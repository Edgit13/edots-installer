//! `edots-theme` — makes a standalone app look like the Edots shell.
//!
//! The shell stores its appearance in `~/.config/quickshell/theme.json`
//! (`design`, `mode`, `accent`, `dynamicColor`, `animations`, …) and the wallpaper
//! palette in `~/.config/quickshell/colors.json`. This crate reads both, builds a
//! [`Theme`] and can watch the files so the app follows the desktop live.

mod color;
mod palette;

pub use color::Rgb;
pub use palette::Palette;

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Design {
    Material,
    Nothing,
    Linear,
}

impl Design {
    pub const ALL: [Design; 3] = [Design::Material, Design::Nothing, Design::Linear];

    pub fn parse(s: &str) -> Design {
        match s.trim().to_ascii_lowercase().as_str() {
            "nothing" => Design::Nothing,
            "linear" => Design::Linear,
            _ => Design::Material,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Design::Material => "material",
            Design::Nothing => "nothing",
            Design::Linear => "linear",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Design::Material => "Material 3",
            Design::Nothing => "Nothing",
            Design::Linear => "Linear",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    System,
    Dark,
    Light,
}

impl Mode {
    pub fn parse(s: &str) -> Mode {
        match s.trim().to_ascii_lowercase().as_str() {
            "light" => Mode::Light,
            "system" => Mode::System,
            _ => Mode::Dark,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Mode::System => "system",
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }
}

/// Geometry and personality of a design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    /// Outline width used instead of shadows.
    pub hairline: f32,
    /// Labels rendered in UPPER CASE monospace (Linear).
    pub label_caps: bool,
    /// Dot-matrix motifs for loaders and avatars (Nothing).
    pub dots: bool,
    /// Flat surfaces: no elevation shadows.
    pub flat: bool,
}

impl Shape {
    pub fn of(d: Design, scale: f32) -> Shape {
        let k = scale.clamp(0.75, 1.6);
        let mut s = match d {
            Design::Material => Shape { xs: 4.0, sm: 8.0, md: 12.0, lg: 16.0, xl: 28.0, hairline: 1.0, label_caps: false, dots: false, flat: false },
            Design::Nothing => Shape { xs: 6.0, sm: 10.0, md: 16.0, lg: 22.0, xl: 30.0, hairline: 1.0, label_caps: false, dots: true, flat: true },
            Design::Linear => Shape { xs: 0.0, sm: 2.0, md: 2.0, lg: 4.0, xl: 4.0, hairline: 1.0, label_caps: true, dots: false, flat: true },
        };
        s.xs *= k;
        s.sm *= k;
        s.md *= k;
        s.lg *= k;
        s.xl *= k;
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub enabled: bool,
    /// 1.0 = normal; >1 faster.
    pub speed: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub design: Design,
    pub dark: bool,
    pub palette: Palette,
    pub shape: Shape,
    pub motion: Motion,
    pub ui_scale: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::build(&Settings::default(), &Value::Null, true)
    }
}

/// Optional overrides chosen inside the app (take priority over the desktop).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Override {
    pub design: Option<Design>,
    pub mode: Option<Mode>,
}

/// What `theme.json` says.
#[derive(Clone, Debug)]
pub struct Settings {
    pub design: Design,
    pub mode: Mode,
    pub accent: Option<Rgb>,
    pub dynamic: bool,
    pub animations: bool,
    pub reduce_motion: bool,
    pub animation_speed: f32,
    pub ui_scale: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            design: Design::Material,
            mode: Mode::Dark,
            accent: None,
            dynamic: true,
            animations: true,
            reduce_motion: false,
            animation_speed: 1.0,
            ui_scale: 1.0,
        }
    }
}

impl Settings {
    /// Accepts both a flat object and one nested under `"theme"`.
    pub fn from_json(v: &Value) -> Settings {
        let root = v.get("theme").filter(|t| t.is_object()).unwrap_or(v);
        let mut s = Settings::default();
        if let Some(x) = root.get("design").and_then(Value::as_str) {
            s.design = Design::parse(x);
        }
        if let Some(x) = root.get("mode").and_then(Value::as_str) {
            s.mode = Mode::parse(x);
        }
        s.accent = root.get("accent").and_then(Value::as_str).and_then(Rgb::from_hex);
        if let Some(x) = root.get("dynamicColor").and_then(Value::as_bool) {
            s.dynamic = x;
        }
        if let Some(x) = root.get("animations").and_then(Value::as_bool) {
            s.animations = x;
        }
        if let Some(x) = root.get("reduceMotion").and_then(Value::as_bool) {
            s.reduce_motion = x;
        }
        if let Some(x) = root.get("animationSpeed").and_then(Value::as_f64) {
            s.animation_speed = (x as f32).clamp(0.25, 4.0);
        }
        if let Some(x) = root.get("uiScale").and_then(Value::as_f64) {
            s.ui_scale = (x as f32).clamp(0.75, 1.6);
        }
        s
    }
}

impl Theme {
    pub fn build(s: &Settings, wall: &Value, system_dark: bool) -> Theme {
        let dark = match s.mode {
            Mode::Dark => true,
            Mode::Light => false,
            Mode::System => system_dark,
        };
        let has_wall = wall.get("primary").and_then(Value::as_str).is_some();
        let wall_accent = if s.dynamic && has_wall {
            wall.get("primary").and_then(Value::as_str).and_then(Rgb::from_hex)
        } else {
            None
        };
        let seed = s.accent.or(wall_accent).unwrap_or(Rgb::hex(0xa4c9fe));
        let palette = match s.design {
            Design::Material if wall_accent.is_some() && s.accent.is_none() => Palette::material_from_wall(wall, dark, seed),
            Design::Material => Palette::material_from_seed(seed, dark),
            Design::Nothing => Palette::nothing(dark),
            Design::Linear => Palette::linear(dark, s.accent.or(wall_accent)),
        };
        Theme {
            design: s.design,
            dark,
            palette,
            shape: Shape::of(s.design, s.ui_scale),
            motion: Motion { enabled: s.animations && !s.reduce_motion, speed: s.animation_speed },
            ui_scale: s.ui_scale,
        }
    }
}

/// `$EDOTS_QS_DIR`, else `$XDG_CONFIG_HOME/quickshell`, else `~/.config/quickshell`.
pub fn shell_config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("EDOTS_QS_DIR") {
        return PathBuf::from(d);
    }
    config_home().join("quickshell")
}

pub fn config_home() -> PathBuf {
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
        return PathBuf::from(x);
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join(".config")
}

fn read_json(p: &Path) -> Value {
    std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Is the desktop dark right now? Used for `mode: system`.
///
/// The shell's palette generator (`wallcolors.py`) already writes `colors.json` for the *resolved*
/// light/dark mode, so that file is the most faithful answer. Without it, ask GNOME
/// (`color-scheme`, then the GTK theme name), like the generator does.
pub fn system_is_dark(wall: &Value) -> bool {
    for k in ["surface", "bg0", "bg"] {
        if let Some(c) = wall.get(k).and_then(Value::as_str).and_then(Rgb::from_hex) {
            return c.luma() < 0.5;
        }
    }
    let get = |key: &str| {
        Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", key])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase())
            .unwrap_or_default()
    };
    let scheme = get("color-scheme");
    if scheme.contains("prefer-dark") {
        return true;
    }
    if scheme.contains("prefer-light") {
        return false;
    }
    let gtk = get("gtk-theme");
    gtk.is_empty() || gtk.contains("dark") || !gtk.contains("adwaita") && !gtk.contains("light")
}

/// Follows the desktop: call [`ThemeWatcher::poll`] a few times per second.
pub struct ThemeWatcher {
    dir: PathBuf,
    stamps: (Option<SystemTime>, Option<SystemTime>),
    pub overrides: Override,
    current: Theme,
    follows_system: bool,
    last_check: std::time::Instant,
}

impl ThemeWatcher {
    pub fn new(overrides: Override) -> Self {
        let mut w = ThemeWatcher { dir: shell_config_dir(), stamps: (None, None), overrides, current: Theme::default(), follows_system: false, last_check: std::time::Instant::now() };
        w.current = w.load();
        w.stamps = w.read_stamps();
        w
    }

    pub fn current(&self) -> &Theme {
        &self.current
    }

    fn read_stamps(&self) -> (Option<SystemTime>, Option<SystemTime>) {
        (mtime(&self.dir.join("theme.json")), mtime(&self.dir.join("colors.json")))
    }

    fn load(&mut self) -> Theme {
        let mut s = Settings::from_json(&read_json(&self.dir.join("theme.json")));
        if let Some(d) = self.overrides.design {
            s.design = d;
        }
        if let Some(m) = self.overrides.mode {
            s.mode = m;
        }
        let wall = read_json(&self.dir.join("colors.json"));
        self.follows_system = s.mode == Mode::System;
        let sys = if self.follows_system { system_is_dark(&wall) } else { true };
        Theme::build(&s, &wall, sys)
    }

    /// Re-reads if the files changed. Returns the new theme when it differs.
    pub fn poll(&mut self) -> Option<&Theme> {
        let st = self.read_stamps();
        // In `system` mode the answer can change without either file changing (GNOME setting).
        let recheck = self.follows_system && self.last_check.elapsed().as_secs_f32() > 2.0;
        if st == self.stamps && !recheck {
            return None;
        }
        self.stamps = st;
        self.last_check = std::time::Instant::now();
        self.reload()
    }

    /// Forces a reload (after changing [`overrides`](Self::overrides)).
    pub fn reload(&mut self) -> Option<&Theme> {
        let t = self.load();
        if t == self.current {
            return None;
        }
        self.current = t;
        Some(&self.current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_flat_and_nested() {
        let flat = Settings::from_json(&json!({"design":"nothing","mode":"light","animationSpeed":9.0}));
        assert_eq!(flat.design, Design::Nothing);
        assert_eq!(flat.mode, Mode::Light);
        assert_eq!(flat.animation_speed, 4.0);
        let nested = Settings::from_json(&json!({"theme":{"design":"linear","accent":"#112233"}}));
        assert_eq!(nested.design, Design::Linear);
        assert_eq!(nested.accent, Some(Rgb::new(0x11, 0x22, 0x33)));
    }

    #[test]
    fn unknown_design_falls_back_to_material() {
        assert_eq!(Design::parse("???"), Design::Material);
    }

    #[test]
    fn wallpaper_roles_drive_material_dark() {
        let wall = json!({"md3": true, "primary": "#a4c9fe", "surface": "#111318", "on_surface": "#e1e2e9"});
        let t = Theme::build(&Settings::default(), &wall, true);
        assert_eq!(t.palette.bg, Rgb::new(0x11, 0x13, 0x18));
        assert_eq!(t.palette.accent, Rgb::new(0xa4, 0xc9, 0xfe));
    }

    #[test]
    fn nothing_ignores_wallpaper() {
        let wall = json!({"md3": true, "primary": "#ff0000"});
        let s = Settings { design: Design::Nothing, ..Settings::default() };
        let t = Theme::build(&s, &wall, true);
        assert_eq!(t.palette, Palette::nothing(true));
        assert!(t.shape.dots);
    }

    #[test]
    fn reduce_motion_disables_motion() {
        let s = Settings { reduce_motion: true, ..Settings::default() };
        assert!(!Theme::build(&s, &Value::Null, true).motion.enabled);
    }

    #[test]
    fn system_mode_follows_the_active_palette() {
        assert!(system_is_dark(&json!({"surface": "#111318"})));
        assert!(!system_is_dark(&json!({"surface": "#F2F2F2"})));
        assert!(!system_is_dark(&json!({"bg0": "#fbf8ff"})));
    }

    #[test]
    fn light_mode_is_light() {
        let s = Settings { mode: Mode::Light, ..Settings::default() };
        let t = Theme::build(&s, &Value::Null, true);
        assert!(t.palette.bg.luma() > 0.9 && !t.dark);
    }
}
