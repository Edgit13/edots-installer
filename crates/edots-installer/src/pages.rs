//! Pages: Discover, Search, Installed, Updates, Activity, Settings.

use crate::app::*;
use crate::bg;
use crate::ds::*;
use crate::i18n::Lang;
use crate::icons::{icon, icon_t, Icon};
use crate::widgets::{self, Kind};
use edots_pkg::{catalog, Op, Package, Source};
use edots_theme::{Design, Mode};
use eframe::egui::{self, vec2, Align2, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowMode {
    Browse,
    Installed,
    Update,
}

fn heading(ds: &Ds, ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let p = ui.painter();
    match ds.design {
        Design::Material => {
            ds.text(p, rect.left_center(), Align2::LEFT_CENTER, text, 18.0, ds.pal.on, Fam::Sans);
        }
        Design::Nothing => {
            ds.text(p, rect.left_center(), Align2::LEFT_CENTER, text, 17.0, ds.pal.on, Fam::Dot);
            p.circle_filled(Pos2::new(rect.max.x - 3.0, rect.center().y), 2.0, ds.pal.tert);
            p.line_segment([Pos2::new(rect.min.x + ds.text_width(p, text, 17.0, Fam::Dot) + 14.0, rect.center().y), Pos2::new(rect.max.x - 14.0, rect.center().y)], Stroke::new(1.0, ds.pal.outline_var));
        }
        Design::Linear => {
            let s = format!("// {}", text.to_uppercase());
            ds.text(p, rect.left_center(), Align2::LEFT_CENTER, &s, 11.5, ds.pal.accent, Fam::Mono);
            p.line_segment([Pos2::new(rect.min.x + ds.text_width(p, &s, 11.5, Fam::Mono) + 12.0, rect.center().y), Pos2::new(rect.max.x, rect.center().y)], Stroke::new(1.0, ds.pal.outline_var));
        }
    }
}

/// Wrapping row of chips; returns the clicked index.
fn chips(ds: &Ds, ui: &mut Ui, salt: &str, labels: &[String], sel: usize) -> Option<usize> {
    let w = ui.available_width();
    let p = ui.painter().clone();
    let (h, gap) = (34.0, 8.0);
    let (mut x, mut y) = (0.0, 0.0);
    let (origin, _) = ui.allocate_exact_size(vec2(w, 0.0), Sense::hover());
    let mut pos = vec![];
    for l in labels {
        let cw = widgets::chip_width(ds, &p, l);
        if x + cw > w && x > 0.0 {
            x = 0.0;
            y += h + gap;
        }
        pos.push(Rect::from_min_size(origin.min + vec2(x, y), vec2(cw, h)));
        x += cw + gap;
    }
    ui.allocate_exact_size(vec2(w, y + h), Sense::hover());
    let mut out = None;
    for (i, (l, r)) in labels.iter().zip(pos).enumerate() {
        if widgets::chip(ds, ui, Id::new((salt, i)), r, l, i == sel).clicked() {
            out = Some(i);
        }
    }
    out
}

fn empty_state(ds: &Ds, ui: &mut Ui, ic: Icon, title: &str, sub: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 260.0), Sense::hover());
    let p = ui.painter();
    let c = rect.center() + vec2(0.0, -40.0 + (ds.time as f32 * 1.5).sin() * if ds.motion { 4.0 } else { 0.0 });
    ds.ctx.request_repaint_after(std::time::Duration::from_millis(33));
    match ds.design {
        Design::Material => {
            p.rect_filled(Rect::from_center_size(c, vec2(84.0, 84.0)), 28.0, ds.pal.cont);
        }
        Design::Nothing => {
            for i in 0..16 {
                let a = std::f32::consts::TAU * i as f32 / 16.0;
                p.circle_filled(c + vec2(a.cos(), a.sin()) * 40.0, 1.8, alpha(ds.pal.on, 0.25));
            }
        }
        Design::Linear => {
            p.rect_stroke(Rect::from_center_size(c, vec2(80.0, 80.0)), 0.0, Stroke::new(1.0, ds.pal.outline), StrokeKind::Middle);
        }
    }
    icon(p, c, 34.0, ic, if ds.design == Design::Material { ds.pal.on_cont } else { ds.pal.on }, 1.8);
    ds.text(p, c + vec2(0.0, 70.0), Align2::CENTER_CENTER, title, 18.0, ds.pal.on, ds.title_fam());
    ds.text(p, c + vec2(0.0, 98.0), Align2::CENTER_CENTER, sub, 13.0, ds.pal.var, ds.label_fam());
}

impl App {
    pub(crate) fn src_color(&self, ds: &Ds, s: Source) -> egui::Color32 {
        match s {
            Source::Edots => ds.pal.accent,
            Source::App => ds.pal.tert,
            Source::Repo => ds.pal.success,
            Source::Aur => ds.pal.warning,
            Source::Flatpak => ds.pal.tert,
        }
    }

    /// Install / Update / Remove button, or the live progress pill while a task runs.
    pub(crate) fn action(&self, ds: &Ds, ui: &mut Ui, id: Id, rect: Rect, p: &Package, mode: RowMode) -> Option<Act> {
        let key = p.key();
        let pal = &ds.pal;
        let rr = if ds.design == Design::Linear { ds.shape.sm } else { rect.height() / 2.0 };
        if let Some(t) = self.active_task(&key) {
            let pt = ui.painter();
            pt.rect_filled(rect, rr, pal.hi);
            if ds.design != Design::Material {
                pt.rect_stroke(rect, rr, Stroke::new(1.0, pal.outline_var), StrokeKind::Inside);
            }
            let v = if t.state == TaskState::Queued { None } else { Some(ds.follow(("prog", t.id), t.progress, 0.35)) };
            let label = if t.state == TaskState::Queued { self.tr("Queued").to_string() } else { format!("{}%", (v.unwrap_or(0.0) * 100.0) as u32) };
            ds.text(pt, Pos2::new(rect.center().x, rect.center().y - 5.0), Align2::CENTER_CENTER, &ds.caps(&label), 11.5, pal.on, ds.label_fam());
            let bar = Rect::from_min_max(Pos2::new(rect.min.x + 16.0, rect.max.y - 11.0), Pos2::new(rect.max.x - 16.0, rect.max.y - 5.0));
            widgets::progress(ds, pt, bar, v, pal.accent);
            return None;
        }
        let inst = self.inst_version(p).is_some();
        let upd = inst && self.update_map.contains_key(&key);
        if upd || mode == RowMode::Update {
            return widgets::button(ds, ui, id, rect, self.tr("Update"), Kind::Primary, Some(Icon::Updates)).clicked().then(|| Act::Do(Op::Update, p.clone()));
        }
        if inst {
            if mode == RowMode::Installed {
                let asking = matches!(&self.confirm, Some((k, _)) if *k == key);
                let label = if asking { "Sure?" } else { self.tr("Remove") };
                let r = widgets::button(ds, ui, id, rect, label, Kind::Danger, Some(Icon::Trash));
                return r.clicked().then(|| if asking { Act::Do(Op::Remove, p.clone()) } else { Act::AskRemove(key) });
            }
            let t = ds.anim_slow((id, "inst"), true, 0.5);
            let pt = ui.painter();
            let (fill, col) = if ds.design == Design::Material { (pal.cont, pal.on_cont) } else { (egui::Color32::TRANSPARENT, pal.success) };
            pt.rect_filled(rect, rr, fill);
            if ds.design != Design::Material {
                pt.rect_stroke(rect, rr, Stroke::new(1.0, alpha(pal.success, 0.5)), StrokeKind::Inside);
            }
            let label = ds.caps(self.tr("Installed"));
            let tw = ds.text_width(pt, &label, widgets::label_size(ds), ds.label_fam());
            let x0 = rect.center().x - (tw + 22.0) / 2.0;
            icon_t(pt, Pos2::new(x0 + 8.0, rect.center().y), 15.0, Icon::Check, col, 1.8, t);
            ds.text(pt, Pos2::new(x0 + 22.0, rect.center().y), Align2::LEFT_CENTER, &label, widgets::label_size(ds), col, ds.label_fam());
            ds.keep_animating(t);
            return None;
        }
        widgets::button(ds, ui, id, rect, self.tr("Install"), Kind::Primary, Some(Icon::Download)).clicked().then(|| Act::Do(Op::Install, p.clone()))
    }

    pub fn row(&self, ds: &Ds, ui: &mut Ui, idx: usize, p: &Package, t0: f64, mode: RowMode) -> Option<Act> {
        let w = ui.available_width();
        let e = ds.enter(t0, idx.min(16) as f32 * 0.03, 0.38);
        ds.keep_animating(e);
        let (r0, _) = ui.allocate_exact_size(vec2(w, 76.0), Sense::hover());
        let rect = r0.translate(vec2(0.0, (1.0 - e) * 14.0));
        let mut out = None;
        ui.scope(|ui| {
            ui.set_opacity(e);
            let id = Id::new(("row", p.key(), mode as u8));
            let resp = ui.interact(rect, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ds.anim((id, "h"), resp.hovered());
            let pt = ui.painter().clone();
            widgets::card(ds, &pt, rect, hov, ds.shape.lg);
            widgets::avatar(ds, &pt, Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(48.0, 48.0)), &p.id, &p.name);
            let btn = Rect::from_min_size(Pos2::new(rect.max.x - 16.0 - 118.0, rect.center().y - 18.0), vec2(118.0, 36.0));
            let tag_label = p.source.label();
            let tagw = ds.text_width(&pt, &ds.caps(tag_label), 10.5, Fam::Mono) + 12.0;
            let tx = rect.min.x + 76.0;
            let room = btn.min.x - tx - 16.0;
            let show_tag = room > 260.0;
            let text_w = if show_tag { room - tagw - 12.0 } else { room };
            let name_r = ds.text(&pt, Pos2::new(tx, rect.min.y + 24.0), Align2::LEFT_CENTER, &p.name, 15.5, ds.pal.on, Fam::Sans);
            let ver = match (mode, self.update_map.get(&p.key())) {
                (RowMode::Update, Some(n)) | (_, Some(n)) if mode != RowMode::Browse => format!("{} → {}", p.installed.clone().unwrap_or_default(), n),
                _ => p.version.clone(),
            };
            if !ver.is_empty() && name_r.width() < text_w - 40.0 {
                let col = if mode == RowMode::Update { ds.pal.accent } else { ds.pal.var };
                ds.text_fit(&pt, Pos2::new(name_r.max.x + 10.0, rect.min.y + 18.5), &ver, 11.0, col, Fam::Mono, (text_w - name_r.width() - 10.0).max(10.0), 1);
            }
            ds.text_fit(&pt, Pos2::new(tx, rect.min.y + 40.0), if p.description.is_empty() { &p.id } else { &p.description }, 12.5, ds.pal.var, ds.label_fam(), text_w, 1);
            if show_tag {
                widgets::tag(ds, &pt, Pos2::new(btn.min.x - 12.0 - tagw, rect.center().y), tag_label, self.src_color(ds, p.source));
            }
            let act = self.action(ds, ui, id.with("act"), btn, p, mode);
            if act.is_some() {
                out = act;
            } else if resp.clicked() {
                out = Some(Act::Open(p.clone()));
            }
        });
        out
    }

    fn tile(&self, ds: &Ds, ui: &mut Ui, rect0: Rect, idx: usize, p: &Package, t0: f64) -> Option<Act> {
        let e = ds.enter(t0, idx.min(16) as f32 * 0.035, 0.4);
        ds.keep_animating(e);
        let rect = rect0.translate(vec2(0.0, (1.0 - e) * 16.0));
        let mut out = None;
        ui.scope(|ui| {
            ui.set_opacity(e);
            let id = Id::new(("tile", p.key()));
            let resp = ui.interact(rect, id, Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ds.anim((id, "h"), resp.hovered());
            let lift = hov * -3.0;
            let rect = rect.translate(vec2(0.0, lift));
            let pt = ui.painter().clone();
            widgets::card(ds, &pt, rect, hov, ds.shape.lg);
            widgets::avatar(ds, &pt, Rect::from_min_size(rect.min + vec2(16.0, 16.0), vec2(46.0, 46.0)), &p.id, &p.name);
            let tw = ds.text_width(&pt, &ds.caps(p.source.label()), 10.5, Fam::Mono) + 12.0;
            widgets::tag(ds, &pt, Pos2::new(rect.max.x - 16.0 - tw, rect.min.y + 28.0), p.source.label(), self.src_color(ds, p.source));
            ds.text_fit(&pt, Pos2::new(rect.min.x + 74.0, rect.min.y + 20.0), &p.name, 15.5, ds.pal.on, Fam::Sans, rect.width() - 74.0 - tw - 30.0, 1);
            let sub = if matches!(p.source, Source::Edots | Source::App) { p.origin.as_str() } else { p.category.unwrap_or("") };
            ds.text_fit(&pt, Pos2::new(rect.min.x + 74.0, rect.min.y + 42.0), sub, 11.5, ds.pal.var, ds.label_fam(), 120.0, 1);
            ds.text_fit(&pt, Pos2::new(rect.min.x + 16.0, rect.min.y + 76.0), &p.description, 12.5, ds.pal.var, ds.label_fam(), rect.width() - 32.0, 2);
            let btn = Rect::from_min_size(Pos2::new(rect.min.x + 16.0, rect.max.y - 16.0 - 34.0), vec2(118.0, 34.0));
            let act = self.action(ds, ui, id.with("act"), btn, p, RowMode::Browse);
            if act.is_some() {
                out = act;
            } else if resp.clicked() {
                out = Some(Act::Open(p.clone()));
            }
        });
        out
    }

    fn grid(&self, ds: &Ds, ui: &mut Ui, items: &[Package], t0: f64, acts: &mut Vec<Act>) {
        let w = ui.available_width();
        let gap = 12.0;
        let cols = (((w + gap) / (300.0 + gap)).floor() as usize).max(1);
        let tw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let th = 178.0;
        let rows = items.len().div_ceil(cols);
        let (origin, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (th + gap) - gap.min(rows as f32 * (th + gap))), Sense::hover());
        for (i, p) in items.iter().enumerate() {
            let (c, r) = (i % cols, i / cols);
            let rect = Rect::from_min_size(origin.min + vec2(c as f32 * (tw + gap), r as f32 * (th + gap)), vec2(tw, th));
            if let Some(a) = self.tile(ds, ui, rect, i, p, t0) {
                acts.push(a);
            }
        }
    }

    // ---------------- Discover ----------------

    pub fn page_discover(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 230.0), Sense::hover());
        let pt = ui.painter().clone();
        widgets::card(ds, &pt, rect, 0.0, ds.shape.xl);
        let t = ds.enter(self.hero_t0, 0.0, 0.6);
        ds.keep_animating(t);
        let n = self.products.len();
        let clip = pt.with_clip_rect(rect);
        if t < 1.0 && self.hero_prev != self.hero {
            self.hero_slide(ds, ui, &clip, rect, self.hero_prev, 1.0 - t, -40.0 * t, false, acts);
        }
        self.hero_slide(ds, ui, &clip, rect, self.hero, t, 40.0 * (1.0 - t), true, acts);
        for i in 0..n {
            let on = ds.anim_slow(("hero_dot", i), i == self.hero, 0.3);
            let wd = 8.0 + 18.0 * on;
            let x = rect.max.x - 24.0 - (n - i) as f32 * 22.0 + (22.0 - wd) / 2.0 + 18.0;
            let r = Rect::from_min_size(Pos2::new(x, rect.max.y - 24.0), vec2(wd, 6.0));
            if ui.interact(r.expand(6.0), Id::new(("hd", i)), Sense::click()).clicked() {
                acts.push(Act::Hero(i));
            }
            pt.rect_filled(r, if ds.design == Design::Linear { 0.0 } else { 3.0 }, mix(alpha(ds.pal.on, 0.3), ds.pal.accent, on));
        }
        ui.add_space(10.0);
        heading(ds, ui, self.tr("Edots products"));
        self.grid(ds, ui, &self.products, self.view_t0 + 0.2, acts);
        let apps: Vec<Package> = self.apps.iter().filter(|p| self.caps.supports(p.source)).cloned().collect();
        if !apps.is_empty() {
            ui.add_space(10.0);
            heading(ds, ui, self.tr("Edots apps"));
            self.grid(ds, ui, &apps, self.view_t0 + 0.28, acts);
        }
        ui.add_space(10.0);
        heading(ds, ui, self.tr("Popular apps"));
        let mut labels = vec![self.tr("All").to_string()];
        labels.extend(catalog::CATEGORIES.iter().map(|c| self.tr(c).to_string()));
        let sel = self.category.map(|c| c + 1).unwrap_or(0);
        if let Some(i) = chips(ds, ui, "cat", &labels, sel) {
            acts.push(Act::Category(if i == 0 { None } else { Some(i - 1) }));
        }
        let cat_t0 = ds.time - ds.follow("cat_t", 0.0, 0.0) as f64;
        let _ = cat_t0;
        let items: Vec<Package> = self.curated.iter().filter(|p| self.category.map(|c| p.category == Some(catalog::CATEGORIES[c])).unwrap_or(true)).filter(|p| self.caps.supports(p.source)).cloned().collect();
        self.grid(ds, ui, &items, self.view_t0 + 0.35, acts);
    }

    #[allow(clippy::too_many_arguments)]
    fn hero_slide(&self, ds: &Ds, ui: &mut Ui, pt: &egui::Painter, rect: Rect, i: usize, a: f32, xoff: f32, live: bool, acts: &mut Vec<Act>) {
        let p = &self.products[i];
        let mut painter = pt.clone();
        painter.set_opacity(a);
        let art = Rect::from_min_max(Pos2::new(rect.min.x + rect.width() * 0.54, rect.min.y), rect.max).translate(vec2(xoff * 0.6, 0.0));
        bg::hero_art(ds, &painter, art, i);
        let x = rect.min.x + 32.0 + xoff;
        ds.text(&painter, Pos2::new(x, rect.min.y + 34.0), Align2::LEFT_CENTER, &ds.caps(self.tr("Featured")), 11.5, ds.pal.accent, Fam::Mono);
        ds.text(&painter, Pos2::new(x, rect.min.y + 74.0), Align2::LEFT_CENTER, &p.name, if ds.design == Design::Linear { 30.0 } else { 36.0 }, ds.pal.on, ds.title_fam());
        ds.text_fit(&painter, Pos2::new(x, rect.min.y + 104.0), &p.description, 14.0, ds.pal.var, ds.label_fam(), rect.width() * 0.46 - 20.0, 3);
        if live {
            let by = rect.max.y - 30.0 - 40.0;
            let b1 = Rect::from_min_size(Pos2::new(x, by), vec2(132.0, 40.0));
            if let Some(act) = self.action(ds, ui, Id::new(("hero_act", i)), b1, p, RowMode::Browse) {
                acts.push(act);
            }
            let b2 = Rect::from_min_size(Pos2::new(x + 144.0, by), vec2(130.0, 40.0));
            if widgets::button(ds, ui, Id::new(("hero_more", i)), b2, self.tr("Details"), Kind::Tonal, None).clicked() {
                acts.push(Act::Open(p.clone()));
            }
        }
    }

    // ---------------- Search ----------------

    pub fn page_search(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        let mut labels = vec![format!("{} {}", self.tr("All"), self.results.len())];
        let mut srcs: Vec<Option<Source>> = vec![None];
        for s in Source::ALL {
            if self.caps.supports(s) {
                let n = self.results.iter().filter(|(p, _)| p.source == s).count();
                labels.push(format!("{} {}", s.label(), n));
                srcs.push(Some(s));
            }
        }
        let sel = srcs.iter().position(|s| *s == self.filter).unwrap_or(0);
        if let Some(i) = chips(ds, ui, "sf", &labels, sel) {
            acts.push(Act::Filter(srcs[i]));
        }
        let shown: Vec<&(Package, f64)> = self.results.iter().filter(|(p, _)| self.filter.map(|f| p.source == f).unwrap_or(true)).collect();
        if !self.pending.is_empty() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            widgets::spinner(ds, ui.painter(), r.left_center() + vec2(9.0, 0.0), 7.0, ds.pal.accent);
            let mut names: Vec<&str> = self.pending.iter().map(|s| s.label()).collect();
            names.sort();
            ds.text(ui.painter(), r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, &format!("{} {}", self.tr("Searching…"), names.join(", ")), 12.5, ds.pal.var, ds.label_fam());
        }
        if shown.is_empty() && !self.pending.is_empty() {
            for i in 0..5 {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 76.0), Sense::hover());
                widgets::skeleton(ds, ui.painter(), r, ds.shape.lg);
                let _ = i;
            }
        }
        for (i, (p, t0)) in shown.iter().enumerate() {
            if let Some(a) = self.row(ds, ui, i, p, *t0, RowMode::Browse) {
                acts.push(a);
            }
        }
        if shown.is_empty() && self.pending.is_empty() {
            empty_state(ds, ui, Icon::Search, self.tr("No results"), self.tr("Try another name or source"));
        }
        for n in &self.notes {
            ui.label(RichText::new(n).color(ds.pal.warning).size(12.0));
        }
    }

    // ---------------- Installed ----------------

    pub fn page_installed(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        let mut items: Vec<Package> = self.installed.values().filter(|p| !matches!(self.overrides.get(&p.key()), Some(None))).cloned().collect();
        for t in self.tasks.iter().filter(|t| t.state == TaskState::Done && t.op != Op::Remove) {
            if let Some(p) = &t.pkg {
                if !items.iter().any(|x| x.key() == p.key()) && matches!(self.overrides.get(&p.key()), Some(Some(_))) {
                    let mut q = p.clone();
                    q.installed = self.inst_version(p);
                    items.push(q);
                }
            }
        }
        let q = self.query.trim().to_lowercase();
        items.retain(|p| q.is_empty() || p.name.to_lowercase().contains(&q) || p.id.contains(&q));
        let mut labels = vec![format!("{} {}", self.tr("All"), items.len())];
        let mut srcs: Vec<Option<Source>> = vec![None];
        for s in Source::ALL {
            let n = items.iter().filter(|p| p.source == s).count();
            if n > 0 {
                labels.push(format!("{} {}", s.label(), n));
                srcs.push(Some(s));
            }
        }
        let sel = srcs.iter().position(|s| *s == self.filter).unwrap_or(0);
        if let Some(i) = chips(ds, ui, "if", &labels, sel) {
            acts.push(Act::Filter(srcs[i]));
        }
        items.retain(|p| self.filter.map(|f| p.source == f).unwrap_or(true));
        items.sort_by(|a, b| (a.source, a.name.to_lowercase()).cmp(&(b.source, b.name.to_lowercase())));
        if items.is_empty() {
            empty_state(ds, ui, Icon::Installed, self.tr("Nothing installed yet"), "");
        }
        for (i, p) in items.iter().enumerate() {
            if let Some(a) = self.row(ds, ui, i, p, self.view_t0, RowMode::Installed) {
                acts.push(a);
            }
        }
    }

    // ---------------- Updates ----------------

    pub fn page_updates(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, 96.0), Sense::hover());
        let pt = ui.painter().clone();
        widgets::card(ds, &pt, rect, 0.0, ds.shape.xl);
        let n = self.updates.len();
        let num = ds.follow("upd_n", n as f32, 0.5).round() as usize;
        ds.text(&pt, Pos2::new(rect.min.x + 30.0, rect.center().y), Align2::LEFT_CENTER, &num.to_string(), 44.0, if n > 0 { ds.pal.accent } else { ds.pal.success }, ds.title_fam());
        let label = if self.checking { self.tr("Checking for updates…") } else if n == 0 { self.tr("Everything is up to date") } else { self.tr("updates available") };
        let nx = rect.min.x + 30.0 + ds.text_width(&pt, &num.to_string(), 44.0, ds.title_fam()) + 18.0;
        ds.text(&pt, Pos2::new(nx, rect.center().y), Align2::LEFT_CENTER, label, 15.0, ds.pal.on, ds.label_fam());
        if self.checking {
            widgets::spinner(ds, &pt, Pos2::new(rect.max.x - 40.0, rect.center().y), 10.0, ds.pal.accent);
        } else {
            let bw = widgets::button_width(ds, &pt, self.tr("Check again"), true);
            let mut x = rect.max.x - 24.0 - bw;
            if widgets::button(ds, ui, Id::new("chk"), Rect::from_min_size(Pos2::new(x, rect.center().y - 20.0), vec2(bw, 40.0)), self.tr("Check again"), Kind::Tonal, Some(Icon::Refresh)).clicked() {
                acts.push(Act::CheckUpdates);
            }
            if n > 0 && self.running_count() == 0 {
                let uw = widgets::button_width(ds, &pt, self.tr("Update all"), true);
                x -= uw + 10.0;
                if widgets::button(ds, ui, Id::new("upall"), Rect::from_min_size(Pos2::new(x, rect.center().y - 20.0), vec2(uw, 40.0)), self.tr("Update all"), Kind::Primary, Some(Icon::Download)).clicked() {
                    acts.push(Act::Bulk);
                }
            }
        }
        for e in &self.update_errors {
            ui.label(RichText::new(e).color(ds.pal.warning).size(12.0));
        }
        if n == 0 && !self.checking {
            let (r, _) = ui.allocate_exact_size(vec2(w, 280.0), Sense::hover());
            let t = ds.enter(self.updates_t0, 0.1, 0.9);
            ds.keep_animating(t);
            let c = r.center() + vec2(0.0, -20.0);
            let pt = ui.painter();
            let col = ds.pal.success;
            let n = 40;
            let pts: Vec<Pos2> = (0..=(n as f32 * t.min(0.7) / 0.7) as usize).map(|i| c + vec2((i as f32 / n as f32 * std::f32::consts::TAU - 1.57).cos(), (i as f32 / n as f32 * std::f32::consts::TAU - 1.57).sin()) * 46.0).collect();
            if pts.len() > 1 {
                pt.add(egui::Shape::line(pts, Stroke::new(2.5, col)));
            }
            icon_t(pt, c, 56.0, Icon::Check, col, 3.0, ((t - 0.6) / 0.4).clamp(0.0, 1.0));
            ds.text(pt, c + vec2(0.0, 86.0), Align2::CENTER_CENTER, self.tr("Everything on your system is up to date."), 14.0, ds.pal.var, ds.label_fam());
        }
        for (i, p) in self.updates.iter().enumerate() {
            if let Some(a) = self.row(ds, ui, i, p, self.updates_t0.max(self.view_t0), RowMode::Update) {
                acts.push(a);
            }
        }
    }

    // ---------------- Activity ----------------

    pub fn page_activity(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.tasks.is_empty() {
            empty_state(ds, ui, Icon::Activity, self.tr("No activity yet"), self.tr("Installs and updates show up here"));
            return;
        }
        let w = ui.available_width();
        let h = (ui.clip_rect().height() - 16.0).max(380.0);
        let (area, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let lw = (w * 0.4).clamp(280.0, 400.0);
        let left = Rect::from_min_size(area.min, vec2(lw, h));
        let right = Rect::from_min_max(Pos2::new(left.max.x + 14.0, area.min.y), area.max);
        let sel = self.sel_task.or_else(|| self.tasks.last().map(|t| t.id));
        let pt = ui.painter().clone();
        let mut y = left.min.y;
        for (i, t) in self.tasks.iter().rev().enumerate() {
            let r = Rect::from_min_size(Pos2::new(left.min.x, y), vec2(lw, 66.0));
            y += 74.0;
            if r.min.y > area.max.y {
                break;
            }
            let e = ds.enter(t.t0, 0.0, 0.35);
            ds.keep_animating(e);
            let r = r.translate(vec2((1.0 - e) * -24.0, 0.0));
            let id = Id::new(("task", t.id));
            let resp = ui.interact(r, id, Sense::click());
            let hov = ds.anim((id, "h"), resp.hovered() || sel == Some(t.id));
            let mut p2 = pt.clone();
            p2.set_opacity(e);
            widgets::card(ds, &p2, r, hov, ds.shape.lg);
            ds.text_fit(&p2, r.min.xy_offset(16.0, 14.0), &t.title, 14.0, ds.pal.on, Fam::Sans, lw - 120.0, 1);
            let (lab, col) = match &t.state {
                TaskState::Queued => (self.tr("Queued"), ds.pal.var),
                TaskState::Running => (self.tr("Running"), ds.pal.accent),
                TaskState::Done => (self.tr("Done"), ds.pal.success),
                TaskState::Failed(_) => (self.tr("Failed"), ds.pal.error),
            };
            let tw = ds.text_width(&p2, &ds.caps(lab), 10.5, Fam::Mono) + 12.0;
            widgets::tag(ds, &p2, Pos2::new(r.max.x - 14.0 - tw, r.min.y + 24.0), lab, col);
            let v = match t.state {
                TaskState::Queued => None,
                TaskState::Running if t.progress <= 0.0 => None,
                _ => Some(ds.follow(("tp", t.id), t.progress, 0.35)),
            };
            widgets::progress(ds, &p2, Rect::from_min_max(Pos2::new(r.min.x + 16.0, r.max.y - 18.0), Pos2::new(r.max.x - 16.0, r.max.y - 10.0)), v, if matches!(t.state, TaskState::Failed(_)) { ds.pal.error } else { ds.pal.accent });
            if resp.clicked() {
                acts.push(Act::SelectTask(t.id));
            }
            let _ = i;
        }
        // log panel
        widgets::card(ds, &pt, right, 0.0, ds.shape.lg);
        if let Some(t) = sel.and_then(|id| self.tasks.iter().find(|t| t.id == id)) {
            ds.text_fit(&pt, right.min.xy_offset(18.0, 16.0), &t.title, 14.0, ds.pal.on, Fam::Sans, right.width() - 180.0, 1);
            let bw = widgets::button_width(ds, &pt, self.tr("Copy log"), false);
            if widgets::button(ds, ui, Id::new("cplog"), Rect::from_min_size(Pos2::new(right.max.x - 14.0 - bw, right.min.y + 10.0), vec2(bw, 32.0)), self.tr("Copy log"), Kind::Ghost, None).clicked() {
                acts.push(Act::CopyLog(t.id));
            }
            let inner = Rect::from_min_max(right.min + vec2(18.0, 54.0), right.max - vec2(14.0, 12.0));
            let mut cui = ui.new_child(UiBuilder::new().max_rect(inner));
            cui.set_clip_rect(inner);
            egui::ScrollArea::vertical().id_salt(("log", t.id)).stick_to_bottom(true).auto_shrink([false, false]).show(&mut cui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.set_width(inner.width());
                for l in &t.logs {
                    let low = l.to_lowercase();
                    let col = if l.starts_with("$ ") { ds.pal.accent } else if low.contains("error") || low.contains("failed") { ds.pal.error } else if low.contains("warning") { ds.pal.warning } else if l.trim_start().starts_with('(') { ds.pal.var } else { ds.pal.on };
                    ui.add(egui::Label::new(RichText::new(l).font(ds.font(Fam::Mono, 12.0)).color(col)).wrap());
                }
            });
        } else {
            ds.text(&pt, right.center(), Align2::CENTER_CENTER, self.tr("Select a task to see its log"), 13.0, ds.pal.var, ds.label_fam());
        }
    }

    // ---------------- Settings ----------------

    pub fn page_settings(&self, ds: &Ds, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.spacing_mut().item_spacing = vec2(12.0, 14.0);
        let w = ui.available_width().min(760.0);
        let pt = ui.painter().clone();
        let pal = &ds.pal;
        let row_h = 60.0;
        // Appearance
        let (r, _) = ui.allocate_exact_size(vec2(w, 56.0 + row_h * 4.0), Sense::hover());
        widgets::card(ds, &pt, r, 0.0, ds.shape.xl);
        ds.text(&pt, r.min.xy_offset(24.0, 30.0).to_left_center(), Align2::LEFT_CENTER, self.tr("Appearance"), 16.0, pal.on, ds.title_fam());
        let rows_top = r.min.y + 56.0;
        let lab = |i: usize, text: &str, sub: &str| {
            let y = rows_top + i as f32 * row_h + row_h / 2.0;
            ds.text(&pt, Pos2::new(r.min.x + 24.0, y - if sub.is_empty() { 0.0 } else { 8.0 }), Align2::LEFT_CENTER, text, 14.0, pal.on, ds.label_fam());
            if !sub.is_empty() {
                ds.text(&pt, Pos2::new(r.min.x + 24.0, y + 10.0), Align2::LEFT_CENTER, sub, 11.5, pal.var, ds.label_fam());
            }
            y
        };
        let y = lab(0, self.tr("Design"), self.tr("Follow the desktop theme or pick one here"));
        let dsel = match self.prefs.design { None => 0, Some(Design::Material) => 1, Some(Design::Nothing) => 2, Some(Design::Linear) => 3 };
        if let Some(i) = widgets::segmented(ds, ui, Id::new("seg_design"), Rect::from_center_size(Pos2::new(r.max.x - 24.0 - 230.0, y), vec2(460.0, 38.0)), &[self.tr("Follow desktop"), "Material 3", "Nothing", "Linear"], dsel) {
            acts.push(Act::SetDesign([None, Some(Design::Material), Some(Design::Nothing), Some(Design::Linear)][i]));
        }
        let y = lab(1, self.tr("Mode"), "");
        let msel = match self.prefs.mode { None | Some(Mode::System) => 0, Some(Mode::Dark) => 1, Some(Mode::Light) => 2 };
        if let Some(i) = widgets::segmented(ds, ui, Id::new("seg_mode"), Rect::from_center_size(Pos2::new(r.max.x - 24.0 - 160.0, y), vec2(320.0, 38.0)), &[self.tr("Follow desktop"), self.tr("Dark"), self.tr("Light")], msel) {
            acts.push(Act::SetMode([None, Some(Mode::Dark), Some(Mode::Light)][i]));
        }
        let y = lab(2, self.tr("Language"), "");
        let lsel = match self.prefs.lang { None => 0, Some(Lang::En) => 1, Some(Lang::Uk) => 2 };
        if let Some(i) = widgets::segmented(ds, ui, Id::new("seg_lang"), Rect::from_center_size(Pos2::new(r.max.x - 24.0 - 160.0, y), vec2(320.0, 38.0)), &[self.tr("Auto"), "English", "Українська"], lsel) {
            acts.push(Act::SetLang([None, Some(Lang::En), Some(Lang::Uk)][i]));
        }
        let y = lab(3, self.tr("Ambient effects"), self.tr("Animated backdrop and artwork"));
        if widgets::switch(ds, ui, Id::new("sw_amb"), Pos2::new(r.max.x - 24.0 - 46.0, y - 13.0), self.prefs.ambient).clicked() {
            acts.push(Act::Ambient(!self.prefs.ambient));
        }
        // Tools
        let (r, _) = ui.allocate_exact_size(vec2(w, 112.0), Sense::hover());
        widgets::card(ds, &pt, r, 0.0, ds.shape.xl);
        ds.text(&pt, Pos2::new(r.min.x + 24.0, r.min.y + 30.0), Align2::LEFT_CENTER, self.tr("Detected tools"), 16.0, pal.on, ds.title_fam());
        let tools = [("pacman", self.caps.pacman), (self.caps.aur_helper.as_deref().unwrap_or("paru / yay"), self.caps.aur_helper.is_some()), ("flatpak", self.caps.flatpak), ("edots", self.caps.edots), ("git", self.caps.git), ("cargo", self.caps.cargo), ("pkexec", self.caps.pkexec)];
        let (mut x, mut yy) = (r.min.x + 24.0, r.min.y + 62.0);
        for (name, ok) in tools {
            let cw = ds.text_width(&pt, name, 12.5, Fam::Mono) + 52.0;
            if x + cw > r.max.x - 20.0 {
                x = r.min.x + 24.0;
                yy += 40.0;
            }
            let cr = Rect::from_min_size(Pos2::new(x, yy), vec2(cw, 32.0));
            let col = if ok { pal.success } else { pal.error };
            pt.rect_filled(cr, if ds.design == Design::Linear { 2.0 } else { 16.0 }, alpha(col, 0.12));
            icon(&pt, Pos2::new(cr.min.x + 18.0, cr.center().y), 13.0, if ok { Icon::Check } else { Icon::Close }, col, 1.8);
            ds.text(&pt, Pos2::new(cr.min.x + 34.0, cr.center().y), Align2::LEFT_CENTER, name, 12.5, pal.on, Fam::Mono);
            x += cw + 8.0;
        }
        // About
        let (r, _) = ui.allocate_exact_size(vec2(w, 120.0), Sense::hover());
        widgets::card(ds, &pt, r, 0.0, ds.shape.xl);
        ds.text(&pt, Pos2::new(r.min.x + 24.0, r.min.y + 30.0), Align2::LEFT_CENTER, &format!("Edots Installer {}", env!("CARGO_PKG_VERSION")), 16.0, pal.on, ds.title_fam());
        if self.demo {
            ds.text(&pt, Pos2::new(r.min.x + 24.0, r.min.y + 54.0), Align2::LEFT_CENTER, self.tr("Demo mode: nothing is really installed"), 12.0, pal.warning, ds.label_fam());
        }
        let mut x = r.min.x + 24.0;
        for (i, (label, url)) in [("ekhub.pp.ua", "https://ekhub.pp.ua/"), ("GitHub", "https://github.com/Edgit13/Dotfiles")].into_iter().enumerate() {
            let bw = widgets::button_width(ds, &pt, label, true);
            let bx = x;
            x += bw + 10.0;
            let x = bx;
            if widgets::button(ds, ui, Id::new(("about", i)), Rect::from_min_size(Pos2::new(x, r.max.y - 52.0), vec2(bw, 36.0)), label, Kind::Tonal, Some(Icon::External)).clicked() {
                acts.push(Act::Url(url.into()));
            }
        }
    }
}

trait PosExt {
    fn xy_offset(self, x: f32, y: f32) -> Pos2;
    fn to_left_center(self) -> Pos2;
}
impl PosExt for Pos2 {
    fn xy_offset(self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.x + x, self.y + y)
    }
    fn to_left_center(self) -> Pos2 {
        self
    }
}
