import QtQuick
import QtMultimedia
import WhatsLight

// A video with handles for its beginning and end
Item {
    id: root

    property string path
    property bool mute: false
    property real from: 0 // seconds
    property real to: 0   // 0 for the end
    readonly property real length: player.duration / 1000
    readonly property real last: to > 0 ? to : length
    // The person moved one of the handles
    signal cut(real from, real to)

    Accessible.role: Accessible.Button
    Accessible.name: player.playing ? qsTr("Pause") : qsTr("Play")
    Accessible.onPressAction: toggle()

    function toggle() {
        if (!player.playing && player.position >= last * 1000 - 50)
            player.position = from * 1000
        player.playing ? player.pause() : player.play()
    }

    MediaPlayer {
        id: player
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: AudioOutput { muted: root.mute || !Desktop.real }
        // Shows the first picture
        onSourceChanged: pause()
        Component.onCompleted: pause()
        onPositionChanged: if (playing && root.to > 0 && position >= root.to * 1000) pause()
    }
    VideoOutput { id: output; anchors { fill: parent; bottomMargin: 64 } }
    TapHandler { onTapped: point => { if (point.position.y < track.y) root.toggle() } }
    Rectangle {
        anchors.centerIn: output
        width: 64
        height: 64
        radius: 32
        color: Qt.rgba(0, 0, 0, 0.5)
        visible: !player.playing
        Icon { anchors.centerIn: parent; iconName: "play"; size: 34; color: "white" }
    }

    Item {
        id: track
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 12 }
        height: 40
        Label { anchors { left: parent.left; verticalCenter: parent.verticalCenter } text: Ui.clock(root.from); size: 13; dim: true }
        Label { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: Ui.clock(root.last); size: 13; dim: true }
        Rectangle {
            id: line
            function place(second) { return root.length > 0 ? width * second / root.length : 0 }
            function second(x) { return Math.max(0, Math.min(1, x / width)) * root.length }
            anchors { left: parent.left; right: parent.right; leftMargin: 56; rightMargin: 56; verticalCenter: parent.verticalCenter }
            height: 34
            radius: 6
            color: Theme.bubbleOverlay
            Rectangle {
                x: line.place(root.from)
                width: line.place(root.last) - x
                height: parent.height
                radius: 6
                color: "transparent"
                border { width: 3; color: Theme.accent }
            }
            Rectangle { x: line.place(player.position / 1000) - 1; y: 3; width: 2; height: parent.height - 6; color: Theme.content }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onPressed: mouse => player.position = line.second(mouse.x) * 1000; onPositionChanged: mouse => player.position = line.second(mouse.x) * 1000 }
            Repeater {
                model: 2
                Rectangle {
                    id: handle
                    required property int index
                    objectName: index ? "end" : "start"
                    x: index ? line.place(root.last) - 6 : line.place(root.from) - 6
                    y: -3
                    width: 12
                    height: parent.height + 6
                    radius: 6
                    color: Theme.accent
                    Rectangle { anchors.centerIn: parent; width: 2; height: 14; radius: 1; color: Theme.contentOnAccent }
                    MouseArea {
                        anchors { fill: parent; margins: -4 }
                        cursorShape: Qt.SizeHorCursor
                        preventStealing: true
                        onPositionChanged: mouse => {
                            const at = line.second(mapToItem(line, mouse.x, 0).x)
                            player.pause()
                            if (handle.index)
                                root.cut(root.from, at >= root.length - 0.05 ? 0 : Math.max(at, root.from + 1))
                            else
                                root.cut(Math.min(at, root.last - 1), root.to)
                            player.position = (handle.index ? root.last : root.from) * 1000
                        }
                    }
                }
            }
        }
    }
}
