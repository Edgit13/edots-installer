#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
install -Dm755 target/release/edots-installer "$HOME/.local/bin/edots-installer"
install -Dm644 edots-installer.desktop "$HOME/.local/share/applications/edots-installer.desktop"
install -Dm644 assets/edots-installer.svg "$HOME/.local/share/icons/hicolor/scalable/apps/edots-installer.svg"
echo "Installed. Run: edots-installer"
