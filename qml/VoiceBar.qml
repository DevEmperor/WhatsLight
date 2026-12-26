import QtQuick
import WhatsLight

// A voice message that keeps playing after its chat was left
Rectangle {
    id: bar

    readonly property var playing: Core.state.voice ? Core.state.voice.playing || null : null
    readonly property bool away: playing !== null && playing.state !== "idle" && (!Ui.chat || Ui.chat.id !== playing.chat)

    visible: away
    width: 340
    height: 50
    radius: 25
    color: Theme.surfaceElevated
    border { width: 1; color: Theme.divider }

    IconButton { x: 5; anchors.verticalCenter: parent.verticalCenter; iconName: bar.playing && bar.playing.state === "paused" ? "play" : "pause"; hint: iconName === "play" ? qsTr("Play") : qsTr("Pause"); onClicked: Core.send({ do: "play", message: bar.playing.message }) }
    Column {
        x: 54
        width: parent.width - 108
        anchors.verticalCenter: parent.verticalCenter
        Label { width: parent.width; text: bar.playing ? bar.playing.title || "" : ""; size: 14; strong: true }
        Label { text: bar.playing ? Ui.clock(bar.playing.position / 1000) + " / " + Ui.clock(bar.playing.total / 1000) : ""; size: 12; dim: true }
    }
    IconButton { anchors { right: parent.right; rightMargin: 5; verticalCenter: parent.verticalCenter } iconName: "close"; hint: qsTr("Stop"); onClicked: Core.send({ do: "stop_voice" }) }
    TapHandler { onTapped: Ui.openChat(bar.playing.chat, bar.playing.message) }
}
