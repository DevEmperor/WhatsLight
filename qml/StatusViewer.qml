import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Status updates, one after the other and one person after the other
Rectangle {
    id: viewer

    property string person
    property int current: 0
    // Everybody in the part of the list somebody chose from. Seeing them moves them there, so the order is kept here
    property var queue: []
    property bool moving: false
    // Milliseconds for what does not take a time of its own
    property int showsFor: 6000
    property bool held: false
    property bool paused: false
    property bool quiet: false
    // Writing an answer, a menu or a dialog stops the clock
    readonly property bool waiting: held || paused || answer.activeFocus || Ui.covers > 0
    property var reacted: ({}) // our emoji by status
    readonly property var look: Ui.statusFont(item && item.details ? item.details.font || 0 : 0)
    readonly property var owner: of(person)
    readonly property var items: owner ? owner.items : []
    readonly property var item: items[current] || null
    readonly property string words: item && item.text ? item.text.text || "" : ""
    readonly property bool plays: !!item && (item.kind === "video" || item.kind === "audio") && !!item.path
    property var latest: null       // of a video or a voice message
    // For a moment that is still the one of the status before
    readonly property var player: latest && item && latest.path === item.path ? latest : null
    // What cannot be shown is downloaded once more: 1 while that is tried, 2 when it did not help. By status
    property var tries: ({})
    readonly property bool broken: plays ? player !== null && player.broken : photo.status === Image.Error
    readonly property bool lost: !!item && (!!item.failed || tries[item.id] === 2)
    // The clock starts when there is something to see. What is lost says so for as long as a picture is shown
    readonly property bool ready: !!item && (item.kind === "text" || item.kind === "other" || lost
                                             || (plays ? player !== null && player.begun : photo.status === Image.Ready))
    property string timed           // the status whose clock runs
    readonly property int length: plays && !lost && player && player.duration > 0 ? player.duration : showsFor

    function of(id) { return (Core.state.statuses || []).find(entry => entry.id === id) || null }
    function show(owner) {
        const fresh = person => person.seen < person.items.length
        const people = Core.state.statuses || []
        queue = owner.me || owner.muted ? [owner.id]
                : people.filter(person => !person.me && !person.muted && fresh(person) === fresh(owner)).map(person => person.id)
        tries = {}
        visible = true
        enter(owner.id, false)
        forceActiveFocus()
    }
    // Begins with the first one that is new, or with the last one on the way back
    function enter(id, last) {
        moving = true
        person = id
        const first = items.findIndex(item => !item.viewed)
        current = last ? items.length - 1 : owner.me || first < 0 ? 0 : first
        moving = false
        answer.clear()
        start()
    }
    // Where the next or the previous person is in the queue, or -1
    function beside(by) {
        for (let at = queue.indexOf(person) + by; at >= 0 && at < queue.length; at += by)
            if (of(queue[at]))
                return at
        return -1
    }
    function reply() {
        const words = answer.text.trim()
        if (!words || !item)
            return
        Core.send({ do: "reply_status", id: item.id, text: words })
        answer.clear()
        forceActiveFocus()
    }
    function react(emoji) {
        Core.send({ do: "react_status", id: item.id, emoji: reacted[item.id] === emoji ? "" : emoji })
    }
    function menu(from, x, y) {
        if (!item)
            return
        const id = item.id
        const person = owner
        Ui.menu(person.me ? [
            { icon: "delete", text: qsTr("Delete"), danger: true, run: () => Ui.dialog("deleteStatus", { id: id }) }
        ] : [
            { icon: "chats", text: qsTr("Message %1").arg(person.name.replace(/^~/, "")), run: () => { close(); Ui.openChat(person.id) } },
            person.muted ? { icon: "notifications", text: qsTr("Unmute status"), run: () => Core.send({ do: "mute_status", person: person.id, on: false }) }
                         : { icon: "mute", text: qsTr("Mute status"), run: () => Ui.dialog("muteStatus", person) }
        ], from, x, y)
    }
    // The one on screen was deleted
    onItemsChanged: {
        if (!visible || !person || moving)
            return
        if (!items.length)
            leave(1)
        else if (current >= items.length) {
            current = items.length - 1
            start()
        }
    }
    Connections {
        target: Core
        function onHappened(name, data) {
            if (name !== "status_reacted")
                return
            viewer.reacted = Object.assign({}, viewer.reacted, { [data.id]: data.emoji })
            if (viewer.visible && data.emoji)
                Ui.toast(qsTr("Reaction sent"))
        }
    }

    function start() {
        reset()
        paused = false
        if (!item)
            return close()
        fetch(item)
        if (!owner.me && !item.viewed)
            Core.send({ do: "viewed_status", id: item.id })
        // The next one is there when its turn comes
        const after = beside(1)
        const next = items[current + 1] || (after < 0 ? null : of(queue[after]).items.find(item => !item.viewed))
        if (next && !next.failed)
            fetch(next)
        begin()
        mend()
    }
    function reset() {
        progress.stop()
        bar.value = 0
        timed = ""
    }
    function begin() {
        if (!ready || timed === item.id)
            return
        timed = item.id
        progress.restart()
    }
    function mend() {
        if (!broken || !item || lost)
            return
        const again = !tries[item.id]
        tries = Object.assign({}, tries, { [item.id]: again ? 1 : 2 })
        if (again)
            Core.send({ do: "fetch_status", id: item.id, again: true })
    }
    function fetch(item) {
        if (!item.path && item.kind !== "text" && item.kind !== "other")
            Core.send({ do: "fetch_status", id: item.id })
    }
    function step(by) {
        if (!visible)
            return
        if (current + by < 0 || current + by >= items.length)
            return leave(by)
        current += by
        start()
    }
    // On to the next person, or back to the one before
    function leave(by) {
        const at = beside(by)
        if (at >= 0)
            enter(queue[at], by < 0)
        else if (by > 0)
            close()
    }
    function close() { visible = false; reset(); person = ""; queue = [] }

    onBrokenChanged: if (visible && !moving) mend()
    onReadyChanged: {
        if (!visible || moving)
            return
        if (ready)
            begin()
        else if (item && !item.path) // It is downloaded again
            reset()
    }
    visible: false
    color: item && (item.kind === "text" || item.kind === "audio") && item.background ? item.background : "#111b21"
    Keys.onEscapePressed: close()
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)
    Keys.onSpacePressed: paused = !paused

    MouseArea {
        anchors.fill: parent
        property bool writing: false
        // The list below would open a menu about somebody else
        acceptedButtons: Qt.AllButtons
        onPressed: mouse => { writing = answer.activeFocus; viewer.held = mouse.button === Qt.LeftButton; viewer.forceActiveFocus() }
        // A click beside the answer only ends writing it
        onReleased: mouse => {
            viewer.held = false
            if (mouse.button === Qt.RightButton)
                viewer.menu(viewer, mouse.x, mouse.y)
            else if (mouse.button === Qt.LeftButton && !writing)
                viewer.step(mouse.x < width / 3 ? -1 : 1)
        }
        onCanceled: viewer.held = false
    }

    QtObject { id: bar; property real value: 0 }
    NumberAnimation { id: progress; target: bar; property: "value"; from: 0; to: 1; duration: viewer.length; paused: running && viewer.waiting; onFinished: Qt.callLater(viewer.step, 1) }

    Image {
        id: photo
        anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 170 : 100 }
        source: viewer.item && viewer.item.kind === "image" && viewer.item.path ? Pictures.whole(viewer.item.path) : ""
        sourceSize: Qt.size(Math.max(1, width) * Screen.devicePixelRatio, Math.max(1, height) * Screen.devicePixelRatio)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        // The same file can be there again and better
        cache: false
    }
    // A new player for every file, so that nothing of the one before is left
    Repeater {
        readonly property string path: viewer.visible && viewer.plays ? viewer.item.path : ""
        model: path ? [path] : []
        StatusPlayer {
            id: playing
            required property string modelData
            anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 170 : 100 }
            path: modelData
            paused: viewer.waiting
            mute: viewer.quiet
            Component.onCompleted: viewer.latest = playing
            Component.onDestruction: if (viewer.latest === playing) viewer.latest = null
        }
    }
    Ring {
        id: ring
        property bool due: false
        readonly property bool wanted: viewer.visible && !viewer.ready
        anchors.centerIn: parent
        visible: wanted && due
        size: 48
        color: "white"
        // Most of the time it is there at once
        Timer { interval: 300; running: ring.wanted; onTriggered: ring.due = true }
        onWantedChanged: due = false
    }
    Column {
        anchors.centerIn: parent
        visible: !!viewer.item && viewer.item.kind === "audio" && viewer.ready && !viewer.lost
        spacing: 18
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 120
            height: 120
            radius: 60
            color: Qt.rgba(1, 1, 1, 0.18)
            Icon { anchors.centerIn: parent; iconName: "mic-filled"; size: 56; color: "white" }
        }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: viewer.item && viewer.item.seconds ? Ui.clock(viewer.item.seconds) : ""; size: 20; color: "white" }
    }
    component Words: Label {
        id: said
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        textFormat: Text.StyledText
        color: "white"
        linkColor: "white"
        onLinkActivated: link => Ui.openLink(link, said, said.width / 2, said.height)
        Accessible.role: Accessible.StaticText
        HoverHandler { cursorShape: said.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
    }
    Words {
        anchors.centerIn: parent
        width: Math.min(parent.width - 80, 700)
        visible: !!viewer.item && (viewer.item.kind === "text" || viewer.item.kind === "other" || viewer.lost)
        text: viewer.lost ? qsTr("This status update couldn't be loaded") : Ui.linked(viewer.words)
        size: viewer.words.length > 180 ? 24 : 36
        font { family: viewer.look.family; bold: viewer.look.bold }
        Accessible.name: viewer.words
    }
    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: foot.top; bottomMargin: 6 }
        height: caption.height + 40
        // Makes room for the reactions while an answer is written
        opacity: answer.activeFocus && !answer.text ? 0 : 1
        visible: !!viewer.item && viewer.item.kind !== "text" && viewer.item.kind !== "other" && viewer.words
        color: Qt.rgba(0, 0, 0, 0.5)
        // Five lines of it, cut off as in LongText.qml
        Item {
            id: caption
            anchors { left: parent.left; right: parent.right; margins: 60; verticalCenter: parent.verticalCenter }
            height: captionText.implicitHeight / captionText.lineCount * Math.min(5, captionText.lineCount)
            clip: captionText.lineCount > 5
            Words { id: captionText; width: parent.width; text: Ui.linked(viewer.words); size: 16; Accessible.name: viewer.words }
        }
    }

    Row {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 14 }
        width: Math.min(parent.width - 40, 720)
        spacing: 4
        Repeater {
            model: viewer.items.length
            Rectangle {
                id: part
                required property int index
                width: (parent.width - 4 * (viewer.items.length - 1)) / viewer.items.length
                height: 3
                radius: 1.5
                color: Qt.rgba(1, 1, 1, 0.35)
                Rectangle { height: 3; radius: 1.5; color: "white"; width: parent.width * (part.index < viewer.current ? 1 : part.index === viewer.current ? bar.value : 0) }
            }
        }
    }
    Row {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 30 }
        width: Math.min(parent.width - 40, 720)
        spacing: 12
        Avatar { size: 40; person: viewer.person }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            Label { text: viewer.owner ? viewer.owner.name : ""; size: 16; color: "white" }
            Label { text: viewer.item ? viewer.item.time : ""; size: 13; color: Qt.rgba(1, 1, 1, 0.7) }
        }
    }
    Row {
        anchors { right: parent.right; top: parent.top; margins: 24 }
        spacing: 6
        IconButton { visible: !!viewer.item && viewer.item.kind === "video"; iconName: viewer.quiet ? "speaker-off" : "speaker"; tint: "white"; hint: viewer.quiet ? qsTr("Sound on") : qsTr("Sound off"); onClicked: viewer.quiet = !viewer.quiet }
        IconButton { iconName: viewer.paused ? "play" : "pause"; tint: "white"; hint: viewer.paused ? qsTr("Play") : qsTr("Pause"); onClicked: viewer.paused = !viewer.paused }
        IconButton { iconName: "more"; tint: "white"; hint: qsTr("Menu"); onClicked: viewer.menu(this, width, height + 4) }
        IconButton { iconName: "close"; tint: "white"; hint: qsTr("Close"); onClicked: viewer.close() }
    }

    // Who saw it, below my own
    Item {
        id: foot
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 }
        width: Math.min(parent.width - 40, 640)
        height: 48

        Rectangle {
            anchors.centerIn: parent
            visible: !!viewer.owner && viewer.owner.me
            width: seen.width + 32
            height: 40
            radius: 20
            Accessible.role: Accessible.Button
            Accessible.name: views.text
            Accessible.onPressAction: Ui.dialog("statusViewers", { id: viewer.item.id })
            color: viewsHover.hovered ? Qt.rgba(1, 1, 1, 0.24) : Qt.rgba(1, 1, 1, 0.14)
            Row {
                id: seen
                anchors.centerIn: parent
                spacing: 8
                Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "eye"; size: 20; color: "white" }
                Label {
                    id: views
                    readonly property int count: viewer.item && viewer.item.details ? viewer.item.details.views || 0 : 0
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("%n views", "1 view", count)
                    size: 14.5
                    color: "white"
                }
            }
            HoverHandler { id: viewsHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Ui.dialog("statusViewers", { id: viewer.item.id }) }
        }

        Row {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.top; bottomMargin: 10 }
            visible: answer.activeFocus && !answer.text
            spacing: 10
            Repeater {
                model: ["❤️", "😂", "😮", "😢", "🙏", "👏", "🎉", "💯"]
                Rectangle {
                    id: quick
                    required property string modelData
                    width: 48
                    height: 48
                    radius: 24
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("React with %1").arg(modelData)
                    Accessible.onPressAction: viewer.react(modelData)
                    color: viewer.item && viewer.reacted[viewer.item.id] === modelData ? Qt.rgba(1, 1, 1, 0.4) : quickHover.hovered ? Qt.rgba(1, 1, 1, 0.25) : Qt.rgba(0, 0, 0, 0.35)
                    Emoji { anchors.centerIn: parent; text: quick.modelData; size: 24; grown: quickHover.hovered }
                    HoverHandler { id: quickHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: { viewer.react(quick.modelData); viewer.forceActiveFocus() } }
                }
            }
        }
        Rectangle {
            anchors.fill: parent
            visible: !!viewer.owner && !viewer.owner.me
            radius: 24
            color: Qt.rgba(0, 0, 0, 0.45)
            border { width: 1; color: Qt.rgba(1, 1, 1, answer.activeFocus ? 0.6 : 0.3) }
            Controls.TextField {
                id: answer
                anchors { left: parent.left; leftMargin: 20; right: sendAnswer.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                placeholderText: qsTr("Reply")
                Accessible.name: placeholderText
                placeholderTextColor: Qt.rgba(1, 1, 1, 0.65)
                color: "white"
                selectionColor: Qt.rgba(1, 1, 1, 0.35)
                font.pointSize: Theme.points(15)
                background: null
                onAccepted: viewer.reply()
                Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape
                Keys.onEscapePressed: { clear(); viewer.forceActiveFocus() }
            }
            Text {
                anchors { right: sendAnswer.left; rightMargin: 4; verticalCenter: parent.verticalCenter }
                visible: !!viewer.item && !!viewer.reacted[viewer.item.id] && !answer.activeFocus
                text: viewer.item ? viewer.reacted[viewer.item.id] || "" : ""
                font.pointSize: Theme.points(18)
                renderType: Text.NativeRendering
            }
            IconButton { id: sendAnswer; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } iconName: "send"; iconSize: 22; tint: "white"; enabled: answer.text.trim() !== ""; hint: qsTr("Send"); onClicked: viewer.reply() }
        }
    }
}
