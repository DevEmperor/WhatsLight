import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Shows chosen files over the chat before they are sent
Rectangle {
    id: panel

    property var files: [] // [{path, name, size, picture, video, caption, from, to, mute, gif}]
    property bool documents: false
    property int current: 0
    property bool once: false
    property bool hd: !!Ui.settings && !!Ui.settings.hd
    readonly property var file: files[Math.min(current, files.length - 1)] || null
    readonly property bool media: !documents && files.every(file => file.picture || file.video)
    readonly property bool editable: !documents && !!file && file.picture && file.ending !== "GIF"
    readonly property bool film: !documents && !!file && file.video
    signal finished()
    // More files are wanted
    signal more()

    function add(paths, asDocuments, text) {
        const first = files.length === 0
        documents = first ? asDocuments : documents
        keep()
        const known = files.map(file => file.path)
        files = files.concat(paths.filter(path => !known.includes(path)).map(path => Object.assign({ caption: "" }, Desktop.describe(path))))
        if (first && files.length && text)
            caption.text = text
        else
            show(first ? 0 : files.length - 1)
        caption.forceActiveFocus()
    }
    function change(at, changes) {
        const next = files.slice()
        next[at] = Object.assign({}, next[at], changes)
        files = next
    }
    // Takes over what was done with the shown file
    function keep() {
        if (!file)
            return
        const at = Math.min(current, files.length - 1)
        const changes = { caption: caption.text }
        if (editable && tools.path) {
            const saved = tools.save()
            if (saved !== file.path)
                Object.assign(changes, { path: saved, original: file.original || file.path })
        }
        change(at, changes)
    }
    function show(at) {
        current = Math.max(0, Math.min(at, files.length - 1))
        caption.text = file ? file.caption : ""
    }
    function open(at) {
        keep()
        show(at)
        caption.forceActiveFocus()
    }
    function remove(at) {
        keep()
        const left = files.filter((_, index) => index !== at)
        if (!left.length)
            return close()
        const next = at < current ? current - 1 : current
        files = left
        show(next)
    }
    function move(from, to) {
        keep()
        const next = files.slice()
        next.splice(to, 0, next.splice(from, 1)[0])
        files = next
        show(to)
    }
    function send() {
        if (!files.length)
            return
        keep()
        Desktop.sendFiles({
            do: "send_files", pane: Core.pane, account: Ui.account, chat: Ui.chat.id, documents: documents, view_once: once && media, hd: hd,
            files: files.map(file => ({ path: file.path, caption: file.caption.trim(), from: file.from || 0, to: file.to || 0, mute: !!file.mute, gif: !!file.gif })),
            reply: Ui.reply ? { id: Ui.reply.id } : undefined
        })
        Ui.reply = null
        close()
    }
    function close() {
        files = []
        current = 0
        once = false
        hd = Qt.binding(() => !!Ui.settings && !!Ui.settings.hd)
        caption.clear()
        tools.mode = ""
        finished()
    }

    visible: files.length > 0
    color: Theme.dark ? Theme.surface : Theme.surfaceEmphasized
    Keys.onEscapePressed: tools.mode ? tools.settle() : close()
    // The messages below get no click, whatever button it is
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons }

    IconButton { x: 14; y: 12; z: 1; iconName: "close"; hint: qsTr("Cancel"); onClicked: panel.close() }
    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 22
        width: Math.min(implicitWidth, parent.width - 140)
        visible: !panel.editable && !panel.film
        text: panel.file ? panel.file.name : ""
        size: 15
        dim: true
    }
    Row {
        anchors.right: parent.right
        anchors.rightMargin: 14
        y: 12
        z: 1
        spacing: 4
        IconButton {
            visible: panel.film
            iconName: panel.file && panel.file.mute ? "speaker-off" : "speaker"
            hint: panel.file && panel.file.mute ? qsTr("With sound") : qsTr("Without sound")
            onClicked: panel.change(panel.current, { mute: !panel.file.mute })
        }
        IconButton {
            visible: panel.film
            iconName: "gif"
            fill: panel.file && panel.file.gif ? Theme.accent : "transparent"
            tint: panel.file && panel.file.gif ? Theme.contentOnAccent : Theme.content
            hint: qsTr("Send as GIF")
            onClicked: panel.change(panel.current, { gif: !panel.file.gif })
        }
        IconButton {
            visible: panel.media
            iconName: "hd"
            fill: panel.hd ? Theme.accent : "transparent"
            tint: panel.hd ? Theme.contentOnAccent : Theme.content
            hint: panel.hd ? qsTr("HD quality") : qsTr("Standard quality")
            onClicked: panel.hd = !panel.hd
        }
    }

    Item {
        anchors { top: parent.top; topMargin: 8; left: parent.left; right: parent.right; bottom: captionBox.top; bottomMargin: 16; leftMargin: 40; rightMargin: 40 }
        PictureTools {
            id: tools
            anchors.fill: parent
            inset: 16 // for the button that closes
            visible: panel.editable
            path: panel.editable ? panel.file.path : ""
        }
        Loader {
            anchors { fill: parent; topMargin: 52 }
            active: panel.film
            sourceComponent: VideoTrim {
                path: panel.file ? panel.file.path : ""
                mute: !!panel.file && (!!panel.file.mute || !!panel.file.gif)
                from: panel.file && panel.file.from || 0
                to: panel.file && panel.file.to || 0
                onCut: (from, to) => panel.change(panel.current, { from: from, to: to })
            }
        }
        Column {
            anchors.centerIn: parent
            visible: !!panel.file && !panel.editable && !panel.film
            spacing: 14
            Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: panel.file && panel.file.video ? "video-filled" : panel.file && panel.file.picture ? "image" : "document-filled"; size: 96; color: Theme.contentDisabled }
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
            placeholderText: panel.files.length > 1 ? qsTr("Add a caption to this file") : qsTr("Add a caption")
            Accessible.name: placeholderText
            placeholderTextColor: Theme.contentDim
            color: Theme.content
            selectionColor: Theme.selection
            font.pointSize: Theme.points(15)
            onAccepted: panel.send()
        }
        IconButton {
            id: onceButton
            anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
            visible: panel.media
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
        Divider { width: parent.width }
        ListView {
            id: list
            anchors { left: parent.left; right: send.left; margins: 20; verticalCenter: parent.verticalCenter }
            height: 56
            orientation: ListView.Horizontal
            spacing: 8
            model: panel.files
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            SmoothScroll { target: list }
            delegate: Rectangle {
                id: small
                required property var modelData
                required property int index
                width: 56
                height: 56
                radius: 10
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.name || modelData.path.replace(/^.*\//, "")
                Accessible.selected: panel.current === index
                Accessible.onPressAction: panel.open(index)
                z: drag.active ? 1 : 0
                color: Theme.bubbleOverlay
                border { width: panel.current === index ? 3 : 0; color: Theme.accent }
                transform: Translate { x: drag.active ? drag.activeTranslation.x : 0 }
                Image {
                    readonly property int corner: Math.round(8 * Screen.devicePixelRatio)
                    anchors { fill: parent; margins: 3 }
                    source: small.modelData.picture ? Pictures.file(small.modelData.path, corner) : small.modelData.video ? Pictures.still(small.modelData.path, corner) : ""
                    sourceSize: Qt.size(50 * Screen.devicePixelRatio, 50 * Screen.devicePixelRatio)
                    asynchronous: true
                }
                Icon { anchors.centerIn: parent; visible: !small.modelData.picture; iconName: small.modelData.video ? "play" : "document-filled"; size: small.modelData.video ? 22 : 24; color: small.modelData.video ? "white" : Theme.content }
                Rectangle { anchors { left: parent.left; bottom: parent.bottom; margins: 4 } width: 8; height: 8; radius: 4; color: Theme.accent; visible: !!small.modelData.caption }
                Rectangle {
                    anchors { right: parent.right; top: parent.top; margins: 2 }
                    width: 18
                    height: 18
                    radius: 9
                    visible: smallHover.hovered || Desktop.readAloud
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Remove")
                    Accessible.onPressAction: panel.remove(small.index)
                    color: Qt.rgba(0, 0, 0, 0.6)
                    Icon { anchors.centerIn: parent; iconName: "close"; size: 13; color: "white" }
                    TapHandler { gesturePolicy: TapHandler.WithinBounds; onTapped: panel.remove(small.index) }
                }
                HoverHandler { id: smallHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: point => { if (point.position.x < 36 || point.position.y > 20) panel.open(small.index) } }
                DragHandler {
                    id: drag
                    target: null
                    yAxis.enabled: false
                    onActiveChanged: {
                        const to = Math.max(0, Math.min(panel.files.length - 1, small.index + Math.round(activeTranslation.x / 64)))
                        if (!active && to !== small.index)
                            Qt.callLater(panel.move, small.index, to)
                    }
                }
            }
            footer: Item {
                width: 64
                height: 56
                Rectangle {
                    x: panel.files.length ? 8 : 0
                    width: 56
                    height: 56
                    radius: 10
                    color: "transparent"
                    border { width: 1; color: Theme.outline }
                    IconButton { anchors.fill: parent; iconName: "add"; hint: qsTr("Add file"); onClicked: panel.more() }
                }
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
            hint: qsTr("Send %n files", "Send", panel.files.length)
            onClicked: panel.send()
        }
    }
    DropArea { anchors.fill: parent; onEntered: drag => drag.accepted = drag.hasUrls; onDropped: event => panel.add(Desktop.localFiles(event.urls), panel.documents) }
}
