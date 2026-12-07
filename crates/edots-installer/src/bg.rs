//! Animated backdrop and hero artwork, one per design.

use crate::ds::*;
use edots_theme::Design;
use eframe::egui::{vec2, Color32, Painter, Pos2, Rect, Stroke};

fn glow(p: &Painter, c: Pos2, r: f32, color: Color32, strength: f32) {
    // Cheap radial gradient: stacked translucent discs.
    let n = 16;
    for i in 0..n {
        let f = i as f32 / n as f32;
        p.circle_filled(c, r * (1.0 - f), alpha(color, strength / n as f32 * (0.35 + 0.65 * f)));
    }
}

pub fn backdrop(ds: &Ds, p: &Painter, rect: Rect) {
    let pal = &ds.pal;
    p.rect_filled(rect, 0.0, pal.bg);
    let t = if ds.ambient { ds.time as f32 } else { 0.0 };
    match ds.design {
        Design::Material => {
            let s = rect.width().max(rect.height());
            glow(p, rect.min + vec2(rect.width() * (0.78 + 0.05 * (t * 0.13).sin()), rect.height() * (0.12 + 0.06 * (t * 0.17).cos())), s * 0.42, pal.accent, if ds.dark { 0.10 } else { 0.16 });
            glow(p, rect.min + vec2(rect.width() * (0.22 + 0.05 * (t * 0.11).cos()), rect.height() * (0.95 + 0.04 * (t * 0.19).sin())), s * 0.36, pal.tert, if ds.dark { 0.07 } else { 0.12 });
        }
        Design::Nothing => {
            let step = 22.0;
            let (cols, rows) = ((rect.width() / step) as i32 + 1, (rect.height() / step) as i32 + 1);
            for j in 0..rows {
                for i in 0..cols {
                    let c = rect.min + vec2(i as f32 * step + 11.0, j as f32 * step + 11.0);
                    let w = ((i as f32 * 0.35 + j as f32 * 0.22 - t * 0.9).sin() * 0.5 + 0.5).powi(6);
                    p.circle_filled(c, 1.0 + w * 0.9, alpha(pal.on, 0.05 + w * 0.10));
                }
            }
        }
        Design::Linear => {
            let step = 48.0;
            let mut x = rect.min.x + 40.0;
            while x < rect.max.x {
                p.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], Stroke::new(1.0, alpha(pal.outline_var, 0.45)));
                x += step;
            }
            let mut y = rect.min.y + 24.0;
            while y < rect.max.y {
                p.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], Stroke::new(1.0, alpha(pal.outline_var, 0.45)));
                y += step;
            }
            let sweep = rect.min.y + (rect.height() + 200.0) * ((t * 0.05) % 1.0) - 100.0;
            for i in 0..14 {
                let f = i as f32 / 14.0;
                p.line_segment([Pos2::new(rect.min.x, sweep + i as f32 * 2.0), Pos2::new(rect.max.x, sweep + i as f32 * 2.0)], Stroke::new(1.0, alpha(pal.accent, 0.035 * (1.0 - f))));
            }
        }
    }
}

/// Large decorative art on the right side of the hero card.
pub fn hero_art(ds: &Ds, p: &Painter, rect: Rect, seed: usize) {
    let pal = &ds.pal;
    let t = ds.time as f32 + seed as f32 * 1.7;
    let p = p.with_clip_rect(rect.intersect(p.clip_rect()));
    match ds.design {
        Design::Material => {
            let c = rect.center();
            let r = rect.height() * 0.42;
            let a = Pos2::new(c.x + (t * 0.7).sin() * r * 0.35, c.y + (t * 0.5).cos() * r * 0.18);
            glow(&p, a, r * 1.5, pal.accent, 0.55);
            p.circle_filled(a, r * 0.62, alpha(pal.accent, 0.85));
            let b = Pos2::new(c.x + r * 0.7 + (t * 0.6).cos() * r * 0.12, c.y - r * 0.35 + (t * 0.8).sin() * r * 0.1);
            p.circle_filled(b, r * 0.34, alpha(pal.tert, 0.9));
            let sq = Rect::from_center_size(Pos2::new(c.x - r * 0.75, c.y + r * 0.55), vec2(r * 0.55, r * 0.55));
            p.rect_filled(sq.translate(vec2(0.0, (t * 0.9).sin() * 6.0)), r * 0.18, alpha(pal.on_cont, 0.35));
            for k in 1..4 {
                p.circle_stroke(a, r * (0.9 + k as f32 * 0.28) + (t * 1.2 + k as f32).sin() * 3.0, Stroke::new(1.0, alpha(pal.accent, 0.22 / k as f32)));
            }
        }
        Design::Nothing => {
            let step = 14.0;
            let (cols, rows) = ((rect.width() / step) as i32, (rect.height() / step) as i32);
            let red = ((t * 0.6) as i32).rem_euclid(cols.max(1));
            for j in 0..rows {
                for i in 0..cols {
                    let c = rect.min + vec2(i as f32 * step + step * 0.5, j as f32 * step + step * 0.5);
                    let (x, y) = (i as f32, j as f32);
                    let v = (((x * 0.42 + t * 1.5).sin() + (y * 0.55 - t * 1.1).sin() + ((x - cols as f32 / 2.0).hypot(y - rows as f32 / 2.0) * 0.5 - t * 2.0).sin()) / 3.0 * 0.5 + 0.5).powi(2);
                    let is_red = i == red && (j as f32 - (t * 2.0).sin() * rows as f32 * 0.3 - rows as f32 / 2.0).abs() < 1.0;
                    p.circle_filled(c, 1.0 + v * 4.2, if is_red { pal.tert } else { alpha(pal.on, 0.10 + v * 0.9) });
                }
            }
        }
        Design::Linear => {
            let step = 28.0;
            let mut x = rect.min.x;
            while x < rect.max.x {
                p.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], Stroke::new(1.0, alpha(pal.outline, 0.35)));
                x += step;
            }
            let mut y = rect.min.y;
            while y < rect.max.y {
                p.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], Stroke::new(1.0, alpha(pal.outline, 0.35)));
                y += step;
            }
            let f = (t * 0.22).fract();
            let d = rect.width() + rect.height();
            for i in 0..26 {
                let o = d * f - i as f32 * 3.0;
                let a = Pos2::new(rect.min.x + o, rect.min.y);
                let b = Pos2::new(rect.min.x + o - rect.height(), rect.max.y);
                p.line_segment([a, b], Stroke::new(1.5, alpha(pal.accent, 0.5 * (1.0 - i as f32 / 26.0))));
            }
            let m = rect.center() + vec2((t * 0.8).sin() * rect.width() * 0.25, (t * 0.6).cos() * rect.height() * 0.2);
            p.rect_stroke(Rect::from_center_size(m, vec2(46.0, 46.0)), 0.0, Stroke::new(1.0, pal.accent), eframe::egui::StrokeKind::Middle);
            p.circle_filled(m, 2.5, pal.accent);
            ds.text(&p, m + vec2(30.0, 30.0), eframe::egui::Align2::LEFT_TOP, &format!("X {:04} / Y {:04}", (m.x - rect.min.x) as i32, (m.y - rect.min.y) as i32), 10.0, pal.var, Fam::Mono);
        }
    }
}
