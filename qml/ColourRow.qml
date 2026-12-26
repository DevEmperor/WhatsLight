import QtQuick
import WhatsLight

// Grounds for a status without a picture
Row {
    id: row

    readonly property var colours: ["#1f7a5c", "#54656f", "#7a4fb5", "#b5476b", "#c2622d", "#2d72c2", "#8a7a1f", "#3f3f46"]
    property int chosen: 0
    readonly property color colour: colours[chosen]
    // As WhatsApp sends it, with the opacity in front
    readonly property double number: parseInt("ff" + colours[chosen].slice(1), 16)

    spacing: 10
    Repeater {
        model: row.colours
        Rectangle {
            required property string modelData
            required property int index
            width: 28
            height: 28
            radius: 14
            color: modelData
            border { width: row.chosen === index ? 3 : 0; color: Theme.content }
            Accessible.role: Accessible.RadioButton
            Accessible.name: qsTr("Color %1").arg(index + 1)
            Accessible.checked: row.chosen === index
            Accessible.onPressAction: row.chosen = index
            Keys.onSpacePressed: row.chosen = index
            activeFocusOnTab: true
            Rectangle { anchors { fill: parent; margins: -4 } radius: width / 2; color: "transparent"; border { width: parent.activeFocus ? 2 : 0; color: Theme.accent } }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: row.chosen = parent.index }
        }
    }
}
