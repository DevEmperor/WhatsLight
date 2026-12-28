// What the windows of single chats and the one with the list have to do with each other
const has = title => hand.windows().some(name => name.includes(title))
const front = title => (hand.windows()[0] || "").includes(title)
const apart = title => !!chats().find(row => row.title === title).apart
const idOf = title => chats().find(row => row.title === title).id

open("Family")
Ui.openWindow(idOf("Emma Clarke"))
holds("a chat of the list gets a window", () => front("Emma Clarke") && Core.state.chat.title === "Family")
window.requestActivate()
holds("the main window is in front", () => front("WhatsLight"))
Ui.openChat(idOf("Emma Clarke"))
holds("a click in the list shows the window", () => front("Emma Clarke") && Core.state.chat.title === "Family")

// Something for the list goes there
hand.turnTo("Emma Clarke")
hand.press("Ctrl+N")
holds("a new chat begins in the main window", () => front("WhatsLight") && !!Ui.top && Ui.top.page === "newChat")
Ui.pop()

// An answer to somebody from a group, whose chat has its own window
Ui.answerIn(idOf("Emma Clarke"), { id: "x", author: "Emma Clarke", colour: 1, text: "A question from the group" })
holds("an answer in private goes to that window", () => front("Emma Clarke"))
sees("with what it answers", "A question from the group")
hand.press("Escape")

// A second one, and the lock over all of them
hand.turnTo("WhatsLight")
window.requestActivate()
holds("back in the main window", () => front("WhatsLight"))
hand.press("Ctrl+Shift+O")
holds("a second one with the keyboard", () => has("Family") && has("Emma Clarke"))
Core.send({ do: "set_app_lock", code: "secret1" })
hand.wait(300)
Core.send({ do: "lock" })
holds("the lock takes the names", () => !has("Family") && !has("Emma Clarke") && hand.windows().length === 3)
Core.send({ do: "unlock", code: "secret1" })
holds("and gives them back", () => has("Family") && has("Emma Clarke"))

hand.turnTo("Family")
until(() => hand.still())
hand.wait(300)
hand.type("Half a thought")
hand.wait(700)
hand.closeWindow()
holds("the button of the frame closes it", () => !has("Family") && !apart("Family"))
hand.turnTo("WhatsLight")
open("Family")
sees("what was begun there is still here", "Half a thought")

// A chat that goes takes its window along
Core.send({ do: "delete_chat", chat: idOf("Emma Clarke") })
holds("a deleted chat has no window", () => !has("Emma Clarke"))
