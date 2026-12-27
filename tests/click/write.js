// Everything about typing a text: formatting, lists, emoticons, scheduling
open("Emma Clarke")
const field = window.activeFocusItem
holds("ready to type", () => (field.objectName === "composer"))

// The field gives back all the room an answer took
const low = pane.composer.height
hand.press("Alt+R")
holds("an answer takes room", () => pane.composer.height > low + 40)
hand.press("Escape")
holds("and gives it back", () => pane.composer.height === low)

hand.type("hello big world")
field.select(6, 9)
hand.wait(500)
sees("formatting above the selection", "Numbered list")
picture("write-format")
hand.press("Ctrl+B")
holds("bold", () => (field.text === "hello *big* world"))
hand.press("Ctrl+B")
holds("not bold", () => (field.text === "hello big world"))
hand.press("Ctrl+Shift+I")
holds("code", () => (field.text === "hello `big` world"))
hand.press("Ctrl+Shift+I")
hand.press("Ctrl+Shift+X")
holds("strikethrough", () => (field.text === "hello ~big~ world"))
hand.press("Ctrl+Shift+X")
hand.press("Ctrl+Shift+7")
holds("numbered list", () => (field.text === "1. hello big world"))
hand.press("Ctrl+Shift+8")
holds("bulleted list", () => (field.text === "- hello big world"))
hand.press("Ctrl+Shift+.")
holds("quote", () => (field.text === "> hello big world"))
hand.press("Ctrl+Shift+.")
holds("plain again", () => (field.text === "hello big world"))

pane.composer.setText("")
hand.type("- milk")
hand.press("Shift+Return")
hand.type("bread")
holds("the list goes on", () => (field.text === "- milk\n- bread"))
hand.press("Shift+Return")
hand.press("Shift+Return")
holds("an empty entry ends it", () => (field.text === "- milk\n- bread\n"))

pane.composer.setText("")
hand.type("Fine :-) and <3")
holds("emoticons become emoji", () => (field.text === "Fine 🙂 and ❤️"))
pane.composer.setText("")
hand.type("http://x")
holds("an address stays", () => (field.text === "http://x"))

// Emoji for a word after a colon, in a strip above the field
pane.composer.setText("")
hand.type("Good :tea")
holds("a few emoji fit", () => pane.composer.suggestions.length > 1)
picture("write-emoji")
const second = pane.composer.suggestions[1].emoji
hand.press("Right")
hand.press("Return")
holds("the chosen one is in the text", () => field.text === "Good " + second)
holds("and the strip is gone", () => pane.composer.suggestions.length === 0)

pane.composer.setText("")
hand.type("Happy birthday!")
hand.check("menu of the send button", hand.clickOn("Send", true))
hand.wait(300)
picture("write-send-menu")
click("Schedule message", 500)
picture("write-schedule")
click("Schedule", 700)
holds("the field is empty", () => (field.text === ""))
holds("it waits", () => (Ui.more.scheduled.some(one => one.text === "Happy birthday!")))
sees("bar above the field", "scheduled message")
picture("write-scheduled-bar")
click("scheduled message", 500)
picture("write-scheduled")
click("Cancel message", 500)
holds("cancelled", () => (!Ui.more.scheduled.some(one => one.text === "Happy birthday!")))

// In a group an answer names the person, also for a message that shows no name because it follows another one
open("Weekend hike 🥾")
const later = () => {
    for (let at = pane.view.source.count - 1; at >= 0; --at) {
        const row = pane.view.itemAtRow(at)
        if (row && row.message && !row.message.outgoing && !row.message.firstInGroup && row.message.can.includes("reply")) return row.message
    }
    return null
}
if (until(() => { if (!later()) pane.view.scrollBy(-60); hand.painted(); return later() !== null })) {
    Ui.answer(later())
    hand.wait(300)
    picture("write-answer")
    holds("the answer names the person", () => Ui.reply.author !== "" && Ui.reply.author !== Ui.chat.title && Ui.reply.author === later().author)
}
