import QtQuick
import WhatsLight

// Small window for as long as somebody calls. It also comes when the window with the chats is closed.
Window {
    id: window

    readonly property var latest: Core.state.call || null
    property var call: null
    readonly property bool ringing: !!latest && latest.live && latest.incoming
    // A call that is not to disturb anybody only comes up on the calls page
    readonly property bool loud: ringing && !latest.quiet

    // Not "ringing", which may still belong to the state before
    onLatestChanged: if (latest && latest.live && latest.incoming) call = latest
    onLoudChanged: {
        visible = loud
        if (loud) {
            raise()
            above.restart()
        }
    }

    width: 380
    height: 430
    minimumWidth: width
    maximumWidth: width
    minimumHeight: height
    maximumHeight: height
    title: call ? call.title : ""
    color: "#0b1014"
    contentItem { x: Theme.nudge; y: Theme.nudge }
    visible: false
    flags: Qt.Dialog
    onClosing: if (ringing) Core.send({ do: "decline_call" })
    Timer { id: above; interval: 300; onTriggered: Desktop.keepAbove(window, true) }

    component Answer: Column {
        id: answer
        property alias ground: round.ground
        property alias iconName: round.iconName
        property string text
        signal clicked()
        spacing: 10
        CallButton { id: round; anchors.horizontalCenter: parent.horizontalCenter; implicitHeight: 64; name: answer.text; onClicked: answer.clicked() }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: answer.text; size: 14; color: "white"; Accessible.ignored: true; TapHandler { onTapped: answer.clicked() } }
    }

    Column {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 48 }
        spacing: 10
        Avatar { anchors.horizontalCenter: parent.horizontalCenter; size: 132; person: window.call ? window.call.chat : ""; group: !!window.call && window.call.group }
        Item { width: 1; height: 2 }
        Label { anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(implicitWidth, window.width - 48); text: window.call ? window.call.title : ""; size: 24; color: "white" }
        Label { anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(implicitWidth, window.width - 48); text: window.call ? window.call.text : ""; size: 15; color: Qt.rgba(1, 1, 1, 0.7) }
        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, window.width - 48)
            visible: !!window.call && !!window.call.accountName
            text: visible ? qsTr("For %1").arg(window.call.accountName) : ""
            size: 13.5
            color: Qt.rgba(1, 1, 1, 0.55)
        }
    }
    Row {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 34 }
        spacing: 84
        Answer { ground: "#ea0038"; iconName: "call-end"; text: qsTr("Decline"); onClicked: Core.send({ do: "decline_call" }) }
        Answer { ground: "#1daa61"; iconName: window.call && window.call.video ? "video-filled" : "call-filled"; text: qsTr("Accept"); onClicked: Core.send({ do: "answer_call" }) }
    }
}
