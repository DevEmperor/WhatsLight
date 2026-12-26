// A window that stays closed gives up its content, and has everything again when it opens
const rests = what => holds(what, () => window.face === null)
const back = () => { window.show(); until(() => window.face !== null && window.ready); hand.wait(600) }
window.restAfter = 300

open("Emma Clarke")
hand.type("Half a sentence")
hand.wait(300)
Ui.showInfo(Ui.chat.id)
hand.wait(400)
window.hide()
rests("nothing is left of it")
hand.wait(900)

// The rest goes on meanwhile
const noah = () => chats().find(row => row.title === "Noah Bennett").text
const before = noah()
Core.send({ do: "send_text", chat: chats().find(row => row.title === "Noah Bennett").id, text: "Sent while the window is closed" })
holds("a message goes out without it", () => noah() !== before)
back()
sees("the same chat", "Emma Clarke")
hand.check("the info is open", Ui.drawer === "info")
if (Ui.drawerCovers)
    Ui.closeDrawer()
sees("what was half written", "Half a sentence")
hand.check("no dialog counts", Ui.covers === 0)
hand.press("Ctrl+A")
hand.press("Delete")
picture("rest-back")

// The keys and dialogs work as before
hand.press("Alt+K")
opened()
hand.press("Escape")
holds("the palette came and went", () => Ui.covers === 0)

// Files that wait to be sent stay
Ui.closeDrawer()
Ui.filesRequested([clip], false)
until(() => window.face.busy)
window.hide()
hand.wait(900)
hand.check("files that wait keep it", window.face !== null && window.face.busy)
window.show()
until(() => window.active)
hand.wait(300)
hand.press("Escape")
holds("not any more", () => !window.face.busy)

// The code is asked for again
Core.send({ do: "set_app_lock", code: "secret1" })
hand.wait(300)
window.hide()
Core.send({ do: "lock" })
rests("also when it is locked")
window.show()
sees("the lock", "WhatsLight is locked")
until(() => window.active)
hand.wait(300)
hand.type("secret1")
hand.press("Return")
holds("opens", () => window.ready && Ui.covers === 0)
sees("with the chats", "Emma Clarke")

// Asked for from the desktop
window.hide()
rests("once more")
Desktop.pageRequested("status")
Desktop.raise()
holds("the page from the command line", () => window.face !== null && Ui.page === "status")
