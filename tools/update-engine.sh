#!/usr/bin/env bash
# Takes over a version of ZapFast. The branch vendor/zapfast holds its files below engine/, first unchanged, then
# with our name in place of ZapFast's, so git can merge a new version into our changed copy.
#
# Usage: tools/update-engine.sh <checkout of ZapFast>
#        git merge vendor/zapfast
set -euo pipefail
source=$(realpath "${1:?folder of a ZapFast checkout}")
project=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
list=$project/tools/engine-files.txt
branch=vendor/zapfast

revision=$(git -C "$source" rev-parse --short=12 HEAD)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$source/Cargo.toml" | head -1)
[[ -z $(git -C "$source" status --porcelain) ]] || { echo "The checkout has changes: $source" >&2; exit 1; }

work=$(mktemp -d)
cleanup() {
    git -C "$project" worktree remove --force "$work/tree" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT
if git -C "$project" show-ref --quiet "refs/heads/$branch"; then
    git -C "$project" worktree add -q "$work/tree" "$branch"
    git -C "$work/tree" rm -rq --ignore-unmatch engine
else
    git -C "$project" worktree add -q --orphan -b "$branch" "$work/tree"
fi

while read -r path; do
    [[ -n $path ]] || continue
    mkdir -p "$work/tree/engine/$(dirname "$path")"
    cp -r "$source/$path" "$work/tree/engine/$path"
done <"$list"
git -C "$work/tree" add -A
git -C "$work/tree" diff --cached --quiet || git -C "$work/tree" commit -q -m "ZapFast $version ($revision)"

# The name is part of folders, keyring entries, ids and texts. Changing it here keeps it out of every merge.
# The licence and the package description keep the original name.
cd "$work/tree/engine"
grep -rliZ zapfast src assets tests | xargs -0r sed -i 's/ZapFast/WhatsLight/g; s/zapfast/whatslight/g; s/ZAPFAST/WHATSLIGHT/g'
find src assets tests -name '*zapfast*' -print0 | while IFS= read -r -d '' path; do
    mv "$path" "$(dirname "$path")/$(basename "$path" | sed 's/zapfast/whatslight/g')"
done
git add -A
git commit -q -m "Rename ZapFast $version to WhatsLight"
cd "$project"
git log -2 --stat --format='%h %s' "$branch" | grep -E '^[0-9a-f]{7,} |changed'
