#!/usr/bin/env bash
# Takes the pictures of the README and the wiki anew, with made-up chats and on an invisible screen, in twice the size.
# Usage: tools/pictures.sh [folder [part …]]      without a folder into docs/pictures
# Parts: light, dark, chats, messages, windows, pages, settings, languages, german, link, tray, updates
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
[[ -n ${GENTLE:-} ]] || exec "$root/tools/gently.sh" "$0" "$@"
out=$(realpath -m "${1:-$root/docs/pictures}")
app=${WHATSLIGHT_DEV:-$HOME/.cache/whatslight-dev}/app/whatslight
work=$(mktemp -d "${TMPDIR:-/tmp}/whatslight-pictures.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
shift || true
parts=" ${*:-light dark chats messages windows pages settings languages german link tray updates} "

take() { # <part> <theme> [option …], the steps come from standard input
    [[ $parts == *" $1 "* ]] || { cat >/dev/null; return 0; }
    mkdir "$work/$1"
    {
        echo "const aloud = 0, shots = \"$work/$1/\", clip = \"\", painting = \"\""
        cat "$root/tests/click/prelude.js"
        echo "const quiet = () => { hand.move(window.width - 3, 3); hand.wait(500) }"
        cat
    } >"$work/$1.js"
    SCALE=2 SOUND=1 timeout 90 "$root/tools/headless.sh" 2800x1800 "$app" --demo --size 1280x800 --theme "$2" "${@:3}" \
        --script "$work/$1.js" >"$work/$1.log" 2>&1 || { grep -v "^ok" "$work/$1.log"; exit 1; }
    ! grep "^FAILED" "$work/$1.log"
}

take light light <<'END'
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
take dark dark <<'END'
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
take chats light <<'END'
Ui.go("status")
hand.wait(500)
const folder = Core.state.statuses[0].items[0].path.replace(/[^/]*$/, "")
Ui.go("chats")
hand.wait(200)
open("Weekend hike 🥾")
seek("Which route?")
pane.view.scrollBy(90)
hand.wait(400)
quiet()
picture("poll")
open("Riverside neighbours")
click("View votes", 700)
const votes = find(window.contentItem, "unfolded")
votes.fold(votes.order[0])
hand.wait(500)
quiet()
picture("votes")
Ui.closeDrawer()
open("Emma Clarke")
open("Weekend hike 🥾")
hand.type("That was so good :heart")
hand.wait(500)
quiet()
picture("emoji-strip")
hand.press("Escape")
hand.press("Ctrl+A")
hand.press("Backspace")
hand.clickOn("Then it's settled", true)
hand.wait(300)
click("More reactions", 300)
opened()
hand.type("mountain")
hand.wait(500)
quiet()
picture("emoji-reaction")
hand.press("Escape")
hand.press("Escape")
until(() => Ui.covers === 0)
open("Emma Clarke")
Ui.filesRequested([folder + "lake.jpg", folder + "cat.jpg"], false)
hand.wait(700)
hand.type("The lake in the morning")
quiet()
picture("files")
const tools = find(find(window.contentItem, "documents"), "inks")
click("Draw")
const sheet = find(tools, "thickness")
const middle = sheet.mapToItem(null, sheet.width / 2, sheet.height / 2)
click("Arrow")
hand.drag(middle.x - 200, middle.y + 150, middle.x - 60, middle.y + 40)
quiet()
picture("editor")
hand.press("Escape")
hand.wait(400)
if (Ui.covers > 0)
    click("Discard", 400)
until(() => Ui.covers === 0)
hand.press("Ctrl+F")
hand.wait(300)
hand.type("lake")
hand.wait(800)
quiet()
picture("search")
END
take messages light <<'END'
open("Weekend hike 🥾")
seek("Tickets Saturday.pdf")
const document = row(last().messageId).mapToItem(null, row(last().messageId).width - 120, 60)
hand.move(document.x, document.y)
hand.wait(900)
picture("readers")
hand.press("Ctrl+G")
opened()
hand.press("Left")
quiet()
picture("date")
hand.press("Escape")
until(() => Ui.covers === 0)
seek("8:12 train")
choose("8:12 train", "Remind me", 500)
picture("reminder")
hand.press("Escape")
until(() => Ui.covers === 0)
hand.wait(300)
const trips = Core.state.keep.marks.find(mark => mark.name === "Trips")
Ui.showKept(trips.id)
hand.wait(700)
quiet()
picture("tags")
Ui.go("chats")
Ui.set("undo_send", 30)
hand.type("Shall we meet at eight?")
hand.press("Return")
hand.wait(700)
quiet()
picture("undo-send")
click("Undo", 400)
hand.press("Ctrl+A")
hand.press("Backspace")
Ui.set("undo_send", 0)
open("Emma Clarke")
seek("Can you send me the address again?")
choose("Can you send me the address again?", "Edit history", 700)
picture("versions")
hand.press("Escape")
until(() => Ui.covers === 0)
seek("This message was deleted")
click("Show", 500)
quiet()
picture("deleted")
info("Emma Clarke")
until(() => hand.sees("Earlier photos"))
quiet()
picture("portraits")
// This one is the picture that somebody would get
open("Weekend hike 🥾")
const talk = Array.from({ length: Core.timeline.count }, (_, at) => pane.view.itemAtRow(at)).filter(row => row && row.message.messageId && row.message.can.length)
let drawn = false
find(pane, "done").make(talk.slice(-4).map(row => row.message.messageId), result => { result.saveToFile(shots + "one-picture.png"); drawn = true })
holds("several messages are in one picture", () => drawn)
END
take windows light <<'END'
const waiting = chats().find(row => row.unread > 0 && !row.channel && !row.muted)
choose(waiting.title, "Read without receipt", 700)
quiet()
picture("quiet")
Ui.set("compact_list", true)
open("Weekend hike 🥾")
quiet()
picture("compact")
Ui.set("compact_list", false)
open("City choir")
const sticker = () => {
    for (let at = 0; at < pane.view.source.count; ++at) {
        const row = pane.view.itemAtRow(at)
        if (row && row.message && row.message.media && row.message.extra && row.message.extra.animated !== undefined)
            return row
    }
    return null
}
for (let i = 0; i < 30 && !(sticker() && sticker().mapToItem(null, 0, 0).y > 300); ++i) {
    hand.wheel(window.width - 200, 300, 1)
    hand.wait(150)
}
until(() => !pane.view.moving)
const middle = sticker().mapToItem(null, 120, 90)
hand.click(middle.x, middle.y)
opened()
picture("sticker")
hand.press("Escape")
until(() => Ui.covers === 0)
open("Emma Clarke")
click("Menu")
click("Open in own window", 900)
hand.turnTo("Emma Clarke")
hand.wait(500)
quiet()
picture("own-window")
END
take pages light <<'END'
Ui.go("status")
hand.wait(800)
quiet()
picture("status")
Ui.go("channels")
hand.wait(500)
click("Mountain weather", 1000)
quiet()
picture("channels")
Ui.closeChat()
Ui.go("communities")
hand.wait(500)
hand.clickOn("Riverside neighbours")
hand.wait(900)
quiet()
picture("communities")
Ui.go("chats")
open("Emma Clarke")
dialog("chatTheme", {})
quiet()
picture("chat-theme")
hand.press("Escape")
until(() => Ui.covers === 0)
dialog("shortcuts")
quiet()
picture("shortcuts")
END
take settings light <<'END'
open("Emma Clarke")
Core.send({ do: "load_privacy" })
for (const [name, file] of [["general", "settings"], ["notifications", "notifications"], ["privacy", "privacy"], ["storage", "storage"], ["speech", "speech"]]) {
    Ui.go("settings")
    Ui.push("settings", { name: name })
    hand.wait(900)
    quiet()
    picture(file)
}
END
# The dictionaries in it are those of this computer
take languages light <<'END'
open("Emma Clarke")
hand.type("Bis glaich, see you at the statoin")
Ui.set("spelling_languages", ["de_DE", "en_US"])
hand.wait(900)
dialog("spelling")
quiet()
picture("spelling")
END
take german light --language de <<'END'
open("Emma Clarke")
Ui.go("settings")
Ui.push("settings", { name: "general" })
hand.wait(900)
quiet()
picture("german")
END
take link light <<'END'
Ui.go("profile")
hand.wait(500)
reach("Add account", 300, 500)
click("Add account", 1200)
quiet()
picture("link")
click("Log in with phone number", 400)
hand.type("+49 170 0000002")
click("Next", 500)
holds("the second account is there", () => window.face !== null && Core.state.me && Core.state.me.name === "Robin at work" && hand.still())
hand.wait(800)
Ui.go("profile")
hand.wait(500)
reach("Add account", 300, 500)
quiet()
picture("accounts")
END
if [[ $parts == *" tray "* ]]; then
    mkdir "$work/tray"
    "$root/tools/icons/tray.py" "$work/tray/tray.png"
fi
if [[ $parts == *" updates "* ]]; then
    SCALE=2 SCREENSIZE=2800x1800 SHOTS="$work/updates" "$root/tests/updates.sh"
    rm -f "$work"/updates/update-{failed,settings,ready}.png "$work/updates/uninstall.png"
fi
for picture in "$work"/*/*.png; do
    magick "$picture" -quality 86 "$out/$(basename "$picture" .png).webp"
done
# For the settings of the repository, GitHub shows it beside links. A test of the wallpaper uses it too.
[[ ! -e $work/light/chat.png ]] || magick "$work/light/chat.png" -resize 1280x -gravity north -crop 1280x640+0+0 +repage "$out/preview.png"
ls -sh "$out"
