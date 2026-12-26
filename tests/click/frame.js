// The title bar of WhatsLight's own
const bar = find(window.contentItem, "inUse") && Array.from(window.contentItem.children).find(item => item.frame && item.large !== undefined)
// Everything lies a tiny bit off the grid, see Theme.nudge
const nav = () => Math.round(find(window.contentItem, "composer").mapToItem(null, 0, 0).y)
hand.check("usually there is none", !bar.visible && nav() === 0)

Ui.set("own_frame", true)
holds("it can be switched on", () => bar.visible && (window.flags & Qt.FramelessWindowHint) !== 0)
holds("everything else moves down", () => nav() === bar.height)
open("Emma Clarke")
hand.wait(400)
picture("frame")

hand.click(window.width - 66, 17)
holds("it makes the window large", () => bar.large)
hand.wait(400)
hand.click(window.width - 66, 17)
holds("and small again", () => !bar.large)

Ui.set("own_frame", false)
holds("the system takes over again", () => !bar.visible && (window.flags & Qt.FramelessWindowHint) === 0 && nav() === 0)
