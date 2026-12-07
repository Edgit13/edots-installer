//! Pure text parsers for the tools we shell out to. Unit-tested without any tool installed.

use crate::model::{Package, Source};
use serde_json::Value;

/// Removes ANSI escape sequences (colour codes, cursor moves).
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            if it.peek() == Some(&'[') {
                it.next();
                for n in it.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if !c.is_control() || c == '\t' {
            out.push(c);
        }
    }
    out
}

/// `pacman -Ss` output:
/// ```text
/// extra/firefox 133.0-1 [installed]
///     Standalone web browser from mozilla.org
/// ```
pub fn parse_pacman_ss(text: &str) -> Vec<Package> {
    let mut out: Vec<Package> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(p) = out.last_mut() {
                if !p.description.is_empty() {
                    p.description.push(' ');
                }
                p.description.push_str(line.trim());
            }
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(head) = parts.next() else { continue };
        let Some((repo, name)) = head.split_once('/') else { continue };
        let version = parts.next().unwrap_or("").to_string();
        let mut p = Package::new(Source::Repo, name);
        p.origin = repo.to_string();
        p.version = version.clone();
        if let Some(i) = line.find("[installed") {
            let tail = &line[i..];
            p.installed = Some(match tail.strip_prefix("[installed:") {
                Some(rest) => rest.trim_end_matches(']').trim().to_string(),
                None => version,
            });
        }
        out.push(p);
    }
    out
}

/// `pacman -Qi` / `-Qei` blocks (run with `LC_ALL=C`).
pub fn parse_pacman_qi(text: &str, foreign: &dyn Fn(&str) -> bool) -> Vec<Package> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let (mut name, mut ver, mut desc, mut size, mut url) = (String::new(), String::new(), String::new(), None, None);
        for line in block.lines() {
            let Some((k, v)) = line.split_once(':') else { continue };
            let v = v.trim();
            match k.trim() {
                "Name" => name = v.to_string(),
                "Version" => ver = v.to_string(),
                "Description" => desc = v.to_string(),
                "Installed Size" => size = Some(v.to_string()),
                "URL" if v != "None" => url = Some(v.to_string()),
                _ => {}
            }
        }
        if name.is_empty() {
            continue;
        }
        let mut p = Package::new(if foreign(&name) { Source::Aur } else { Source::Repo }, name);
        p.installed = Some(ver.clone());
        p.version = ver;
        p.description = desc;
        p.size = size;
        p.url = url;
        out.push(p);
    }
    out
}

/// `pacman -Qu` / `checkupdates` / `yay -Qua`: `name old -> new`.
pub fn parse_updates(text: &str, source: Source) -> Vec<Package> {
    text.lines()
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.len() < 4 || t[2] != "->" {
                return None;
            }
            let mut p = Package::new(source, t[0]);
            p.version = t[3].to_string();
            p.installed = Some(t[1].to_string());
            p.update_to = Some(t[3].to_string());
            Some(p)
        })
        .collect()
}

/// AUR RPC v5 `search` / `info` response.
pub fn parse_aur_rpc(json: &str) -> Vec<Package> {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return Vec::new() };
    let Some(arr) = v.get("results").and_then(Value::as_array) else { return Vec::new() };
    let mut items: Vec<(f64, Package)> = arr
        .iter()
        .filter_map(|r| {
            let name = r.get("Name")?.as_str()?;
            let mut p = Package::new(Source::Aur, name);
            p.version = r.get("Version").and_then(Value::as_str).unwrap_or("").to_string();
            p.description = r.get("Description").and_then(Value::as_str).unwrap_or("").to_string();
            p.origin = "aur".into();
            p.url = r.get("URL").and_then(Value::as_str).map(str::to_string);
            p.votes = r.get("NumVotes").and_then(Value::as_u64).map(|x| x as u32);
            Some((r.get("Popularity").and_then(Value::as_f64).unwrap_or(0.0), p))
        })
        .collect();
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    items.into_iter().map(|(_, p)| p).collect()
}

/// `flatpak search/list --columns=application,name,description,version,origin` (tab separated).
pub fn parse_flatpak(text: &str, installed: bool) -> Vec<Package> {
    text.lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').map(str::trim).collect();
            if c.len() < 2 || c[0].is_empty() || c[0].eq_ignore_ascii_case("Application ID") || !c[0].contains('.') {
                return None;
            }
            let mut p = Package::new(Source::Flatpak, c[0]);
            p.name = c[1].to_string();
            p.description = c.get(2).copied().unwrap_or("").to_string();
            p.version = c.get(3).copied().unwrap_or("").to_string();
            p.origin = c.get(4).copied().unwrap_or("flathub").to_string();
            if p.origin.is_empty() {
                p.origin = "flathub".into();
            }
            if installed {
                p.installed = Some(p.version.clone());
            }
            Some(p)
        })
        .collect()
}

/// `flatpak remote-ls --updates --columns=application,name,version`.
pub fn parse_flatpak_updates(text: &str) -> Vec<Package> {
    parse_flatpak(text, false)
        .into_iter()
        .map(|mut p| {
            // The version column here is the *new* version; the old one is filled in by the caller.
            p.update_to = Some(p.version.clone());
            p.description.clear();
            p
        })
        .collect()
}

/// Extracts progress (0..1) from a log line, if it carries any.
/// Understands pacman's `( 3/12) installing foo` and `45%` style output.
pub fn parse_progress(line: &str) -> Option<f32> {
    let t = line.trim_start();
    if let Some(rest) = t.strip_prefix('(') {
        if let Some(end) = rest.find(')') {
            if let Some((a, b)) = rest[..end].split_once('/') {
                if let (Ok(a), Ok(b)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
                    if b > 0.0 && a <= b {
                        return Some((a / b).clamp(0.0, 1.0));
                    }
                }
            }
        }
    }
    let i = line.rfind('%')?;
    let digits: String = line[..i].chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    let n: f32 = digits.parse().ok()?;
    (n <= 100.0).then_some(n / 100.0)
}

/// Percent-encodes a query for use inside a URL path/query.
pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacman_search() {
        let t = "extra/firefox 133.0-1 [installed]\n    Standalone web browser from mozilla.org\ncore/linux 6.12.1.arch1-1 (base) [installed: 6.11.0.arch1-1]\n    The Linux kernel\n    and modules\nextra/foo 1-1\n    Bar\n";
        let v = parse_pacman_ss(t);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].id, "firefox");
        assert_eq!(v[0].origin, "extra");
        assert_eq!(v[0].installed.as_deref(), Some("133.0-1"));
        assert_eq!(v[1].installed.as_deref(), Some("6.11.0.arch1-1"));
        assert_eq!(v[1].description, "The Linux kernel and modules");
        assert!(v[2].installed.is_none());
    }

    #[test]
    fn pacman_info_blocks() {
        let t = "Name            : fish\nVersion         : 4.0-1\nDescription     : Smart shell\nURL             : https://fishshell.com\nInstalled Size  : 7.00 MiB\n\nName            : yay\nVersion         : 12.4-1\nDescription     : AUR helper\nURL             : None\n";
        let v = parse_pacman_qi(t, &|n| n == "yay");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].source, Source::Repo);
        assert_eq!(v[0].size.as_deref(), Some("7.00 MiB"));
        assert_eq!(v[1].source, Source::Aur);
        assert!(v[1].url.is_none());
    }

    #[test]
    fn updates_lines() {
        let v = parse_updates("firefox 132.0-1 -> 133.0-1\ngarbage\nlinux 6.11-1 -> 6.12-1\n", Source::Repo);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].update_to.as_deref(), Some("133.0-1"));
        assert_eq!(v[0].installed.as_deref(), Some("132.0-1"));
    }

    #[test]
    fn aur_rpc_sorted_by_popularity() {
        let j = r#"{"resultcount":2,"results":[{"Name":"a","Version":"1","Description":"x","NumVotes":3,"Popularity":0.5},{"Name":"b","Version":"2","Description":null,"NumVotes":9,"Popularity":4.0,"URL":"https://b"}],"type":"search"}"#;
        let v = parse_aur_rpc(j);
        assert_eq!(v[0].id, "b");
        assert_eq!(v[0].votes, Some(9));
        assert_eq!(v[1].id, "a");
        assert!(parse_aur_rpc("not json").is_empty());
    }

    #[test]
    fn flatpak_rows() {
        let t = "org.mozilla.firefox\tFirefox\tWeb browser\t133.0\tflathub\nbad line\nApplication ID\tName\n";
        let v = parse_flatpak(t, true);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "Firefox");
        assert_eq!(v[0].origin, "flathub");
        assert!(v[0].is_installed());
    }

    #[test]
    fn progress_forms() {
        assert_eq!(parse_progress("( 3/12) installing foo"), Some(0.25));
        assert_eq!(parse_progress("Installing… ████ 45%"), Some(0.45));
        assert_eq!(parse_progress("resolving dependencies..."), None);
        assert_eq!(parse_progress("downloaded 250%"), None);
    }

    #[test]
    fn ansi_and_url() {
        assert_eq!(strip_ansi("\u{1b}[1;32mok\u{1b}[0m"), "ok");
        assert_eq!(url_encode("a b&c"), "a%20b%26c");
    }
}
