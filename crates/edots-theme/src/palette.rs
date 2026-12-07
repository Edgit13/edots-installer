//! Semantic palettes for the three Edots designs.

use crate::color::Rgb;
use serde_json::Value;

/// Every colour role the UI needs. One struct for all designs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg: Rgb,
    pub surface_lo: Rgb,
    pub surface: Rgb,
    pub surface_hi: Rgb,
    pub surface_hst: Rgb,
    pub on: Rgb,
    pub on_var: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub accent_container: Rgb,
    pub on_accent_container: Rgb,
    pub tertiary: Rgb,
    pub outline: Rgb,
    pub outline_var: Rgb,
    pub error: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
}

impl Palette {
    pub fn lerp(&self, o: &Palette, t: f32) -> Palette {
        let m = |a: Rgb, b: Rgb| a.lerp(b, t);
        Palette {
            bg: m(self.bg, o.bg),
            surface_lo: m(self.surface_lo, o.surface_lo),
            surface: m(self.surface, o.surface),
            surface_hi: m(self.surface_hi, o.surface_hi),
            surface_hst: m(self.surface_hst, o.surface_hst),
            on: m(self.on, o.on),
            on_var: m(self.on_var, o.on_var),
            accent: m(self.accent, o.accent),
            on_accent: m(self.on_accent, o.on_accent),
            accent_container: m(self.accent_container, o.accent_container),
            on_accent_container: m(self.on_accent_container, o.on_accent_container),
            tertiary: m(self.tertiary, o.tertiary),
            outline: m(self.outline, o.outline),
            outline_var: m(self.outline_var, o.outline_var),
            error: m(self.error, o.error),
            success: m(self.success, o.success),
            warning: m(self.warning, o.warning),
        }
    }

    fn status(dark: bool) -> (Rgb, Rgb, Rgb) {
        if dark {
            (Rgb::hex(0xffb4ab), Rgb::hex(0x8fd694), Rgb::hex(0xf2c14e))
        } else {
            (Rgb::hex(0xba1a1a), Rgb::hex(0x1b7a3a), Rgb::hex(0x8a6100))
        }
    }

    /// Material 3 style tonal scheme derived from one seed colour.
    pub fn material_from_seed(seed: Rgb, dark: bool) -> Palette {
        let (h, s, _) = seed.to_hsl();
        let s = s.clamp(0.40, 0.85);
        let tone = |hue: f32, sat: f32, l: f32| Rgb::from_hsl(hue, sat, l);
        let n = 0.10; // neutral tint
        let (error, success, warning) = Self::status(dark);
        if dark {
            let accent = tone(h, s, 0.78);
            Palette {
                bg: tone(h, n, 0.07),
                surface_lo: tone(h, n, 0.10),
                surface: tone(h, n, 0.125),
                surface_hi: tone(h, n, 0.16),
                surface_hst: tone(h, n, 0.20),
                on: tone(h, 0.08, 0.90),
                on_var: tone(h, 0.08, 0.75),
                accent,
                on_accent: tone(h, s, 0.16),
                accent_container: tone(h, s * 0.8, 0.28),
                on_accent_container: tone(h, s, 0.90),
                tertiary: tone(h + 60.0, s * 0.6, 0.80),
                outline: tone(h, 0.06, 0.58),
                outline_var: tone(h, 0.08, 0.28),
                error,
                success,
                warning,
            }
        } else {
            let accent = tone(h, s, 0.40);
            Palette {
                bg: tone(h, 0.25, 0.98),
                surface_lo: tone(h, 0.20, 0.96),
                surface: tone(h, 0.18, 0.94),
                surface_hi: tone(h, 0.16, 0.92),
                surface_hst: tone(h, 0.14, 0.89),
                on: tone(h, 0.10, 0.10),
                on_var: tone(h, 0.08, 0.35),
                accent,
                on_accent: Rgb::new(255, 255, 255),
                accent_container: tone(h, s, 0.87),
                on_accent_container: tone(h, s, 0.12),
                tertiary: tone(h + 60.0, s * 0.6, 0.40),
                outline: tone(h, 0.06, 0.48),
                outline_var: tone(h, 0.10, 0.80),
                error,
                success,
                warning,
            }
        }
    }

    /// Uses exact matugen roles from `colors.json` when present, generator for the gaps.
    pub fn material_from_wall(wall: &Value, dark: bool, fallback_seed: Rgb) -> Palette {
        let get = |k: &str| wall.get(k).and_then(Value::as_str).and_then(Rgb::from_hex);
        let seed = get("primary").unwrap_or(fallback_seed);
        let mut p = Self::material_from_seed(seed, dark);
        // Exact matugen roles are only trustworthy for the dark scheme (what the shell writes).
        if dark && wall.get("md3").and_then(Value::as_bool).unwrap_or(false) {
            let set = |dst: &mut Rgb, k: &str| {
                if let Some(c) = get(k) {
                    *dst = c;
                }
            };
            set(&mut p.bg, "surface");
            set(&mut p.surface_lo, "surface_container_low");
            set(&mut p.surface, "surface_container");
            set(&mut p.surface_hi, "surface_container_high");
            set(&mut p.surface_hst, "surface_container_highest");
            set(&mut p.on, "on_surface");
            set(&mut p.on_var, "on_surface_variant");
            set(&mut p.accent, "primary");
            set(&mut p.on_accent, "on_primary");
            set(&mut p.accent_container, "primary_container");
            set(&mut p.on_accent_container, "on_primary_container");
            set(&mut p.tertiary, "tertiary");
            set(&mut p.outline, "outline");
            set(&mut p.outline_var, "outline_variant");
            set(&mut p.error, "error");
        }
        p
    }

    /// Nothing: monochrome with exactly one red accent.
    pub fn nothing(dark: bool) -> Palette {
        let red = Rgb::hex(0xd71921);
        let (error, success, warning) = (red, Rgb::hex(0x8fd694), Rgb::hex(0xf2c14e));
        if dark {
            Palette {
                bg: Rgb::hex(0x000000),
                surface_lo: Rgb::hex(0x0a0a0a),
                surface: Rgb::hex(0x111111),
                surface_hi: Rgb::hex(0x1a1a1a),
                surface_hst: Rgb::hex(0x262626),
                on: Rgb::hex(0xffffff),
                on_var: Rgb::hex(0xa8a8a8),
                accent: Rgb::hex(0xffffff),
                on_accent: Rgb::hex(0x000000),
                accent_container: Rgb::hex(0x262626),
                on_accent_container: Rgb::hex(0xffffff),
                tertiary: red,
                outline: Rgb::hex(0x4a4a4a),
                outline_var: Rgb::hex(0x2a2a2a),
                error,
                success,
                warning,
            }
        } else {
            Palette {
                bg: Rgb::hex(0xf2f2f2),
                surface_lo: Rgb::hex(0xf7f7f7),
                surface: Rgb::hex(0xffffff),
                surface_hi: Rgb::hex(0xebebeb),
                surface_hst: Rgb::hex(0xe0e0e0),
                on: Rgb::hex(0x000000),
                on_var: Rgb::hex(0x5c5c5c),
                accent: Rgb::hex(0x000000),
                on_accent: Rgb::hex(0xffffff),
                accent_container: Rgb::hex(0xe0e0e0),
                on_accent_container: Rgb::hex(0x000000),
                tertiary: red,
                outline: Rgb::hex(0x8a8a8a),
                outline_var: Rgb::hex(0xd0d0d0),
                error,
                success: Rgb::hex(0x1b7a3a),
                warning: Rgb::hex(0x8a6100),
            }
        }
    }

    /// Linear: cool near-black hairline surfaces, one jade (or wallpaper) accent.
    pub fn linear(dark: bool, accent: Option<Rgb>) -> Palette {
        let (error, success, warning) = Self::status(dark);
        if dark {
            let a = accent.unwrap_or(Rgb::hex(0x3dd6a0));
            Palette {
                bg: Rgb::hex(0x07080a),
                surface_lo: Rgb::hex(0x0a0c0f),
                surface: Rgb::hex(0x0e1013),
                surface_hi: Rgb::hex(0x14171b),
                surface_hst: Rgb::hex(0x1b1f24),
                on: Rgb::hex(0xe6e8eb),
                on_var: Rgb::hex(0x8a9099),
                accent: a,
                on_accent: a.readable_on(),
                accent_container: Rgb::hex(0x0e1013).lerp(a, 0.16),
                on_accent_container: a.lerp(Rgb::hex(0xffffff), 0.35),
                tertiary: a,
                outline: Rgb::hex(0x2c323a),
                outline_var: Rgb::hex(0x1c2026),
                error,
                success,
                warning,
            }
        } else {
            let a = accent.unwrap_or(Rgb::hex(0x0f9d74));
            Palette {
                bg: Rgb::hex(0xf7f8f9),
                surface_lo: Rgb::hex(0xf2f4f5),
                surface: Rgb::hex(0xffffff),
                surface_hi: Rgb::hex(0xedf0f2),
                surface_hst: Rgb::hex(0xe3e7ea),
                on: Rgb::hex(0x0d0f12),
                on_var: Rgb::hex(0x5b6470),
                accent: a,
                on_accent: a.readable_on(),
                accent_container: Rgb::hex(0xffffff).lerp(a, 0.14),
                on_accent_container: a.lerp(Rgb::hex(0x000000), 0.45),
                tertiary: a,
                outline: Rgb::hex(0xc2c9d0),
                outline_var: Rgb::hex(0xdfe3e7),
                error,
                success,
                warning,
            }
        }
    }
}
