import QtQuick
import WhatsLight

// The number both sides of a chat compare to be sure that nobody reads along
Dialog {
    id: dialog

    property var given: ({}) // {id, title}
    property string code
    property string error

    title: qsTr("Verify security code")
    text: qsTr("Open the contact info of this chat on the phone of %1 and choose Encryption. The chat is safe if both numbers are the same.").arg((given.title || "").replace(/^~/, ""))
    cancel: qsTr("Close")
    onOpened: Core.send({ do: "load_security_code", id: given.id })

    Connections {
        target: Core
        function onHappened(name, data) {
            if (name !== "security_code" || data.id !== dialog.given.id)
                return
            dialog.code = data.code || ""
            dialog.error = data.code ? "" : qsTr("The code couldn't be loaded. Try again when you are connected")
        }
    }

    Rectangle {
        width: parent.width
        height: 132
        radius: 16
        color: Theme.surfaceEmphasized
        Grid {
            anchors.centerIn: parent
            visible: dialog.code !== ""
            columns: 4
            columnSpacing: 26
            rowSpacing: 10
            Repeater {
                model: dialog.code.match(/\d{5}/g) || []
                Text {
                    required property string modelData
                    text: modelData
                    font { family: "monospace"; pointSize: Theme.points(18) }
                    color: Theme.content
                    renderType: Text.NativeRendering
                }
            }
        }
        Label { anchors.centerIn: parent; width: parent.width - 40; visible: !dialog.code; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: dialog.error || qsTr("Loading"); size: 14.5; dim: true }
    }
    SettingRow {
        margin: -10
        available: dialog.code !== ""
        iconName: "copy"
        title: qsTr("Copy code")
        onClicked: { Desktop.copy(dialog.code.replace(/(\d{5})(?=\d)/g, "$1 ")); Ui.toast(qsTr("Security code copied")) }
    }
}
