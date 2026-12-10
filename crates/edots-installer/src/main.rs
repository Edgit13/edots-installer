//! Edots Installer: a standalone GUI package installer themed like the Edots shell.
#![allow(deprecated)]

mod app;
mod bg;
mod ds;
mod frame;
mod i18n;
mod icons;
mod overlay;
mod pages;
mod widgets;

use app::{App, Dev, View};
use edots_theme::Design;
use eframe::egui;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |n: &str| args.iter().any(|a| a == n);
    let val = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    if flag("--help") || flag("-h") {
        println!("edots-installer [--demo] [--design material|nothing|linear] [--view discover|installed|updates|activity|settings] [--query TEXT]\n  --demo     simulated catalog and installs, safe on any machine");
        return Ok(());
    }
    let demo = flag("--demo") || std::env::var_os("EDOTS_INSTALLER_DEMO").is_some();
    let dev = Dev { shot: val("--shot"), frames: 0, taken: false };
    let view = val("--view").map(|v| match v.as_str() {
        "installed" => View::Installed,
        "updates" => View::Updates,
        "activity" => View::Activity,
        "settings" => View::Settings,
        _ => View::Discover,
    });
    let design = val("--design").map(|d| Design::parse(&d));
    let query = val("--query");
    let open = flag("--open");
    let install = val("--install");

    let size = val("--size").and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))).unwrap_or([1180.0, 760.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size([760.0, 520.0]).with_app_id("edots-installer").with_title("Edots Installer"),
        ..Default::default()
    };
    eframe::run_native(
        "Edots Installer",
        options,
        Box::new(move |cc| {
            let mut app = App::new(cc, demo, dev);
            if let Some(v) = view {
                app.view = v;
            }
            if let Some(d) = design {
                app.watcher.overrides.design = Some(d);
                if let Some(th) = app.watcher.reload().cloned() {
                    app.shown = th.clone();
                    app.from = th.clone();
                    app.to = th;
                }
            }
            if let Some(q) = query {
                app.query = q;
                app.query_dirty = true;
                app.query_edit = -10.0;
            }
            if let Some(id) = install {
                let known = app
                    .apps
                    .iter()
                    .find(|p| p.id == id)
                    .or_else(|| app.products.iter().find(|p| p.id == id))
                    .cloned();
                if let Some(p) = known {
                    app.enqueue(edots_pkg::Op::Install, p, 0.0);
                } else {
                    let mut p = edots_pkg::Package::new(edots_pkg::Source::Repo, id.clone());
                    p.name = id;
                    p.version = "1.0".into();
                    app.enqueue(edots_pkg::Op::Install, p, 0.0);
                }
            }
            if open {
                let p = app.products[0].clone();
                app.detail_last = Some(p.clone());
                app.detail = Some(p);
            }
            Ok(Box::new(app))
        }),
    )
}
