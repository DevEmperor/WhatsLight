// A link that only looks like another site: label in the bubble and a question before it opens
const browsed = []
Core.happened.connect((name, data) => { if (name === "browse") browsed.push(data.url) })

open("~Alex")
sees("the bubble says so", "Suspicious link")
hand.wait(300)
picture("links-label")
const bubble = pane.view.itemAtRow(pane.view.source.count - 1)
holds("a screen reader says so too", () => Ui.spoken(bubble.message).includes("Suspicious link"))

// Clicks the first link of the bubble
const words = find(bubble, "selectionColor")
const press = () => {
    for (let y = 4; y < words.height; y += 8)
        for (let x = 2; x < words.width; x += 6)
            // Not at its very edge, where the pointer may be beside it
            if (words.linkAt(x, y).startsWith("https://") && words.linkAt(x + 6, y + 6).startsWith("https://")) {
                const at = words.mapToItem(null, x + 3, y + 3)
                return hand.click(at.x, at.y)
            }
    hand.check("a link to click", false)
}
press()
opened()
picture("links-question")
sees("it asks first", "This link contains unusual characters")
hand.press("Return")
gone("Enter does not open it", "This link contains unusual characters")
hand.check("nothing was opened", browsed.length === 0)

press()
opened()
click("Open link")
holds("it opens when wanted", () => browsed.length === 1 && browsed[0].startsWith("https://xn--"))

// Honest links open at once
open("Weekend hike 🥾")
Core.send({ do: "open_link", link: "https://example.org/über" })
holds("no question for an honest link", () => browsed.length === 2)
hand.check("and no dialog", Ui.covers === 0)
