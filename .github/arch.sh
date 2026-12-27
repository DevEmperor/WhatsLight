#!/usr/bin/env bash
# Prepares an Arch Linux container for the builds at GitHub: installs what packaging/PKGBUILD names and the given packages.
# Usage: .github/arch.sh [package …]
set -euo pipefail
cd "$(dirname "$0")/.."
source packaging/PKGBUILD
pacman -Syu --noconfirm --needed --noprogressbar base-devel "${depends[@]}" "${makedepends[@]}" "$@" >/tmp/pacman.log 2>&1 ||
    { tail -40 /tmp/pacman.log; exit 1; }
# The files belong to the user outside of the container
git config --global --add safe.directory "$PWD"
pacman -Q qt6-base kwindowsystem rust cmake
