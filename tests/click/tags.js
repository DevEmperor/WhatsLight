// Tags of one's own: put on a message, a new one, the page of a tag, on several messages at once, and gone again
const said = text => { for (let at = 0; at < Core.timeline.count; ++at) { const one = pane.view.itemAtRow(at); if (one && one.message && one.message.text && one.message.text.startsWith(text)) return one.message } return null }
const all = () => Core.state.keep.marks
// The names of the tags of a message, also while it is out of sight
const marks = id => Core.timeline.tagsOf(id).map(tag => (all().find(mark => mark.id === tag) || {}).name)
open("Weekend hike 🥾")
until(() => { if (!said("Perfect. I booked")) hand.wheel(window.width - 200, 300, 1); return said("Perfect. I booked") })
const plan = said("Perfect. I booked").messageId
holds("the message has two tags", () => marks(plan).length === 2)
seek("Trips")
sees("Trips")
tidy("the tags have their own room")
picture("tag-bubble")
// An answer has the same words, so this looks for the message itself
until(() => { if (!said("I'm in too")) hand.wheel(window.width - 200, 300, 1); return said("I'm in too") })
const early = said("I'm in too").messageId
chooseOwn(early, "Tag", 400)
picture("tag-menu")
click("To pay", 500)
holds("the second tag is on it", () => marks(early).includes("To pay"))
chooseOwn(early, "Tag", 400)
click("To pay", 500)
holds("and off again", () => !marks(early).includes("To pay"))

chooseOwn(early, "Tag", 400)
click("New tag", 400)
opened()
hand.type("Important")
hand.wait(300)
picture("tag-dialog")
hand.press("Return")
holds("a new tag that is on the message", () => marks(early).includes("Important"))
holds("three tags", () => all().length === 3)

// A click on a tag lists its messages from all chats
const trips = all().find(mark => mark.name === "Trips")
Ui.showKept(trips.id)
hand.wait(600)
holds("three messages from two chats", () => Core.starred.count === 3)
picture("tag-page")

// Several at once
Ui.selecting = true
hand.wait(300)
Ui.select(plan)
Ui.select(early)
hand.wait(400)
picture("tag-selection")
hand.check("the button for it", hand.clickOn("Tag"))
hand.wait(400)
click("To pay", 600)
holds("one of them had it already, now both have it", () => marks(plan).includes("To pay") && marks(early).includes("To pay"))
Ui.stopSelecting()

const important = all().find(mark => mark.name === "Important").id
Core.send({ do: "delete_mark", id: important })
holds("the tag is gone, the message stays", () => all().length === 2 && !Core.timeline.tagsOf(early).includes(important) && Core.timeline.rowOf(early) >= 0)
