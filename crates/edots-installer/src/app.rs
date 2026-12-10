//! Application state, event handling and the window frame (sidebar + header + page).

use crate::bg;
use crate::ds::*;
use crate::i18n::{t, Lang};
use crate::icons::{icon, Icon};
use crate::widgets::{self, Kind};
use edots_pkg::{backend, rank, Capabilities, Op, Package, PkgKey, Runner, Service, ServiceEvent, Source, Target, Task, TaskEvent, TaskId};
use edots_theme::{Design, Mode, Override, Theme, ThemeWatcher};
use eframe::egui::{self, vec2, Align2, Context, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, UiBuilder};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum View {
    Discover,
    Search,
    Installed,
    Updates,
    Activity,
    Settings,
}

#[derive(Clone, PartialEq, Debug)]
pub enum TaskState {
    Queued,
    Running,
    Done,
    Failed(String),
}

pub struct TaskView {
    pub id: TaskId,
    pub op: Op,
    pub title: String,
    pub key: Option<PkgKey>,
    pub pkg: Option<Package>,
    pub state: TaskState,
    pub progress: f32,
    pub logs: Vec<String>,
    pub t0: f64,
    pub t1: Option<f64>,
}

impl TaskView {
    pub fn active(&self) -> bool {
        matches!(self.state, TaskState::Queued | TaskState::Running)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Ok,
    Err,
    Info,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub t0: f64,
    pub task: Option<TaskId>,
}

/// Everything a page can ask the app to do. Pages are pure; the app applies these after drawing.
pub enum Act {
    Open(Package),
    Do(Op, Package),
    AskRemove(PkgKey),
    View(View),
    Category(Option<usize>),
    Hero(usize),
    Bulk,
    CheckUpdates,
    SelectTask(TaskId),
    CopyLog(TaskId),
    Url(String),
    Filter(Option<Source>),
    SetDesign(Option<Design>),
    SetMode(Option<Mode>),
    SetLang(Option<Lang>),
    Ambient(bool),
    CloseDrawer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub design: Option<Design>,
    pub mode: Option<Mode>,
    pub lang: Option<Lang>,
    pub ambient: bool,
}

impl Prefs {
    fn path() -> std::path::PathBuf {
        edots_theme::config_home().join("edots/installer.json")
    }

    pub fn load() -> Prefs {
        let v: serde_json::Value = std::fs::read_to_string(Self::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Prefs {
            design: v.get("design").and_then(|x| x.as_str()).map(Design::parse),
            mode: v.get("mode").and_then(|x| x.as_str()).map(Mode::parse),
            lang: v.get("lang").and_then(|x| x.as_str()).map(|s| if s == "uk" { Lang::Uk } else { Lang::En }),
            ambient: v.get("ambient").and_then(|x| x.as_bool()).unwrap_or(true),
        }
    }

    pub fn save(&self) {
        let v = serde_json::json!({
            "design": self.design.map(|d| d.id()),
            "mode": self.mode.map(|m| m.id()),
            "lang": self.lang.map(|l| l.id()),
            "ambient": self.ambient,
        });
        let p = Self::path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, serde_json::to_string_pretty(&v).unwrap_or_default());
    }
}

pub struct Dev {
    pub shot: Option<String>,
    pub frames: u32,
    pub taken: bool,
}

pub struct App {
    pub ctx: Context,
    pub watcher: ThemeWatcher,
    pub shown: Theme,
    pub from: Theme,
    pub to: Theme,
    pub blend: f32,
    pub theme_poll: f64,
    pub style_key: (u32, bool),

    pub svc: Service,
    pub runner: Runner,
    pub caps: Arc<Capabilities>,
    pub demo: bool,
    pub prefs: Prefs,
    pub lang: Lang,

    pub view: View,
    pub view_t0: f64,
    pub back_view: View,
    pub query: String,
    pub query_edit: f64,
    pub query_dirty: bool,
    pub focus_search: bool,
    pub search_gen: u64,
    pub searched: String,
    pub pending: HashSet<Source>,
    pub results: Vec<(Package, f64)>,
    pub notes: Vec<String>,
    pub filter: Option<Source>,

    pub installed: HashMap<PkgKey, Package>,
    pub overrides: HashMap<PkgKey, Option<String>>,
    pub updates: Vec<Package>,
    pub update_map: HashMap<PkgKey, String>,
    pub checking: bool,
    pub update_errors: Vec<String>,
    pub updates_t0: f64,

    pub curated: Vec<Package>,
    pub products: Vec<Package>,
    pub apps: Vec<Package>,
    pub category: Option<usize>,
    pub hero: usize,
    pub hero_prev: usize,
    pub hero_t0: f64,

    pub tasks: Vec<TaskView>,
    pub next_task: TaskId,
    pub sel_task: Option<TaskId>,
    pub toasts: Vec<Toast>,
    pub detail: Option<Package>,
    pub detail_last: Option<Package>,
    pub confirm: Option<(PkgKey, f64)>,
    pub acts: Vec<Act>,
    pub dev: Dev,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, demo: bool, dev: Dev) -> App {
        install_fonts(&cc.egui_ctx);
        let prefs = Prefs::load();
        let overrides = Override { design: prefs.design, mode: prefs.mode };
        let watcher = ThemeWatcher::new(overrides);
        let theme = watcher.current().clone();
        let ctx = cc.egui_ctx.clone();
        let notify: edots_pkg::Notify = Arc::new(move || ctx.request_repaint());
        let svc = Service::new(demo, notify.clone());
        let runner = Runner::new(demo, notify);
        let caps = svc.caps.clone();
        svc.refresh_installed();
        svc.check_updates();
        let lang = prefs.lang.unwrap_or_else(Lang::from_env);
        App {
            ctx: cc.egui_ctx.clone(),
            watcher,
            shown: theme.clone(),
            from: theme.clone(),
            to: theme,
            blend: 1.0,
            theme_poll: 0.0,
            style_key: (0, false),
            svc,
            runner,
            caps,
            demo,
            prefs,
            lang,
            view: View::Discover,
            view_t0: -10.0,
            back_view: View::Discover,
            query: String::new(),
            query_edit: 0.0,
            query_dirty: false,
            focus_search: false,
            search_gen: 0,
            searched: String::new(),
            pending: HashSet::new(),
            results: vec![],
            notes: vec![],
            filter: None,
            installed: HashMap::new(),
            overrides: HashMap::new(),
            updates: vec![],
            update_map: HashMap::new(),
            checking: true,
            update_errors: vec![],
            updates_t0: -10.0,
            curated: edots_pkg::catalog::curated(),
            products: edots_pkg::catalog::edots_products(),
            apps: edots_pkg::catalog::edots_apps(),
            category: None,
            hero: 0,
            hero_prev: 0,
            hero_t0: -10.0,
            tasks: vec![],
            next_task: 1,
            sel_task: None,
            toasts: vec![],
            detail: None,
            detail_last: None,
            confirm: None,
            acts: vec![],
            dev,
        }
    }

    pub fn tr(&self, s: &'static str) -> &'static str {
        t(self.lang, s)
    }

    // ---------- state queries ----------

    pub fn inst_version(&self, p: &Package) -> Option<String> {
        let k = p.key();
        if let Some(o) = self.overrides.get(&k) {
            return o.clone();
        }
        self.installed.get(&k).and_then(|x| x.installed.clone()).or_else(|| p.installed.clone())
    }

    pub fn active_task(&self, k: &PkgKey) -> Option<&TaskView> {
        self.tasks.iter().rev().find(|t| t.active() && t.key.as_ref() == Some(k))
    }

    pub fn running_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.active()).count()
    }

    // ---------- mutation ----------

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind, task: Option<TaskId>, now: f64) {
        self.toasts.push(Toast { text: text.into(), kind, t0: now, task });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn set_view(&mut self, v: View, now: f64) {
        if self.view != v {
            if self.view != View::Search {
                self.back_view = self.view;
            }
            self.view = v;
            self.view_t0 = now;
            self.confirm = None;
        }
    }

    fn push_task(&mut self, op: Op, target: Target, command: Vec<String>, now: f64) {
        let id = self.next_task;
        self.next_task += 1;
        let task = Task { id, op, target: target.clone(), command };
        let (key, pkg) = match &target {
            Target::Package(p) => (Some(p.key()), Some(p.clone())),
            Target::Everything(_) => (None, None),
        };
        self.tasks.push(TaskView { id, op, title: task.title(), key, pkg, state: TaskState::Queued, progress: 0.0, logs: vec![], t0: now, t1: None });
        self.runner.submit(task);
    }

    pub fn enqueue(&mut self, op: Op, p: Package, now: f64) {
        if self.active_task(&p.key()).is_some() {
            return;
        }
        match backend::command(op, &p, &self.caps) {
            Ok(cmd) => self.push_task(op, Target::Package(p), cmd, now),
            Err(e) => self.toast(e, ToastKind::Err, None, now),
        }
    }

    fn bulk_update(&mut self, now: f64) {
        for s in [Source::Repo, Source::Aur, Source::Flatpak] {
            if self.updates.iter().any(|u| u.source == s) {
                match backend::bulk_command(s, &self.caps) {
                    Ok(cmd) => self.push_task(Op::Update, Target::Everything(s), cmd, now),
                    Err(e) => self.toast(e, ToastKind::Err, None, now),
                }
            }
        }
        for p in self.updates.clone().into_iter().filter(|u| u.source == Source::Edots) {
            self.enqueue(Op::Update, p, now);
        }
    }

    pub fn start_search(&mut self, now: f64) {
        let q = self.query.trim().to_string();
        if q.chars().count() < 2 {
            self.results.clear();
            self.pending.clear();
            self.searched.clear();
            return;
        }
        if q == self.searched {
            return;
        }
        self.searched = q.clone();
        self.search_gen += 1;
        self.results.clear();
        self.notes.clear();
        let sources: Vec<Source> = Source::ALL.into_iter().filter(|s| self.caps.supports(*s)).collect();
        self.pending = sources.iter().copied().collect();
        self.svc.search(self.search_gen, &q, &sources);
        let _ = now;
    }

    // ---------- per-frame logic ----------

    pub fn poll_events(&mut self, now: f64) {
        while let Ok(e) = self.runner.events.try_recv() {
            match e {
                TaskEvent::Started(id) => {
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
                        t.state = TaskState::Running;
                    }
                }
                TaskEvent::Log(id, l) => {
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
                        t.logs.push(l);
                        if t.logs.len() > 3000 {
                            t.logs.drain(0..500);
                        }
                    }
                }
                TaskEvent::Progress(id, p) => {
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
                        t.progress = t.progress.max(p);
                    }
                }
                TaskEvent::Finished(id, res) => self.finish_task(id, res, now),
            }
        }
        while let Ok(e) = self.svc.events.try_recv() {
            match e {
                ServiceEvent::SearchPart { gen, source, items, error } => {
                    if gen != self.search_gen {
                        continue;
                    }
                    self.pending.remove(&source);
                    if let Some(er) = error {
                        self.notes.push(er);
                    }
                    for p in items {
                        if !self.results.iter().any(|(r, _)| r.key() == p.key()) {
                            self.results.push((p, now));
                        }
                    }
                    let q = self.searched.clone();
                    self.results.sort_by_key(|(p, _)| std::cmp::Reverse(rank(&q, p)));
                    self.results.retain(|(p, _)| rank(&q, p) > 0);
                }
                ServiceEvent::Installed(v) => {
                    self.installed = v.into_iter().map(|p| (p.key(), p)).collect();
                }
                ServiceEvent::Updates { items, errors } => {
                    self.update_map = items.iter().filter_map(|p| p.update_to.clone().map(|v| (p.key(), v))).collect();
                    self.updates = items;
                    self.update_errors = errors;
                    self.checking = false;
                    self.updates_t0 = now;
                }
            }
        }
    }

    fn finish_task(&mut self, id: TaskId, res: Result<(), String>, now: f64) {
        let Some(i) = self.tasks.iter().position(|t| t.id == id) else { return };
        let (op, title, pkg) = (self.tasks[i].op, self.tasks[i].title.clone(), self.tasks[i].pkg.clone());
        self.tasks[i].t1 = Some(now);
        match res {
            Ok(()) => {
                self.tasks[i].state = TaskState::Done;
                self.tasks[i].progress = 1.0;
                if let Some(p) = pkg {
                    let ver = if p.version.is_empty() { Some("installed".to_string()) } else { Some(p.update_to.clone().unwrap_or(p.version.clone())) };
                    match op {
                        Op::Remove => {
                            self.overrides.insert(p.key(), None);
                        }
                        _ => {
                            self.overrides.insert(p.key(), ver);
                            self.updates.retain(|u| u.key() != p.key());
                            self.update_map.remove(&p.key());
                        }
                    }
                    let verb = match op {
                        Op::Install => "Installed ",
                        Op::Remove => "Removed ",
                        Op::Update => "Updated ",
                    };
                    let msg = format!("{}{}", self.tr(verb), p.name);
                    self.toast(msg, ToastKind::Ok, Some(id), now);
                } else {
                    self.updates.clear();
                    self.update_map.clear();
                    let msg = format!("{} ✓", title);
                    self.toast(msg, ToastKind::Ok, Some(id), now);
                    self.svc.check_updates();
                }
                self.svc.refresh_installed();
            }
            Err(e) => {
                self.tasks[i].logs.push(format!("error: {e}"));
                self.tasks[i].state = TaskState::Failed(e.clone());
                let msg = format!("{} {}: {}", title, self.tr("failed"), e);
                self.toast(msg, ToastKind::Err, Some(id), now);
            }
        }
    }

    pub fn poll_theme(&mut self, now: f64) {
        if now - self.theme_poll > 0.4 {
            self.theme_poll = now;
            if let Some(th) = self.watcher.poll().cloned() {
                self.retheme(th);
            }
        }
    }

    pub fn retheme(&mut self, th: Theme) {
        self.from = self.shown.clone();
        self.to = th;
        self.blend = if self.to.motion.enabled { 0.0 } else { 1.0 };
    }

    fn apply_prefs(&mut self) {
        self.prefs.save();
        self.watcher.overrides = Override { design: self.prefs.design, mode: self.prefs.mode };
        if let Some(th) = self.watcher.reload().cloned() {
            self.retheme(th);
        }
        self.lang = self.prefs.lang.unwrap_or_else(Lang::from_env);
    }

    pub fn make_ds(&mut self, ctx: &Context) -> Ds {
        let (dt, time) = ctx.input(|i| (i.stable_dt, i.time));
        if self.blend < 1.0 {
            self.blend = if self.to.motion.enabled { (self.blend + dt / (0.55 / self.to.motion.speed.max(0.25))).min(1.0) } else { 1.0 };
            ctx.request_repaint();
        }
        let e = ease_in_out(self.blend);
        let palette = self.from.palette.lerp(&self.to.palette, e);
        let shape = lerp_shape(&self.from.shape, &self.to.shape, e);
        let design = if e < 0.5 { self.from.design } else { self.to.design };
        self.shown = Theme { design, dark: self.to.dark, palette, shape, motion: self.to.motion, ui_scale: self.to.ui_scale };
        let ambient = self.prefs.ambient && self.to.motion.enabled;
        if ambient {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
        Ds { ctx: ctx.clone(), pal: Pal::from(&palette), shape, design, dark: self.to.dark, motion: self.to.motion.enabled, speed: self.to.motion.speed, ambient, time }
    }

    pub fn style_for(&mut self, ds: &Ds) {
        let key = (ds.pal.accent.r() as u32 | (ds.pal.accent.g() as u32) << 8 | (ds.pal.accent.b() as u32) << 16, ds.dark);
        if key == self.style_key && self.blend >= 1.0 {
            return;
        }
        self.style_key = key;
        let pal = ds.pal;
        ds.ctx.global_style_mut(|s| {
            s.visuals.selection.bg_fill = alpha(pal.accent, 0.35);
            s.visuals.selection.stroke = Stroke::new(1.0, pal.accent);
            s.visuals.text_cursor.stroke = Stroke::new(1.5, pal.accent);
            s.visuals.override_text_color = Some(pal.on);
            s.visuals.widgets.noninteractive.bg_fill = pal.surface;
            s.visuals.panel_fill = pal.bg;
            s.visuals.window_fill = pal.surface;
            s.interaction.tooltip_delay = 0.4;
        });
    }

    // ---------- the frame ----------

    pub fn shortcuts(&mut self, ctx: &Context, now: f64) {
        let typing = ctx.egui_wants_keyboard_input();
        let (ctrl_k, esc, slash) = ctx.input_mut(|i| (i.consume_key(Modifiers::CTRL, Key::K), i.key_pressed(Key::Escape), !typing && i.consume_key(Modifiers::NONE, Key::Slash)));
        if ctrl_k || slash {
            self.focus_search = true;
        }
        if esc {
            if self.detail.is_some() {
                self.detail = None;
            } else if !self.query.is_empty() {
                self.query.clear();
                self.query_dirty = true;
            }
        }
        for (n, v) in [(Key::Num1, View::Discover), (Key::Num2, View::Installed), (Key::Num3, View::Updates), (Key::Num4, View::Activity), (Key::Num5, View::Settings)] {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, n)) {
                self.set_view(v, now);
            }
        }
    }

    pub fn apply_acts(&mut self, now: f64) {
        let acts = std::mem::take(&mut self.acts);
        let mut prefs_changed = false;
        for a in acts {
            match a {
                Act::Open(p) => {
                    self.detail_last = Some(p.clone());
                    self.detail = Some(p);
                }
                Act::Do(op, p) => {
                    self.confirm = None;
                    self.enqueue(op, p, now);
                }
                Act::AskRemove(k) => self.confirm = Some((k, now)),
                Act::View(v) => {
                    if v != View::Search {
                        self.query.clear();
                        self.query_dirty = true;
                    }
                    self.set_view(v, now);
                }
                Act::Category(c) => self.category = c,
                Act::Hero(i) => {
                    self.hero_prev = self.hero;
                    self.hero = i % self.products.len();
                    self.hero_t0 = now;
                }
                Act::Bulk => self.bulk_update(now),
                Act::CheckUpdates => {
                    self.checking = true;
                    self.svc.check_updates();
                }
                Act::SelectTask(id) => self.sel_task = Some(id),
                Act::CopyLog(id) => {
                    if let Some(t) = self.tasks.iter().find(|t| t.id == id) {
                        let text = t.logs.join("\n");
                        self.ctx.copy_text(text);
                    }
                }
                Act::Url(u) => {
                    let _ = std::process::Command::new("xdg-open").arg(u).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
                }
                Act::Filter(f) => self.filter = f,
                Act::SetDesign(d) => {
                    self.prefs.design = d;
                    prefs_changed = true;
                }
                Act::SetMode(m) => {
                    self.prefs.mode = m;
                    prefs_changed = true;
                }
                Act::SetLang(l) => {
                    self.prefs.lang = l;
                    prefs_changed = true;
                }
                Act::Ambient(b) => {
                    self.prefs.ambient = b;
                    prefs_changed = true;
                }
                Act::CloseDrawer => self.detail = None,
            }
        }
        if prefs_changed {
            self.apply_prefs();
        }
    }

}
