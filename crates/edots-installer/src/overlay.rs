//! Detail drawer (slides in from the right) and toasts.

use crate::app::*;
use crate::ds::*;
use crate::i18n::t;
use crate::icons::{icon, icon_t, Icon};
use crate::pages::RowMode;
use crate::widgets::{self, Kind};
use edots_pkg::Source;
use edots_theme::Design;
use eframe::egui::{self, vec2, Align2, Context, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind};

impl App {
    pub fn overlays(&mut self, ds: &Ds, ctx: &Context) {
        let screen = ctx.content_rect();
        let mut acts: Vec<Act> = Vec::new();
        let open = self.detail.is_some();
        let tt = ds.anim_slow("drawer", open, 0.32);
        if tt > 0.002 {
            if let Some(p) = self.detail.clone().or_else(|| self.detail_last.clone()) {
                egui::Area::new(Id::new("scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                    ui.painter().rect_filled(r, 0.0, egui::Color32::from_black_alpha((tt * if ds.dark { 130.0 } else { 70.0 }) as u8));
                    if resp.clicked() {
                        acts.push(Act::CloseDrawer);
                    }
                });
                let w = 430.0f32.min(screen.width() - 24.0);
                let x = screen.max.x - w * ease_out(tt) - 12.0 * ease_out(tt) + 12.0 * 0.0;
                let rect = Rect::from_min_size(Pos2::new(x, screen.min.y + 12.0), vec2(w, screen.height() - 24.0));
                egui::Area::new(Id::new("drawer")).order(Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
                    let (r, _) = ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
                    self.drawer_body(ds, ui, r, &p, tt, &mut acts);
                });
            }
        }
        self.toasts_ui(ds, ctx, screen, &mut acts);
        self.acts.extend(acts);
    }

    fn drawer_body(&self, ds: &Ds, ui: &mut egui::Ui, r: Rect, p: &edots_pkg::Package, tt: f32, acts: &mut Vec<Act>) {
        let pal = &ds.pal;
        let pt = ui.painter().clone();
        widgets::card(ds, &pt, r, 0.0, ds.shape.xl);
        let mut op = pt.clone();
        op.set_opacity(tt.clamp(0.0, 1.0));
        let pad = 28.0;
        let cb = Rect::from_center_size(Pos2::new(r.max.x - 36.0, r.min.y + 36.0), vec2(36.0, 36.0));
        if widgets::icon_button(ds, ui, Id::new("drawer_close"), cb, Icon::Close, self.tr("Close")).clicked() {
            acts.push(Act::CloseDrawer);
        }
        widgets::avatar(ds, &op, Rect::from_min_size(r.min + vec2(pad, pad + 6.0), vec2(68.0, 68.0)), &p.id, &p.name);
        let tx = r.min.x + pad + 84.0;
        ds.text_fit(&op, Pos2::new(tx, r.min.y + pad + 12.0), &p.name, 22.0, pal.on, ds.title_fam(), r.width() - 84.0 - pad * 2.0 - 30.0, 1);
        let tw = widgets::tag(ds, &op, Pos2::new(tx, r.min.y + pad + 58.0), p.source.label(), self.src_color(ds, p.source));
        if !p.version.is_empty() {
            ds.text(&op, Pos2::new(tx + tw + 10.0, r.min.y + pad + 58.0), Align2::LEFT_CENTER, &p.version, 12.0, pal.var, Fam::Mono);
        }
        let mut y = r.min.y + pad + 98.0;
        let body = if p.description.is_empty() { &p.id } else { &p.description };
        let h = ds.text_fit(&op, Pos2::new(r.min.x + pad, y), body, 14.0, pal.on, ds.label_fam(), r.width() - pad * 2.0, 0);
        y += h + 22.0;
        let inst = self.inst_version(p);
        let mut rows: Vec<(&str, String)> = vec![(t(self.lang, "Source"), p.source.label().to_string())];
        if !p.origin.is_empty() {
            rows.push((if matches!(p.source, Source::Edots | Source::App) { t(self.lang, "License") } else { t(self.lang, "Repository") }, p.origin.clone()));
        }
        if let Some(v) = &inst {
            rows.push((t(self.lang, "Installed"), v.clone()));
        }
        if let Some(s) = &p.size {
            rows.push((t(self.lang, "Size"), s.clone()));
        }
        if let Some(v) = p.votes {
            rows.push((t(self.lang, "Votes"), v.to_string()));
        }
        rows.push(("ID", p.id.clone()));
        for (i, (k, v)) in rows.iter().enumerate() {
            let e = ds.enter(self.view_t0.max(ds.time - 0.0) - 1.0 + 1.0 - 1.0, 0.0, 0.01).max(0.0) * 0.0 + 1.0;
            let _ = e;
            let ry = y + i as f32 * 30.0;
            pt.line_segment([Pos2::new(r.min.x + pad, ry - 5.0), Pos2::new(r.max.x - pad, ry - 5.0)], Stroke::new(1.0, alpha(pal.outline_var, 0.6)));
            ds.text(&op, Pos2::new(r.min.x + pad, ry + 9.0), Align2::LEFT_CENTER, &ds.caps(k), 11.0, pal.var, ds.label_fam());
            ds.text_fit(&op, Pos2::new(r.min.x + pad + 130.0, ry + 1.0), v, 13.0, pal.on, Fam::Mono, r.width() - pad * 2.0 - 130.0, 1);
        }
        y += rows.len() as f32 * 30.0 + 10.0;
        if p.source == Source::Aur {
            let wr = Rect::from_min_size(Pos2::new(r.min.x + pad, y), vec2(r.width() - pad * 2.0, 78.0));
            pt.rect_filled(wr, ds.shape.md, alpha(pal.warning, 0.12));
            pt.rect_stroke(wr, ds.shape.md, Stroke::new(1.0, alpha(pal.warning, 0.4)), StrokeKind::Inside);
            icon(&pt, wr.min + vec2(22.0, 24.0), 16.0, Icon::Warn, pal.warning, 1.6);
            ds.text_fit(&pt, wr.min + vec2(42.0, 14.0), self.tr("AUR packages are built from community recipes that this installer does not review."), 12.0, pal.on, ds.label_fam(), wr.width() - 56.0, 3);
            y += 90.0;
            let b = Rect::from_min_size(Pos2::new(r.min.x + pad, y), vec2(190.0, 36.0));
            if widgets::button(ds, ui, Id::new("pkgbuild"), b, self.tr("Review PKGBUILD"), Kind::Tonal, Some(Icon::External)).clicked() {
                acts.push(Act::Url(format!("https://aur.archlinux.org/packages/{}", p.id)));
            }
            y += 46.0;
        }
        if let Some(u) = &p.url {
            let b = Rect::from_min_size(Pos2::new(r.min.x + pad, y), vec2(170.0, 36.0));
            if widgets::button(ds, ui, Id::new("site"), b, self.tr("Open website"), Kind::Ghost, Some(Icon::External)).clicked() {
                acts.push(Act::Url(u.clone()));
            }
        }
        let ab = Rect::from_min_size(Pos2::new(r.min.x + pad, r.max.y - pad - 46.0), vec2(r.width() - pad * 2.0, 46.0));
        if let Some(a) = self.action(ds, ui, Id::new("drawer_act"), ab, p, RowMode::Installed) {
            acts.push(a);
        }
    }

    fn toasts_ui(&mut self, ds: &Ds, ctx: &Context, screen: Rect, acts: &mut Vec<Act>) {
        let pal = ds.pal;
        for (i, tst) in self.toasts.iter().enumerate().rev() {
            let age = (ds.time - tst.t0) as f32;
            let e = ease_out_back((age / 0.4).min(1.0)).min(1.04);
            let fade = ((5.0 - age) / 0.5).clamp(0.0, 1.0);
            let slot = (self.toasts.len() - 1 - i) as f32;
            let size = vec2(360.0, 58.0);
            let pos = Pos2::new(screen.max.x - size.x - 22.0 + (1.0 - e) * 60.0, screen.max.y - 22.0 - size.y - slot * (size.y + 10.0));
            egui::Area::new(Id::new(("toast", tst.t0.to_bits()))).order(Order::Tooltip).fixed_pos(pos).show(ctx, |ui| {
                ui.set_opacity(fade * e.min(1.0));
                let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                let pt = ui.painter().clone();
                widgets::card(ds, &pt, r, 0.0, ds.shape.md.max(6.0) + 4.0);
                let col = match tst.kind {
                    ToastKind::Ok => pal.success,
                    ToastKind::Err => pal.error,
                    ToastKind::Info => pal.accent,
                };
                let c = Pos2::new(r.min.x + 28.0, r.center().y);
                pt.circle_filled(c, 14.0, alpha(col, 0.16));
                match tst.kind {
                    ToastKind::Ok => icon_t(&pt, c, 16.0, Icon::Check, col, 1.8, (age / 0.5).min(1.0)),
                    ToastKind::Err => icon(&pt, c, 16.0, Icon::Warn, col, 1.6),
                    ToastKind::Info => icon(&pt, c, 16.0, Icon::Download, col, 1.6),
                }
                ds.text_fit(&pt, Pos2::new(r.min.x + 54.0, r.min.y + 10.0), &tst.text, 13.0, pal.on, ds.label_fam(), size.x - 70.0 - if tst.task.is_some() && tst.kind == ToastKind::Err { 70.0 } else { 0.0 }, 2);
                if tst.kind == ToastKind::Err && tst.task.is_some() {
                    ds.text(&pt, Pos2::new(r.max.x - 14.0, r.center().y), Align2::RIGHT_CENTER, &ds.caps(self.tr("View log")), 11.0, pal.accent, Fam::Mono);
                }
                if resp.clicked() {
                    if let Some(id) = tst.task {
                        acts.push(Act::SelectTask(id));
                        acts.push(Act::View(View::Activity));
                    }
                }
            });
        }
        let _ = Design::Material;
    }
}
