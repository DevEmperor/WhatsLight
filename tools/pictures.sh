#!/usr/bin/env bash
# Takes the pictures of the README and the guide anew, with made-up chats and on an invisible screen, in twice the size.
# Usage: tools/pictures.sh [folder]      without a folder into docs/pictures
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
out=$(realpath -m "${1:-$root/docs/pictures}")
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-pictures.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

take() { # <theme>, the steps come from standard input
    mkdir "$work/$1"
    { echo "const aloud = 0, shots = \"$work/$1/\", clip = \"\", painting = \"\""; cat "$root/tests/click/prelude.js" -; } >"$work/$1.js"
    SCALE=2 SOUND=1 timeout 90 "$root/tools/headless.sh" 2800x1800 "$app" --demo --size 1280x800 --theme "$1" \
        --script "$work/$1.js" >"$work/$1.log" 2>&1 || { grep -v "^ok" "$work/$1.log"; exit 1; }
    ! grep "^FAILED" "$work/$1.log"
}

take light <<'END'
const quiet = () => { hand.move(window.width - 3, 3); hand.wait(500) }
open("Weekend hike 🥾")
quiet()
picture("chat")
Ui.showInfo(Ui.chat.id)
hand.wait(900)
picture("group")
// Another accent colour and the page where it is chosen
hand.press("Escape")
hand.wait(500)
Ui.set("accent", "#7a4fd0")
Ui.go("settings")
Ui.push("settings", { name: "chats" })
hand.wait(700)
quiet()
picture("accent")
Ui.set("accent", "")
Ui.go("chats")
const club = Core.state.more.ownGroups.find(group => group.name.startsWith("Book club"))
Core.send({ do: "call", chat: club.id, video: true })
hand.wait(1500)
holds("the others are there", () => Core.state.call && Core.state.call.active)
hand.wait(1500)
picture("call")
END
take dark <<'END'
const quiet = () => { hand.move(window.width - 3, 3); hand.wait(500) }
open("Weekend hike 🥾")
quiet()
picture("chat-dark")
open("Emma Clarke")
// The long voice message, turned into text
const voice = () => {
    for (let row = pane.view.source.count - 1; row >= 0; --row) {
        const item = pane.view.itemAtRow(row), one = item && find(item, "transcript")
        if (one && one.message && !one.message.outgoing && one.message.kind === 11)
            return one
    }
    return null
}
until(() => { pane.view.scrollBy(-60); hand.painted(); return voice() !== null })
Ui.transcribe(voice().message.messageId)
click("Download 706.1 MB")
holds("a transcript", () => voice() && voice().transcript !== "")
pane.view.showRow(Core.timeline.rowOf(voice().message.messageId))
hand.wait(2500)
quiet()
picture("voice-dark")
hand.press("Alt+K")
opened()
hand.type("call")
hand.wait(500)
picture("palette-dark")
END
for picture in "$work"/*/*.png; do
    magick "$picture" -quality 86 "$out/$(basename "$picture" .png).webp"
done
# For the settings of the repository, GitHub shows it beside links. A test of the wallpaper uses it too.
magick "$work/light/chat.png" -resize 1280x -gravity north -crop 1280x640+0+0 +repage "$out/preview.png"
ls -sh "$out"
