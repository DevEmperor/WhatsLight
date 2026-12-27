#!/usr/bin/env bash
# Publishes the guide in docs/wiki as the wiki at GitHub, with the pictures of docs/pictures.
# The pages are only written here, next to the code they describe. What somebody changes in the wiki at GitHub is overwritten.
#
#   tools/publish-wiki.sh            checks all links and pictures, then publishes
#   tools/publish-wiki.sh --check    only checks
#
# GitHub makes the repository of a wiki with its first page. That one has to be saved by hand once, in the tab "Wiki".
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
python3 "$root/tools/check-wiki.py"
[ "${1:-}" = --check ] && exit

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git clone --quiet https://github.com/DevEmperor/WhatsLight.wiki.git "$work/wiki"
rsync -a --delete --exclude .git "$root/docs/wiki/" "$work/wiki/"
rsync -a --delete --include='*.webp' --exclude='*' "$root/docs/pictures/" "$work/wiki/pictures/"
cd "$work/wiki"
git add -A
if git diff --cached --quiet; then
    echo "The wiki is up to date"
    exit
fi
git -c user.name="$(git -C "$root" config user.name)" -c user.email="$(git -C "$root" config user.email)" commit --quiet -m "Guide of $(git -C "$root" describe --always --tags)"
git push --quiet
echo "Published: https://github.com/DevEmperor/WhatsLight/wiki"
