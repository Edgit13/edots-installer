//! Talking to pacman, an AUR helper, Flatpak and the `edots` CLI.

use crate::model::{Op, Package, Source};
use crate::parse::*;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct Capabilities {
    pub pacman: bool,
    pub aur_helper: Option<String>,
    pub flatpak: bool,
    pub edots: bool,
    pub git: bool,
    pub cargo: bool,
    pub pkexec: bool,
    pub checkupdates: bool,
}

pub fn which(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(bin)).find(|p| p.is_file())
}

impl Capabilities {
    pub fn detect() -> Self {
        let has = |b: &str| which(b).is_some();
        Capabilities {
            pacman: has("pacman"),
            aur_helper: ["paru", "yay"].into_iter().find(|b| has(b)).map(str::to_string),
            flatpak: has("flatpak"),
            edots: has("edots"),
            git: has("git"),
            cargo: has("cargo"),
            pkexec: has("pkexec"),
            checkupdates: has("checkupdates"),
        }
    }

    /// Everything on: used by `--demo` so the UI can be explored on any machine.
    pub fn demo() -> Self {
        Capabilities {
            pacman: true,
            aur_helper: Some("paru".into()),
            flatpak: true,
            edots: true,
            git: true,
            cargo: true,
            pkexec: true,
            checkupdates: true,
        }
    }

    pub fn supports(&self, s: Source) -> bool {
        match s {
            Source::Repo => self.pacman,
            Source::Aur => self.aur_helper.is_some(),
            Source::Flatpak => self.flatpak,
            Source::Edots => true,
            Source::App => self.git && self.cargo,
        }
    }
}

/// Runs a tool and returns stdout even on a non-zero exit (pacman uses exit 1 for "no match").
pub fn capture(bin: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(bin)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("{bin}: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn clean_query(q: &str) -> String {
    q.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') { c } else { ' ' }).collect::<String>().trim().to_string()
}

pub fn search_repo(q: &str) -> Result<Vec<Package>, String> {
    let q = clean_query(q);
    if q.is_empty() {
        return Ok(vec![]);
    }
    let mut args = vec!["-Ss", "--"];
    let terms: Vec<&str> = q.split_whitespace().collect();
    args.extend(terms);
    Ok(parse_pacman_ss(&capture("pacman", &args)?))
}

pub fn search_aur(q: &str) -> Result<Vec<Package>, String> {
    let q = clean_query(q);
    if q.len() < 2 {
        return Ok(vec![]);
    }
    let url = format!("https://aur.archlinux.org/rpc/v5/search/{}?by=name-desc", url_encode(&q));
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(8))).build().into();
    let mut resp = agent.get(&url).call().map_err(|e| format!("AUR: {e}"))?;
    let body = resp.body_mut().read_to_string().map_err(|e| format!("AUR: {e}"))?;
    let mut v = parse_aur_rpc(&body);
    v.truncate(30);
    Ok(v)
}

pub fn search_flatpak(q: &str) -> Result<Vec<Package>, String> {
    let q = clean_query(q);
    if q.is_empty() {
        return Ok(vec![]);
    }
    let t = capture("flatpak", &["search", "--columns=application,name,description,version,remotes", "--", &q])?;
    let mut v = parse_flatpak(&t, false);
    v.truncate(30);
    Ok(v)
}

/// Everything installed explicitly through pacman (repo + foreign) and every Flatpak app.
pub fn list_installed(caps: &Capabilities) -> Vec<Package> {
    let mut out = Vec::new();
    if caps.pacman {
        let foreign: HashSet<String> = capture("pacman", &["-Qmq"]).unwrap_or_default().lines().map(str::to_string).collect();
        if let Ok(t) = capture("pacman", &["-Qei"]) {
            out.extend(parse_pacman_qi(&t, &|n| foreign.contains(n)));
        }
    }
    if caps.flatpak {
        if let Ok(t) = capture("flatpak", &["list", "--app", "--columns=application,name,description,version,origin"]) {
            out.extend(parse_flatpak(&t, true));
        }
    }
    for mut p in crate::catalog::edots_products() {
        if edots_installed(&p.id) {
            p.installed = Some(p.version.clone());
            out.push(p);
        }
    }
    for mut p in crate::catalog::edots_apps() {
        if edots_installed(&p.id) {
            p.installed = Some(p.version.clone());
            out.push(p);
        }
    }
    out
}

/// Heuristics: the CLI has no stable machine-readable "installed" list, so look for each product's footprint.
pub fn edots_installed(id: &str) -> bool {
    let cfg = edots_theme::config_home();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    match id {
        "edots-desktop" => cfg.join("quickshell/bar/shell.qml").exists(),
        "nook-wallpapers" => std::fs::read_dir(home.join("Pictures/Wallpapers")).map(|mut d| d.next().is_some()).unwrap_or(false),
        "nook-toolbox" => which("upkg").is_some(),
        "edots-plugins" => cfg.join("edots/plugins").is_dir(),
        "edots-player" => home.join(".local/bin/edots-player").is_file() || which("edots-player").is_some(),
        _ => false,
    }
}

/// Available updates from every source, plus human-readable errors for sources that failed.
pub fn list_updates(caps: &Capabilities) -> (Vec<Package>, Vec<String>) {
    let mut out = Vec::new();
    let mut errs = Vec::new();
    if caps.pacman {
        let t = if caps.checkupdates { capture("checkupdates", &[]) } else { capture("pacman", &["-Qu"]) };
        match t {
            Ok(t) => out.extend(parse_updates(&t, Source::Repo)),
            Err(e) => errs.push(e),
        }
    }
    if let Some(h) = &caps.aur_helper {
        match capture(h, &["-Qua"]) {
            Ok(t) => out.extend(parse_updates(&t, Source::Aur)),
            Err(e) => errs.push(e),
        }
    }
    if caps.flatpak {
        match capture("flatpak", &["remote-ls", "--updates", "--app", "--columns=application,name,version,remotes"]) {
            Ok(t) => out.extend(parse_flatpak_updates(&t)),
            Err(e) => errs.push(e),
        }
    }
    (out, errs)
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

/// Builds the command line for one operation. Privileged pacman calls go through `pkexec`,
/// so the Edots polkit dialog asks for the password - no terminal needed.
pub fn command(op: Op, p: &Package, caps: &Capabilities) -> Result<Vec<String>, String> {
    let need_pkexec = || if caps.pkexec { Ok(()) } else { Err("pkexec (polkit) is required to change system packages".to_string()) };
    match (p.source, op) {
        (Source::Repo, Op::Install) => {
            need_pkexec()?;
            Ok(s(&["pkexec", "pacman", "-S", "--noconfirm", "--needed", &p.id]))
        }
        (Source::Repo, Op::Update) => {
            need_pkexec()?;
            Ok(s(&["pkexec", "pacman", "-S", "--noconfirm", &p.id]))
        }
        (Source::Repo | Source::Aur, Op::Remove) => {
            need_pkexec()?;
            Ok(s(&["pkexec", "pacman", "-Rns", "--noconfirm", &p.id]))
        }
        (Source::Aur, Op::Install | Op::Update) => {
            let h = caps.aur_helper.as_deref().ok_or("No AUR helper found (install paru or yay)")?;
            need_pkexec()?;
            let mut c = s(&[h, "-S", "--noconfirm", "--sudo", "pkexec"]);
            if h == "paru" {
                c.push("--skipreview".into());
            }
            if op == Op::Install {
                c.push("--needed".into());
            }
            c.push(p.id.clone());
            Ok(c)
        }
        (Source::Flatpak, Op::Install) => {
            let remote = if p.origin.is_empty() { "flathub" } else { p.origin.as_str() };
            Ok(s(&["flatpak", "install", "-y", "--noninteractive", remote, &p.id]))
        }
        (Source::Flatpak, Op::Update) => Ok(s(&["flatpak", "update", "-y", "--noninteractive", &p.id])),
        (Source::Flatpak, Op::Remove) => Ok(s(&["flatpak", "uninstall", "-y", "--noninteractive", &p.id])),
        (Source::Edots, op) => {
            if !caps.edots {
                return Err("The `edots` command was not found. Clone https://github.com/Edgit13/Dotfiles and run ./install.sh first".into());
            }
            let verb = match op {
                Op::Install => "install",
                Op::Remove => "remove",
                Op::Update => "update",
            };
            Ok(s(&["edots", "pkg", verb, &p.id]))
        }
        (Source::App, op) => {
            if matches!(op, Op::Install | Op::Update) {
                if !caps.git {
                    return Err("git is required to install Edots apps".into());
                }
                if !caps.cargo {
                    return Err("cargo is required to build Edots apps".into());
                }
            }
            let script = app_script(&p.id, op)?;
            Ok(s(&["bash", "-lc", script.as_str()]))
        }
    }
}

/// Standalone apps live in their own repositories. Keep the checkout under
/// `~/.local/share/edots/apps`, pull on update, and let the repo's install.sh
/// place the binary and desktop entry.
fn app_script(id: &str, op: Op) -> Result<String, String> {
    if id != "edots-player" {
        return Err(format!("unknown Edots app: {id}"));
    }
    let dir = "$HOME/.local/share/edots/apps/edots-player";
    let script = match op {
        Op::Install | Op::Update => format!(
            "set -euo pipefail\n\
             dir=\"{dir}\"\n\
             if [ -d \"$dir/.git\" ]; then git -C \"$dir\" pull --ff-only; \
             else mkdir -p \"$(dirname \"$dir\")\"; git clone --depth 1 https://github.com/Edgit13/edots-player.git \"$dir\"; fi\n\
             bash \"$dir/install.sh\""
        ),
        Op::Remove => format!(
            "set -euo pipefail\n\
             rm -f \"$HOME/.local/bin/edots-player\" \"$HOME/.local/share/applications/edots-player.desktop\"\n\
             rm -rf \"{dir}\""
        ),
    };
    Ok(script)
}

/// Update everything of one source.
pub fn bulk_command(source: Source, caps: &Capabilities) -> Result<Vec<String>, String> {
    match source {
        Source::Repo => {
            if !caps.pkexec {
                return Err("pkexec (polkit) is required to update the system".into());
            }
            Ok(s(&["pkexec", "pacman", "-Syu", "--noconfirm"]))
        }
        Source::Aur => {
            let h = caps.aur_helper.as_deref().ok_or("No AUR helper found")?;
            let mut c = s(&[h, "-Sua", "--noconfirm", "--sudo", "pkexec"]);
            if h == "paru" {
                c.push("--skipreview".into());
            }
            Ok(c)
        }
        Source::Flatpak => Ok(s(&["flatpak", "update", "-y", "--noninteractive"])),
        Source::Edots => Err("Edots products update one by one".into()),
        Source::App => Err("Edots apps update one by one".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_use_pkexec_and_noconfirm() {
        let caps = Capabilities::demo();
        let mut p = Package::new(Source::Repo, "firefox");
        let c = command(Op::Install, &p, &caps).unwrap();
        assert_eq!(c[0], "pkexec");
        assert!(c.contains(&"--noconfirm".to_string()));
        p.source = Source::Aur;
        let c = command(Op::Install, &p, &caps).unwrap();
        assert_eq!(c[0], "paru");
        assert!(c.contains(&"pkexec".to_string()) && c.last().unwrap() == "firefox");
    }

    #[test]
    fn missing_tools_are_reported() {
        let caps = Capabilities::default();
        let p = Package::new(Source::Aur, "x");
        assert!(command(Op::Install, &p, &caps).is_err());
        let e = Package::new(Source::Edots, "edots-desktop");
        assert!(command(Op::Install, &e, &caps).unwrap_err().contains("edots"));
        let a = Package::new(Source::App, "edots-player");
        assert!(command(Op::Install, &a, &caps).unwrap_err().contains("git"));
        assert!(command(Op::Remove, &a, &caps).is_ok());
    }

    #[test]
    fn edots_app_installs_from_its_repo() {
        let caps = Capabilities::demo();
        let p = Package::new(Source::App, "edots-player");
        let c = command(Op::Install, &p, &caps).unwrap();
        assert_eq!(c[0], "bash");
        assert_eq!(c[1], "-lc");
        assert!(c[2].contains("Edgit13/edots-player"));
        assert!(c[2].contains("install.sh"));
        assert!(command(Op::Install, &Package::new(Source::App, "nope"), &caps).is_err());
    }

    #[test]
    fn query_is_sanitised() {
        assert_eq!(clean_query("  fire(fox)*  "), "fire fox");
    }
}
