// Searching emoji wherever one is chosen: for a reaction, for the line below the name and on a picture
open("Weekend hike 🥾")
const settled = "Then it's settled"
const rowWith = text => {
    for (let at = pane.view.source.count - 1; at >= 0; --at) {
        const row = pane.view.itemAtRow(at)
        if (row && row.message && String(row.message.text).includes(text)) return row
    }
    return null
}
holds("the message is there", () => !!rowWith(settled) && !pane.view.moving)
const more = () => {
    // The first click may only close what is open
    until(() => Ui.covers === 0 && hand.still())
    hand.clickOn(settled, true)
    hand.wait(300)
    click("More reactions", 300)
    opened()
}

// For a reaction one can type at once
more()
sees("a field to search", "Search emoji")
sees("and the groups", "Smileys & People")
picture("emoji-reaction")
hand.type("tomato")
holds("finds it", () => hand.sees("🍅"))
gone("without the others", "😀")
picture("emoji-found")
hand.press("Return")
until(() => Ui.covers === 0)
holds("Enter takes the first", () => rowWith(settled).message.reactions.includes("🍅"))

// The same with a click, and what is not there is said
more()
hand.type("qqqq")
sees("nothing is found", "No emoji found")
picture("emoji-none")
hand.press("Return")
holds("Enter does nothing then", () => Ui.covers === 1)
hand.press("Escape")
holds("Escape empties the field", () => Ui.covers === 1 && !hand.sees("No emoji found"))
hand.type("rocket")
click("🚀", 300)
until(() => Ui.covers === 0)
holds("a click takes it", () => rowWith(settled).message.reactions.includes("🚀"))

// For the line below the name
Ui.go("profile")
hand.wait(400)
click("About", 300)
opened()
click("Add an emoji", 400)
hand.type("coffee")
holds("searches there too", () => hand.sees("☕"))
picture("emoji-about")
hand.press("Return")
holds("and takes it", () => hand.sees("☕") && !hand.sees("Search emoji"))
hand.press("Escape")
