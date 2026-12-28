#!/usr/bin/env bash
# Builds and runs the tests of the Rust parts. They see neither network nor keyring nor home folder, see
# tools/isolated.sh. The engine has many that wait for something, so its parts run at the same time.
# Usage: tools/unit.sh          core and engine
#        tools/unit.sh core     only the core
#        tools/unit.sh engine   only the engine
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6} CARGO_TERM_COLOR=never
packages=()
[[ ${1:-} == engine ]] || packages+=(-p whatslight-core)
[[ ${1:-} == core ]] || packages+=(-p whatslight-engine)
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-unit.XXXXXX")
trap 'rm -rf "$work"' EXIT

cd "$root"
if ! cargo test --no-run --lib --tests "${packages[@]}" --message-format short \
    --target-dir "${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/target" >"$work/build" 2>&1; then
    grep ": error" "$work/build" || tail -20 "$work/build"
    echo "The tests do not build"
    exit 1
fi

worker=backend::worker::
engine=(
    "archive::"
    "${worker}tests:: --skip archive::"
    "${worker}receipt_tests::"
    "$worker --skip ${worker}tests:: --skip ${worker}receipt_tests:: --skip ${worker}calls:: --skip ${worker}link"
    "${worker}calls::"
    "${worker}link"
    "backend:: --skip $worker"
    "--skip archive:: --skip backend::"
)
part() { # <folder> <program> <options …>
    local name=$BASHPID
    { (cd "$root/$1" && "$root/tools/isolated.sh" "${@:2}") || echo "FAILED: $1 ${*:3}"; } >"$work/$name.log" 2>&1
}
while read -r program; do
    case $program in
    */engine-*) for options in "${engine[@]}"; do part engine "$program" $options & done ;;
    *) part core "$program" & ;;
    esac
done < <(sed -n 's/^ *Executable .*(\(.*\))$/\1/p' "$work/build")
wait

cat "$work"/*.log | grep -E "^test .* FAILED$|^FAILED|panicked at" || true
cat "$work"/*.log | awk '/^test result/ { passed += $4; failed += $6; skipped += $8 }
    END { printf "%d passed, %d failed, %d skipped\n", passed, failed, skipped; exit !passed }'
! grep -q "^FAILED" "$work"/*.log
