#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v makepkg >/dev/null || { echo "Install base-devel and makepkg first." >&2; exit 1; }
mkdir -p "$root/target"
cd "$root/packaging/arch"
PKGDEST="$root/target" makepkg --force --noconfirm
package="$(find "$root/target" -maxdepth 1 -type f -name 'autoclicker-*.pkg.tar.*' -print | sort -V | tail -n1)"
if [[ -z "$package" ]]; then
    echo "No Arch package was created in target/." >&2
    exit 1
fi
cd "$root/target"
sudo pacman -U --noconfirm "./$(basename "$package")"
