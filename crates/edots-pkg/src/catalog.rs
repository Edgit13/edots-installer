//! Curated, offline catalog: the Edots products and a hand-picked set of popular apps.

use crate::model::{Package, Source};

pub const CATEGORIES: [&str; 6] = ["Browsers", "Develop", "Media", "Chat", "Games", "Tools"];

/// The four Edots products (`edots pkg install <id>`), see https://ekhub.pp.ua/.
pub fn edots_products() -> Vec<Package> {
    let items: [(&str, &str, &str, &str); 4] = [
        (
            "edots-desktop",
            "Edots Desktop",
            "A whole Wayland desktop in one Quickshell process: bar, launcher, lock screen, notifications and dashboard. Three design languages and a palette distilled from your wallpaper.",
            "MIT",
        ),
        (
            "nook-wallpapers",
            "Nook Wallpapers",
            "A curated wallpaper library. The picker files every image by dominant colour, and any of them can seed the palette engine.",
            "CC BY 4.0",
        ),
        (
            "nook-toolbox",
            "Nook Toolbox",
            "Small command-line tools: `upkg` wraps pacman, AUR and Flatpak behind one command; `utimer` is a countdown that can run a command at zero.",
            "MIT",
        ),
        (
            "edots-plugins",
            "Edots Plugins",
            "A plugin is a folder and a manifest. Add a surface, a bar module or both - no recompilation and no fork of the shell.",
            "MIT",
        ),
    ];
    items
        .into_iter()
        .map(|(id, name, desc, lic)| {
            let mut p = Package::new(Source::Edots, id);
            p.name = name.into();
            p.description = desc.into();
            p.version = "1.0.0".into();
            p.origin = lic.into();
            p.url = Some(format!("https://ekhub.pp.ua/products/{id}.html"));
            p.category = Some("Edots");
            p
        })
        .collect()
}

/// Standalone Edots apps. They live in their own repositories, so the installer
/// clones and builds them instead of calling `edots pkg`.
pub fn edots_apps() -> Vec<Package> {
    let items: [(&str, &str, &str, &str, &str); 1] = [(
        "edots-player",
        "Edots Player",
        "A fast, light music player: library search, cover art and MPRIS, with the shell palette live. Rust + egui, no GTK or Qt.",
        "MIT",
        "0.1.0",
    )];
    items
        .into_iter()
        .map(|(id, name, desc, lic, ver)| {
            let mut p = Package::new(Source::App, id);
            p.name = name.into();
            p.description = desc.into();
            p.version = ver.into();
            p.origin = lic.into();
            p.url = Some(format!("https://ekhub.pp.ua/products/{id}.html"));
            p.category = Some("Edots");
            p
        })
        .collect()
}

/// (category, source, id, display name, description)
const CURATED: &[(&str, Source, &str, &str, &str)] = &[
    ("Browsers", Source::Repo, "firefox", "Firefox", "Fast, private and open-source web browser from Mozilla."),
    ("Browsers", Source::Repo, "chromium", "Chromium", "The open-source base of Chrome, with the latest web platform."),
    ("Browsers", Source::Repo, "vivaldi", "Vivaldi", "A highly customisable browser with tab stacks and built-in tools."),
    ("Browsers", Source::Aur, "zen-browser-bin", "Zen Browser", "A calm, Firefox-based browser focused on focus and tidy tabs."),
    ("Browsers", Source::Aur, "brave-bin", "Brave", "Chromium browser with built-in ad and tracker blocking."),
    ("Develop", Source::Repo, "neovim", "Neovim", "Hyperextensible Vim-based text editor."),
    ("Develop", Source::Repo, "git", "Git", "The distributed version control system."),
    ("Develop", Source::Repo, "rustup", "Rustup", "Rust toolchain installer: stable, beta and nightly."),
    ("Develop", Source::Repo, "docker", "Docker", "Containers: build, ship and run applications anywhere."),
    ("Develop", Source::Aur, "visual-studio-code-bin", "VS Code", "Microsoft's editor with extensions, debugging and a built-in terminal."),
    ("Develop", Source::Repo, "lazygit", "Lazygit", "A simple terminal UI for git commands."),
    ("Media", Source::Repo, "mpv", "mpv", "Minimal, scriptable video player that plays almost anything."),
    ("Media", Source::Repo, "vlc", "VLC", "The classic cross-platform media player."),
    ("Media", Source::Repo, "obs-studio", "OBS Studio", "Record and live-stream with scenes, sources and filters."),
    ("Media", Source::Repo, "gimp", "GIMP", "Powerful raster image editor."),
    ("Media", Source::Repo, "krita", "Krita", "Digital painting made for illustrators and concept artists."),
    ("Media", Source::Repo, "blender", "Blender", "3D modelling, animation, rendering and video editing."),
    ("Media", Source::Aur, "spotify", "Spotify", "Stream music from the official Spotify client."),
    ("Chat", Source::Repo, "telegram-desktop", "Telegram", "Fast, secure messaging from the official desktop client."),
    ("Chat", Source::Repo, "discord", "Discord", "Voice, video and text chat for communities."),
    ("Chat", Source::Repo, "signal-desktop", "Signal", "Private messaging with end-to-end encryption."),
    ("Chat", Source::Repo, "thunderbird", "Thunderbird", "Mail, calendar and feeds in one open-source client."),
    ("Games", Source::Repo, "steam", "Steam", "Valve's game store and launcher (needs the multilib repo)."),
    ("Games", Source::Repo, "lutris", "Lutris", "One launcher for native, Wine and emulated games."),
    ("Games", Source::Repo, "prismlauncher", "Prism Launcher", "Manage many Minecraft instances and mods."),
    ("Games", Source::Aur, "heroic-games-launcher-bin", "Heroic", "Open-source launcher for Epic, GOG and Amazon games."),
    ("Tools", Source::Repo, "btop", "btop", "Beautiful resource monitor for CPU, memory, disks and network."),
    ("Tools", Source::Repo, "fastfetch", "Fastfetch", "Quick system information with a pretty logo."),
    ("Tools", Source::Repo, "yazi", "Yazi", "Blazing-fast terminal file manager with previews."),
    ("Tools", Source::Repo, "bitwarden", "Bitwarden", "Open-source password manager."),
    ("Tools", Source::Repo, "qbittorrent", "qBittorrent", "A lightweight BitTorrent client."),
    ("Tools", Source::Repo, "libreoffice-fresh", "LibreOffice", "Full office suite: documents, sheets and slides."),
    ("Tools", Source::Aur, "obsidian", "Obsidian", "Private notes in plain Markdown, linked like a second brain."),
    ("Tools", Source::Flatpak, "com.github.tchx84.Flatseal", "Flatseal", "Review and tweak Flatpak app permissions."),
    ("Tools", Source::Flatpak, "org.localsend.localsend_app", "LocalSend", "Share files with nearby devices over your network."),
];

pub fn curated() -> Vec<Package> {
    CURATED
        .iter()
        .map(|(cat, src, id, name, desc)| {
            let mut p = Package::new(*src, *id);
            p.name = (*name).into();
            p.description = (*desc).into();
            p.category = Some(cat);
            p.origin = match src {
                Source::Flatpak => "flathub".into(),
                Source::Aur => "aur".into(),
                _ => String::new(),
            };
            p
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curated_entry_has_known_category() {
        for p in curated() {
            assert!(CATEGORIES.contains(&p.category.unwrap()), "{}", p.id);
            assert!(!p.description.is_empty());
        }
    }

    #[test]
    fn four_products() {
        assert_eq!(edots_products().len(), 4);
    }

    #[test]
    fn player_is_an_app() {
        let apps = edots_apps();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].id, "edots-player");
        assert_eq!(apps[0].source, Source::App);
        assert_eq!(apps[0].version, "0.1.0");
    }
}
