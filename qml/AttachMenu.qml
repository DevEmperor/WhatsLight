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
        case "poll": Ui.dialog("poll"); break
        case "location": Ui.dialog("location"); break
        }
    }

    padding: 8
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent
    enter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 90 } }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 80 } }
    background: Card {}
    contentItem: Column {
        Repeater {
            model: [
                { kind: "document", icon: "document-filled", colour: "#7f66ff", text: qsTr("Document") },
                { kind: "photos", icon: "images-filled", colour: "#007bfc", text: qsTr("Photos & videos") },
                { kind: "audio", icon: "headphones", colour: "#fa6533", text: qsTr("Audio") },
                { kind: "poll", icon: "poll-filled", colour: "#ffb938", text: qsTr("Poll") },
                { kind: "location", icon: "location-filled", colour: "#1fa855", text: qsTr("Location") }
            ]
            Item {
                id: entry
                required property var modelData
                width: 212
                height: 40
                Rectangle { anchors.fill: parent; radius: 8; color: Theme.surfaceHighlight; visible: hover.hovered }
                Icon { x: 12; anchors.verticalCenter: parent.verticalCenter; iconName: entry.modelData.icon; size: 22; color: entry.modelData.colour }
                Label { x: 46; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData.text; size: 14.5 }
                HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: menu.choose(entry.modelData.kind) }
            }
        }
    }

    FileDialog {
        id: files
        property string kind
        title: kind === "photos" ? qsTr("Photos & videos") : kind === "audio" ? qsTr("Audio") : qsTr("Documents")
        fileMode: FileDialog.OpenFiles
        nameFilters: kind === "photos" ? [qsTr("Photos and videos (%1)").arg("*.jpg *.jpeg *.png *.webp *.gif *.bmp *.heic *.avif *.mp4 *.mov *.mkv *.webm *.3gp *.m4v")]
                     : kind === "audio" ? [qsTr("Audio (%1)").arg("*.mp3 *.ogg *.opus *.m4a *.aac *.wav *.flac")] : []
        onAccepted: Ui.filesRequested(Desktop.localFiles(selectedFiles), kind === "document")
    }
}
