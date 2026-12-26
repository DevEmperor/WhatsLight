import QtQuick
import WhatsLight

// A shortcut like "Ctrl+Shift+N", each key on its own cap
Row {
    id: caps

    property string keys
    readonly property var names: ({ Up: "↑", Down: "↓", Return: qsTr("Enter") })

    spacing: 4
    Accessible.role: Accessible.StaticText
    Accessible.name: keys

    Repeater {
        // "Ctrl++" is Ctrl and +
        model: caps.keys ? caps.keys.split(/\+(?=.)/) : []
        Rectangle {
            id: cap
            required property string modelData
            width: Math.max(26, words.implicitWidth + 12)
            height: 24
            radius: 6
            color: Theme.surfaceHighlight
            Label { id: words; anchors.centerIn: parent; text: caps.names[cap.modelData] || cap.modelData; size: 12 }
        }
    }
}
