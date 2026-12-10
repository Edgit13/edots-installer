<div align="center">

<img src="assets/edots-installer.svg" alt="Edots Installer" width="112">

# Edots Installer

**A standalone GUI package installer for the Edots desktop.**
Pacman repos, the AUR, Flatpak, the four Edots products and the standalone Edots apps in one quiet window.

[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/UI-egui%20%2F%20eframe-6B4EBA?style=flat-square)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/License-MIT-000000?style=flat-square)](LICENSE)
[![Edots](https://img.shields.io/badge/Part%20of-Edots-E01B24?style=flat-square)](https://github.com/Edgit13/Dotfiles)

</div>

<br>

<img src="assets/screenshot.png" alt="Edots Installer — Discover page in Linear" width="100%">

<br>

Edots Installer is a small native app for Arch-based desktops. It installs and
updates packages from **pacman**, the **AUR** and **Flatpak**, and it also knows
the **Edots products** from `edots pkg` (desktop, wallpapers, toolbox, plugins)
plus the standalone **Edots apps** such as Edots Player. No GTK, no Qt, no
browser: the whole UI is Rust + egui.

It follows the running shell: `~/.config/quickshell/theme.json` and
`colors.json` are watched live, so **Material 3**, **Nothing** and **Linear**
(light or dark, wallpaper palette) match the bar without a restart.

<br>

## ✨ Features

| | |
|---|---|
| 🔎 **One search** | Repos, AUR, Flatpak, Edots products and Edots apps share one field. Type a name, see the source, version and size, then install. |
| 📦 **Real package work** | Install, remove and update through the normal `pacman`, `paru`/`yay` and `flatpak` commands. Nothing is hidden behind a private format. |
| 🧵 **Background queue** | Searches, installs and updates run on worker threads. The window stays responsive; logs stream into the activity page. |
| 🔐 **Polkit, not a terminal** | Privileged pacman calls use `pkexec`, so the Edots polkit dialog asks for the password. No embedded terminal and no saved password. |
| 🎨 **Three designs** | Material 3 Expressive, Nothing and Linear, including light/dark and the wallpaper palette. `--design` switches them for a run. |
| 🧭 **Five pages** | Discover, Installed, Updates, Activity and Settings, with search, filters and a detail drawer. |
| ⚠️ **AUR is explicit** | AUR builds go through `paru`/`yay` with `--noconfirm`; the detail drawer links to the PKGBUILD and warns before you continue. Review it if you do not trust the package. |
| 🧪 **Demo mode** | `--demo` uses a simulated catalog and simulated installs, so the UI can be tried anywhere without touching the system. |

## Requirements

- An Arch-based distribution with `pacman`.
- Rust stable (the workspace uses the 2021 edition).
- Wayland or X11. The binary is built with the `glow` renderer and both
  `wayland` and `x11` eframe features.
- Optional, discovered at runtime: `flatpak`, `paru` or `yay`, `pkexec`, the
  `edots` CLI for the product catalog, and `git` + `cargo` for Edots apps.

## Build and run

```sh
git clone https://github.com/Edgit13/edots-installer
cd edots-installer

cargo run --release                 # real backends
cargo run --release -- --demo       # simulated catalog, safe anywhere
```

Useful flags:

| Flag | What it does |
|---|---|
| `--demo` | Simulated catalog and installs; also enabled by `EDOTS_INSTALLER_DEMO=1`. |
| `--design material\|nothing\|linear` | Use one design for this run instead of the current `theme.json`. |
| `--view discover\|installed\|updates\|activity\|settings` | Open a page directly. |
| `--query TEXT` | Pre-fill the search field. |
| `--size 1180x760` | Window size. |
| `--open` | Open the first Edots product detail on start. |
| `--install ID` | Queue a package by name (useful for screenshots and scripts). |
| `--shot PATH` | Render a frame to a file and exit (development helper). |

Shortcuts: <kbd>Ctrl</kbd>+<kbd>K</kbd> or <kbd>/</kbd> search,
<kbd>Esc</kbd> close, <kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>5</kbd> pages.

## Install

```sh
./install.sh
```

The script builds the release binary, then installs:

```text
~/.local/bin/edots-installer
~/.local/share/applications/edots-installer.desktop
~/.local/share/icons/hicolor/scalable/apps/edots-installer.svg
```

Make sure `~/.local/bin` is on your `PATH`, then launch **Edots Installer** from
the app launcher or run `edots-installer`.

## Architecture

```text
crates/
  edots-theme/      Design, Palette, Shape, Motion; reads theme.json + colors.json; ThemeWatcher (live)
  edots-pkg/        Package/Task model, parsers, backends, Runner (queue + streamed logs),
                    Service (async search/updates), curated Edots catalog and apps
  edots-installer/  egui app: ds (design system), widgets, icons, bg (animated art),
                    pages, overlay (drawer/toasts), frame, app (state + Act pattern)
```

- Pages are pure: they draw from `&App` and return `Act`s; `App::apply_acts`
  mutates state once per frame.
- All blocking work (pacman, flatpak, AUR RPC, installs) runs on background
  threads and reports through channels.
- Privileged pacman calls use `pkexec`; the Edots polkit agent shows the
  password dialog on the active monitor.
- Preferences (design, mode, language, ambient override) live in
  `~/.config/edots/installer.json`; defaults follow the desktop.

## Edots apps

Standalone apps are cloned into `~/.local/share/edots/apps/<id>`, built with
`cargo`, and installed by the repository's own `install.sh`. **Edots Player** is
the first entry. Removing an app deletes its checkout, binary and desktop entry,
but keeps the app's settings in `~/.config`.

## Tests

```sh
cargo test --workspace
```

The tests cover the package parsers, command building, ranking and theme
logic. They do not install anything.

## License

MIT © 2026 Nook. See [LICENSE](LICENSE).

Edots Installer is part of the [Edots](https://github.com/Edgit13/Dotfiles)
desktop. The shell, wallpapers and plugin SDK live there.
