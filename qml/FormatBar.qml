import QtQuick
import WhatsLight

// Formatting for the selected text, right above it
Item {
    id: bar

    // "bold", "italic", "strike", "code", "block", "numbers", "bullets" or "quote"
    signal chosen(string kind)

    width: row.width + 12
    height: 44

    Card { anchors.fill: parent; radius: 12 }
    MouseArea { anchors.fill: parent }
    Row {
        id: row
        anchors.centerIn: parent
        Repeater {
            model: [
                { kind: "bold", icon: "bold", text: qsTr("Bold") }, { kind: "italic", icon: "italic", text: qsTr("Italic") },
                { kind: "strike", icon: "strike", text: qsTr("Strikethrough") }, { kind: "code", icon: "code", text: qsTr("Code") },
                { kind: "numbers", icon: "list-numbered", text: qsTr("Numbered list") }, { kind: "bullets", icon: "list", text: qsTr("Bulleted list") },
                { kind: "quote", icon: "quote", text: qsTr("Quote") }
            ]
            IconButton {
                required property var modelData
                width: 36
                height: 36
                focusPolicy: Qt.NoFocus
                iconName: modelData.icon
                iconSize: 20
                hint: modelData.text
                onClicked: bar.chosen(modelData.kind)
            }
        }
    }
}
