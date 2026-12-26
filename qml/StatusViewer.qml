import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Status updates of one person, one after the other
Rectangle {
    id: viewer

    property string person
    property int current: 0
    property bool held: false
    property bool paused: false
    property bool quiet: false
    // Writing an answer, a menu or a dialog stops the clock
    readonly property bool waiting: held || paused || answer.activeFocus || Ui.covers > 0
    property var reacted: ({}) // our emoji by status
    readonly property var look: Ui.statusFont(item && item.details ? item.details.font || 0 : 0)
    readonly property var owner: (Core.state.statuses || []).find(entry => entry.id === person) || null
    readonly property var items: owner ? owner.items : []
    readonly property var item: items[current] || null
    readonly property string words: item && item.text ? item.text.text || "" : ""
    readonly property bool ready: !!item && (item.kind === "text" || item.kind === "other" || !!item.path)
    readonly property int length: item && item.kind === "video" && item.seconds ? item.seconds * 1000 : 6000

    function show(owner) {
        person = owner.id
        const first = owner.items.findIndex(item => !item.viewed)
        current = owner.me || first < 0 ? 0 : first
        visible = true
        forceActiveFocus()
        start()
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
    function menu(from) {
        const id = item.id
        const person = owner
        Ui.menu(person.me ? [
            { icon: "delete", text: qsTr("Delete"), danger: true, run: () => Ui.dialog("deleteStatus", { id: id }) }
        ] : [
            { icon: "chats", text: qsTr("Message %1").arg(person.name.replace(/^~/, "")), run: () => { close(); Ui.openChat(person.id) } },
            person.muted ? { icon: "notifications", text: qsTr("Unmute status"), run: () => Core.send({ do: "mute_status", person: person.id, on: false }) }
                         : { icon: "mute", text: qsTr("Mute status"), run: () => Ui.dialog("muteStatus", person) }
        ], from, from.width, from.height + 4)
    }
    // The one on screen was deleted
    onItemsChanged: if (visible && person) { if (!items.length) close(); else if (current >= items.length) { current = items.length - 1; start() } }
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
        progress.stop()
        bar.value = 0
        paused = false
        if (!item)
            return close()
        if (!item.path && item.kind !== "text" && item.kind !== "other")
            Core.send({ do: "fetch_status", id: item.id })
        if (!owner.me && !item.viewed)
            Core.send({ do: "viewed_status", id: item.id })
        if (ready)
            progress.restart()
    }
    function step(by) {
        if (current + by < 0)
            return
        if (current + by >= items.length)
            return close()
        current += by
        start()
    }
    function close() { visible = false; progress.stop(); person = "" }

    onReadyChanged: if (visible && ready && !progress.running) progress.restart()
    visible: false
    color: item && (item.kind === "text" || item.kind === "audio") && item.background ? item.background : "#111b21"
    Keys.onEscapePressed: close()
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)
    Keys.onSpacePressed: paused = !paused

    MouseArea {
        anchors.fill: parent
        property bool writing: false
        onPressed: { writing = answer.activeFocus; viewer.held = true; viewer.forceActiveFocus() }
        // A click beside the answer only ends writing it
        onReleased: mouse => { viewer.held = false; if (!writing) viewer.step(mouse.x < width / 3 ? -1 : 1) }
    }

    QtObject { id: bar; property real value: 0 }
    NumberAnimation { id: progress; target: bar; property: "value"; from: 0; to: 1; duration: viewer.length; paused: running && viewer.waiting; onFinished: viewer.step(1) }

    Image {
        anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 170 : 100 }
        visible: !!viewer.item && viewer.item.kind === "image"
        source: visible && viewer.item.path ? Pictures.whole(viewer.item.path) : ""
        sourceSize: Qt.size(Math.max(1, width) * Screen.devicePixelRatio, Math.max(1, height) * Screen.devicePixelRatio)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
    }
    Loader {
        anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 170 : 100 }
        active: viewer.visible && !!viewer.item && (viewer.item.kind === "video" || viewer.item.kind === "audio") && !!viewer.item.path
        sourceComponent: StatusPlayer { path: viewer.item ? viewer.item.path || "" : ""; paused: viewer.waiting; mute: viewer.quiet }
    }
    Column {
        anchors.centerIn: parent
        visible: !!viewer.item && viewer.item.kind === "audio"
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
    Label {
        anchors.centerIn: parent
        width: Math.min(parent.width - 80, 700)
        visible: !!viewer.item && (viewer.item.kind === "text" || viewer.item.kind === "other" || viewer.item.failed)
        text: viewer.item && viewer.item.failed ? qsTr("This status update couldn't be loaded") : viewer.words
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        size: text.length > 180 ? 24 : 36
        color: "white"
        font { family: viewer.look.family; bold: viewer.look.bold }
    }
    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: foot.top; bottomMargin: 6 }
        height: captionText.implicitHeight + 40
        // Makes room for the reactions while an answer is written
        opacity: answer.activeFocus && !answer.text ? 0 : 1
        visible: !!viewer.item && viewer.item.kind !== "text" && viewer.item.kind !== "other" && viewer.words
        color: Qt.rgba(0, 0, 0, 0.5)
        Label { id: captionText; anchors { left: parent.left; right: parent.right; margins: 60; verticalCenter: parent.verticalCenter } horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; maximumLineCount: 5; text: viewer.words; size: 16; color: "white" }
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
        IconButton { iconName: "more"; tint: "white"; hint: qsTr("Menu"); onClicked: viewer.menu(this) }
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
                    text: count === 1 ? qsTr("1 view") : qsTr("%1 views").arg(count)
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
                    Text { anchors.centerIn: parent; text: quick.modelData; font.pointSize: Theme.points(24); renderType: Text.NativeRendering }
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
