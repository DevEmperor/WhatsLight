#!/usr/bin/env bash
# Builds a package for Arch Linux from the project folder, for people who prefer that to the AppImage. It lands in packaging/, the one of the version before is removed.
# Install it with: sudo pacman -U packaging/whatslight-<version>-1-x86_64.pkg.tar.zst
set -euo pipefail
cd "$(dirname "$0")"
[[ -n ${GENTLE:-} ]] || exec ../tools/gently.sh "$PWD/$(basename "$0")" "$@"
cache=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}
export PKGDEST="$PWD" BUILDDIR="$cache/package" WHATSLIGHT_CARGO_DIR="$cache/target"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} CMAKE_BUILD_PARALLEL_LEVEL=${CMAKE_BUILD_PARALLEL_LEVEL:-6}
mkdir -p "$BUILDDIR"
makepkg --force --noconfirm "$@"
ls -t whatslight-[0-9]*.pkg.tar.zst | tail -n +2 | xargs -r rm -f --
ls -sh whatslight-[0-9]*.pkg.tar.zst
