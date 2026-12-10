//! `edots-pkg` — package backends, task runner and curated catalog for the Edots installer.

pub mod backend;
pub mod catalog;
pub mod model;
pub mod parse;
pub mod runner;
pub mod service;

pub use backend::Capabilities;
pub use model::*;
pub use runner::{Notify, Runner};
pub use service::{Service, ServiceEvent};

/// Relevance of a package for a search query (higher = better, 0 = no match at all).
pub fn rank(query: &str, p: &Package) -> u32 {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return 1;
    }
    let (name, id, desc) = (p.name.to_lowercase(), p.id.to_lowercase(), p.description.to_lowercase());
    let mut score = 0;
    if name == q || id == q {
        score += 1000;
    } else if name.starts_with(&q) || id.starts_with(&q) {
        score += 600;
    } else if name.contains(&q) || id.contains(&q) {
        score += 300;
    }
    if desc.contains(&q) {
        score += 40;
    }
    score += p.votes.map(|v| (v / 50).min(60)).unwrap_or(0);
    if score > 0 {
        score += match p.source {
            Source::Edots => 80,
            Source::App => 70,
            Source::Repo => 30,
            Source::Flatpak => 15,
            Source::Aur => 0,
        };
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_beats_prefix_beats_substring() {
        let mk = |id: &str| Package::new(Source::Repo, id);
        let (a, b, c) = (rank("fire", &mk("fire")), rank("fire", &mk("firefox")), rank("fire", &mk("campfire")));
        assert!(a > b && b > c && c > 0);
        assert_eq!(rank("zzz", &mk("firefox")), 0);
    }

    #[test]
    fn edots_products_rank_first_on_tie() {
        let mut a = Package::new(Source::Edots, "edots-desktop");
        a.name = "Edots".into();
        let b = Package::new(Source::Aur, "edots");
        assert!(rank("edots", &a) > rank("edots", &b));
    }
}
