import QtQuick
import WhatsLight

// Four digits that strangers need beside your username
Dialog {
    id: dialog

    property var given: ({}) // {key}, empty if there is none yet
    property string key
    property bool busy: false
    property string problem

    title: qsTr("Username key")
    text: qsTr("This key is meant to be shared along with your username. Contacts, people who know your phone number and people you're already talking to won't need your key.")
    confirm: qsTr("Save key")
    ready: !busy && key !== (given.key || "")
    onAboutToShow: key = given.key || another()

    function another() { return Array.from({ length: 4 }, () => Math.floor(Math.random() * 10)).join("") }
    // It closes once WhatsApp has accepted the key
    function save(wanted) {
        busy = true
        problem = ""
        Core.send({ do: "set_username_key", key: wanted })
    }
    function accept() {
        if (ready)
            save(key)
    }

    Connections {
        target: Core
        function onHappened(event, data) {
            if (event !== "username_key_saved")
                return
            dialog.busy = false
            dialog.problem = data.error || ""
            if (data.error)
                return
            Ui.toast(!data.key ? qsTr("Username key removed") : dialog.given.key ? qsTr("Username key changed") : qsTr("Username key added"))
            dialog.close()
        }
    }

    Rectangle {
        width: parent.width
        height: 88
        radius: 16
        color: Theme.surfaceHighlight
        Label {
            anchors.centerIn: parent
            text: dialog.key.split("").join(" ")
            size: 32
            strong: true
            Accessible.role: Accessible.StaticText
            Accessible.name: qsTr("Key %1").arg(text)
        }
    }
    Flow {
        width: parent.width
        spacing: 4
        PushButton { flat: true; iconName: "refresh"; text: qsTr("Suggest a different key"); enabled: !dialog.busy; onClicked: dialog.key = dialog.another() }
        PushButton { visible: !!dialog.given.key; flat: true; danger: true; text: qsTr("Remove key"); enabled: !dialog.busy; onClicked: dialog.save("") }
    }
    Label { width: parent.width; visible: text; text: dialog.problem; size: 13.5; color: Theme.negative; wrapMode: Text.Wrap; elide: Text.ElideNone }
}
