#!/usr/bin/env bash
# The app starts itself again, as after a restored backup or a new zoom: the new one takes the place of the old one.
# It runs with a home folder of its own and without a network, see tools/sample.sh.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
export WHATSLIGHT_DEV=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}
app=$WHATSLIGHT_DEV/app/whatslight
if [[ -z ${OWN_HOME:-} ]]; then
    result=$(time=40 WHATSLIGHT_SAMPLE_BIN=$root/tests/restart.sh "$root/tools/sample.sh" test 2>/dev/null) || true
    grep -E "^ok|^FAILED" <<<"$result" || true
    [[ $(grep -c "^ok" <<<"$result") == 3 ]] && echo "✓ restart" && exit
    echo "✗ restart"
    exit 1
fi

# Inside, where the made-up account is. Without "test" it is only to be filled in.
[[ ${1:-} == test ]] || exec "$app"
echo 'hand.wait(1500); Desktop.restart()' >"$HOME/restart.js"
"$app" --script "$HOME/restart.js" &
first=$!
wait "$first" || true
echo "ok      the first one ended"
second=
for _ in {1..80}; do
    second=$(pgrep -x whatslight || true)
    [[ -n $second && $second != "$first" ]] && break
    sleep 0.1
done
[[ -n $second ]] && echo "ok      another one runs" || echo "FAILED  another one runs"
sleep 2
"$app" --quit
for _ in {1..80}; do
    kill -0 "$second" 2>/dev/null || { echo "ok      and listens"; exit; }
    sleep 0.1
done
echo "FAILED  and listens"
kill "$second"
