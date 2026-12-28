// Menus: the entry below the pointer is marked, and a press beside one closes it and reaches what lies there
const all = (item, test, list) => { if (test(item)) list.push(item); for (const child of item.children || []) all(child, test, list); return list }
const button = hint => all(window.contentItem, item => item.hint === hint && item.visible, [])[0]
const at = item => item.mapToItem(null, item.width / 2, item.height / 2)
// Longer than hand.click, like a finger
const press = place => hand.drag(place.x, place.y, place.x + 1, place.y)
const marked = () => all(window.contentItem, item => item.marked === true, []).map(item => item.modelData.text).join(", ")

open("Book club 📚")
const dots = at(button("Menu"))
const fresh = at(button("New chat"))

for (const rest of [50, 800]) {
    press(dots)
    hand.check("the menu opens", Ui.covers === 1)
    // With the pointer at rest the name of a button used to appear, and then no click closed the menu
    hand.move(fresh.x, fresh.y)
    hand.wait(rest)
    gone("no name of a button below a menu", "New chat (Ctrl+N)")
    press(fresh)
    hand.check("one press closes it", Ui.covers === 0)
    holds("and opens what lies there", () => Ui.top && Ui.top.page === "newChat")
    Ui.pop()
    hand.wait(100)
}

press(dots)
press(dots)
hand.wait(200)
hand.check("its own button closes it", Ui.covers === 0)
press(dots)
hand.check("and opens it again", Ui.covers === 1)

// Down and up again over the entries: always the one below the pointer
const names = ["New group", "Starred messages", "Select chats", "Mark all as read"]
for (const name of names.concat(names.slice().reverse())) {
    hand.hoverOn(name)
    hand.wait(60)
    hand.check("marked: " + name, marked() === name)
}
hand.press("Escape")
hand.check("Escape closes it", Ui.covers === 0)

// From one row to the next, and the same for messages
hand.clickOn("Emma Clarke", true)
hand.check("menu of a chat", Ui.covers === 1)
hand.clickOn("Noah Bennett", true)
hand.check("menu of the next one", Ui.covers === 1)
// Shortly after midnight a new day stands between them
const message = [2, 3].map(back => pane.view.itemAtRow(pane.view.source.count - back)).find(row => row.message && row.message.can.length > 0)
const place = at(message)
hand.click(place.x, place.y, true)
hand.check("menu of a message", Ui.covers === 1)
hand.move(fresh.x, fresh.y)
hand.wait(700)
press(fresh)
hand.check("closed at the first press", Ui.covers === 0)
holds("the list hears it", () => Ui.top && Ui.top.page === "newChat")
Ui.pop()

const plus = at(button("Attach"))
press(plus)
hand.check("what can be sent", Ui.covers === 1)
press(plus)
hand.wait(200)
hand.check("closed by its button", Ui.covers === 0)
