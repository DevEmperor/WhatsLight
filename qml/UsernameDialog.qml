import QtQuick
import WhatsLight

// Chooses the name people can find you with instead of your number
Dialog {
    id: dialog

    property var given: ({}) // {name}, empty for the first one
    readonly property string name: field.text.trim().replace(/^@/, "")
    property bool free: false
    property bool busy: false
    property string problem

    title: given.name ? qsTr("Change username") : qsTr("Create username")
    text: given.name ? qsTr("People in your conversations will see your new username after you change it")
                     : qsTr("People will be able to find you with this username")
    confirm: qsTr("Save")
    ready: free && !busy
    onAboutToShow: { field.text = given.name || ""; field.selectAll(); field.forceActiveFocus() }

    // It closes once WhatsApp has accepted the name
    function accept() {
        if (!ready)
            return
        busy = true
        Core.send({ do: "set_username", name: name })
    }
    function wrong(name) {
        const small = name.toLowerCase()
        if (/[^a-z0-9_.]/.test(small))
            return qsTr("Usernames can only have a-z, 0-9, periods and underscores.")
        if (name.length < 3 || name.length > 35)
            return qsTr("Use between %1-%2 characters for your username.").arg(3).arg(35)
        if (!/[a-z]/.test(small))
            return qsTr("Choose a username with at least one letter.")
        if (/^\.|\.$|\.\./.test(name))
            return qsTr("Usernames can't start or end with a period or have 2 periods in a row.")
        if (small.startsWith("www."))
            return qsTr("Usernames can't start with www.")
        if (/\.(com|org|net|int|edu|gov|mil|arpa|html|htm|txt|xml)$/.test(small))
            return qsTr("Usernames can't end with a domain.")
        return /whatsapp|instagram|facebook|oculus/.test(small) ? qsTr("This username is not available.") : ""
    }
    function changed() {
        free = false
        problem = ""
        if (name && name !== given.name)
            pause.restart()
        else
            pause.stop()
    }

    Timer {
        id: pause
        interval: 750
        onTriggered: {
            dialog.problem = dialog.wrong(dialog.name)
            if (!dialog.problem)
                Core.send({ do: "check_username", name: dialog.name })
        }
    }
    Connections {
        target: Core
        function onHappened(event, data) {
            if (data.name !== dialog.name)
                return
            if (event === "username_checked") {
                dialog.free = !!data.free
                dialog.problem = data.error || (data.free ? "" : qsTr("This username is not available."))
            } else if (event === "username_saved") {
                dialog.busy = false
                dialog.problem = data.error || ""
                if (data.error)
                    return
                if (dialog.given.name)
                    Ui.toast(qsTr("You changed your username to @%1").arg(data.name))
                else
                    Ui.offer(qsTr("You’re @%1").arg(data.name), qsTr("Add key"), () => Ui.dialog("usernameKey", {}))
                dialog.close()
            }
        }
    }

    Item {
        width: parent.width
        height: 44
        Label { anchors.verticalCenter: parent.verticalCenter; text: "@"; size: 17; dim: true }
        LineField {
            id: field
            x: 24
            width: parent.width - x
            maximumLength: 36
            placeholderText: qsTr("Username")
            wrong: dialog.problem !== ""
            inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            onTextChanged: dialog.changed()
            onAccepted: dialog.accept()
        }
    }
    Label {
        width: parent.width
        height: Math.max(20, implicitHeight)
        text: dialog.problem || (dialog.free ? qsTr("This username is available.") : pause.running || dialog.busy ? qsTr("One moment…") : "")
        size: 13.5
        color: dialog.problem ? Theme.negative : dialog.free ? Theme.link : Theme.contentDim
        wrapMode: Text.Wrap
        elide: Text.ElideNone
    }
}
