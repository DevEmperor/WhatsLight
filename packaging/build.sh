#!/usr/bin/env bash
# Builds the Arch package from the project folder. It lands in packaging/, the one of the version before is removed.
# Install it with: sudo pacman -U packaging/homilia-<version>-1-x86_64.pkg.tar.zst
set -euo pipefail
cd "$(dirname "$0")"
cache=${HOMILIA_DEV:-$HOME/.cache/homilia-dev}
export PKGDEST="$PWD" BUILDDIR="$cache/package" HOMILIA_CARGO_DIR="$cache/target"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-10} CMAKE_BUILD_PARALLEL_LEVEL=${CMAKE_BUILD_PARALLEL_LEVEL:-10}
mkdir -p "$BUILDDIR"
nice makepkg --force --noconfirm "$@"
ls -t homilia-[0-9]*.pkg.tar.zst | tail -n +2 | xargs -r rm -f --
ls -sh homilia-[0-9]*.pkg.tar.zst
