// Several messages in one picture: copied, and sent to somebody
const maker = find(pane, "done")
const messages = () => Array.from({ length: pane.view.source.count }, (_, at) => pane.view.itemAtRow(at)).map(row => row && row.message).filter(message => message && message.messageId && message.can.length)
const take = list => { for (const id of list) Ui.select(id) }

open("Weekend hike 🥾")
holds("messages are there", () => messages().length > 4)
let ids = messages().slice(-6).map(message => message.messageId)
Core.send({ do: "star", messages: ids, on: true })
holds("they have a star", () => messages().filter(message => ids.includes(message.messageId)).every(message => message.starred))
take(ids)
hand.wait(300)
picture("one-picture-chosen")
click("As one picture", 500)
picture("one-picture-menu")
click("Copy as one picture")
sees("it says so", "Messages copied as one picture")
holds("nothing is chosen any more", () => !Ui.selecting)
const copied = Desktop.clipboardFiles()
hand.check("a picture is on the clipboard", copied.length === 1)
const look = Qt.createQmlObject("import QtQuick; Image { visible: false }", window.contentItem)
look.source = "file://" + encodeURI(copied[0])
// Whatever the scale of the screen is
holds("in twice the size", () => look.status === 1 && Math.abs(look.implicitWidth - 1040) < 2)
look.destroy()
holds("and what drew it is gone", () => maker.item === null)

// As it is, for a look at it
const draw = name => {
    let done = false
    maker.make(ids, result => { if (shots) result.saveToFile(shots + name + ".png"); done = true })
    holds(name + " is drawn", () => done)
}
draw("one-picture-group")
// All kinds of messages, with the rest of the long ones
for (const title of ["Emma Clarke", "City choir", "Noah Bennett"]) {
    open(title)
    ids = messages().slice(-9).map(message => message.messageId)
    draw("one-picture-" + title.split(" ")[0].toLowerCase())
}

open("Emma Clarke")
ids = messages().slice(-3).map(message => message.messageId)
take(ids)
hand.wait(300)
click("As one picture", 500)
click("Send as one picture")
opened()
picture("one-picture-to")
hand.type("Noah")
hand.wait(400)
hand.press("Return")
const panel = find(window.contentItem, "documents")
holds("it waits in the other chat to be sent", () => Ui.chat.title === "Noah Bennett" && panel.files.length === 1 && panel.files[0].picture)
hand.wait(500)
picture("one-picture-panel")
const before = last().messageId
click("Send", 500)
holds("and is sent", () => last().messageId !== before && /\.(jpg|png)$/.test(last().media))
hand.wait(500)
picture("one-picture-sent")
