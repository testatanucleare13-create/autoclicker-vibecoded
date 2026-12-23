#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$root/Cargo.toml" | head -n1)"
appdir="$root/target/AppDir"
output="$root/target/autoclicker-$version-x86_64.AppImage"

command -v linuxdeploy >/dev/null || { echo "Install linuxdeploy with its AppImage plugin first." >&2; exit 1; }
cargo build --manifest-path "$root/Cargo.toml" --release
rm -rf "$appdir"
install -D -m 0755 "$root/target/release/autoclicker" "$appdir/usr/bin/autoclicker"
install -D -m 0644 "$root/packaging/autoclicker.desktop" "$appdir/autoclicker.desktop"
install -D -m 0644 "$root/packaging/autoclicker.desktop" "$appdir/usr/share/applications/autoclicker.desktop"
install -D -m 0644 "$root/packaging/autoclicker.desktop" "$appdir/usr/share/applications/it.autoclicker.desktop"
install -D -m 0644 "$root/packaging/autoclicker.svg" "$appdir/usr/share/icons/hicolor/scalable/apps/autoclicker.svg"
export LINUXDEPLOY_OUTPUT_APP_NAME="AutoClicker"
export LINUXDEPLOY_OUTPUT_VERSION="$version"
export LDAI_OUTPUT="$output"
linuxdeploy --appdir "$appdir" --executable "$appdir/usr/bin/autoclicker" \
  --desktop-file "$appdir/autoclicker.desktop" --output appimage
test -f "$output"
printf 'Created %s\n' "$output"
