import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Shows chosen files over the chat before they are sent
Rectangle {
    id: panel

    property var files: [] // [{path, name, size, picture, video}]
    property bool documents: false
    property int current: 0
    property bool once: false
    readonly property var file: files[Math.min(current, files.length - 1)] || null
    readonly property bool pictures: !documents && files.every(file => file.picture || file.video)
    signal finished()

    function add(paths, asDocuments) {
        documents = files.length ? documents : asDocuments
        const known = files.map(file => file.path)
        files = files.concat(paths.filter(path => !known.includes(path)).map(path => Object.assign({ path: path }, Desktop.describe(path))))
        caption.forceActiveFocus()
    }
    function send() {
        if (!files.length)
            return
        Desktop.sendFiles({
            do: "send_files", chat: Ui.chat.id, paths: files.map(file => file.path), documents: documents, view_once: once && pictures,
            caption: caption.text.trim(), reply: Ui.reply ? { id: Ui.reply.id } : undefined
        })
        Ui.reply = null
        close()
    }
    function close() {
        files = []
        current = 0
        once = false
        caption.clear()
        finished()
    }

    visible: files.length > 0
    color: Theme.dark ? Theme.surface : Theme.surfaceEmphasized
    Keys.onEscapePressed: close()
    MouseArea { anchors.fill: parent }

    IconButton { x: 14; y: 12; iconName: "close"; hint: qsTr("Cancel"); onClicked: panel.close() }
    Label { anchors.horizontalCenter: parent.horizontalCenter; y: 22; width: Math.min(implicitWidth, parent.width - 140); text: panel.file ? panel.file.name : ""; size: 15; dim: true }

    Item {
        anchors { top: parent.top; topMargin: 64; left: parent.left; right: parent.right; bottom: captionBox.top; bottomMargin: 20; leftMargin: 40; rightMargin: 40 }
        Image {
            anchors.fill: parent
            visible: !!panel.file && panel.file.picture
            source: visible ? Pictures.whole(panel.file.path) : ""
            sourceSize: Qt.size(Math.max(1, width) * Screen.devicePixelRatio, Math.max(1, height) * Screen.devicePixelRatio)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }
        Column {
            anchors.centerIn: parent
            visible: !!panel.file && !panel.file.picture
            spacing: 14
            Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: panel.file && panel.file.video ? "video-filled" : "document-filled"; size: 96; color: Theme.contentDisabled }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: panel.file ? panel.file.name : ""; size: 18 }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: panel.file ? panel.file.size : ""; size: 14; dim: true }
        }
    }

    Rectangle {
        id: captionBox
        anchors { horizontalCenter: parent.horizontalCenter; bottom: strip.top; bottomMargin: 16 }
        width: Math.min(parent.width - 80, 650)
        height: 48
        radius: 24
        color: Theme.composer
        TextField {
            id: caption
            anchors { left: parent.left; leftMargin: 20; right: onceButton.left; top: parent.top; bottom: parent.bottom }
            background: null
            padding: 0
            verticalAlignment: TextInput.AlignVCenter
            placeholderText: qsTr("Add a caption")
            placeholderTextColor: Theme.contentDim
            color: Theme.content
            selectionColor: Theme.selection
            font.pointSize: Theme.points(15)
            onAccepted: panel.send()
        }
        IconButton {
            id: onceButton
            anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
            visible: panel.pictures
            width: visible ? 40 : 0
            iconName: "view-once"
            tint: panel.once ? Theme.accent : Theme.contentDim
            hint: panel.once ? qsTr("Can be opened once") : qsTr("View once")
            onClicked: panel.once = !panel.once
        }
    }

    Item {
        id: strip
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 92
        Rectangle { width: parent.width; height: 1; color: Theme.divider }
        ListView {
            anchors { left: parent.left; right: send.left; margins: 20; verticalCenter: parent.verticalCenter }
            height: 56
            orientation: ListView.Horizontal
            spacing: 8
            model: panel.files
            clip: true
            delegate: Rectangle {
                id: small
                required property var modelData
                required property int index
                width: 56
                height: 56
                radius: 10
                color: Theme.bubbleOverlay
                border { width: panel.current === index ? 3 : 0; color: Theme.accent }
                Image { anchors { fill: parent; margins: 3 } visible: small.modelData.picture; source: visible ? Pictures.file(small.modelData.path, Math.round(8 * Screen.devicePixelRatio)) : ""; sourceSize: Qt.size(50 * Screen.devicePixelRatio, 50 * Screen.devicePixelRatio); asynchronous: true }
                Icon { anchors.centerIn: parent; visible: !small.modelData.picture; iconName: small.modelData.video ? "video-filled" : "document-filled" }
                Rectangle {
                    anchors { right: parent.right; top: parent.top; margins: 2 }
                    width: 18
                    height: 18
                    radius: 9
                    visible: smallHover.hovered
                    color: Qt.rgba(0, 0, 0, 0.6)
                    Icon { anchors.centerIn: parent; iconName: "close"; size: 13; color: "white" }
                    TapHandler { onTapped: { const left = panel.files.filter((_, at) => at !== small.index); left.length ? panel.files = left : panel.close() } }
                }
                HoverHandler { id: smallHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: panel.current = small.index }
            }
        }
        IconButton {
            id: send
            anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter }
            width: 56
            height: 56
            fill: Theme.accent
            tint: Theme.contentOnAccent
            iconName: "send"
            hint: qsTr("Send")
            onClicked: panel.send()
        }
    }
    DropArea { anchors.fill: parent; onEntered: drag => drag.accepted = drag.hasUrls; onDropped: event => panel.add(Desktop.localFiles(event.urls), panel.documents) }
}
