// Animations: chats, menus, the drawer and new messages move into place, or are there at once if somebody wants that
const conversation = () => pane.view.parent
const looked = (item, right) => { if (right(item)) return item; for (const child of item.children || []) { const found = looked(child, right); if (found) return found } return null }
const drawerItem = () => looked(window.contentItem, item => item.shown !== undefined && item.wanted !== undefined && item.page !== undefined)

// What a value was while something happened
const during = (run, value, time) => {
    const seen = []
    run()
    const end = Date.now() + (time || 500)
    while (Date.now() < end) {
        seen.push(value())
        hand.wait(4)
    }
    seen.push(value())
    return seen
}
const between = (seen, from, to) => seen.some(one => one > from + 0.01 && one < to - 0.01)
const end = seen => seen[seen.length - 1]
const id = title => chats().find(row => row.title === title).id

open("Emma Clarke")
hand.wait(400)

for (const on of [true, false]) {
    const how = on ? "with animations: " : "without: "
    Ui.set("motion", on)
    holds(how + "the setting is kept", () => Core.state.settings.motion === on)
    hand.wait(200)

    // Another chat
    let seen = during(() => Ui.openChat(id("Noah Bennett")), () => conversation().opacity, 700)
    hand.check(how + (on ? "another chat fades in" : "another chat is there at once"), between(seen, 0, 1) === on && end(seen) === 1)
    seen = during(() => Ui.openChat(id("Emma Clarke")), () => conversation().opacity, 700)
    hand.check(how + "and back", between(seen, 0, 1) === on && end(seen) === 1)
    holds(how + "it is the right chat", () => Ui.chat.title === "Emma Clarke")

    // The drawer slides, and the messages beside it get their new width only once
    const drawn = drawerItem()
    const widths = new Set()
    seen = during(() => Ui.showInfo(Ui.chat.id), () => { widths.add(Math.round(pane.view.width)); return drawn.shown }, 700)
    hand.check(how + (on ? "the drawer slides in" : "the drawer is there at once"), between(seen, 0, 1) === on && end(seen) === 1)
    hand.check(how + "the messages are laid out once", widths.size <= 2)
    seen = during(() => Ui.closeDrawer(), () => drawn.shown, 500)
    hand.check(how + (on ? "and out again" : "and gone at once"), between(seen, 0, 1) === on && end(seen) === 0)
    hand.check(how + "nothing of it is left", !drawn.visible && drawn.page === "")

    // A new message pushes the others up
    pane.view.showEnd()
    hand.wait(400)
    const before = last()
    const above = row(before.messageId)
    const from = above.y
    seen = during(() => Core.send({ do: "send_text", chat: Ui.chat.id, text: "Moving on", mentions: [] }), () => above.y, 600)
    const to = end(seen)
    hand.check(how + "the message above went up", to < from - 10)
    hand.check(how + (on ? "bit by bit" : "in one go"), between(seen, to, from) === on)
    answered()
    hand.wait(500)
    tidy(how + "no message lies on another one")
    hand.check(how + "the end is in sight", pane.view.atEnd)

    // What opens below does the same
    const lowest = row(last().messageId)
    const place = lowest.y
    seen = during(() => { pane.composer.panel = "emoji" }, () => lowest.y, 600)
    hand.check(how + "emoji push it up", end(seen) < place - 100 && between(seen, end(seen), place) === on)
    seen = during(() => { pane.composer.panel = "" }, () => lowest.y, 600)
    hand.check(how + "and it comes back", Math.abs(end(seen) - place) < 1 && between(seen, end(seen) - 1000, place) === true)

    // Pages of the list
    Ui.go("settings")
    hand.wait(300)
    Ui.push("settings", { name: "chats" })
    hand.wait(400)
    if (on)
        picture("motion-settings")
    Ui.pop()
    hand.wait(300)
    Ui.go("chats")
    hand.wait(300)
    sees(how + "the chats are back", "Noah Bennett")
}

// Somebody changes their mind halfway: nothing stays half visible
Ui.set("motion", true)
hand.wait(200)
for (const title of ["Noah Bennett", "Emma Clarke", "City choir", "Emma Clarke"]) {
    Ui.openChat(id(title))
    hand.wait(40)
}
Ui.showInfo(id("Emma Clarke"))
hand.wait(50)
Ui.closeDrawer()
hand.wait(50)
Ui.drawer = "search"
hand.wait(50)
Ui.closeDrawer()
hand.wait(700)
hand.check("everything is in its place", conversation().opacity === 1 && drawerItem().shown === 0 && Ui.chat.title === "Emma Clarke")
tidy("and in order")
