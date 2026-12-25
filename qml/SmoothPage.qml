import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Page that scrolls in the same even steps as SmoothList. A click right after the wheel counts, which it does not while a
// Flickable rolls by itself
Flickable {
    id: page

    clip: true
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ThinScrollBar {}

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse
        onWheel: event => {
            const from = glide.running ? glide.to : page.contentY
            glide.to = Math.max(0, Math.min(page.contentHeight - page.height, from - event.angleDelta.y / 120 * 100))
            glide.restart()
        }
    }
    NumberAnimation { id: glide; target: page; property: "contentY"; duration: 130; easing.type: Easing.OutCubic }
}
