// Who has read our message in a group, beside it while the pointer is there
const strip = () => {
    const all = []
    const look = item => { if (item.told !== undefined && item.sorts !== undefined) all.push(item); for (const child of item.children || []) look(child) }
    look(pane.view)
    return all.find(item => item.visible && item.opacity === 1) || null
}
const point = id => {
    pane.view.showRow(Core.timeline.rowOf(id))
    hand.wait(400)
    until(() => !pane.view.moving && row(id))
    const at = row(id).mapToItem(null, row(id).width - 100, 20)
    hand.move(at.x, at.y)
}
const own = () => {
    const ids = []
    for (let at = 0; at < pane.view.source.count; ++at) {
        const one = pane.view.itemAtRow(at)
        if (one && one.message && one.message.outgoing) ids.push(one.message.messageId)
    }
    return ids
}
open("Weekend hike 🥾")
const words = last()
hand.check("there is something of ours", words.can.includes("readers"))
const known = words.messageId
point(known)
holds("the pictures come", () => strip() !== null)
const told = strip().told
hand.check("some have read it, the others only got it", told.readCount > 0 && told.readCount + told.deliveredCount === 5)
hand.check("who reads is not told twice", told.read.every(one => !told.delivered.some(other => other.id === one.id)))
const bubble = strip().mapToItem(null, 0, 0)
hand.check("it is inside of the chat", bubble.x > window.width - pane.width && bubble.x + strip().width < window.width)
named("the pictures")
picture("readers")

// The pointer goes along the pictures
const from = strip().mapToItem(null, 0, strip().height / 2)
hand.move(from.x + 40, from.y)
hand.wait(500)
hand.check("they stay while the pointer is on them", strip() !== null)
sees("the name and the time", "· Read")
picture("readers-name")
hand.click(from.x + 40, from.y)
holds("a click shows all of it", () => Ui.drawer === "receipts")
sees("Message info")
Ui.closeDrawer()
hand.move(5, 5)
holds("they go with the pointer", () => strip() === null)

// Nothing in a chat of two, nor for the messages of others
open("Emma Clarke")
hand.check("not in a chat of two", !last().can.includes("readers"))
open("Weekend hike 🥾")
let theirs = null
for (let at = pane.view.source.count - 1; at >= 0 && !theirs; --at) {
    const one = pane.view.itemAtRow(at)
    if (one && one.message && one.message.messageId && !one.message.outgoing && one.message.sender) theirs = one.message
}
hand.check("not for the messages of others", !!theirs && !theirs.can.includes("readers"))

// A long message leaves little room beside it
Ui.write()
Core.send({ do: "send_text", chat: Ui.chat.id, text: "This is a long message that takes all of the room there is beside it. ".repeat(4).trim() })
holds("it is sent", () => last().messageId !== known && last().can.includes("readers"))
point(last().messageId)
holds("they find a place there too", () => strip() !== null)
const place = strip().mapToItem(null, 0, 0)
hand.check("inside of the window", place.x >= window.width - pane.width && place.y + strip().height <= window.height)
picture("readers-long")
hand.check("own messages are known", own().length > 1)
