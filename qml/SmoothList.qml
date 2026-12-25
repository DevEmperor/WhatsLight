import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// List that scrolls in even steps with a mouse wheel and keeps its rows for reuse
ListView {
    id: list

    clip: true
    reuseItems: true
    cacheBuffer: 400
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ThinScrollBar {}

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse
        onWheel: event => {
            const lowest = list.originY + Math.max(0, list.contentHeight - list.height)
            const from = glide.running ? glide.to : list.contentY
            glide.to = Math.max(list.originY, Math.min(lowest, from - event.angleDelta.y / 120 * 100))
            glide.restart()
        }
    }
    NumberAnimation { id: glide; target: list; property: "contentY"; duration: 130; easing.type: Easing.OutCubic }
}
