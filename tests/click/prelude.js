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
const click = (text, wait) => { const ok = hand.clickOn(text); if (!ok) hand.check("click on " + text, false); hand.wait(wait || 300) }
// Opens the menu of a message, or of anything else with this text, and chooses an entry
const choose = (text, entry, wait) => {
    if (!hand.clickOn(text, true))
        hand.check("menu of " + text, false)
    hand.wait(250)
    if (entry)
        click(entry, wait || 400)
}
const sees = (what, text) => hand.check(what, hand.sees(text || what))
const gone = (what, text) => hand.check(what, !hand.sees(text || what))
const row = id => { const at = Core.timeline.rowOf(id); return at < 0 ? null : pane.view.itemAtRow(at) }
// The last own message. Made-up people answer after a moment, so it need not be the last one.
const last = () => {
    for (let at = pane.view.source.count - 1; at >= 0; --at) {
        const row = pane.view.itemAtRow(at)
        if (row && row.message && row.message.outgoing) return row.message
    }
    return { extra: {} }
}
const picture = name => { if (shots) hand.picture(shots + name + ".png") }
