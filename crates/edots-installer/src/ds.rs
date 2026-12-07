//! Design system: colours, shape, motion and text helpers, derived live from `edots-theme`.

use edots_theme::{Design, Palette, Rgb, Shape};
use eframe::egui::{self, text::LayoutJob, Align2, Color32, Context, FontFamily, FontId, Id, Painter, Pos2, Rect};
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

pub fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color32,
    pub lo: Color32,
    pub surface: Color32,
    pub hi: Color32,
    pub hst: Color32,
    pub on: Color32,
    pub var: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub cont: Color32,
    pub on_cont: Color32,
    pub tert: Color32,
    pub outline: Color32,
    pub outline_var: Color32,
    pub error: Color32,
    pub success: Color32,
    pub warning: Color32,
}

impl Pal {
    pub fn from(p: &Palette) -> Pal {
        Pal {
            bg: c32(p.bg),
            lo: c32(p.surface_lo),
            surface: c32(p.surface),
            hi: c32(p.surface_hi),
            hst: c32(p.surface_hst),
            on: c32(p.on),
            var: c32(p.on_var),
            accent: c32(p.accent),
            on_accent: c32(p.on_accent),
            cont: c32(p.accent_container),
            on_cont: c32(p.on_accent_container),
            tert: c32(p.tertiary),
            outline: c32(p.outline),
            outline_var: c32(p.outline_var),
            error: c32(p.error),
            success: c32(p.success),
            warning: c32(p.warning),
        }
    }
}

pub fn lerp_shape(a: &Shape, b: &Shape, t: f32) -> Shape {
    let l = |x: f32, y: f32| x + (y - x) * t;
    let pick = if t < 0.5 { a } else { b };
    Shape { xs: l(a.xs, b.xs), sm: l(a.sm, b.sm), md: l(a.md, b.md), lg: l(a.lg, b.lg), xl: l(a.xl, b.xl), hairline: l(a.hairline, b.hairline), label_caps: pick.label_caps, dots: pick.dots, flat: pick.flat }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fam {
    Sans,
    Mono,
    Dot,
}

/// Per-frame snapshot handed to every widget.
#[derive(Clone)]
pub struct Ds {
    pub ctx: Context,
    pub pal: Pal,
    pub shape: Shape,
    pub design: Design,
    pub dark: bool,
    pub motion: bool,
    pub speed: f32,
    pub ambient: bool,
    pub time: f64,
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.70158 * t.powi(3) + 1.70158 * t.powi(2)
}

impl Ds {
    pub fn secs(&self, base: f32) -> f32 {
        if self.motion { base / self.speed.max(0.25) } else { 0.0 }
    }

    /// Eased 0..1 follower of a bool.
    pub fn anim(&self, id: impl Hash + Debug, on: bool) -> f32 {
        self.ctx.animate_bool_with_time_and_easing(Id::new(id), on, self.secs(0.18), egui::emath::easing::cubic_out)
    }

    pub fn anim_slow(&self, id: impl Hash + Debug, on: bool, base: f32) -> f32 {
        self.ctx.animate_bool_with_time_and_easing(Id::new(id), on, self.secs(base), egui::emath::easing::cubic_out)
    }

    /// Smooth follower of a number.
    pub fn follow(&self, id: impl Hash + Debug, target: f32, base: f32) -> f32 {
        self.ctx.animate_value_with_time(Id::new(id), target, self.secs(base))
    }

    /// Entrance progress (0..1) for something that started at `t0`, delayed by `delay`.
    pub fn enter(&self, t0: f64, delay: f32, dur: f32) -> f32 {
        if !self.motion {
            return 1.0;
        }
        let e = ((self.time - t0) as f32 - delay) / (dur / self.speed.max(0.25));
        ease_out(e)
    }

    pub fn keep_animating(&self, e: f32) {
        if e < 1.0 {
            self.ctx.request_repaint();
        }
    }

    // ---- text ----
    pub fn font(&self, fam: Fam, size: f32) -> FontId {
        match fam {
            Fam::Sans => FontId::proportional(size),
            Fam::Mono => FontId::monospace(size),
            Fam::Dot => FontId::new(size, FontFamily::Name("dot".into())),
        }
    }

    /// Family used for small labels and captions in this design.
    pub fn label_fam(&self) -> Fam {
        if self.shape.label_caps { Fam::Mono } else { Fam::Sans }
    }

    /// Family for big titles and numerals.
    pub fn title_fam(&self) -> Fam {
        match self.design {
            Design::Nothing => Fam::Dot,
            Design::Linear => Fam::Mono,
            Design::Material => Fam::Sans,
        }
    }

    pub fn caps(&self, s: &str) -> String {
        if self.shape.label_caps { s.to_uppercase() } else { s.to_string() }
    }

    pub fn layout(&self, p: &Painter, s: &str, size: f32, fam: Fam, color: Color32, wrap: f32, rows: usize) -> Arc<egui::Galley> {
        let mut job = LayoutJob::simple(s.to_string(), self.font(fam, size), color, if wrap <= 0.0 { f32::INFINITY } else { wrap });
        if rows > 0 {
            job.wrap.max_rows = rows;
            job.wrap.break_anywhere = rows == 1;
        }
        p.layout_job(job)
    }

    pub fn text_width(&self, p: &Painter, s: &str, size: f32, fam: Fam) -> f32 {
        self.layout(p, s, size, fam, Color32::WHITE, 0.0, 0).size().x
    }

    /// Draws one line, anchored; returns its rect.
    pub fn text(&self, p: &Painter, pos: Pos2, anchor: Align2, s: &str, size: f32, color: Color32, fam: Fam) -> Rect {
        p.text(pos, anchor, s, self.font(fam, size), color)
    }

    /// Draws text clipped to `width` with an ellipsis; returns the drawn height.
    pub fn text_fit(&self, p: &Painter, pos: Pos2, s: &str, size: f32, color: Color32, fam: Fam, width: f32, rows: usize) -> f32 {
        let g = self.layout(p, s, size, fam, color, width, rows);
        let h = g.size().y;
        p.galley(pos, g, color);
        h
    }
}

/// Stable per-name hue for identicons.
pub fn hash_of(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn install_fonts(ctx: &Context) {
    use std::process::Command;
    fn find(pattern: &str) -> Option<Vec<u8>> {
        let out = Command::new("fc-match").args(["-f", "%{family}|%{file}", pattern]).output().ok()?;
        let s = String::from_utf8_lossy(&out.stdout).into_owned();
        let (fam, file) = s.split_once('|')?;
        let want = pattern.to_lowercase().replace(' ', "");
        if !fam.to_lowercase().replace(' ', "").contains(&want) {
            return None;
        }
        std::fs::read(file).ok()
    }
    let mut defs = egui::FontDefinitions::default();
    let mut add = |key: &str, pats: &[&str], fams: &[FontFamily]| -> bool {
        for pat in pats {
            if let Some(bytes) = find(pat) {
                defs.font_data.insert(key.to_string(), Arc::new(egui::FontData::from_owned(bytes)));
                for f in fams {
                    defs.families.entry(f.clone()).or_default().insert(0, key.to_string());
                }
                return true;
            }
        }
        false
    };
    add("sys-sans", &["Google Sans Flex", "Inter", "Noto Sans"], &[FontFamily::Proportional]);
    let mono = add("sys-mono", &["JetBrainsMono Nerd Font", "JetBrains Mono", "Lettera Mono", "Space Mono"], &[FontFamily::Monospace]);
    let dot_found = add("sys-dot", &["Ndot57", "Doto", "DotGothic16"], &[]);
    let dot_chain: Vec<String> = if dot_found {
        let mut v = vec!["sys-dot".to_string()];
        v.extend(defs.families[&FontFamily::Monospace].iter().cloned());
        v
    } else {
        defs.families[&FontFamily::Monospace].clone()
    };
    let _ = mono;
    defs.families.insert(FontFamily::Name("dot".into()), dot_chain);
    ctx.set_fonts(defs);
}
