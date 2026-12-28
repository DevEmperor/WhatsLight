import QtQuick
import WhatsLight

// For what covers the chats, such as a photo: it fades in, and when it closes its ground fades out. By then it is empty,
// so this takes its place, and nothing has to wait until it is gone.
Rectangle {
    id: curtain

    required property Item of

    anchors.fill: of
    visible: opacity > 0
    opacity: 0

    Connections {
        target: curtain.of
        function onVisibleChanged() {
            if (curtain.of.visible) {
                away.stop()
                curtain.opacity = 0
                entrance.restart()
            } else if (Theme.lively) {
                entrance.complete()
                away.restart()
            }
        }
    }
    // The ground it had, not the one of nothing
    Binding { curtain.color: curtain.of.color; when: curtain.of.visible; restoreMode: Binding.RestoreNone }
    Entrance { id: entrance; item: curtain.of; time: 120 }
    NumberAnimation { id: away; target: curtain; property: "opacity"; from: 1; to: 0; duration: 110 }
}
