#!/usr/bin/env bash
# Builds WhatsLight and runs its tests. Several of them run beside each other, but never more than two windows.
# Usage: tools/test.sh groups polls window   the Rust parts, and of tests/click and tests those a change touches, light
#                                            and dark. docs/ARCHITECTURE.md lists them all
#        tools/test.sh                       everything, a quarter of an hour, before a version with large changes
# GitHub runs everything after every push in any case, see .github/workflows/build.yml.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app

clicks=() scripts=()
for name in "$@"; do
    found=
    [[ ! -e $root/tests/click/$name.js ]] || { clicks+=("$name"); found=1; }
    [[ ! -e $root/tests/$name.sh ]] || { scripts+=("$name"); found=1; }
    [[ -n $found ]] || { echo "There is no test $name" >&2; exit 1; }
done
if [[ $# -eq 0 ]]; then
    for test in "$root"/tests/*.sh; do scripts+=("$(basename "$test" .sh)"); done
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-test.XXXXXX")
trap 'rm -rf "$work"' EXIT
check() { # <what> <command …>
    local start=$SECONDS
    if "${@:2}" >"$work/$1" 2>&1; then
        echo "✓ $1, $((SECONDS - start)) s"
    else
        touch "$work/failed"
        echo "✗ $1"$'\n'"$(grep -v "^✓\|^ok" "$work/$1")"
    fi
}
# One after the other, those of a second row at the same time
row() { for test in "$@"; do check "$test.sh" "$root/tests/$test.sh"; done; }

"$root/tools/build.sh"
check "Rust parts" "$root/tools/unit.sh" & rust=$!
check "Parts for the desktop" "$root/tools/headless.sh" "$app/whatslight-desktop-test" -silent
if [[ $# -eq 0 || ${#clicks[@]} -gt 0 ]]; then
    check "Window, light" env JOBS=1 "$root/tools/click.sh" "${clicks[@]}" & light=$!
    check "Window, dark and small" env JOBS=1 THEME=dark SIZE=840x600 "$root/tools/click.sh" "${clicks[@]}" & dark=$!
    wait $light $dark
fi
half=$(((${#scripts[@]} + 1) / 2))
row "${scripts[@]:0:half}" & one=$!
row "${scripts[@]:half}" & two=$!
wait $one $two $rust
[[ ! -e $work/failed ]] || exit 1
echo "Everything passes"
