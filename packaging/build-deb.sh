#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$root/Cargo.toml" | head -n1)"
arch="$(dpkg --print-architecture)"
stage="$root/target/deb-stage"
package="$root/target/autoclicker_${version}_${arch}.deb"

cargo build --manifest-path "$root/Cargo.toml" --release
rm -rf "$stage"
install -D -m 0755 "$root/target/release/autoclicker" "$stage/usr/bin/autoclicker"
install -D -m 0644 "$root/packaging/autoclicker.desktop" "$stage/usr/share/applications/autoclicker.desktop"
install -D -m 0644 "$root/packaging/autoclicker.desktop" "$stage/usr/share/applications/it.autoclicker.desktop"
install -D -m 0644 "$root/packaging/autoclicker.svg" "$stage/usr/share/icons/hicolor/scalable/apps/autoclicker.svg"
install -d "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: autoclicker
Version: $version
Section: utils
Priority: optional
Architecture: $arch
Depends: libgtk-4-1, libx11-6, libxtst6, libei1, liboeffis1
Maintainer: AutoClicker contributors
Description: Lightweight graphical autoclicker for Linux
 Supports X11 and Wayland RemoteDesktop portals.
CONTROL
dpkg-deb --root-owner-group --build "$stage" "$package"
printf 'Created %s\n' "$package"
cd "$root/target"
sudo dpkg -i "./$(basename "$package")"
