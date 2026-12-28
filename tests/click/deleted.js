// Messages somebody deleted for everyone can be shown again
const deleted = () => { for (let at = 0; at < Core.timeline.count; ++at) { const one = pane.view.itemAtRow(at); if (one && one.message && one.message.extra.deleted) return one.message } return null }
const shows = () => { const one = deleted(); return !!one && one.extra.deleted.shown }

open("Emma Clarke")
seek("This message was deleted")
holds("it is hidden at first", () => deleted() && !shows())
picture("deleted-hidden")
click("Show", 300)
holds("it is there again", () => shows() && deleted().text.startsWith("Did I leave my umbrella"))
sees("says that it was deleted", "Deleted · ")
holds("nobody can answer it", () => !["reply", "react", "forward", "star"].some(what => deleted().can.includes(what)))
holds("but it can be copied", () => deleted().can.includes("copy"))
picture("deleted-shown")

// It stays while something else happens in the chat
hand.type("On my way")
hand.press("Return")
answered()
seek("Did I leave my umbrella")
holds("it is still there", shows)
click("Hide", 300)
holds("hidden again", () => deleted() && !shows())
gone("Did I leave my umbrella")
sees("This message was deleted")

// The menu has little to offer for it, and no line above or below that
const menus = []
Ui.menuRequested.connect(entries => menus.push(entries))
hand.clickOn("This message was deleted", true)
hand.wait(400)
picture("deleted-menu")
hand.press("Escape")
hand.wait(200)
hand.check("nothing to copy as an image", menus.length === 1 && !menus[0].some(entry => entry.text === "Copy as image"))

// The menu does the same
choose("This message was deleted", "Show deleted message", 300)
holds("from the menu as well", shows)
choose("Did I leave my umbrella", "Hide deleted message", 300)
holds("and back", () => !shows())

// Of an own answer nothing stays, neither what it quoted nor the reactions
const messageWhere = test => { for (let at = 0; at < Core.timeline.count; ++at) { const one = pane.view.itemAtRow(at); if (one && one.message && test(one.message)) return one.message } return null }
seek("Ha, I know exactly what you mean")
const mine = messageWhere(one => one.text === "Ha, I know exactly what you mean").messageId
const answer = () => messageWhere(one => one.messageId === mine)
Core.send({ do: "react", message: mine, emoji: "👍" })
holds("an answer with a reaction", () => answer().quoteId !== "" && answer().reactions !== "")
Core.send({ do: "delete", messages: [mine], everyone: true })
holds("deleted without its quote and reaction", () => answer().text === "You deleted this message" && answer().quoteId === "" && answer().reactions === "")
picture("deleted-own")

// A picture opens on its own, since the album of the chat does not have it any more
open("City choir")
seek("This message was deleted")
click("Show", 400)
holds("the picture is there", () => shows() && deleted().media.length > 0)
seek("Is this the right hall?")
picture("deleted-picture")
Ui.viewerRequested(deleted().messageId)
const viewer = find(window.contentItem, "openMessage")
holds("it opens", () => viewer.visible && viewer.items.length === 1 && !viewer.shared)
hand.wait(300)
picture("deleted-viewer")
hand.press("Escape")
holds("and closes", () => !viewer.visible)
