import QtQuick
import WhatsLight

// Who sees the own status
Dialog {
    id: dialog

    property var given: ({})
    property string mode: "contacts"

    title: qsTr("Status privacy")
    text: qsTr("Changes don't affect status updates you've already sent.")
    confirm: qsTr("Save")
    ready: mode === "contacts" || people.chosenIds.length > 0
    onOpened: Core.send({ do: "load_status_audience" })
    Component.onCompleted: take()
    onConfirmed: Core.send({ do: "status_audience", mode: mode, people: mode === "contacts" ? [] : people.chosenIds })

    function take() {
        const known = Ui.more.audience || {}
        mode = known.mode || "contacts"
        const chosen = {}
        for (const id of known.people || []) {
            const at = Core.contacts.find(id)
            chosen[id] = at < 0 ? id.split("@")[0] : Core.contacts.at(at).title
        }
        people.chosen = chosen
    }

    Choice { text: qsTr("My contacts"); checked: dialog.mode === "contacts"; onClicked: dialog.mode = "contacts" }
    Choice { text: qsTr("My contacts except…"); checked: dialog.mode === "except"; onClicked: dialog.mode = "except" }
    Choice { text: qsTr("Only share with…"); checked: dialog.mode === "only"; onClicked: dialog.mode = "only" }
    PeopleList { id: people; x: -20; width: parent.width + 40; height: dialog.fitting(300, 3 * 48); visible: dialog.mode !== "contacts"; choosing: true; without: Core.state.me ? { [Core.state.me.id]: true } : ({}) }
}
