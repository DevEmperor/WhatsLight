import QtQuick
import WhatsLight

// Status updates of one person, one after the other
Rectangle {
    id: viewer

    property string person
    property int current: 0
    property bool held: false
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
    function start() {
        progress.stop()
        bar.value = 0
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
    color: item && item.kind === "text" && item.background ? item.background : "#111b21"
    Keys.onEscapePressed: close()
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)
    Keys.onSpacePressed: held = !held

    MouseArea {
        anchors.fill: parent
        onPressed: viewer.held = true
        onReleased: mouse => { viewer.held = false; viewer.step(mouse.x < width / 3 ? -1 : 1) }
    }

    QtObject { id: bar; property real value: 0 }
    NumberAnimation { id: progress; target: bar; property: "value"; from: 0; to: 1; duration: viewer.length; paused: running && viewer.held; onFinished: viewer.step(1) }

    Image {
        anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 100 : 30 }
        visible: !!viewer.item && viewer.item.kind === "image"
        source: visible && viewer.item.path ? Pictures.whole(viewer.item.path) : ""
        sourceSize: Qt.size(Math.max(1, width) * Screen.devicePixelRatio, Math.max(1, height) * Screen.devicePixelRatio)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
    }
    Loader {
        anchors { fill: parent; topMargin: 90; bottomMargin: viewer.words ? 100 : 30 }
        active: viewer.visible && !!viewer.item && (viewer.item.kind === "video" || viewer.item.kind === "audio") && !!viewer.item.path
        sourceComponent: VideoPlayer { path: viewer.item ? viewer.item.path || "" : "" }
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
    }
    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: captionText.implicitHeight + 40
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
    IconButton { anchors { right: parent.right; top: parent.top; margins: 24 } iconName: "close"; tint: "white"; hint: qsTr("Close"); onClicked: viewer.close() }
}
