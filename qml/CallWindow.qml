import QtQuick
import WhatsLight

// A call has its own window, like in WhatsApp for the desktop
Window {
    id: window

    property var call: null
    readonly property var latest: Core.state.call || null
    readonly property bool incoming: !!call && call.incoming
    readonly property bool videos: !!call && (call.camera || call.remoteVideo || call.people.some(person => person.video))

    // The last state stays for a moment, so the window can say why the call ended
    onLatestChanged: {
        if (latest) {
            call = latest
            Desktop.setTone(latest.tone || "")
            if (latest.live) {
                gone.stop()
                visible = true
            } else {
                gone.restart()
            }
        } else {
            Desktop.setTone("")
            if (call && call.live)
                call = Object.assign({}, call, { live: false, text: qsTr("Call ended") })
            if (visible && !gone.running)
                gone.restart()
        }
    }
    Timer { id: gone; interval: 1600; onTriggered: { window.visible = false; window.call = null } }

    width: 760
    height: 560
    minimumWidth: 420
    minimumHeight: 420
    title: call ? call.title : ""
    color: "#0f1a1a"
    visible: false
    onClosing: close => {
        if (call && call.live)
            Core.send({ do: call.incoming ? "decline_call" : "hang_up" })
    }

    component Round: IconButton {
        width: 56
        height: 56
        iconSize: 26
        tint: "white"
        fill: Qt.rgba(1, 1, 1, 0.14)
    }

    CallVideo {
        id: remote
        anchors.fill: parent
        visible: !!window.call && !window.call.group && window.call.remoteVideo && active
        slot: "remote"
        fill: false
    }

    // Everybody in a group call
    Grid {
        id: grid
        readonly property var people: window.call ? window.call.people.filter(person => person.joined) : []
        anchors { fill: parent; margins: 12; bottomMargin: 104; topMargin: 60 }
        visible: !!window.call && window.call.group && !window.incoming
        columns: Math.ceil(Math.sqrt(people.length + 1))
        spacing: 8
        readonly property int lines: Math.ceil((people.length + 1) / columns)
        Repeater {
            model: [{ id: Core.state.me ? Core.state.me.id : "", name: qsTr("You"), video: !!window.call && window.call.camera, own: true }].concat(grid.people)
            Rectangle {
                id: person
                required property var modelData
                width: (grid.width - (grid.columns - 1) * 8) / grid.columns
                height: (grid.height - (grid.lines - 1) * 8) / grid.lines
                radius: 14
                color: Qt.rgba(1, 1, 1, 0.07)
                clip: true
                Avatar { anchors.centerIn: parent; size: Math.min(96, parent.height * 0.5); person: person.modelData.id; visible: !personVideo.visible }
                CallVideo { id: personVideo; anchors.fill: parent; visible: person.modelData.video && active; slot: person.modelData.own ? "local" : person.modelData.id; mirrored: !!person.modelData.own }
                Label { anchors { left: parent.left; bottom: parent.bottom; margins: 12 } text: person.modelData.name; size: 13.5; color: "white" }
            }
        }
    }

    Column {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: remote.visible ? 18 : 78 }
        visible: !grid.visible
        spacing: 10
        Avatar { anchors.horizontalCenter: parent.horizontalCenter; size: 132; visible: !remote.visible; person: window.call ? window.call.chat : ""; group: !!window.call && window.call.group }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: window.call ? window.call.title : ""; size: remote.visible ? 17 : 26; color: "white" }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: window.call ? window.call.text : ""; size: 15; color: Qt.rgba(1, 1, 1, 0.7) }
        Label { anchors.horizontalCenter: parent.horizontalCenter; visible: !!window.call && window.call.lost.length > 0; text: window.call && window.call.lost.length ? qsTr("%1 is no longer connected").arg(window.call.lost[0]) : ""; size: 13.5; color: "#ffb938" }
    }
    Label {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 20 }
        visible: grid.visible
        text: window.call ? window.call.title + "  ·  " + window.call.text : ""
        size: 15
        color: "white"
    }
    CallVideo {
        anchors { right: parent.right; bottom: parent.bottom; rightMargin: 18; bottomMargin: 110 }
        width: 172
        height: 116
        visible: !!window.call && !window.call.group && window.call.camera && active
        slot: "local"
        mirrored: true
    }

    // The other side asks to turn on video
    Rectangle {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: controls.top; bottomMargin: 18 }
        visible: !!window.call && window.call.videoRequested && !window.call.camera
        width: ask.width + 32
        height: 52
        radius: 26
        color: Qt.rgba(0, 0, 0, 0.5)
        Row {
            id: ask
            anchors.centerIn: parent
            spacing: 12
            Label { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Switch to video call?"); size: 14.5; color: "white" }
            PushButton { height: 36; text: qsTr("Switch"); onClicked: Core.send({ do: "camera", on: true }) }
        }
    }

    Row {
        id: controls
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 28 }
        spacing: 18
        visible: !!window.call && window.call.live

        Round { visible: window.incoming; fill: "#ea0038"; iconName: "call-end"; hint: qsTr("Decline"); onClicked: Core.send({ do: "decline_call" }) }
        Round { visible: window.incoming; fill: "#1daa61"; iconName: window.call && window.call.video ? "video-filled" : "call-filled"; hint: qsTr("Accept"); onClicked: Core.send({ do: "answer_call" }) }

        Round {
            visible: !window.incoming
            iconName: window.call && window.call.camera ? "video-filled" : "video-off"
            fill: window.call && window.call.camera ? "white" : Qt.rgba(1, 1, 1, 0.14)
            tint: window.call && window.call.camera ? "#0a0a0a" : "white"
            hint: window.call && window.call.camera ? qsTr("Turn camera off") : qsTr("Turn camera on")
            onClicked: Core.send({ do: "camera", on: !window.call.camera })
        }
        Round {
            visible: !window.incoming
            iconName: window.call && window.call.muted ? "mic-off" : "mic-filled"
            fill: window.call && window.call.muted ? "white" : Qt.rgba(1, 1, 1, 0.14)
            tint: window.call && window.call.muted ? "#0a0a0a" : "white"
            hint: window.call && window.call.muted ? qsTr("Unmute") : qsTr("Mute")
            onClicked: Core.send({ do: "mute_call", on: !window.call.muted })
        }
        Round {
            visible: !window.incoming
            iconName: window.call && window.call.speakerMuted ? "speaker-off" : "speaker"
            fill: window.call && window.call.speakerMuted ? "white" : Qt.rgba(1, 1, 1, 0.14)
            tint: window.call && window.call.speakerMuted ? "#0a0a0a" : "white"
            hint: window.call && window.call.speakerMuted ? qsTr("Turn sound on") : qsTr("Turn sound off")
            onClicked: Core.send({ do: "mute_speaker", on: !window.call.speakerMuted })
        }
        Round { visible: !window.incoming; fill: "#ea0038"; iconName: "call-end"; hint: qsTr("End call"); onClicked: Core.send({ do: "hang_up" }) }
    }
}
