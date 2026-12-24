#!/usr/bin/env bash
# Runs the real app, not the demo, with a made-up linked account on an invisible screen. It has a home folder and a
# password store of its own and no network, so neither WhatsApp nor the data of the user is touched.
# Usage: tools/sample.sh <options of homilia, for example --script test.js>
#   HOMILIA_SAMPLE_HOME  folder for the home, a new one is filled, a known one is used again
#   HOMILIA_SAMPLE_BIN   program to run instead of the development build
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cache=${HOMILIA_DEV:-$HOME/.cache/homilia-dev}
program=${HOMILIA_SAMPLE_BIN:-$cache/app/homilia}
home=${HOMILIA_SAMPLE_HOME:-$(mktemp -d "${TMPDIR:-/tmp}/homilia-sample.XXXXXX")}
[[ -n ${HOMILIA_SAMPLE_HOME:-} ]] || trap 'rm -rf "$home"' EXIT
state=$home/.local/state/homilia
mkdir -p "$home"

run() { # <seconds> <options …>
    local time=$1
    shift
    timeout "$time" bwrap --dev-bind / / --tmpfs /home --ro-bind "$cache" "$cache" --bind "$home" /home/tester \
        --tmpfs /run --proc /proc --unshare-pid --unshare-net --die-with-parent --setenv HOME /home/tester \
        --unsetenv XDG_CONFIG_HOME --unsetenv XDG_DATA_HOME --unsetenv XDG_STATE_HOME --unsetenv XDG_CACHE_HOME \
        "$root/tools/headless.sh" "${size:-1400x900}" bash -c '
            python3 "$0/tools/test-keyring.py" /home/tester/keys.json & keys=$!
            sleep 0.6
            status=0
            "$@" || status=$?
            kill $keys
            exit $status' "$root" "$program" "$@"
}

if [[ ! -e $state/session.db ]]; then
    # The first start creates the key, then the account is filled in
    run 6 >/dev/null 2>&1 || true
    rm -f "$state"/archive.db*
    test=$(cargo test --locked --manifest-path "$root/Cargo.toml" -p homilia-engine --lib --no-run \
        --target-dir "$cache/target" 2>&1 | sed -n 's/.*Executable.*(\(.*\))/\1/p')
    HOMILIA_SAMPLE=$state HOMILIA_SAMPLE_KEY=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))[0][3])' \
        "$home/keys.json") "$test" --ignored --exact backend::worker::sample::fill >"$home/fill.log" 2>&1 ||
        { tail -20 "$home/fill.log"; exit 1; }
fi
run "${time:-60}" "$@"
