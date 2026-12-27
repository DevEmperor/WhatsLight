import QtQuick
import QtQuick.Dialogs
import WhatsLight

// Makes a sticker from a picture: choose, cut out, draw, send or keep
Dialog {
    id: dialog

    property var given: ({}) // {path}
    property bool transparent: true
    property string emoji: "😀"
    readonly property bool chosen: tools.path !== ""

    function make(chat) {
        const path = tools.save(true)
        Core.send({ do: "make_sticker", path: path, transparent: transparent, emojis: [emoji], chat: chat || undefined, reply: chat && Ui.reply ? { id: Ui.reply.id } : undefined })
        if (chat)
            Ui.reply = null
        close()
    }
    function start(path) {
        tools.path = path
        tools.mode = ""
        tools.choose("crop")
    }

    title: qsTr("New sticker")
    wide: 560
    confirm: chosen ? qsTr("Send") : ""
    ready: chosen && !!Ui.chat && !Ui.chat.closed
    onOpened: if (given.path) start(given.path)
    onConfirmed: make(Ui.chat.id)

    Item {
        width: parent.width
        height: Math.max(260, Math.min(460, (dialog.parent ? dialog.parent.height : 800) - 300))
        PictureTools { id: tools; anchors.fill: parent; square: true; visible: dialog.chosen }
        Rectangle {
            anchors.fill: parent
            visible: !dialog.chosen
            radius: 12
            color: "transparent"
            border { width: 1; color: Theme.outline }
            Column {
                anchors.centerIn: parent
                spacing: 16
                Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: "sticker"; size: 56; color: Theme.contentDisabled }
                Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Choose a picture or drop one here"); size: 15; dim: true }
                PushButton { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Choose picture"); onClicked: files.open() }
            }
            DropArea {
                anchors.fill: parent
                onEntered: drag => drag.accepted = drag.hasUrls
                onDropped: event => { const paths = Desktop.localFiles(event.urls); if (paths.length && Desktop.describe(paths[0]).picture) dialog.start(paths[0]) }
            }
        }
    }
    Item {
        width: parent.width
        height: 56
        visible: dialog.chosen
        Row {
            anchors.verticalCenter: parent.verticalCenter
            spacing: 8
            Label { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Emoji"); size: 14.5; dim: true }
            Repeater {
                model: ["😀", "😂", "❤️", "👍", "🎉", "😢", "😡", "🐱"]
                Rectangle {
                    id: mood
                    required property string modelData
                    width: 34
                    height: 34
                    radius: 17
                    activeFocusOnTab: true
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData
                    Accessible.checked: dialog.emoji === modelData
                    Accessible.onPressAction: dialog.emoji = modelData
                    Keys.onSpacePressed: dialog.emoji = modelData
                    border { width: activeFocus ? 2 : 0; color: Theme.accent }
                    color: dialog.emoji === modelData ? Theme.accentDim : moodHover.hovered ? Theme.surfaceHighlight : "transparent"
                    Text { anchors.centerIn: parent; text: mood.modelData; font.pointSize: Theme.points(18); renderType: Text.NativeRendering }
                    HoverHandler { id: moodHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: dialog.emoji = mood.modelData }
                }
            }
        }
        IconButton { anchors { right: parent.right; verticalCenter: parent.verticalCenter } iconName: "star"; hint: qsTr("Only add to favorites"); onClicked: dialog.make("") }
    }
    Choice { visible: dialog.chosen; box: true; text: qsTr("Keep transparent parts"); checked: dialog.transparent; onClicked: dialog.transparent = !dialog.transparent }

    FileDialog {
        id: files
        parentWindow: Ui.window
        title: qsTr("Choose picture")
        nameFilters: [qsTr("Pictures (%1)").arg("*.jpg *.jpeg *.png *.webp *.bmp *.avif *.heic")]
        onAccepted: { const paths = Desktop.localFiles([selectedFile]); if (paths.length) dialog.start(paths[0]) }
    }
}
