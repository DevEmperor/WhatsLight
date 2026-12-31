import QtQuick
import WhatsLight

// Photos and videos of a chat over the whole window
Rectangle {
    id: viewer

    property var items: []
    property int current: 0
    property string title
    // A single picture without a chat around it, like somebody's profile photo
    property string single
    // Only the video on the whole screen
    property bool full: false
    property real start: 0
    readonly property var item: items[current] || null
    readonly property string path: single || (item ? item.path || "" : "")
    readonly property bool isVideo: !single && !!item && !!item.video
    // Nobody else has a deleted one any more
    readonly property bool portrait: !!item && !!item.portrait
    readonly property bool shared: !!item && !item.gone && !portrait
    readonly property bool canAnswer: shared && !String(item.chat).endsWith("@newsletter") && !String(item.chat).endsWith("@broadcast")

    function openMessage(message) { Core.send({ do: "gallery", message: message }) }
    function showGallery(data) {
        const at = data.items.findIndex(item => item.message === data.around)
        single = ""
        title = data.title
        items = data.items
        current = at < 0 ? data.items.length - 1 : at
        reset()
        visible = items.length > 0
        forceActiveFocus()
        load()
        // The strip only follows once it is laid out, and stayed at the oldest pictures
        strip.forceLayout()
        strip.positionViewAtIndex(current, ListView.Center)
    }
    function showPicture(path, name) {
        items = []
        title = name
        single = path
        reset()
        visible = true
        forceActiveFocus()
    }
    // Pictures somebody had before. They lie in the archive, so what stands for the message is all of it
    function showPortraits(person, name, list, first) {
        single = ""
        title = name
        items = list.map(one => Object.assign({ sender: person, name: name }, one))
        current = first
        reset()
        visible = true
        forceActiveFocus()
    }
    function load() {
        if (!item || item.path || item.portrait)
            return
        change(item.message, { error: "", asking: false })
        Core.send({ do: "download", message: item.message, quiet: true })
    }
    function change(message, values) {
        const at = items.findIndex(item => item.message === message)
        if (at < 0)
            return
        const next = items.slice()
        next[at] = Object.assign({}, next[at], values)
        items = next
    }
    function step(by) {
        if (current + by < 0 || current + by >= items.length)
            return
        current += by
        start = 0
        reset()
        turned.fromX = by > 0 ? 40 : -40
        turned.restart()
        load()
    }
    function reset() { frame.zoom = 1; frame.x = 0; frame.y = 0; frame.turn = 0 }
    function close() {
        fill(false)
        visible = false
        items = []
        single = ""
        start = 0
    }
    function fill(on) {
        if (full === on)
            return
        full = on
        const window = viewer.Window.window
        on ? window.showFullScreen() : window.showNormal()
    }
    function goTo() {
        const shown = item
        close()
        Ui.openChat(shown.chat, shown.message)
    }
    function reply() {
        const shown = item
        close()
        Ui.answerIn(shown.chat, { id: shown.message, author: shown.name, colour: shown.colour || 0, text: shown.video ? qsTr("Video") : qsTr("Photo"), thumbnail: shown.thumbnail || "" })
    }
    function react(emoji) {
        const next = emoji === item.reaction ? "" : emoji
        Core.send({ do: "react", message: item.message, emoji: emoji })
        change(item.message, { reaction: next })
        reactions.visible = false
    }
    function deletePortrait() {
        const gone = item.portrait
        Core.send({ do: "delete_portrait", id: gone })
        const left = items.filter(one => one.portrait !== gone)
        if (!left.length)
            return close()
        current = Math.min(current, left.length - 1)
        items = left
    }
    function star() {
        Core.send({ do: "star", messages: [item.message], on: !item.starred })
        change(item.message, { starred: !item.starred })
    }
    function forward() {
        const message = item.message
        close()
        Ui.dialog("forward", { messages: [message] })
    }
    function copy() {
        if (isVideo || !path)
            return
        Desktop.copyPicture(path)
        Ui.toast(qsTr("Image copied"))
    }
    function showMenu(x, y) {
        const message = item && !portrait ? item.message : ""
        const entries = []
        if (!isVideo && path)
            entries.push({ icon: "copy", text: qsTr("Copy image"), run: copy })
        if (message)
            entries.push({ icon: "save", text: qsTr("Save as…"), run: () => Core.send({ do: "save_as", message: message }) })
        if (message && path)
            entries.push({ icon: "folder", text: qsTr("Show in folder"), run: () => Core.send({ do: "show_in_folder", message: message }) })
        entries.push({ separator: true })
        if (message)
            entries.push({ icon: "chats", text: qsTr("Go to message"), run: goTo })
        if (canAnswer)
            entries.push({ icon: "undo", text: qsTr("Reply"), run: reply })
        if (shared) {
            entries.push({ icon: "forwarded", text: qsTr("Forward"), run: forward })
            entries.push({ icon: item.starred ? "star-off" : "star", text: item.starred ? qsTr("Unstar") : qsTr("Star"), run: star })
        }
        if (portrait)
            entries.push({ icon: "delete", text: qsTr("Delete"), danger: true, run: deletePortrait })
        if (entries.length > 1)
            Ui.menu(entries, viewer, x, y)
    }

    visible: false
    focus: visible
    color: full ? "#000000" : Theme.dark ? "#0b0c0c" : "#ffffff"
    Keys.onEscapePressed: full ? fill(false) : reactions.visible ? reactions.visible = false : close()
    Keys.onLeftPressed: isVideo && full ? film.item.jump(-5) : step(-1)
    Keys.onRightPressed: isVideo && full ? film.item.jump(5) : step(1)
    Keys.onPressed: event => {
        if (event.key === Qt.Key_Plus) frame.zoomTo(frame.zoom * 1.25)
        else if (event.key === Qt.Key_Minus) frame.zoomTo(frame.zoom / 1.25)
        else if (event.key === Qt.Key_R && !isVideo) frame.turn += 90
        else if (event.key === Qt.Key_Space && isVideo && film.item) film.item.toggle()
        else if (event.key === Qt.Key_F && isVideo) fill(!full)
        else if (event.matches(StandardKey.Copy)) copy()
        else return
        event.accepted = true
    }
    // The chat lies below and gets every click that is not taken here. Its menu would be about another message.
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        onWheel: {}
        onClicked: mouse => {
            if (reactions.visible)
                reactions.visible = false
            else if (mouse.button === Qt.LeftButton)
                viewer.close()
            else if (mouse.button === Qt.RightButton && stage.contains(mapToItem(stage, mouse.x, mouse.y)))
                viewer.showMenu(mouse.x, mouse.y)
        }
    }

    Item {
        id: stage
        anchors { top: viewer.full ? parent.top : bar.bottom; left: parent.left; right: parent.right; bottom: viewer.full ? parent.bottom : strip.top }
        anchors { leftMargin: viewer.full ? 0 : 76; rightMargin: viewer.full ? 0 : 76; topMargin: viewer.full ? 0 : 8; bottomMargin: viewer.full ? 0 : 8 }
        clip: frame.zoom > 1
        transform: turned.shift
        Entrance { id: turned; item: stage }

        // Moves and grows, the picture in it only turns
        Item {
            id: frame
            property real zoom: 1
            property int turn: 0
            readonly property bool across: turn % 180 !== 0
            readonly property real sharpness: Screen.devicePixelRatio * (zoom > 1 ? 3 : 1)
            function zoomTo(next) {
                zoom = Math.max(1, Math.min(6, next))
                if (zoom === 1) { x = 0; y = 0 }
            }
            width: parent.width
            height: parent.height
            visible: !viewer.isVideo
            Accessible.role: Accessible.Graphic
            Accessible.name: qsTr("Photo")
            scale: zoom
            Behavior on scale { NumberAnimation { duration: Theme.time(120) } }
            DragHandler { enabled: frame.zoom > 1 }
            TapHandler { onDoubleTapped: frame.zoom > 1 ? frame.zoomTo(1) : frame.zoomTo(2.5) }
            WheelHandler { acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad; onWheel: event => frame.zoomTo(frame.zoom * (event.angleDelta.y > 0 ? 1.15 : 1 / 1.15)) }

            Image {
                anchors.centerIn: parent
                width: picture.width
                height: picture.height
                rotation: picture.rotation
                visible: picture.status !== Image.Ready && !viewer.single
                source: viewer.item && viewer.item.thumbnail ? Pictures.preview(viewer.item.thumbnail) : ""
                fillMode: Image.PreserveAspectFit
            }
            Image {
                id: picture
                anchors.centerIn: parent
                width: frame.across ? parent.height : parent.width
                height: frame.across ? parent.width : parent.height
                rotation: frame.turn
                source: viewer.isVideo ? "" : Pictures.whole(viewer.path)
                sourceSize: Qt.size(Math.max(1, width) * frame.sharpness, Math.max(1, height) * frame.sharpness)
                fillMode: Image.PreserveAspectFit
                asynchronous: true
                retainWhileLoading: true
                Behavior on rotation { enabled: frame.turn !== 0; NumberAnimation { duration: Theme.time(160); easing.type: Easing.OutCubic } }
            }
        }
        Image {
            anchors.fill: parent
            visible: viewer.isVideo && viewer.path === ""
            source: viewer.isVideo && viewer.item.thumbnail ? Pictures.preview(viewer.item.thumbnail) : ""
            fillMode: Image.PreserveAspectFit
        }
        Loader {
            id: film
            anchors.fill: parent
            active: viewer.visible && viewer.isVideo && viewer.path !== ""
            sourceComponent: VideoPlayer {
                path: viewer.path
                start: viewer.start
                full: viewer.full
                onFullRequested: viewer.fill(!viewer.full)
                onCornerRequested: {
                    Ui.corner = { path: viewer.path, message: viewer.item.message, title: viewer.item.name, position: position }
                    viewer.close()
                }
            }
        }
        // The file is on its way, or cannot be had any more
        Column {
            id: missing
            anchors.centerIn: parent
            visible: !viewer.path && !viewer.portrait
            width: Math.min(460, parent.width)
            spacing: 14
            TransferButton {
                anchors.horizontalCenter: parent.horizontalCenter
                state_: !viewer.item ? "" : viewer.item.error ? "failed" : viewer.item.asking ? "asking" : "loading"
                error: viewer.item && viewer.item.error || ""
                onDownload: viewer.load()
            }
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: reason.text !== ""
                width: reason.width + 28
                height: reason.implicitHeight + 16
                radius: 12
                color: Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.7)
                Paragraph {
                    id: reason
                    x: 14
                    y: 8
                    width: Math.min(implicitWidth, missing.width - 28)
                    text: !viewer.item ? "" : viewer.item.error || (viewer.item.asking ? qsTr("Asking your phone…") : "")
                    horizontalAlignment: Text.AlignHCenter
                    size: 14
                    color: "white"
                }
            }
        }
    }

    Item {
        id: bar
        width: parent.width
        height: 66
        visible: !viewer.full
        Avatar { x: 20; anchors.verticalCenter: parent.verticalCenter; size: 40; visible: !!viewer.item; person: viewer.item ? viewer.item.sender : "" }
        Column {
            x: viewer.item ? 74 : 24
            width: parent.width - x - tools.width - 30
            anchors.verticalCenter: parent.verticalCenter
            Label { width: parent.width; text: viewer.item ? viewer.item.name : viewer.title; size: 16; strong: true }
            Label { width: parent.width; visible: !!viewer.item; text: viewer.item ? viewer.item.time : ""; size: 13; dim: true }
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
            spacing: 6
            IconButton { visible: !viewer.isVideo; iconName: frame.zoom > 1 ? "zoom-out" : "zoom-in"; hint: qsTr("Zoom"); onClicked: frame.zoom > 1 ? frame.zoomTo(1) : frame.zoomTo(2.5) }
            IconButton { visible: !viewer.isVideo; iconName: "rotate"; hint: qsTr("Rotate"); onClicked: frame.turn += 90 }
            IconButton { visible: !!viewer.item && !viewer.portrait; iconName: "chats"; hint: qsTr("Go to message"); onClicked: viewer.goTo() }
            IconButton { visible: viewer.canAnswer; iconName: "undo"; hint: qsTr("Reply"); onClicked: viewer.reply() }
            IconButton {
                visible: viewer.shared
                iconName: "emoji"
                hint: qsTr("React")
                fill: viewer.item && viewer.item.reaction ? Theme.accentDim : "transparent"
                onClicked: reactions.visible = !reactions.visible
            }
            IconButton { visible: viewer.shared; iconName: viewer.item && viewer.item.starred ? "star-filled" : "star"; hint: viewer.item && viewer.item.starred ? qsTr("Unstar") : qsTr("Star"); onClicked: viewer.star() }
            IconButton { visible: viewer.shared; iconName: "forwarded"; hint: qsTr("Forward"); onClicked: viewer.forward() }
            IconButton { visible: !viewer.isVideo && viewer.path !== ""; iconName: "copy"; hint: qsTr("Copy"); onClicked: viewer.copy() }
            IconButton { visible: !!viewer.item && !viewer.portrait; iconName: "download"; hint: qsTr("Save as…"); onClicked: Core.send({ do: "save_as", message: viewer.item.message }) }
            IconButton { visible: viewer.portrait; iconName: "delete"; hint: qsTr("Delete"); onClicked: viewer.deletePortrait() }
            IconButton { iconName: "close"; hint: qsTr("Close"); onClicked: viewer.close() }
        }
    }
    Card {
        id: reactions
        anchors { right: parent.right; rightMargin: 120; top: bar.bottom }
        width: quick.width + 16
        height: 54
        visible: false
        Row {
            id: quick
            anchors.centerIn: parent
            spacing: 2
            Repeater {
                model: {
                    const list = ["👍", "❤️", "😂", "😮", "😢", "🙏"]
                    const own = viewer.item ? viewer.item.reaction : ""
                    return own && !list.includes(own) ? list.concat([own]) : list
                }
                Rectangle {
                    id: choice
                    required property string modelData
                    width: 40
                    height: 40
                    radius: 20
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("React with %1").arg(modelData)
                    Accessible.onPressAction: viewer.react(modelData)
                    color: viewer.item && modelData === viewer.item.reaction ? Theme.surfaceSelected : choiceHover.hovered ? Theme.surfaceHighlight : "transparent"
                    Emoji { anchors.centerIn: parent; text: choice.modelData; grown: choiceHover.hovered }
                    HoverHandler { id: choiceHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.WithinBounds; onTapped: viewer.react(choice.modelData) }
                }
            }
            IconButton { iconName: "add"; tint: Theme.contentDim; hint: qsTr("More reactions"); onClicked: Ui.pickEmoji(reactions, emoji => viewer.react(emoji), true) }
        }
    }
    IconButton { anchors { left: parent.left; leftMargin: 18; verticalCenter: stage.verticalCenter } visible: !viewer.full && viewer.current > 0; fill: Theme.surfaceHighlight; iconName: "chevron-left"; hint: qsTr("Previous"); onClicked: viewer.step(-1) }
    IconButton { anchors { right: parent.right; rightMargin: 18; verticalCenter: stage.verticalCenter } visible: !viewer.full && viewer.current < viewer.items.length - 1; fill: Theme.surfaceHighlight; iconName: "chevron-right"; hint: qsTr("Next"); onClicked: viewer.step(1) }

    ListView {
        id: strip
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 10 }
        width: Math.min(parent.width - 40, contentWidth)
        height: viewer.items.length > 1 ? 72 : 0
        visible: !viewer.full
        orientation: ListView.Horizontal
        spacing: 5
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        SmoothScroll { target: strip }
        model: viewer.items.length
        currentIndex: viewer.current
        preferredHighlightBegin: width / 2 - 36
        preferredHighlightEnd: width / 2 + 36
        highlightRangeMode: ListView.ApplyRange
        highlightMoveDuration: 160
        delegate: Item {
            id: small
            required property int index
            readonly property var item: viewer.items[index] || ({})
            width: 72
            height: 72
            Accessible.role: Accessible.PageTab
            Accessible.name: (item.video ? qsTr("Video %1 of %2") : qsTr("Photo %1 of %2")).arg(index + 1).arg(viewer.items.length)
            Accessible.selected: viewer.current === index
            Accessible.onPressAction: viewer.step(index - viewer.current)
            opacity: viewer.current === index ? 1 : 0.55
            RoundedImage { anchors { fill: parent; margins: viewer.current === small.index ? 0 : 3 } path: small.item.path || ""; film: !!small.item.video; preview: small.item.thumbnail || ""; radius: 6 }
            Icon { anchors.centerIn: parent; visible: !small.item.path && !small.item.thumbnail && !small.item.video; iconName: "image"; size: 26; color: Theme.contentDim }
            Icon { anchors.centerIn: parent; visible: !!small.item.video; iconName: "play"; size: 26; color: "white" }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: viewer.step(small.index - viewer.current) }
        }
    }
}
