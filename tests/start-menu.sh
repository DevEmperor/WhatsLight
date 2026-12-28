#!/usr/bin/env bash
# The search of KDE finds chats by their names and opens them. Asks the running development build with made-up chats the
# way KDE does, and then lets the search of KDE itself ask it, all on an invisible screen and with a home of its own.
# Usage: tests/start-menu.sh [picture]
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
app=$(realpath "${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight")

if [[ ${1:-} != inside ]]; then
    work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-menu.XXXXXX")
    trap 'rm -rf "$work"' EXIT
    mkdir -p "$work"/home/{.config,.local/krunner/dbusplugins}
    export root work PICTURE=${1:+$(realpath "$1")} HOME=$work/home XDG_CONFIG_HOME=$work/home/.config XDG_STATE_HOME=$work/home/.state
    export XDG_DATA_HOME=$work/home/.local XDG_CACHE_HOME=$work/home/.cache OWN_HOME=1
    mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    [[ -e $mesa ]] && export __EGL_VENDOR_LIBRARY_FILENAMES=$mesa
    result=$(WHATSLIGHT_DEV=$(dirname "$(dirname "$app")") timeout 80 "$root/tools/headless.sh" 1200x800 "$0" inside 2>"$work/err") || true
    echo "$result"
    if grep -q FAILED <<<"$result" || [[ $(grep -c "^ok" <<<"$result") != 11 ]]; then
        echo "✗ start menu"
        grep "qml\|krunner\|script\|whatslight" "$work/err" | tail -12
        exit 1
    fi
    echo "✓ start menu"
    exit
fi

check() { # what, whether it is so
    if eval "$2"; then echo "ok      $1"; else echo "FAILED  $1"; fi
}
call() { busctl --user call net.devemperor.whatslight.search /search org.kde.krunner1 "$@" 2>&1 | cut -c1-600; }
find() { call Match s "$1"; }
until_() { for _ in {1..80}; do eval "$1" && return; sleep 0.1; done; return 1; }

# Tells what the window does
cat >"$work/watch.js" <<'EOF'
for (let i = 0; i < 700; ++i) {
    hand.wait(100)
    if (Ui.chat)
        console.log("chat", Ui.chat.title, !!Ui.chat.peeking)
    if (i === 60)
        Core.send({ do: "set_code", kind: "none" })
}
EOF
"$app" --demo --outside --size 1000x700 --theme light --script "$work/watch.js" >"$work/log" 2>&1 &
program=$!
trap 'kill $program 2>/dev/null' EXIT
until_ '[[ $(find emma) == *Emma* ]]' || true

check "a chat by its name" '[[ $(find emma) == *"Emma Clarke"* ]]'
check "a group by a word in its name" '[[ $(find hike) == *"Weekend hike"*Group* ]]'
check "without accents" '[[ $(find cafe) == *"Harbour Caf"* ]]'
check "nothing for a single letter" '[[ $(find e) == "a(sssida{sv}) 0"* ]]'
check "nothing for something else" '[[ $(find firefox) == "a(sssida{sv}) 0"* ]]'
check "nothing of a locked chat" '[[ $(find surprise) == "a(sssida{sv}) 0"* ]]'

# Now KDE asks, and goes on asking while WhatsLight is installed
cat >"$work/search.qml" <<'EOF'
import QtQuick
import org.kde.milou as Milou
Window {
    id: window
    width: 560; height: 420; visible: true; color: "#f7f7f7"
    property int step: 0
    Milou.ResultsView { id: view; anchors { fill: parent; margins: 12 } queryString: "hike"; focus: true }
    Timer {
        interval: 250; running: true; repeat: true
        onTriggered: {
            const model = view.model
            ++window.step
            for (let row = 0; row < view.count; ++row) {
                const at = model.index(row, 0)
                const text = model.data(at, Qt.DisplayRole)
                if (String(text).includes("Weekend hike")) {
                    console.log("found", text)
                    stop()
                    if (picture) window.contentItem.grabToImage(result => { result.saveToFile(picture); end(at) })
                    else end(at)
                    return
                }
            }
            if (window.step === 12)
                console.log("nothing yet")
            // Somebody types again and again
            if (window.step % 4 === 0)
                view.queryString = view.queryString === "hike" ? "hik" : "hike"
        }
    }
    property string picture: Qt.application.arguments[Qt.application.arguments.length - 1].endsWith(".png") ? Qt.application.arguments[Qt.application.arguments.length - 1] : ""
    function end(at) { view.model.run(at); quit.start() }
    Timer { id: quit; interval: 700; onTriggered: Qt.quit() }
}
EOF
qml=$(command -v qml6 || echo /usr/lib/qt6/bin/qml)
timeout 30 "$qml" "$work/search.qml" -- $PICTURE >"$work/search.log" 2>&1 &
check "KDE does not know of WhatsLight yet" 'until_ "grep -q \"nothing yet\" $work/search.log"'
cp "$root/packaging/net.devemperor.whatslight.search.desktop" "$XDG_DATA_HOME/krunner/dbusplugins/net.devemperor.whatslight.desktop"
kwriteconfig6 --notify --file krunnerrc --group Plugins --key net.devemperor.whatslightEnabled true
check "KDE finds the chat without a new start" 'until_ "grep -q \"found Weekend hike\" $work/search.log"'
check "a click opens it" 'until_ "grep -q \"chat Weekend hike\" $work/log"'

id=$(find choir | grep -o '"[^"]*@g.us"' | head -1 | tr -d '"')
check "the button beside it" '[[ $(call Actions) == *peek* ]]'
call Run ss "$(printf '%b' "$id")" peek >/dev/null
check "opens it without a word to the others" 'until_ "grep -q \"chat City choir true\" $work/log"'
