#!/usr/bin/env bash
# Builds WhatsLight and runs everything that has to pass before a release, about half an hour while somebody works on
# this computer. For a single change, run what it touches: docs/ARCHITECTURE.md lists the tests.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app
failed=()
check() { # <what> <command …>
    echo "— $1"
    "${@:2}" || failed+=("$1")
}

"$root/tools/build.sh"
check "Rust parts" "$root/tools/unit.sh"
check "Parts for the desktop" "$root/tools/headless.sh" "$app/whatslight-desktop-test" -silent
check "Window, light" "$root/tools/click.sh"
check "Window, dark and small" env THEME=dark SIZE=800x600 "$root/tools/click.sh"
for test in "$root"/tests/*.sh; do
    check "$(basename "$test")" "$test"
done
if ((${#failed[@]})); then
    printf 'Failed: %s\n' "${failed[@]}"
    exit 1
fi
echo "Everything passes"
