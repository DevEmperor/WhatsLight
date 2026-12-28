// What a message said before it was edited
const said = text => { for (let at = 0; at < Core.timeline.count; ++at) { const one = pane.view.itemAtRow(at); if (one && one.message && one.message.text && one.message.text.startsWith(text)) return one.message } return null }
open("Emma Clarke")
const text = "Can you send me the address again?"
seek(text)
choose(text, "Edit history", 600)
opened()
sees("Edit history")
picture("versions")
hand.press("Escape")
holds("closed again", () => Ui.covers === 0)

// The own message keeps what it said as well
hand.type("See you at sevn")
hand.press("Return")
answered()
const id = last().messageId
Core.send({ do: "edit", chat: Ui.chat.id, message: id, text: "See you at seven" })
holds("it was edited", () => last().edited && last().text === "See you at seven")
holds("and has a history", () => last().can.includes("versions"))
const shown = []
Core.happened.connect((name, data) => { if (name === "versions") shown.push(data) })
Core.send({ do: "versions", message: id })
holds("with both versions", () => shown.length === 1 && shown[0].versions.length === 2)
picture("versions-own")
