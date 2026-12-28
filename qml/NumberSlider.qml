import QtQuick
import WhatsLight

// A number to drag. It counts when the knob is let go, until then only "shown" follows the pointer.
Item {
    id: slider

    // Named as screen readers want them
    property real value: 0
    property real minimumValue: 0
    property real maximumValue: 10
    property real stepSize: 1
    readonly property real shown: isNaN(moved) ? value : moved
    property real moved: NaN
    signal picked(real value)

    function take(number) {
        const wanted = Math.max(minimumValue, Math.min(maximumValue, Math.round(number / stepSize) * stepSize))
        if (wanted === value)
            return moved = NaN
        // Until whoever uses it has answered
        moved = wanted
        picked(wanted)
    }

    onValueChanged: if (!area.pressed) moved = NaN

    implicitHeight: 28
    activeFocusOnTab: true
    Accessible.role: Accessible.Slider
    Accessible.focusable: true
    Accessible.onIncreaseAction: take(shown + stepSize)
    Accessible.onDecreaseAction: take(shown - stepSize)
    Keys.onLeftPressed: take(shown - stepSize)
    Keys.onRightPressed: take(shown + stepSize)
    Keys.onPressed: event => {
        if (event.key !== Qt.Key_Home && event.key !== Qt.Key_End)
            return
        take(event.key === Qt.Key_Home ? minimumValue : maximumValue)
        event.accepted = true
    }

    Rectangle {
        id: line
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
        height: 4
        radius: 2
        color: Theme.outline
        Rectangle { width: knob.x + knob.width / 2; height: parent.height; radius: 2; color: Theme.accent; visible: slider.shown > slider.minimumValue }
    }
    Rectangle {
        id: knob
        // It stays inside of the line at both ends
        readonly property real way: slider.width - width
        x: way * (slider.shown - slider.minimumValue) / (slider.maximumValue - slider.minimumValue)
        anchors.verticalCenter: parent.verticalCenter
        width: 18
        height: 18
        radius: 9
        color: Theme.accent
        scale: area.pressed ? 1.2 : 1
        Behavior on scale { NumberAnimation { duration: Theme.time(90) } }
        Rectangle {
            anchors { fill: parent; margins: -4 }
            radius: width / 2
            color: "transparent"
            visible: slider.activeFocus && !area.pressed
            border { width: 2; color: Theme.accent }
        }
    }
    MouseArea {
        id: area
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        // Otherwise the page below would scroll with it
        preventStealing: true
        function follow(x) {
            const part = Math.max(0, Math.min(1, (x - knob.width / 2) / knob.way))
            slider.moved = slider.minimumValue + Math.round(part * (slider.maximumValue - slider.minimumValue) / slider.stepSize) * slider.stepSize
        }
        onPressed: mouse => { slider.forceActiveFocus(Qt.MouseFocusReason); follow(mouse.x) }
        onPositionChanged: mouse => follow(mouse.x)
        onReleased: slider.take(slider.moved)
        onCanceled: slider.moved = NaN
    }
}
