import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Hides everything until the code is typed
Popup {
    id: lock

    property string error
    property bool waiting: false
    // Somebody forgot the code
    property bool leaving: false

    function open_() {
        error = ""
        waiting = false
        leaving = false
        code.clear()
        open()
    }
    function unlock() {
        if (!code.text || waiting)
            return
        error = ""
        waiting = true
        Core.send({ do: "unlock", code: code.text })
    }

    parent: Overlay.overlay
    // Above every dialog
    z: 1000
    width: parent ? parent.width : 0
    height: parent ? parent.height : 0
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.NoAutoClose
    background: Rectangle { color: Theme.surface }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: Theme.time(120) } }
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    onAboutToShow: code.forceActiveFocus()

    Connections {
        target: Core
        enabled: lock.visible
        function onHappened(name, data) {
            if (name !== "code_wrong")
                return
            lock.waiting = false
            lock.error = data.text
            code.selectAll()
        }
    }

    contentItem: Item {
        Column {
            anchors.centerIn: parent
            width: 320
            spacing: 14
            Image { anchors.horizontalCenter: parent.horizontalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(92, 92) }
            Label { anchors.horizontalCenter: parent.horizontalCenter; topPadding: 6; text: qsTr("WhatsLight is locked"); size: 24 }
            Paragraph {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: lock.leaving && Ui.accounts.length > 1 ? qsTr("Without the code you can only log out of all your accounts. The messages on this computer are deleted, and you link your phone again. Nothing changes on your phone.")
                      : lock.leaving ? qsTr("Without the code you can only log out. The messages on this computer are deleted, and you link your phone again. Nothing changes on your phone.")
                                   : qsTr("Type your code to open it")
                size: 14.5
                dim: true
            }
            LineField {
                id: code
                width: parent.width
                visible: !lock.leaving
                echoMode: TextInput.Password
                horizontalAlignment: TextInput.AlignHCenter
                placeholderText: qsTr("Code")
                wrong: lock.error !== ""
                onTextEdited: lock.error = ""
                onAccepted: lock.unlock()
            }
            Paragraph {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                visible: text && !lock.leaving
                text: lock.error
                size: 13.5
                color: Theme.negative
                onTextChanged: if (text) Accessible.announce(text)
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                topPadding: 6
                spacing: 10
                PushButton { visible: !lock.leaving; enabled: code.text !== "" && !lock.waiting; text: qsTr("Unlock"); onClicked: lock.unlock() }
                PushButton { visible: lock.leaving; outlined: true; text: qsTr("Back"); onClicked: { lock.leaving = false; code.forceActiveFocus() } }
                PushButton { visible: lock.leaving; danger: true; text: qsTr("Log out"); onClicked: Core.send({ do: "unlink" }) }
            }
        }
        PushButton {
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 28 }
            visible: !lock.leaving
            flat: true
            text: qsTr("Forgot the code?")
            onClicked: lock.leaving = true
        }
    }
}
