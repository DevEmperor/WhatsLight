import QtQuick
import WhatsLight

// The password of a backup: chosen for a new one, asked for with an old one
Dialog {
    id: dialog

    // {path} puts this backup back, {run(password)} goes on with a new one
    property var given: ({})
    readonly property bool old: !!given.path
    property string error
    property bool waiting: false

    title: old ? qsTr("Restore backup") : qsTr("Back up chats")
    text: old ? qsTr("Messages that are missing here are added. What you deleted since the backup stays deleted.")
              : qsTr("All messages of this account go into one file, without photos and other files. Only this password opens it, and nobody can recover it.")
    confirm: old ? qsTr("Restore") : qsTr("Choose a place")
    ready: !waiting && password.text.length > 0 && (old || again.text.length > 0)
    onAboutToShow: password.forceActiveFocus()

    function accept() {
        if (!ready)
            return
        if (old) {
            error = ""
            waiting = true
            Core.send({ do: "restore", path: given.path, password: password.text })
        } else if (password.text.length < 8) {
            error = qsTr("Use at least 8 characters")
            password.forceActiveFocus()
        } else if (password.text !== again.text) {
            error = qsTr("The two passwords are not the same")
            again.forceActiveFocus()
        } else {
            given.run(password.text)
            close()
        }
    }

    Connections {
        target: Core
        function onHappened(name, data) {
            if (name === "restored" && dialog.waiting)
                dialog.close()
            if (name !== "not_restored")
                return
            dialog.waiting = false
            dialog.error = data.text
            password.forceActiveFocus()
        }
    }

    Label { width: parent.width; visible: dialog.old; text: (dialog.given.path || "").split("/").pop(); size: 14; elide: Text.ElideMiddle }
    LineField {
        id: password
        width: parent.width
        echoMode: TextInput.Password
        placeholderText: qsTr("Password")
        wrong: dialog.error !== ""
        onTextEdited: dialog.error = ""
        onAccepted: dialog.old ? dialog.accept() : again.forceActiveFocus()
    }
    LineField { id: again; width: parent.width; visible: !dialog.old; echoMode: TextInput.Password; placeholderText: qsTr("Password once more"); onTextEdited: dialog.error = ""; onAccepted: dialog.accept() }
    Paragraph {
        width: parent.width
        visible: text
        text: dialog.error || (dialog.waiting ? qsTr("Adding the messages") : "")
        size: 13.5
        color: dialog.error ? Theme.negative : Theme.contentDim
    }
}
