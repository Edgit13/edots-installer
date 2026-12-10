//! Background lookups (search, installed, updates) delivered as events.

use crate::backend::{self, Capabilities};
use crate::catalog;
use crate::model::*;
use crate::runner::Notify;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub enum ServiceEvent {
    /// One source answered (possibly with nothing). `gen` lets the UI drop stale answers.
    SearchPart { gen: u64, source: Source, items: Vec<Package>, error: Option<String> },
    Installed(Vec<Package>),
    Updates { items: Vec<Package>, errors: Vec<String> },
}

pub struct Service {
    pub caps: Arc<Capabilities>,
    pub demo: bool,
    tx: Sender<ServiceEvent>,
    pub events: Receiver<ServiceEvent>,
    notify: Notify,
}

impl Service {
    pub fn new(demo: bool, notify: Notify) -> Service {
        let (tx, events) = channel();
        let caps = Arc::new(if demo { Capabilities::demo() } else { Capabilities::detect() });
        Service { caps, demo, tx, events, notify }
    }

    fn spawn(&self, name: &str, f: impl FnOnce(Sender<ServiceEvent>) + Send + 'static) {
        let tx = self.tx.clone();
        let notify = self.notify.clone();
        let _ = thread::Builder::new().name(name.into()).spawn(move || {
            f(tx);
            notify();
        });
    }

    /// Starts one lookup thread per available source so results stream in.
    pub fn search(&self, gen: u64, query: &str, sources: &[Source]) {
        for &source in sources {
            if !self.caps.supports(source) && source != Source::Edots {
                let _ = self.tx.send(ServiceEvent::SearchPart { gen, source, items: vec![], error: None });
                continue;
            }
            let q = query.to_string();
            let demo = self.demo;
            self.spawn("edots-search", move |tx| {
                let res = if demo { demo_search(&q, source) } else { real_search(&q, source) };
                let (items, error) = match res {
                    Ok(v) => (v, None),
                    Err(e) => (vec![], Some(e)),
                };
                let _ = tx.send(ServiceEvent::SearchPart { gen, source, items, error });
            });
        }
    }

    pub fn refresh_installed(&self) {
        let caps = self.caps.clone();
        let demo = self.demo;
        self.spawn("edots-installed", move |tx| {
            let v = if demo { demo_installed() } else { backend::list_installed(&caps) };
            let _ = tx.send(ServiceEvent::Installed(v));
        });
    }

    pub fn check_updates(&self) {
        let caps = self.caps.clone();
        let demo = self.demo;
        self.spawn("edots-updates", move |tx| {
            let (items, errors) = if demo {
                thread::sleep(Duration::from_millis(900));
                (demo_updates(), vec![])
            } else {
                backend::list_updates(&caps)
            };
            let _ = tx.send(ServiceEvent::Updates { items, errors });
        });
    }
}

fn real_search(q: &str, source: Source) -> Result<Vec<Package>, String> {
    match source {
        Source::Repo => backend::search_repo(q),
        Source::Aur => backend::search_aur(q),
        Source::Flatpak => backend::search_flatpak(q),
        Source::Edots => Ok(local_match(catalog::edots_products(), q)),
        Source::App => Ok(local_match(catalog::edots_apps(), q)),
    }
}

fn local_match(items: Vec<Package>, q: &str) -> Vec<Package> {
    let q = q.to_lowercase();
    items
        .into_iter()
        .filter(|p| p.name.to_lowercase().contains(&q) || p.id.contains(&q) || p.description.to_lowercase().contains(&q))
        .collect()
}

fn demo_search(q: &str, source: Source) -> Result<Vec<Package>, String> {
    let delay = match source {
        Source::Edots | Source::App => 60,
        Source::Repo => 350,
        Source::Flatpak => 900,
        Source::Aur => 1400,
    };
    thread::sleep(Duration::from_millis(delay));
    if source == Source::Edots {
        return Ok(local_match(catalog::edots_products(), q));
    }
    if source == Source::App {
        return Ok(local_match(catalog::edots_apps(), q));
    }
    let mut v: Vec<Package> = local_match(catalog::curated(), q).into_iter().filter(|p| p.source == source).collect();
    let slug: String = q.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if !slug.is_empty() {
        let mut extra = Package::new(source, format!("{slug}-{}", if source == Source::Aur { "git" } else { "plus" }));
        extra.description = format!("Demo result for \"{q}\" from {}.", source.label());
        extra.version = "1.2.3-1".into();
        extra.origin = if source == Source::Repo { "extra".into() } else { source.label().to_lowercase() };
        extra.votes = (source == Source::Aur).then_some(42);
        v.push(extra);
    }
    Ok(v)
}

fn demo_installed() -> Vec<Package> {
    let mut v: Vec<Package> = catalog::curated().into_iter().filter(|p| matches!(p.id.as_str(), "firefox" | "neovim" | "git" | "btop" | "mpv" | "spotify" | "com.github.tchx84.Flatseal")).collect();
    for p in &mut v {
        p.version = "1.0-1".into();
        p.installed = Some("1.0-1".into());
        p.size = Some("12.4 MiB".into());
    }
    for mut p in catalog::edots_products().into_iter().take(2) {
        p.installed = Some(p.version.clone());
        v.push(p);
    }
    v
}

fn demo_updates() -> Vec<Package> {
    demo_installed()
        .into_iter()
        .filter(|p| p.source != Source::Edots)
        .take(4)
        .enumerate()
        .map(|(i, mut p)| {
            p.update_to = Some(format!("1.{}-1", i + 1));
            p
        })
        .collect()
}
