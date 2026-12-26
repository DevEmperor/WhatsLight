import QtQuick
import WhatsLight

// Sets, changes, removes or asks for the code of the app or of the locked chats
Dialog {
    id: dialog

    // {kind: "app_lock" or "chat_lock", ask: true to open the locked chats, remove: true, done()}
    property var given: ({})
    readonly property bool app: given.kind === "app_lock"
    readonly property bool known: !!Ui.settings[given.kind || "app_lock"] // there is a code already
    readonly property bool fresh: !given.ask && !given.remove
    property string error
    property bool waiting: false

    title: given.ask ? qsTr("Locked chats") : given.remove ? qsTr("Turn off the code") : known ? qsTr("Change the code") : app ? qsTr("Lock WhatsLight") : qsTr("Create a secret code")
    text: given.ask ? qsTr("Type your secret code to open them")
          : given.remove ? qsTr("Type the code once more")
          : app ? qsTr("WhatsLight asks for this code when it starts and after a while without use. It cannot be recovered: without it you have to link this computer again.")
          : qsTr("It opens the locked chats on this computer. It is not sent to your phone.")
    confirm: given.ask ? qsTr("Open") : given.remove ? qsTr("Turn off") : qsTr("Save")
    danger: !!given.remove
    ready: !waiting && (fresh ? code.text.length > 0 && again.text.length > 0 && (!known || old.text.length > 0) : old.text.length > 0)
    onAboutToShow: (old.visible ? old : code).forceActiveFocus()

    // Stays open until the core has looked at the code
    function accept() {
        if (!ready)
            return
        if (fresh && code.text !== again.text) {
            error = qsTr("The two codes are not the same")
            return again.forceActiveFocus()
        }
        error = ""
        waiting = true
        if (given.ask)
            Core.send({ do: "show_locked", code: old.text })
        else
            Core.send({ do: app ? "set_app_lock" : "set_chat_lock", old: old.text, code: given.remove ? "" : code.text })
    }

    Connections {
        target: Core
        function onHappened(name, data) {
            if (!dialog.waiting || !["code_wrong", "code_set", "locked_open"].includes(name))
                return
            dialog.waiting = false
            if (name === "code_wrong") {
                dialog.error = data.text
                return
            }
            if (dialog.given.done)
                dialog.given.done()
            dialog.close()
        }
    }

    LineField {
        id: old
        width: parent.width
        visible: !dialog.fresh || dialog.known
        echoMode: TextInput.Password
        placeholderText: dialog.fresh ? qsTr("Current code") : qsTr("Code")
        wrong: dialog.error !== "" && !dialog.fresh
        onTextEdited: dialog.error = ""
        onAccepted: dialog.accept()
    }
    LineField { id: code; width: parent.width; visible: dialog.fresh; echoMode: TextInput.Password; placeholderText: qsTr("New code"); onTextEdited: dialog.error = ""; onAccepted: again.forceActiveFocus() }
    LineField { id: again; width: parent.width; visible: dialog.fresh; echoMode: TextInput.Password; placeholderText: qsTr("New code once more"); onTextEdited: dialog.error = ""; onAccepted: dialog.accept() }
    Label { width: parent.width; visible: dialog.error; text: dialog.error; size: 13.5; color: Theme.negative; wrapMode: Text.Wrap }
}
