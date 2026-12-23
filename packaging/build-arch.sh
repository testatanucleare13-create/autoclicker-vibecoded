#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v makepkg >/dev/null || { echo "Install base-devel and makepkg first." >&2; exit 1; }
mkdir -p "$root/target"
cd "$root/packaging/arch"
PKGDEST="$root/target" makepkg --force --noconfirm
