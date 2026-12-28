#!/usr/bin/env bash
# Starts the development build with made-up chats on an invisible screen and talks to it as a second start would:
# pages, files to send, the lock and quitting.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-command.XXXXXX")
trap 'rm -rf "$work"' EXIT
echo "Shopping: bread, apples" >"$work/list.txt"
{
    echo 'const shots = ""'
    cat "$root/tests/click/prelude.js"
    cat <<'EOF'
// Every step waits for what the commands below ask for
hand.check("the first one runs", true)
holds("--open status", () => Ui.page === "status")
Ui.go("chats")
holds("--open new-chat", () => Ui.top && Ui.top.page === "newChat")
Ui.pop()
holds("--send asks to whom", () => Ui.covers > 0 && hand.sees("Send to"))
hand.wait(300)
click("Emma Clarke", 300)
holds("and shows the file", () => find(window.contentItem, "documents") && hand.sees("list.txt"))
Core.send({ do: "set_app_lock", code: "secret1" })
holds("--lock", () => Ui.more.locked)
holds("a page waits for the code", () => window.pending !== null)
hand.type("secret1")
hand.press("Return")
holds("and opens after it", () => Ui.page === "calls")
holds("--toggle hides", () => !window.visible)
holds("--toggle shows", () => window.visible && window.active)
const call = () => Core.state.call
Core.send({ do: "ring" })
holds("somebody calls", () => !!call() && call().incoming)
holds("--call accept", () => !!call() && call().active)
holds("--call mute", () => !!call() && call().muted)
holds("--call end", () => !call() || !call().live)
EOF
} >"$work/script.js"

# One after the other, each as soon as the one before was dealt with
cat >"$work/run.sh" <<'EOF'
app=$1 work=$2
export XDG_CONFIG_HOME=$work
"$app" --demo --outside --size 1200x800 --theme light --script "$work/script.js" >"$work/log" 2>&1 &
first=$!
reached() { for _ in {1..150}; do grep -qF "ok      $1" "$work/log" && return; sleep 0.1; done; echo "never reached: $1"; exit 1; }
second() { "$app" --demo --outside "$@"; }
reached "the first one runs"
second --open status
reached "--open status"
second --open new-chat
reached "--open new-chat"
sleep 0.5
cd "$work" && second --send list.txt
reached "and shows the file"
sleep 1
second --lock
reached "--lock"
second --open calls
reached "and opens after it"
sleep 0.5
second --toggle
reached "--toggle hides"
sleep 0.5
second --toggle
reached "--toggle shows"
reached "somebody calls"
second --call accept
reached "--call accept"
second --call mute
reached "--call mute"
second --call end
reached "--call end"
wait "$first"

"$app" --demo --outside --size 1200x800 >>"$work/outer-quit" 2>&1 &
first=$!
sleep 2
second --quit
for _ in {1..80}; do kill -0 "$first" 2>/dev/null || { echo "ok      --quit" >>"$work/log"; exit; }; sleep 0.1; done
echo "FAILED  --quit" >>"$work/log"
kill "$first"
EOF
status=0
mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
[[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
timeout 90 "$root/tools/headless.sh" 1200x800 bash "$work/run.sh" "$app" "$work" >"$work/outer" 2>&1 || status=$?
grep -E "^ok|FAILED|^script|qml:|qrc:" "$work/log" || true
if [[ $status -ne 0 ]] || grep -q FAILED "$work/log" || ! grep -q -e "--call end" "$work/log"; then
    echo "✗ command line"
    grep -v "dbus-daemon\|portal\|^$\|Gtk-WARNING" "$work/outer" | tail -20
    exit 1
fi
echo "✓ command line"
