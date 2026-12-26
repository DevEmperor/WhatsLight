// Wheel and touchpad: everything that scrolls starts and ends softly, goes far enough and stays inside its ends
const list = (() => {
    const search = item => {
        if (item.contentY !== undefined && item.count > 8 && item.visible && item.contentHeight > item.height) return item
        for (const child of item.children || []) { const found = search(child); if (found) return found }
        return null
    }
    return search(window.contentItem)
})()
hand.check("the list of chats", !!list)
const x = 250, y = window.height / 2

hand.wheel(x, y, -1)
const far = Math.min(200, list.contentHeight - list.height)
until(() => list.contentY - list.originY >= far - 1)
hand.wait(300)
hand.check("one notch goes " + (list.contentY - list.originY), Math.abs(list.contentY - list.originY - far) < 1.5)

hand.wheel(x, y, 40)
holds("up to the top", () => list.contentY === list.originY)
hand.wheel(x, y, 1)
hand.check("and not beyond", list.contentY === list.originY)

// Fingers: the list goes on by itself after they left
hand.swipe(x, y, -4, 6)
const left = list.contentY
hand.wait(1500)
hand.check("goes on after a swipe, " + left + " to " + list.contentY, list.contentY > left + 20)
hand.wheel(x, y, 40)
holds("back at the top", () => list.contentY === list.originY)

// The messages move with the same motion
open("Weekend hike 🥾")
pane.view.showEnd()
hand.wait(300)
hand.check("at the end", pane.view.atEnd)
const right = window.width - 250
hand.swipe(right, y, 6, 8)
hand.check("the messages move on", pane.view.moving)
holds("and come to rest", () => !pane.view.moving)
hand.check("away from the end", !pane.view.atEnd)
const before = pane.view.visiblePosition
hand.wheel(right, y, 1)
holds("rests", () => !pane.view.moving)
hand.check("the wheel goes up", pane.view.visiblePosition < before || before === 0)
hand.swipe(right, y, -40, 12)
holds("down to the end again", () => pane.view.atEnd)

// The speed is a setting
const go = speed => {
    Ui.set("scroll_speed", speed)
    hand.wait(150)
    const from = list.contentY
    hand.wheel(x, y, -1)
    // It rests once it stood in the same place several times
    let last = from, same = 0
    until(() => { same = list.contentY === last && last !== from ? same + 1 : 0; last = list.contentY; return same > 4 })
    const gone = list.contentY - from
    hand.wheel(x, y, 40)
    until(() => list.contentY === list.originY)
    return gone
}
const slow = go(0.5)
hand.check("half as fast: " + slow, Math.abs(slow - 100) < 1.5)
Ui.set("scroll_speed", 1)
