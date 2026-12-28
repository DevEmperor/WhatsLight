// Helpers every click test starts with. "hand" moves the pointer and types, see app/demo/hand.h.
const find = (item, name) => { if (item[name] !== undefined) return item; for (const child of item.children || []) { const found = find(child, name); if (found) return found } return null }
const pane = find(window.contentItem, "composer")
const chats = () => Array.from({ length: Core.chats.count }, (_, at) => Core.chats.at(at))
const open = title => {
    const row = chats().find(row => row.title === title)
    hand.check("chat " + title, !!row)
    Ui.openChat(row.id)
    hand.wait(500)
}
// Waits until something is true. Several tests run at once, so nothing takes the same time twice.
const until = test => { for (let i = 0; i < 80 && !test(); ++i) hand.wait(100); return !!test() }
// Before that the keys go nowhere
until(() => window.active)
// With ALOUD=1: everything that can be used has a name for a screen reader
const named = where => {
    const nameless = aloud ? hand.spoken().filter(line => line.endsWith(": ?")) : []
    if (nameless.length)
        hand.check(where + ": everything has a name\n" + nameless.join("\n"), false)
}
// Waits until a dialog is there and has the keys
const opened = () => { until(() => Ui.covers > 0 && hand.still()); hand.wait(200); named("what opened") }
const dialog = (name, data) => { until(() => Ui.covers === 0); Ui.dialog(name, data); opened() }
const click = (text, wait) => { until(() => hand.still() && hand.sees(text)); const ok = hand.clickOn(text); if (!ok) hand.check("click on " + text, false); hand.wait(wait || 300) }
const inMenu = (entry, wait) => {
    hand.wait(250)
    // In a low window the menu scrolls
    if (entry && !hand.sees(entry))
        hand.press("End")
    if (entry)
        click(entry, wait || 400)
}
// Opens the menu of a message, or of anything else with this text, and chooses an entry
const choose = (text, entry, wait) => {
    if (!hand.clickOn(text, true))
        hand.check("menu of " + text, false)
    inMenu(entry, wait)
}
const row = id => { const at = Core.timeline.rowOf(id); return at < 0 ? null : pane.view.itemAtRow(at) }
// The same for an own message whose words are somewhere else too, such as in an answer to it
const chooseOwn = (id, entry, wait) => {
    pane.view.showRow(Core.timeline.rowOf(id))
    hand.wait(400)
    until(() => !pane.view.moving && row(id))
    const at = row(id).mapToItem(null, row(id).width - 100, 16)
    hand.click(at.x, at.y, true)
    inMenu(entry, wait)
}
// Presses the button in a line of the settings
const act = (title, wait) => {
    const looked = (item, right) => { if (right(item)) return item; for (const child of item.children || []) { const found = looked(child, right); if (found) return found } return null }
    const row = looked(window.contentItem, item => item.acted !== undefined && item.title === title && item.visible)
    const button = row && looked(row, item => item.visible && item.width > 0 && item.clicked !== undefined && (item.hint === row.action || item.text === row.action))
    hand.check("a button for " + title, !!button)
    const at = button.mapToItem(null, button.width / 2, button.height / 2)
    hand.click(at.x, at.y)
    hand.wait(wait || 300)
}
const sees = (what, text) => hand.check(what, until(() => hand.sees(text || what)))
const gone = (what, text) => hand.check(what, until(() => !hand.sees(text || what)))
const holds = (what, test) => hand.check(what, until(test))
// Scrolls at a place of the window until the text comes up there
const reach = (text, x, y) => {
    y = Math.min(y, window.height - 60)
    for (let i = 0; i < 60 && !hand.sees(text); ++i) {
        hand.wheel(x, y, -1)
        hand.wait(80)
    }
    // A click while the page still rolls only stops it. In a low window it may roll too far
    hand.wait(400)
    for (let i = 0; i < 12 && !hand.sees(text); ++i) {
        hand.wheel(x, y, 1)
        hand.wait(400)
    }
    hand.check("reaches " + text, until(() => hand.sees(text)))
}
// No message lies on another one
const tidy = what => holds(what, () => {
    for (let i = 1; i < pane.view.source.count; ++i) {
        const above = pane.view.itemAtRow(i - 1), below = pane.view.itemAtRow(i)
        if (above && below && above.y + above.implicitHeight > below.y + 1)
            return false
    }
    return true
})
// Goes back in the chat until the text comes up
const seek = text => {
    for (let i = 0; i < 40 && !hand.sees(text); ++i) {
        hand.wheel(window.width - 200, 300, window.height > 700 ? 3 : 1)
        hand.wait(150)
    }
    // The chat still rolls and may take it out of sight again
    until(() => !pane.view.moving)
    for (let i = 0; i < 10 && !hand.sees(text); ++i) {
        hand.wheel(window.width - 200, 300, -1)
        hand.wait(400)
    }
}
// The same in the drawer on the right, and clicks it
// When the details come, the page begins at its top again
const informed = () => { until(() => Core.state.info && Core.state.info.id); hand.painted(); hand.wait(300) }
const drawer = (text, wait) => { informed(); reach(text, window.width - 200, 600); click(text, wait) }
const info = title => { open(title); Ui.showInfo(Ui.chat.id); informed() }
// The last own message. Made-up people answer after a moment, so it need not be the last one.
const last = () => {
    for (let at = pane.view.source.count - 1; at >= 0; --at) {
        const row = pane.view.itemAtRow(at)
        if (row && row.message && row.message.outgoing) return row.message
    }
    return { extra: {} }
}
// What they write moves the messages. Who types is a row of its own, which goes when the answer comes
const answered = () => holds("somebody answers", () => Core.timeline.rowOf(last().messageId) < pane.view.source.count - 1 && Core.timeline.rowOf("typing") < 0)
const picture = name => { named(name); if (shots) hand.picture(shots + name + ".png") }
