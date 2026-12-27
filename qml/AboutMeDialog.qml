import QtQuick
import WhatsLight

// The line everybody sees below your name, with an emoji and an end if wanted
Dialog {
    id: dialog

    property var given: ({}) // {text}
    property string emoji
    property int seconds: 0
    property bool picking: false
    readonly property var times: [
        { label: qsTr("Always"), seconds: 0 }, { label: qsTr("1 hour"), seconds: 3600 }, { label: qsTr("8 hours"), seconds: 28800 },
        { label: qsTr("1 day"), seconds: 86400 }, { label: qsTr("1 week"), seconds: 604800 }
    ]

    title: qsTr("About")
    confirm: qsTr("Save")
    ready: field.text.trim() !== "" || emoji !== ""
    onAboutToShow: { field.text = given.text || ""; field.forceActiveFocus() }
    onConfirmed: Core.send({ do: "about", text: field.text.trim(), emoji: emoji, seconds: seconds })

    Item {
        width: parent.width
        height: 44
        IconButton { visible: !dialog.emoji; anchors.verticalCenter: parent.verticalCenter; x: -8; iconName: "emoji"; hint: qsTr("Add an emoji"); fill: dialog.picking ? Theme.surfaceHighlight : "transparent"; onClicked: dialog.picking = !dialog.picking }
        Label {
            visible: dialog.emoji
            anchors.verticalCenter: parent.verticalCenter
            text: dialog.emoji
            size: 22
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Remove %1").arg(dialog.emoji)
            Accessible.onPressAction: remove()
            function remove() { dialog.emoji = ""; dialog.picking = false }
            TapHandler { onTapped: parent.remove() }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
        }
        LineField { id: field; x: 40; width: parent.width - x; maximumLength: 139; placeholderText: qsTr("What others can read about you"); onAccepted: dialog.accept() }
    }
    EmojiGrid { width: parent.width; height: 300; visible: dialog.picking; onVisibleChanged: if (visible) focusSearch(); onChosen: emoji => { dialog.emoji = emoji; dialog.picking = false; field.forceActiveFocus() } }
    Label { topPadding: 8; text: qsTr("Show it for"); size: 14; dim: true }
    Flow {
        width: parent.width
        spacing: 8
        Repeater {
            model: dialog.times
            FilterChip { required property var modelData; text: modelData.label; chosen: dialog.seconds === modelData.seconds; onClicked: dialog.seconds = modelData.seconds }
        }
    }
}
