//! Vector icons drawn with strokes: no icon font needed, they follow every design.

use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Discover,
    Installed,
    Updates,
    Activity,
    Settings,
    Search,
    Download,
    Trash,
    Check,
    Close,
    Refresh,
    Chevron,
    External,
    Warn,
    Palette,
}

fn line(p: &Painter, c: Pos2, k: f32, pts: &[(f32, f32)], s: Stroke) {
    let v: Vec<Pos2> = pts.iter().map(|(x, y)| c + vec2(*x, *y) * k).collect();
    p.add(Shape::line(v, s));
}

fn ring(p: &Painter, c: Pos2, k: f32, cx: f32, cy: f32, r: f32, from: f32, to: f32, s: Stroke) {
    let n = 28;
    let v: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / n as f32;
            c + vec2(cx + r * a.cos(), cy + r * a.sin()) * k
        })
        .collect();
    p.add(Shape::line(v, s));
}

/// Draws `icon` centred at `c` inside a `size` box. `t` (0..1) draws a check mark progressively.
pub fn icon_t(p: &Painter, c: Pos2, size: f32, icon: Icon, color: Color32, w: f32, t: f32) {
    let k = size / 2.0;
    let s = Stroke::new(w, color);
    let tau = std::f32::consts::TAU;
    match icon {
        Icon::Search => {
            p.circle_stroke(c + vec2(-0.15, -0.15) * k, 0.55 * k, s);
            line(p, c, k, &[(0.25, 0.25), (0.8, 0.8)], s);
        }
        Icon::Check => {
            let pts: [(f32, f32); 3] = [(-0.62, 0.05), (-0.15, 0.52), (0.66, -0.46)];
            let l1 = ((pts[1].0 - pts[0].0).powi(2) + (pts[1].1 - pts[0].1).powi(2)).sqrt();
            let l2 = ((pts[2].0 - pts[1].0).powi(2) + (pts[2].1 - pts[1].1).powi(2)).sqrt();
            let d = (l1 + l2) * t.clamp(0.0, 1.0);
            if d <= l1 {
                let f = d / l1;
                line(p, c, k, &[pts[0], (pts[0].0 + (pts[1].0 - pts[0].0) * f, pts[0].1 + (pts[1].1 - pts[0].1) * f)], s);
            } else {
                let f = (d - l1) / l2;
                line(p, c, k, &[pts[0], pts[1], (pts[1].0 + (pts[2].0 - pts[1].0) * f, pts[1].1 + (pts[2].1 - pts[1].1) * f)], s);
            }
        }
        Icon::Close => {
            line(p, c, k, &[(-0.55, -0.55), (0.55, 0.55)], s);
            line(p, c, k, &[(0.55, -0.55), (-0.55, 0.55)], s);
        }
        Icon::Download => {
            line(p, c, k, &[(0.0, -0.7), (0.0, 0.35)], s);
            line(p, c, k, &[(-0.42, -0.05), (0.0, 0.38), (0.42, -0.05)], s);
            line(p, c, k, &[(-0.7, 0.78), (0.7, 0.78)], s);
        }
        Icon::Trash => {
            line(p, c, k, &[(-0.72, -0.38), (0.72, -0.38)], s);
            line(p, c, k, &[(-0.25, -0.38), (-0.25, -0.7), (0.25, -0.7), (0.25, -0.38)], s);
            line(p, c, k, &[(-0.5, -0.38), (-0.4, 0.8), (0.4, 0.8), (0.5, -0.38)], s);
        }
        Icon::Refresh => {
            ring(p, c, k, 0.0, 0.0, 0.62, -0.4, tau * 0.82, s);
            let e = c + vec2(0.62 * (-0.4f32).cos(), 0.62 * (-0.4f32).sin()) * k;
            p.add(Shape::line(vec![e + vec2(0.0, -0.42) * k, e, e + vec2(-0.42, 0.02) * k], s));
        }
        Icon::Chevron => line(p, c, k, &[(-0.25, -0.55), (0.3, 0.0), (-0.25, 0.55)], s),
        Icon::Discover => {
            let pts = [(0.0, -0.85), (0.2, -0.2), (0.85, 0.0), (0.2, 0.2), (0.0, 0.85), (-0.2, 0.2), (-0.85, 0.0), (-0.2, -0.2), (0.0, -0.85)];
            line(p, c, k, &pts, s);
        }
        Icon::Installed => {
            for (x, y) in [(-0.45, -0.45), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45)] {
                let r = eframe::egui::Rect::from_center_size(c + vec2(x, y) * k, vec2(0.7, 0.7) * k);
                p.rect_stroke(r, 0.12 * k, s, eframe::egui::StrokeKind::Middle);
            }
        }
        Icon::Updates => {
            p.circle_stroke(c, 0.78 * k, s);
            line(p, c, k, &[(0.0, 0.42), (0.0, -0.42)], s);
            line(p, c, k, &[(-0.3, -0.12), (0.0, -0.44), (0.3, -0.12)], s);
        }
        Icon::Activity => line(p, c, k, &[(-0.85, 0.0), (-0.4, 0.0), (-0.2, -0.62), (0.1, 0.62), (0.32, 0.0), (0.85, 0.0)], s),
        Icon::Settings => {
            for (y, x) in [(-0.5, -0.3), (0.0, 0.35), (0.5, -0.1)] {
                line(p, c, k, &[(-0.8, y), (0.8, y)], s);
                p.circle_filled(c + vec2(x, y) * k, 0.2 * k, color);
            }
        }
        Icon::External => {
            line(p, c, k, &[(0.1, -0.7), (0.7, -0.7), (0.7, -0.1)], s);
            line(p, c, k, &[(0.7, -0.7), (-0.1, 0.1)], s);
            line(p, c, k, &[(-0.2, -0.6), (-0.7, -0.6), (-0.7, 0.7), (0.7, 0.7), (0.7, 0.2)], s);
        }
        Icon::Warn => {
            line(p, c, k, &[(0.0, -0.8), (0.85, 0.7), (-0.85, 0.7), (0.0, -0.8)], s);
            line(p, c, k, &[(0.0, -0.2), (0.0, 0.25)], s);
            p.circle_filled(c + vec2(0.0, 0.48) * k, 0.07 * k + 0.4, color);
        }
        Icon::Palette => {
            p.circle_stroke(c, 0.78 * k, s);
            for (x, y) in [(-0.3, -0.3), (0.3, -0.3), (0.0, 0.25)] {
                p.circle_filled(c + vec2(x, y) * k, 0.14 * k, color);
            }
        }
    }
}

pub fn icon(p: &Painter, c: Pos2, size: f32, ic: Icon, color: Color32, w: f32) {
    icon_t(p, c, size, ic, color, w, 1.0);
}
