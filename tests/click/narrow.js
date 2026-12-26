// The hidden chat list, and what the pointer tells about a chat
const side = find(window.contentItem, "narrow")
const wide = side.width
const settings = () => Core.state.settings

const long = "I found the recipe we talked about, it needs two days in the fridge, so we would have to start on Thursday evening at the latest"
open("Noah Bennett")
hand.type(long)
hand.press("Return")
hand.wait(300)
Ui.closeChat()
hand.wait(500)
hand.move(600, 600)
hand.hoverOn("Noah Bennett")
hand.wait(1300)
picture("narrow-preview")

hand.move(window.width - 100, 300)
hand.press("Alt+H")
holds("the list becomes narrow", () => side.width === 90 && side.narrow)
gone("the names are gone", "Emma Clarke")
hand.wait(300)
picture("narrow")
hand.click(side.x + 45, 200)
holds("a picture opens its chat", () => !!Ui.chat)
hand.move(side.x + 45, 275)
sees("the pointer brings the name back", "Noah Bennett\n")
picture("narrow-hint")

hand.press("Ctrl+F")
holds("the search gets its room", () => side.width > 300)
hand.type("noah")
sees("it finds", "Noah Bennett")
hand.press("Escape")
holds("and the list is narrow again", () => side.width === 90)

Ui.go("settings")
holds("other pages keep their width", () => side.width > 300)
Ui.go("chats")
holds("the chats do not", () => side.width === 90)

hand.click(side.x + 45, 32)
holds("the button brings the list back", () => side.width === wide)

hand.drag(side.x + side.width, 400, side.x + 120, 400)
holds("pulled far to the left it hides", () => side.width === 90 && settings().list_hidden)
hand.drag(side.x + side.width, 400, side.x + 360, 400)
holds("and comes back to the right", () => side.width >= 320 && !settings().list_hidden)
