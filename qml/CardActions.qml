import QtQuick
import WhatsLight

// The line of links at the lower edge of a card. Entries: {text, run, off}
Item {
    id: actions

    property var entries: []

    height: 39

    Rectangle { width: parent.width; height: 1; color: Theme.divider }
    Row {
        y: 1
        Repeater {
            model: actions.entries
            Item {
                id: action
                required property var modelData
                required property int index
                width: actions.width / actions.entries.length
                height: 38
                Accessible.role: Accessible.Button
                Accessible.name: modelData.text
                Accessible.onPressAction: if (!modelData.off) modelData.run(action)
                Rectangle { visible: action.index > 0; width: 1; height: parent.height; color: Theme.divider }
                Label {
                    anchors.centerIn: parent
                    width: Math.min(implicitWidth, parent.width - 16)
                    text: action.modelData.text
                    size: 14
                    strong: true
                    color: Theme.chatLink
                    opacity: action.modelData.off ? 0.5 : 1
                }
                HoverHandler { enabled: !action.modelData.off; cursorShape: Qt.PointingHandCursor }
                TapHandler { enabled: !action.modelData.off && !Ui.selecting; onTapped: action.modelData.run(action) }
            }
        }
    }
}
