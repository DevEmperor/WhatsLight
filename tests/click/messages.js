// What people do with messages all day: mention, react, reply, forward, choose several, edit, search in the chat
const chatOf = title => { for (let i = 0; i < Core.chats.count; ++i) if (Core.chats.at(i).title === title) return Core.chats.at(i); return {} }
const rowWith = text => { for (let i = pane.view.source.count - 1; i >= 0; --i) { const item = pane.view.itemAtRow(i); if (item && item.message && item.message.text && item.message.text.includes(text)) return item } return null }
// The menu of the message itself, not of an answer that quotes it
const menuOf = (text, entry) => {
    until(() => rowWith(text) !== null)
    pane.view.showRow(Core.timeline.rowOf(rowWith(text).message.messageId))
    // A reaction or the way to the message moves it, so it has to rest first. Rows get their place when they are painted
    let at = null, rests = 0
    until(() => {
        hand.painted()
        const row = rowWith(text), now = row && row.mapToItem(null, 130, row.height / 2)
        rests = now && at && now.y === at.y ? rests + 1 : 0
        at = now
        return rests > 4
    })
    hand.click(at.x, at.y, true)
    // The entry may stand below the bubble as well, so the menu has to be there first
    until(() => Ui.covers > 0 && hand.still())
    if (entry && !hand.sees(entry))
        hand.press("End")
    if (entry)
        click(entry, 400)
}

// Mention
open("Weekend hike 🥾")
hand.type("Hi @")
sees("the people of the group", "Mia Fischer")
picture("messages-mention")
hand.press("Down")
hand.press("Return")
hand.type("see you tomorrow")
hand.press("Return")
holds("a mention is sent", () => /^Hi @.+ ?see you tomorrow$/.test(last().text) && !last().text.includes("@4"))
picture("messages-mentioned")
answered()

// React from the menu, look who reacted, take it back
const settled = "Then it's settled"
menuOf(settled, "❤️")
holds("the reaction", () => rowWith(settled).message.reactions.includes("❤"))
const badge = rowWith(settled).message.reactions
click(badge, 400)
opened()
sees("who reacted", "You")
hand.check("beside the message and not in the middle", !hand.sees("Close"))
picture("messages-reactions")
hand.press("Escape")
until(() => Ui.covers === 0)
click(badge, 400)
opened()
hand.click(Ui.reactedAt.x + Ui.reactedAt.width / 2, Ui.reactedAt.y + Ui.reactedAt.height / 2)
hand.wait(300)
hand.check("a second click closes it", Ui.covers === 0 && rowWith(settled).message.reactions === badge)
menuOf(settled, "❤️")
holds("taken back", () => rowWith(settled).message.reactions !== badge)

// React with the button beside the bubble
const at = rowWith(settled).mapToItem(null, 130, rowWith(settled).height / 2)
hand.move(at.x, at.y)
hand.wait(300)
click("React", 300)
click("👍", 500)
holds("a thumb", () => rowWith(settled).message.reactions.includes("👍"))

// Reply
menuOf(settled, "Reply")
sees("what it answers", "Mia Fischer")
hand.type("Great!")
picture("messages-reply")
hand.press("Return")
holds("a reply is sent", () => last().text === "Great!" && !!last().quoteId)

// Edit the last one with the arrow
until(() => Core.timeline.lastEditable() !== "") // it has to be on its way first
hand.press("Up")
holds("it is edited", () => Ui.editing !== "")
hand.press("End")
hand.type(" See you there")
hand.press("Return")
holds("the new text", () => last().text === "Great! See you there" && last().edited)
answered()

// Forward
menuOf(settled, "Forward")
opened()
hand.type("Noah")
hand.wait(300)
hand.press("Return")
picture("messages-forward")
click("Send", 900)
holds("it arrived", () => chatOf("Noah Bennett").text.includes("settled"))

// Several at once
open("Weekend hike 🥾")
menuOf(settled, "Select")
sees("one is chosen", "1 selected")
tidy("the messages make room for the boxes")
pane.view.showEnd()
hand.wait(300)
click("Great! See you there", 200)
sees("two are chosen", "2 selected")
picture("messages-selected")
click("star", 500)
holds("both have a star", () => rowWith(settled).message.starred && last().starred && !Ui.selecting)
menuOf(settled, "Select")
hand.press("Escape")
holds("escape ends it", () => !Ui.selecting)

tidy("and go back again")

// Search in the chat, and over all chats. Both leave the cursor in the message
const writing = () => window.activeFocusItem && window.activeFocusItem.objectName === "composer"
hand.press("Ctrl+Shift+F")
hand.wait(400)
hand.type("settled")
holds("something is found", () => Core.found.count > 0)
hand.wait(400)
picture("messages-search")
hand.press("Escape")
holds("the search in the chat is closed", () => Ui.drawer === "" && writing())
hand.press("Ctrl+F")
hand.type("settled")
hand.wait(300)
hand.press("Escape")
holds("so is the other one", () => Ui.chat && writing())
hand.press("Ctrl+F")
hand.wait(200)
hand.press("Escape")
holds("an empty search does not close the chat", () => Ui.chat && writing())

// Letters go into the message, whatever has the cursor
pane.view.forceActiveFocus()
hand.type("Not yet")
holds("typed without a cursor", () => writing() && window.activeFocusItem.text === "Not yet")

// Unfinished text stays with its chat
open("Noah Bennett")
holds("another chat is empty", () => window.activeFocusItem.text === "")
open("Weekend hike 🥾")
holds("the text is back", () => window.activeFocusItem.text === "Not yet")
hand.press("Ctrl+A")
hand.press("Delete")
hand.press("Escape")
holds("escape closes the chat", () => !Ui.chat)
