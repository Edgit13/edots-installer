//! eframe glue: window layout, sidebar, header, page switching and overlays.

use crate::app::*;
use crate::bg;
use crate::ds::*;
use crate::icons::{icon, Icon};
use crate::widgets::{self, Kind};
use edots_theme::Design;
use eframe::egui::{self, vec2, Align2, Id, Pos2, Rect, Sense, Stroke, StrokeKind, UiBuilder};

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        self.poll_events(now);
        self.poll_theme(now);
        ctx.request_repaint_after(std::time::Duration::from_millis(600));
        self.shortcuts(ctx, now);
        if self.query_dirty && now - self.query_edit > 0.3 {
            self.query_dirty = false;
            if matches!(self.view, View::Discover | View::Search) {
                if self.query.trim().chars().count() >= 2 {
                    self.set_view(View::Search, now);
                    self.start_search(now);
                } else if self.view == View::Search {
                    self.searched.clear();
                    self.results.clear();
                    let b = if self.back_view == View::Search { View::Discover } else { self.back_view };
                    self.set_view(b, now);
                }
            }
        } else if self.query_dirty {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }
        // hero auto-advance
        if self.view == View::Discover && self.to.motion.enabled && now - self.hero_t0 > 7.0 {
            self.acts.push(Act::Hero(self.hero + 1));
        }
        if self.running_count() > 0 {
            ctx.request_repaint();
        }
        self.toasts.retain(|t| now - t.t0 < 5.0);
        if !self.toasts.is_empty() {
            ctx.request_repaint();
        }
        if let Some((_, t0)) = self.confirm {
            if now - t0 > 3.0 {
                self.confirm = None;
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ds = self.make_ds(&ctx);
        self.style_for(&ds);
        let full = ui.max_rect();
        bg::backdrop(&ds, ui.painter(), full);

        let compact = full.width() < 1000.0;
        let sw = ds.follow("sidebar_w", if compact { 76.0 } else { 228.0 }, 0.3);
        let linear = ds.design == Design::Linear;
        let side = if linear { Rect::from_min_max(full.min, Pos2::new(full.min.x + sw, full.max.y)) } else { Rect::from_min_max(full.min + vec2(12.0, 12.0), Pos2::new(full.min.x + 12.0 + sw, full.max.y - 12.0)) };
        self.sidebar(&ds, ui, side, sw < 140.0);

        let left = side.max.x + 22.0;
        let right = full.max.x - 26.0;
        let header = Rect::from_min_max(Pos2::new(left, 18.0), Pos2::new(right, 74.0));
        self.header(&ds, ui, header);

        let content = Rect::from_min_max(Pos2::new(left, 90.0), Pos2::new(right, full.max.y - 8.0));
        let enter = ds.enter(self.view_t0, 0.0, 0.32);
        ds.keep_animating(enter);
        let mut cui = ui.new_child(UiBuilder::new().max_rect(content.translate(vec2(0.0, (1.0 - enter) * 16.0))));
        cui.set_clip_rect(content.expand2(vec2(8.0, 0.0)));
        cui.set_opacity(enter);
        let acts = egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("page", self.view as u8)).show(&mut cui, |ui| ui.set_width(content.width()).pipe(|_| self.page(&ds, ui))).inner;
        self.acts.extend(acts);

        self.overlays(&ds, &ctx);
        self.apply_acts(ctx.input(|i| i.time));
        self.dev_shot(&ctx);
    }
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}

impl App {
    fn page(&self, ds: &Ds, ui: &mut egui::Ui) -> Vec<Act> {
        let mut acts = Vec::new();
        match self.view {
            View::Discover => self.page_discover(ds, ui, &mut acts),
            View::Search => self.page_search(ds, ui, &mut acts),
            View::Installed => self.page_installed(ds, ui, &mut acts),
            View::Updates => self.page_updates(ds, ui, &mut acts),
            View::Activity => self.page_activity(ds, ui, &mut acts),
            View::Settings => self.page_settings(ds, ui, &mut acts),
        }
        ui.add_space(24.0);
        acts
    }

    fn sidebar(&mut self, ds: &Ds, ui: &mut egui::Ui, rect: Rect, collapsed: bool) {
        let p = ui.painter().clone();
        let pal = &ds.pal;
        match ds.design {
            Design::Linear => {
                p.rect_filled(rect, 0.0, alpha(pal.lo, 0.9));
                p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0, pal.outline_var));
            }
            Design::Material => widgets::card(ds, &p, rect, 0.0, ds.shape.xl),
            Design::Nothing => widgets::card(ds, &p, rect, 0.0, ds.shape.lg),
        }
        // logo
        let lc = Pos2::new(rect.min.x + 38.0, rect.min.y + 44.0);
        match ds.design {
            Design::Material => {
                p.rect_filled(Rect::from_center_size(lc, vec2(34.0, 34.0)), 12.0, pal.accent);
                icon(&p, lc, 20.0, Icon::Discover, pal.on_accent, 1.8);
            }
            Design::Nothing => {
                for i in 0..8 {
                    let a = std::f32::consts::TAU * i as f32 / 8.0;
                    p.circle_filled(lc + vec2(a.cos(), a.sin()) * 13.0, 2.0, if i == 0 { pal.tert } else { pal.on });
                }
            }
            Design::Linear => {
                p.rect_stroke(Rect::from_center_size(lc, vec2(30.0, 30.0)), 0.0, Stroke::new(1.0, pal.accent), StrokeKind::Middle);
                p.line_segment([lc + vec2(-8.0, 8.0), lc + vec2(8.0, -8.0)], Stroke::new(1.5, pal.accent));
            }
        }
        let show_text = ds.follow("side_text", if collapsed { 0.0 } else { 1.0 }, 0.2);
        if show_text > 0.05 {
            let pp = p.clone();
            let mut pp = pp;
            pp.set_opacity(show_text);
            ds.text(&pp, Pos2::new(rect.min.x + 64.0, rect.min.y + 34.0), Align2::LEFT_CENTER, &ds.caps("Edots"), if ds.shape.label_caps { 15.0 } else { 19.0 }, pal.on, ds.title_fam());
            ds.text(&pp, Pos2::new(rect.min.x + 64.0, rect.min.y + 57.0), Align2::LEFT_CENTER, &ds.caps("Installer"), 11.0, pal.var, ds.label_fam());
        }
        let items: [(View, Icon, &'static str); 4] = [(View::Discover, Icon::Discover, "Discover"), (View::Installed, Icon::Installed, "Installed"), (View::Updates, Icon::Updates, "Updates"), (View::Activity, Icon::Activity, "Activity")];
        let top = rect.min.y + 96.0;
        let h = 46.0;
        let cur = match self.view {
            View::Search => View::Discover,
            v => v,
        };
        let all: Vec<(View, Icon, &'static str, f32)> = items.iter().map(|(v, i, l)| (*v, *i, *l, 0.0)).chain(std::iter::once((View::Settings, Icon::Settings, "Settings", rect.height() - 96.0 - 54.0 - 4.0 * h))).collect();
        // sliding indicator
        let idx = all.iter().position(|a| a.0 == cur).unwrap_or(0);
        let y_of = |i: usize| top + i as f32 * h + if all[i].0 == View::Settings { all[i].3 } else { 0.0 };
        let iy = ds.follow("nav_y", y_of(idx), 0.32);
        let ind = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, iy), vec2(rect.width() - 20.0, h - 6.0));
        match ds.design {
            Design::Material => {
                p.rect_filled(ind, (h - 6.0) / 2.0, pal.cont);
            }
            Design::Nothing => {
                p.rect_stroke(ind, (h - 6.0) / 2.0, Stroke::new(1.0, pal.outline), StrokeKind::Inside);
                p.circle_filled(Pos2::new(ind.min.x + 8.0, ind.center().y), 2.5, pal.tert);
            }
            Design::Linear => {
                p.rect_filled(ind, 2.0, alpha(pal.accent, 0.10));
                p.rect_filled(Rect::from_min_size(ind.min, vec2(2.0, ind.height())), 0.0, pal.accent);
            }
        }
        let badge_updates = self.updates.len();
        let running = self.running_count();
        for (i, (v, ic, label, _)) in all.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, y_of(i)), vec2(rect.width() - 20.0, h - 6.0));
            let resp = ui.interact(r, Id::new(("nav", i)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ds.anim(("navh", i), resp.hovered());
            let active = *v == cur;
            let on_col = match ds.design {
                Design::Material => pal.on_cont,
                Design::Linear => pal.accent,
                Design::Nothing => pal.on,
            };
            let col = mix(mix(pal.var, pal.on, hov), on_col, ds.anim(("nava", i), active));
            let ic_c = Pos2::new(r.min.x + 26.0, r.center().y);
            icon(&p, ic_c, 20.0, *ic, col, 1.7);
            if show_text > 0.05 {
                let mut pp = p.clone();
                pp.set_opacity(show_text);
                ds.text(&pp, Pos2::new(r.min.x + 50.0, r.center().y), Align2::LEFT_CENTER, &ds.caps(self.tr(label)), if ds.shape.label_caps { 12.0 } else { 14.0 }, col, ds.label_fam());
            }
            let n = match v {
                View::Updates => badge_updates,
                View::Activity => running,
                _ => 0,
            };
            if n > 0 {
                let c = if collapsed { Pos2::new(r.min.x + 38.0, r.center().y - 10.0) } else { Pos2::new(r.max.x - 22.0, r.center().y) };
                let col = if *v == View::Activity { pal.accent } else if ds.design == Design::Nothing { pal.tert } else { pal.accent };
                p.circle_filled(c, 10.0, col);
                ds.text(&p, c, Align2::CENTER_CENTER, &n.min(99).to_string(), 11.0, if ds.design == Design::Nothing { egui::Color32::WHITE } else { pal.on_accent }, Fam::Mono);
            }
            if resp.clicked() {
                self.acts.push(Act::View(*v));
            }
        }
        if self.demo && show_text > 0.5 {
            ds.text(&p, Pos2::new(rect.min.x + 24.0, rect.max.y - 70.0), Align2::LEFT_CENTER, &ds.caps("demo mode"), 10.5, pal.warning, Fam::Mono);
        }
    }

    fn header(&mut self, ds: &Ds, ui: &mut egui::Ui, rect: Rect) {
        let pal = ds.pal;
        let p = ui.painter().clone();
        let title = match self.view {
            View::Discover => "Discover",
            View::Search => "Search",
            View::Installed => "Installed",
            View::Updates => "Updates",
            View::Activity => "Activity",
            View::Settings => "Settings",
        };
        let e = ds.enter(self.view_t0, 0.05, 0.4);
        let mut tp = p.clone();
        tp.set_opacity(e);
        let (size, txt) = match ds.design {
            Design::Material => (28.0, self.tr(title).to_string()),
            Design::Nothing => (30.0, self.tr(title).to_string()),
            Design::Linear => (15.0, ds.caps(self.tr(title))),
        };
        ds.text(&tp, Pos2::new(rect.min.x + (1.0 - e) * 14.0, rect.center().y), Align2::LEFT_CENTER, &txt, size, pal.on, ds.title_fam());

        // search field
        let focused_t = ds.anim_slow("search_focus", ui.memory(|m| m.has_focus(Id::new("search_box"))), 0.25);
        let w = 340.0 + 70.0 * focused_t;
        let field = Rect::from_min_size(Pos2::new(rect.max.x - w, rect.center().y - 20.0), vec2(w, 40.0));
        let r = if ds.design == Design::Linear { ds.shape.sm } else { 20.0 };
        match ds.design {
            Design::Material => {
                p.rect_filled(field, r, mix(pal.hi, pal.hst, focused_t));
            }
            _ => {
                p.rect_filled(field, r, alpha(pal.lo, 0.9));
                p.rect_stroke(field, r, Stroke::new(1.0, mix(pal.outline_var, if ds.design == Design::Linear { pal.accent } else { pal.on }, focused_t)), StrokeKind::Inside);
            }
        }
        icon(&p, Pos2::new(field.min.x + 22.0, field.center().y), 17.0, Icon::Search, mix(pal.var, pal.accent, focused_t), 1.7);
        let hint = if matches!(self.view, View::Discover | View::Search) { self.tr("Search apps, packages, Flatpaks…") } else { self.tr("Filter…") };
        let te_rect = Rect::from_min_max(Pos2::new(field.min.x + 40.0, field.min.y + 4.0), Pos2::new(field.max.x - 40.0, field.max.y - 4.0));
        let before = self.query.clone();
        let fam = if ds.shape.label_caps { Fam::Mono } else { Fam::Sans };
        let resp = ui.put(
            te_rect,
            egui::TextEdit::singleline(&mut self.query)
                .id(Id::new("search_box"))
                .hint_text(egui::RichText::new(hint).color(pal.var))
                .font(ds.font(fam, 14.0))
                .text_color(pal.on)
                .frame(egui::Frame::NONE)
                .vertical_align(egui::Align::Center),
        );
        if self.focus_search {
            self.focus_search = false;
            resp.request_focus();
        }
        if self.query != before {
            self.query_dirty = true;
            self.query_edit = ds.time;
        }
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && matches!(self.view, View::Search | View::Discover) && self.query.trim().chars().count() >= 2 {
            self.searched.clear();
            self.set_view(View::Search, ds.time);
            self.start_search(ds.time);
        }
        if !self.query.is_empty() {
            let cr = Rect::from_center_size(Pos2::new(field.max.x - 22.0, field.center().y), vec2(26.0, 26.0));
            if widgets::icon_button(ds, ui, Id::new("clear_q"), cr, Icon::Close, self.tr("Close")).clicked() {
                self.query.clear();
                self.query_dirty = true;
                self.query_edit = ds.time - 1.0;
            }
        }

        // design cycle + queue pill, to the left of the field
        let mut x = field.min.x - 14.0;
        let br = Rect::from_min_size(Pos2::new(x - 40.0, rect.center().y - 20.0), vec2(40.0, 40.0));
        if widgets::icon_button(ds, ui, Id::new("cycle_design"), br, Icon::Palette, self.tr("Cycle design")).clicked() {
            let next = match self.prefs.design {
                None => Some(Design::Material),
                Some(Design::Material) => Some(Design::Nothing),
                Some(Design::Nothing) => Some(Design::Linear),
                Some(Design::Linear) => None,
            };
            self.acts.push(Act::SetDesign(next));
        }
        x = br.min.x - 12.0;
        if let Some(t) = self.tasks.iter().rev().find(|t| t.active()) {
            let label = format!("{} {}", t.title, if t.state == TaskState::Queued { String::new() } else { format!("{}%", (t.progress * 100.0) as u32) });
            let tw = ds.text_width(&p, &label, 12.5, ds.label_fam()).min(240.0);
            let pr = Rect::from_min_size(Pos2::new(x - tw - 54.0, rect.center().y - 18.0), vec2(tw + 54.0, 36.0));
            let resp = ui.interact(pr, Id::new("queue_pill"), Sense::click());
            let hov = ds.anim("qp_h", resp.hovered());
            let rr = if ds.design == Design::Linear { ds.shape.sm } else { 18.0 };
            p.rect_filled(pr, rr, mix(pal.cont, pal.accent, hov * 0.2));
            if ds.design != Design::Material {
                p.rect_filled(pr, rr, pal.surface);
                p.rect_stroke(pr, rr, Stroke::new(1.0, mix(pal.outline_var, pal.accent, 0.5 + hov * 0.5)), StrokeKind::Inside);
            }
            widgets::spinner(ds, &p, Pos2::new(pr.min.x + 20.0, pr.center().y), 7.0, if ds.design == Design::Material { pal.on_cont } else { pal.accent });
            ds.text_fit(&p, Pos2::new(pr.min.x + 38.0, pr.center().y - 8.0), &label, 12.5, if ds.design == Design::Material { pal.on_cont } else { pal.on }, ds.label_fam(), tw + 4.0, 1);
            if resp.clicked() {
                self.acts.push(Act::View(View::Activity));
            }
        }
    }

    fn dev_shot(&mut self, ctx: &egui::Context) {
        self.dev.frames += 1;
        if let Some(path) = self.dev.shot.clone() {
            ctx.request_repaint();
            if self.dev.frames == 90 && !self.dev.taken {
                self.dev.taken = true;
                ctx.request_screenshot(move |img| {
                    let mut out = format!("P6\n{} {}\n255\n", img.size()[0], img.size()[1]).into_bytes();
                    for c in img.pixels() {
                        out.extend_from_slice(&[c.r(), c.g(), c.b()]);
                    }
                    let _ = std::fs::write(path, out);
                    std::process::exit(0);
                });
            }
        }
    }
}
