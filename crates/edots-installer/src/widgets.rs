//! Design-aware primitives. Every one of them looks different in Material, Nothing and Linear.

use crate::ds::*;
use crate::icons::{icon, Icon};
use edots_theme::{Design, Rgb};
use eframe::egui::{self, vec2, Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Tonal,
    Ghost,
    Danger,
}

fn radius_for(ds: &Ds, h: f32) -> f32 {
    match ds.design {
        Design::Linear => ds.shape.sm,
        _ => h / 2.0,
    }
}

pub fn label_size(ds: &Ds) -> f32 {
    if ds.shape.label_caps { 11.5 } else { 13.0 }
}

pub fn button_width(ds: &Ds, p: &Painter, label: &str, has_icon: bool) -> f32 {
    ds.text_width(p, &ds.caps(label), label_size(ds), ds.label_fam()) + 32.0 + if has_icon { 22.0 } else { 0.0 }
}

pub fn button(ds: &Ds, ui: &mut Ui, id: Id, rect: Rect, label: &str, kind: Kind, ic: Option<Icon>) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hov = ds.anim((id, "h"), resp.hovered());
    let prs = ds.anim((id, "p"), resp.is_pointer_button_down_on());
    let rect = rect.shrink(prs * 1.5);
    let p = ui.painter();
    let pal = &ds.pal;
    let r = radius_for(ds, rect.height());
    let flat_outline = ds.design != Design::Material;
    let (fill, text, stroke) = match kind {
        Kind::Primary => {
            let (f, t) = match ds.design {
                Design::Nothing => (mix(pal.accent, pal.tert, hov), mix(pal.on_accent, Color32::WHITE, hov)),
                Design::Linear => (mix(pal.accent, pal.on, hov * 0.18), pal.on_accent),
                Design::Material => (mix(pal.accent, pal.on_accent, hov * 0.14), pal.on_accent),
            };
            (f, t, None)
        }
        Kind::Tonal => {
            if flat_outline {
                (alpha(pal.hi, hov), mix(pal.on, pal.on, hov), Some(mix(pal.outline_var, pal.outline, hov)))
            } else {
                (mix(pal.cont, pal.accent, hov * 0.18), pal.on_cont, None)
            }
        }
        Kind::Ghost => (alpha(pal.hi, hov), mix(pal.var, pal.on, hov), None),
        Kind::Danger => {
            if flat_outline {
                (alpha(pal.error, hov * 0.15), pal.error, Some(alpha(pal.error, 0.55)))
            } else {
                (alpha(pal.error, 0.14 + hov * 0.12), pal.error, None)
            }
        }
    };
    p.rect_filled(rect, r, fill);
    if let Some(s) = stroke {
        p.rect_stroke(rect, r, Stroke::new(ds.shape.hairline, s), StrokeKind::Inside);
    }
    let size = label_size(ds);
    let txt = ds.caps(label);
    let tw = ds.text_width(p, &txt, size, ds.label_fam());
    let gw = tw + if ic.is_some() { 22.0 } else { 0.0 };
    let mut x = rect.center().x - gw / 2.0;
    if let Some(i) = ic {
        icon(p, Pos2::new(x + 8.0, rect.center().y), 15.0, i, text, 1.6);
        x += 22.0;
    }
    ds.text(p, Pos2::new(x, rect.center().y), Align2::LEFT_CENTER, &txt, size, text, ds.label_fam());
    resp
}

/// Icon-only round/square button.
pub fn icon_button(ds: &Ds, ui: &mut Ui, id: Id, rect: Rect, ic: Icon, tip: &str) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hov = ds.anim((id, "h"), resp.hovered());
    let p = ui.painter();
    let r = if ds.design == Design::Linear { ds.shape.sm } else { rect.height() / 2.0 };
    p.rect_filled(rect, r, alpha(ds.pal.hi, hov));
    if ds.design != Design::Material {
        p.rect_stroke(rect, r, Stroke::new(ds.shape.hairline, mix(ds.pal.outline_var, ds.pal.outline, hov)), StrokeKind::Inside);
    }
    icon(p, rect.center(), rect.height() * 0.46, ic, mix(ds.pal.var, ds.pal.on, hov), 1.6);
    resp.on_hover_text(tip)
}

/// Determinate (`Some`) or indeterminate (`None`) bar.
pub fn progress(ds: &Ds, p: &Painter, rect: Rect, v: Option<f32>, color: Color32) {
    let t = ds.time as f32;
    match ds.design {
        Design::Material => {
            let r = rect.height() / 2.0;
            p.rect_filled(rect, r, ds.pal.hst);
            match v {
                Some(v) => {
                    let w = (rect.width() * v.clamp(0.0, 1.0)).max(rect.height());
                    p.rect_filled(Rect::from_min_size(rect.min, vec2(w, rect.height())), r, color);
                }
                None => {
                    ds.ctx.request_repaint();
                    let ph = (t * 0.9) % 1.0;
                    let w = rect.width() * 0.38;
                    let x = rect.min.x - w + (rect.width() + w) * ease_in_out(ph);
                    let seg = Rect::from_min_max(Pos2::new(x.max(rect.min.x), rect.min.y), Pos2::new((x + w).min(rect.max.x), rect.max.y));
                    if seg.width() > 0.0 {
                        p.rect_filled(seg, r, color);
                    }
                }
            }
        }
        Design::Nothing => {
            let pitch = 6.0;
            let n = ((rect.width() / pitch).floor() as usize).max(4);
            let lit = v.map(|v| v.clamp(0.0, 1.0) * n as f32);
            if v.is_none() {
                ds.ctx.request_repaint();
            }
            for i in 0..n {
                let c = Pos2::new(rect.min.x + pitch * 0.5 + i as f32 * pitch, rect.center().y);
                let on = match lit {
                    Some(l) => (l - i as f32).clamp(0.0, 1.0),
                    None => ((t * 6.0 - i as f32 * 0.55).sin() * 0.5 + 0.5).powi(3),
                };
                let head = lit.map(|l| (l - i as f32) > 0.0 && (l - i as f32) < 1.0).unwrap_or(false);
                let col = if head { ds.pal.tert } else { color };
                p.circle_filled(c, 1.7, alpha(col, 0.16 + 0.84 * on));
            }
        }
        Design::Linear => {
            let y = rect.center().y;
            let track = Rect::from_min_max(Pos2::new(rect.min.x, y - 1.0), Pos2::new(rect.max.x, y + 1.0));
            p.rect_filled(track, 0.0, ds.pal.outline_var);
            match v {
                Some(v) => {
                    let w = rect.width() * v.clamp(0.0, 1.0);
                    p.rect_filled(Rect::from_min_size(Pos2::new(rect.min.x, y - 1.0), vec2(w, 2.0)), 0.0, color);
                    p.rect_filled(Rect::from_center_size(Pos2::new(rect.min.x + w, y), vec2(2.0, 8.0)), 0.0, color);
                }
                None => {
                    ds.ctx.request_repaint();
                    let w = rect.width() * 0.3;
                    let x = rect.min.x - w + (rect.width() + w) * ((t * 0.8) % 1.0);
                    let a = x.max(rect.min.x);
                    let b = (x + w).min(rect.max.x);
                    if b > a {
                        p.rect_filled(Rect::from_min_max(Pos2::new(a, y - 1.0), Pos2::new(b, y + 1.0)), 0.0, color);
                    }
                }
            }
        }
    }
}

pub fn spinner(ds: &Ds, p: &Painter, c: Pos2, r: f32, color: Color32) {
    ds.ctx.request_repaint();
    let t = ds.time as f32;
    match ds.design {
        Design::Material => {
            let sweep = 0.9 + 1.6 * ((t * 2.2).sin() * 0.5 + 0.5);
            let start = t * 4.2;
            let n = 22;
            let pts: Vec<Pos2> = (0..=n).map(|i| c + vec2((start + sweep * i as f32 / n as f32).cos(), (start + sweep * i as f32 / n as f32).sin()) * r).collect();
            p.add(egui::Shape::line(pts, Stroke::new(2.0, color)));
        }
        Design::Nothing => {
            let n = 8;
            let head = (t * 9.0) as usize % n;
            for i in 0..n {
                let a = std::f32::consts::TAU * i as f32 / n as f32;
                let age = (head + n - i) % n;
                p.circle_filled(c + vec2(a.cos(), a.sin()) * r, 1.5, alpha(if age == 0 { ds.pal.tert } else { color }, 1.0 - age as f32 / n as f32 * 0.88));
            }
        }
        Design::Linear => {
            for k in 0..3 {
                let start = t * 3.0 + k as f32 * std::f32::consts::TAU / 3.0;
                let pts: Vec<Pos2> = (0..=8).map(|i| c + vec2((start + 0.9 * i as f32 / 8.0).cos(), (start + 0.9 * i as f32 / 8.0).sin()) * r).collect();
                p.add(egui::Shape::line(pts, Stroke::new(1.4, color)));
            }
        }
    }
}

/// App icon placeholder: unique per name, in the language of the active design.
pub fn avatar(ds: &Ds, p: &Painter, rect: Rect, seed: &str, name: &str) {
    let h = hash_of(seed);
    let pal = &ds.pal;
    match ds.design {
        Design::Material => {
            let hue = (h % 360) as f32;
            let (bg, fg) = if ds.dark { (Rgb::from_hsl(hue, 0.38, 0.26), Rgb::from_hsl(hue, 0.65, 0.86)) } else { (Rgb::from_hsl(hue, 0.50, 0.88), Rgb::from_hsl(hue, 0.55, 0.28)) };
            let bg = mix(c32(bg), pal.cont, 0.25);
            p.rect_filled(rect, rect.height() * 0.32, bg);
            let ch = name.chars().next().unwrap_or('?').to_uppercase().to_string();
            ds.text(p, rect.center(), Align2::CENTER_CENTER, &ch, rect.height() * 0.46, c32(fg), Fam::Sans);
        }
        Design::Nothing => {
            p.rect_filled(rect, rect.height() * 0.3, pal.hi);
            p.rect_stroke(rect, rect.height() * 0.3, Stroke::new(1.0, pal.outline_var), StrokeKind::Inside);
            let inner = rect.shrink(rect.height() * 0.2);
            let cell = inner.width() / 5.0;
            let red = (h >> 40) as usize % 15;
            for y in 0..5 {
                for x in 0..3 {
                    let bit = (h >> (y * 3 + x)) & 1 == 1;
                    let i = y * 3 + x;
                    for mx in if x < 2 { vec![x, 4 - x] } else { vec![x] } {
                        let c = Pos2::new(inner.min.x + cell * (mx as f32 + 0.5), inner.min.y + cell * (y as f32 + 0.5));
                        let col = if bit { if i == red { pal.tert } else { pal.on } } else { alpha(pal.on, 0.13) };
                        p.circle_filled(c, cell * if bit { 0.30 } else { 0.18 }, col);
                    }
                }
            }
        }
        Design::Linear => {
            p.rect_filled(rect, ds.shape.sm, pal.lo);
            p.rect_stroke(rect, ds.shape.sm, Stroke::new(1.0, pal.outline), StrokeKind::Inside);
            let ini: String = name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase();
            ds.text(p, rect.center(), Align2::CENTER_CENTER, &ini, rect.height() * 0.34, pal.accent, Fam::Mono);
        }
    }
}

pub fn chip_width(ds: &Ds, p: &Painter, label: &str) -> f32 {
    ds.text_width(p, &ds.caps(label), label_size(ds), ds.label_fam()) + 30.0
}

pub fn chip(ds: &Ds, ui: &mut Ui, id: Id, rect: Rect, label: &str, selected: bool) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hov = ds.anim((id, "h"), resp.hovered());
    let sel = ds.anim_slow((id, "s"), selected, 0.22);
    let p = ui.painter();
    let pal = &ds.pal;
    let r = radius_for(ds, rect.height());
    let (fill, text, stroke) = match ds.design {
        Design::Material => (mix(alpha(pal.hi, hov * 0.8), pal.cont, sel), mix(pal.var, pal.on_cont, sel), mix(pal.outline_var, Color32::TRANSPARENT, sel)),
        Design::Nothing => (mix(alpha(pal.hi, hov), pal.accent, sel), mix(pal.var, pal.on_accent, sel), mix(pal.outline_var, pal.accent, sel)),
        Design::Linear => (mix(alpha(pal.hi, hov), alpha(pal.accent, 0.12), sel), mix(pal.var, pal.accent, sel), mix(pal.outline_var, pal.accent, sel)),
    };
    p.rect_filled(rect, r, fill);
    p.rect_stroke(rect, r, Stroke::new(ds.shape.hairline, stroke), StrokeKind::Inside);
    ds.text(p, rect.center(), Align2::CENTER_CENTER, &ds.caps(label), label_size(ds), text, ds.label_fam());
    resp
}

/// Small source/status tag. Returns its width.
pub fn tag(ds: &Ds, p: &Painter, left_center: Pos2, label: &str, color: Color32) -> f32 {
    let txt = ds.caps(label);
    let size = 10.5;
    let w = ds.text_width(p, &txt, size, Fam::Mono) + 12.0;
    let rect = Rect::from_min_size(Pos2::new(left_center.x, left_center.y - 9.0), vec2(w, 18.0));
    let r = if ds.design == Design::Linear { 2.0 } else { 6.0 };
    match ds.design {
        Design::Material => {
            p.rect_filled(rect, r, alpha(color, 0.16));
        }
        _ => {
            p.rect_stroke(rect, r, Stroke::new(1.0, alpha(color, 0.5)), StrokeKind::Inside);
        }
    }
    ds.text(p, rect.center(), Align2::CENTER_CENTER, &txt, size, color, Fam::Mono);
    w
}

/// Surface for cards/panels.
pub fn card(ds: &Ds, p: &Painter, rect: Rect, hov: f32, radius: f32) {
    let pal = &ds.pal;
    match ds.design {
        Design::Material => {
            if !ds.shape.flat {
                for i in 1..=4 {
                    let e = i as f32 * 2.0 + hov * 2.0;
                    p.rect_filled(rect.expand(e).translate(vec2(0.0, 2.0 + i as f32 + hov * 2.0)), radius + e, Color32::from_black_alpha((7 - i as u8).saturating_mul(if ds.dark { 4 } else { 2 })));
                }
            }
            p.rect_filled(rect, radius, mix(pal.surface, pal.hi, hov));
        }
        Design::Nothing => {
            p.rect_filled(rect, radius, pal.surface);
            p.rect_stroke(rect, radius, Stroke::new(1.0, mix(pal.outline_var, pal.outline, hov)), StrokeKind::Inside);
        }
        Design::Linear => {
            p.rect_filled(rect, radius, mix(pal.lo, pal.surface, hov));
            p.rect_stroke(rect, radius, Stroke::new(1.0, mix(pal.outline_var, alpha(pal.accent, 0.7), hov)), StrokeKind::Inside);
        }
    }
}

pub fn switch(ds: &Ds, ui: &mut Ui, id: Id, pos: Pos2, on: bool) -> Response {
    let rect = Rect::from_min_size(pos, vec2(46.0, 26.0));
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = ds.anim_slow((id, "on"), on, 0.22);
    let p = ui.painter();
    let pal = &ds.pal;
    let r = if ds.design == Design::Linear { 3.0 } else { 13.0 };
    let knob_x = rect.min.x + 13.0 + 20.0 * ease_out_back(t).min(1.05);
    let kc = Pos2::new(knob_x, rect.center().y);
    match ds.design {
        Design::Material => {
            p.rect_filled(rect, r, mix(pal.hst, pal.accent, t));
            p.rect_stroke(rect, r, Stroke::new(2.0, mix(pal.outline, Color32::TRANSPARENT, t)), StrokeKind::Inside);
            p.circle_filled(kc, 7.0 + 3.0 * t, mix(pal.outline, pal.on_accent, t));
        }
        Design::Nothing => {
            p.rect_filled(rect, r, mix(Color32::TRANSPARENT, pal.accent, t));
            p.rect_stroke(rect, r, Stroke::new(1.0, mix(pal.outline, pal.accent, t)), StrokeKind::Inside);
            p.circle_filled(kc, 7.0, mix(pal.var, pal.tert, t));
        }
        Design::Linear => {
            p.rect_filled(rect, r, mix(pal.lo, alpha(pal.accent, 0.18), t));
            p.rect_stroke(rect, r, Stroke::new(1.0, mix(pal.outline, pal.accent, t)), StrokeKind::Inside);
            p.rect_filled(Rect::from_center_size(kc, vec2(14.0, 14.0)), 2.0, mix(pal.var, pal.accent, t));
        }
    }
    resp
}

/// Segmented control with a sliding indicator. Returns the clicked index.
pub fn segmented(ds: &Ds, ui: &mut Ui, id: Id, rect: Rect, labels: &[&str], sel: usize) -> Option<usize> {
    let n = labels.len().max(1);
    let w = rect.width() / n as f32;
    let pal = &ds.pal;
    let r = radius_for(ds, rect.height());
    {
        let p = ui.painter();
        p.rect_filled(rect, r, if ds.design == Design::Material { pal.hi } else { pal.lo });
        if ds.design != Design::Material {
            p.rect_stroke(rect, r, Stroke::new(1.0, pal.outline_var), StrokeKind::Inside);
        }
        let x = ds.follow((id, "x"), sel as f32, 0.28);
        let ind = Rect::from_min_size(Pos2::new(rect.min.x + w * x, rect.min.y), vec2(w, rect.height())).shrink(3.0);
        let (fill, _) = match ds.design {
            Design::Material => (pal.accent, 0),
            Design::Nothing => (pal.accent, 0),
            Design::Linear => (alpha(pal.accent, 0.16), 0),
        };
        p.rect_filled(ind, radius_for(ds, ind.height()), fill);
        if ds.design == Design::Linear {
            p.rect_stroke(ind, 2.0, Stroke::new(1.0, pal.accent), StrokeKind::Inside);
        }
    }
    let mut clicked = None;
    for (i, l) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(Pos2::new(rect.min.x + w * i as f32, rect.min.y), vec2(w, rect.height()));
        let resp = ui.interact(cell, id.with(i), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let s = ds.anim_slow((id, "t", i), i == sel, 0.2);
        let on_col = if ds.design == Design::Linear { pal.accent } else { pal.on_accent };
        let col = mix(mix(pal.var, pal.on, ds.anim((id, "hv", i), resp.hovered())), on_col, s);
        ds.text(ui.painter(), cell.center(), Align2::CENTER_CENTER, &ds.caps(l), label_size(ds), col, ds.label_fam());
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

pub fn skeleton(ds: &Ds, p: &Painter, rect: Rect, radius: f32) {
    ds.ctx.request_repaint();
    let ph = ((ds.time as f32 * 1.6 + rect.min.y * 0.004).sin() * 0.5 + 0.5) * 0.9;
    p.rect_filled(rect, radius, mix(ds.pal.hi, ds.pal.hst, ph));
}
