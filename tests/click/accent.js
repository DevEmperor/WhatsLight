// The colour of one's own instead of the green one, for everything
const shade = colour => String(colour)
const green = shade(Theme.accent)
Ui.go("settings")
Ui.push("settings", { name: "chats" })
click("Accent color", 300)
opened()
picture("accent-dialog")
hand.check("green is chosen", Core.state.settings.accent === "")

const looked = (item, right) => { if (right(item)) return item; for (const child of item.children || []) { const found = looked(child, right); if (found) return found } return null }
const swatch = name => looked(window.contentItem, item => item.picked !== undefined && item.name === name)
const press = item => { const at = item.mapToItem(null, item.width / 2, item.height / 2); hand.click(at.x, at.y); hand.wait(300) }
press(swatch("Red"))
holds("red is kept", () => Core.state.settings.accent === Looks.accents.find(accent => accent.name === "Red").key)
hand.check("the accent is red", Theme.accent.r > 0.75 && Theme.accent.g < 0.45 && Theme.accent.b < 0.45)
hand.check("links are red", Theme.link.r > Theme.link.g + 0.2 && Theme.link.r > Theme.link.b + 0.2)
hand.check("own messages are red", Theme.bubbleOutgoing.r > Theme.bubbleOutgoing.g)
picture("accent-red-dialog")

// Mixes one
press(swatch("Your own color"))
const field = looked(window.contentItem, item => item.maximumLength === 7)
hand.check("a field for the number", !!field)
// In a low window the dialog scrolls
hand.wheel(window.width / 2, window.height / 2, -10)
hand.wait(600)
press(field)
hand.press("Ctrl+A")
hand.type("#2255ee")
holds("the number is taken", () => Core.state.settings.accent === "#2255ee")
const dialogItem = looked(window.contentItem, item => item.maximumLength === 7).parent
const hues = dialogItem.children[1]
const at = hues.mapToItem(null, hues.width * 0.12, hues.height / 2)
hand.click(at.x, at.y)
holds("the bar changes the hue", () => { const now = Qt.color(Core.state.settings.accent); return now.r > now.b + 0.4 })
picture("accent-mixed")
hand.press("Escape")
hand.wait(300)
Ui.pop()

// Every colour stays readable on white and on dark
const loud = colour => { const part = [colour.r, colour.g, colour.b].map(one => one <= 0.03928 ? one / 12.92 : Math.pow((one + 0.055) / 1.055, 2.4)); return 0.2126 * part[0] + 0.7152 * part[1] + 0.0722 * part[2] }
const apart = (a, b) => { const one = loud(a), two = loud(b); return (Math.max(one, two) + 0.05) / (Math.min(one, two) + 0.05) }
for (const accent of Looks.accents.map(accent => accent.key).concat("#ffff00", "#000000", "#ffffff", "#00ff00")) {
    Ui.set("accent", accent)
    hand.wait(60)
    const name = accent || "green"
    hand.check("links on the page with " + name, apart(Theme.link, Theme.surface) >= 4.4)
    hand.check("text on the accent with " + name, apart(Theme.contentOnAccent, Theme.accent) >= 2.6)
    hand.check("text on own messages with " + name, apart(Theme.content, Theme.bubbleOutgoing) >= 7)
}
Ui.set("accent", "")
holds("and green again", () => shade(Theme.accent) === green)
