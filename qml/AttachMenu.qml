import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Dialogs
import WhatsLight

// What can be sent besides text
Popup {
    id: menu

    function choose(kind) {
        close()
        switch (kind) {
        case "document":
        case "photos":
        case "audio":
            files.kind = kind
            files.open()
            break
        case "camera": Ui.dialog("camera"); break
        case "contact": Ui.dialog("sendContacts"); break
        case "poll": Ui.dialog("poll"); break
        case "quiz": Ui.dialog("poll", { quiz: true }); break
        case "event": Ui.dialog("newEvent"); break
        case "location": Ui.dialog("location"); break
        case "sticker": Ui.dialog("newSticker"); break
        }
    }

    padding: 8
    focus: true
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    closePolicy: Popup.CloseOnEscape
    PressOutside { id: outside; active: menu.visible; inside: menu.background; onPressed: menu.close() }
    // The button it belongs to
    function toggle() { if (!outside.closing) visible ? close() : open() }
    transformOrigin: Popup.BottomLeft
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.time(90) }
        NumberAnimation { property: "scale"; from: 0.9; to: 1; duration: Theme.time(130); easing.type: Easing.OutCubic }
    }
    background: Card {}
    onOpened: rows.itemAt(0).forceActiveFocus()
    contentItem: Column {
        Accessible.role: Accessible.PopupMenu
        Repeater {
            id: rows
            model: [
                { kind: "document", icon: "document-filled", colour: "#7f66ff", text: qsTr("Document") },
                { kind: "photos", icon: "images-filled", colour: "#007bfc", text: qsTr("Photos & videos") },
                { kind: "camera", icon: "camera-filled", colour: "#ff2e74", text: qsTr("Camera") },
                { kind: "audio", icon: "headphones", colour: "#fa6533", text: qsTr("Audio") },
                { kind: "contact", icon: "person-filled", colour: "#009de2", text: qsTr("Contact") },
                { kind: "poll", icon: "poll-filled", colour: "#ffb938", text: qsTr("Poll") },
                { kind: "quiz", icon: "quiz", colour: "#a15de0", text: qsTr("Quiz") },
                { kind: "event", icon: "calendar-filled", colour: "#ff2e74", text: qsTr("Event") },
                { kind: "location", icon: "location-filled", colour: "#1fa855", text: qsTr("Location") },
                { kind: "sticker", icon: "sticker", colour: "#02a698", text: qsTr("New sticker") }
            ]
            Item {
                id: entry
                required property var modelData
                required property int index
                property bool walked: false // shows where the keys are, but not before one was pressed
                function walk(step) {
                    const next = rows.itemAt((index + step + rows.count) % rows.count)
                    next.walked = true
                    next.forceActiveFocus()
                }
                width: 212
                height: 40
                Accessible.role: Accessible.MenuItem
                Accessible.name: modelData.text
                Accessible.onPressAction: menu.choose(modelData.kind)
                Keys.onUpPressed: walk(walked ? -1 : 0)
                Keys.onDownPressed: walk(walked ? 1 : 0)
                Keys.onReturnPressed: menu.choose(modelData.kind)
                Rectangle { anchors.fill: parent; radius: 8; color: Theme.surfaceHighlight; visible: hover.hovered || entry.activeFocus && entry.walked }
                Icon { x: 12; anchors.verticalCenter: parent.verticalCenter; iconName: entry.modelData.icon; size: 22; color: entry.modelData.colour }
                Label { x: 46; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData.text; size: 14.5 }
                HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: menu.choose(entry.modelData.kind) }
            }
        }
    }

    FileDialog {
        id: files
        parentWindow: Ui.window
        property string kind
        title: kind === "photos" ? qsTr("Photos & videos") : kind === "audio" ? qsTr("Audio") : qsTr("Documents")
        fileMode: FileDialog.OpenFiles
        nameFilters: kind === "photos" ? [qsTr("Photos and videos (%1)").arg("*.jpg *.jpeg *.png *.webp *.gif *.bmp *.heic *.avif *.mp4 *.mov *.mkv *.webm *.3gp *.m4v")]
                     : kind === "audio" ? [qsTr("Audio (%1)").arg("*.mp3 *.ogg *.opus *.m4a *.aac *.wav *.flac")] : []
        onAccepted: Ui.filesRequested(Desktop.localFiles(selectedFiles), kind === "document")
    }
}
