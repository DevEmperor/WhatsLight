import QtQuick
import WhatsLight

// Round video message. Plays in place, with sound.
Bubble {
    id: row

    readonly property int diameter: 220

    background: false
    metaChip: true
    paddingTop: 0
    paddingRight: 0
    paddingBottom: 0
    paddingLeft: 0
    contentWidth: diameter
    contentHeight: diameter

    function want() {
        if (message.messageId && !message.media && message.mediaState === "")
            Core.send({ do: "want", message: message.messageId })
    }
    Component.onCompleted: want()
    readonly property string shown: message.messageId
    onShownChanged: video.active = false
    Connections { target: row.message; function onChanged() { row.want() } }

    Rectangle { anchors.fill: parent; radius: width / 2; color: Theme.bubbleOverlay; visible: still.status !== Image.Ready }
    Image {
        anchors.fill: parent
        visible: still.status !== Image.Ready
        source: visible ? Pictures.preview(row.message.thumbnail, -1) : ""
        property real sharpness: Screen.devicePixelRatio
        sourceSize: Qt.size(row.diameter * sharpness, row.diameter * sharpness)
        asynchronous: true
    }
    Image {
        id: still
        anchors.fill: parent
        source: Pictures.still(row.message.media, -1)
        property real sharpness: Screen.devicePixelRatio
        sourceSize: Qt.size(row.diameter * sharpness, row.diameter * sharpness)
        asynchronous: true
    }
    Loader {
        id: video
        anchors.fill: parent
        active: false
        sourceComponent: InlineVideo { path: row.message.media; sound: true; radius: width / 2; onFinished: video.active = false }
    }
    TransferButton {
        anchors.centerIn: parent
        visible: (!here || play) && !video.active
        here: row.message.media.length > 0
        play: true
        state_: row.message.mediaState
        error: row.message.mediaError
        percent: row.message.percent
        onDownload: Core.send({ do: "download", message: row.message.messageId })
        onActivated: video.active = true
    }
    Item {
        anchors.fill: parent
        visible: video.active
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Stop")
        Accessible.onPressAction: video.active = false
        TapHandler { onTapped: video.active = false }
    }
}
