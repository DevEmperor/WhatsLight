import QtQuick
import WhatsLight

// The contacts that are left out of a privacy setting
Dialog {
    id: dialog

    property var given: ({}) // {kind, title}
    property bool loaded: false
    property bool saving: false

    function accept() {
        if (!ready)
            return
        saving = true
        Core.send({ do: "save_except", kind: given.kind, people: people.chosenIds })
        close()
    }

    title: qsTr("My contacts except…")
    text: given.title
    confirm: qsTr("Save")
    ready: loaded && !saving
    Component.onCompleted: Core.send({ do: "load_except", kind: given.kind })

    Connections {
        target: Core
        function onHappened(name, data) {
            if (name !== "privacy_except" || data.kind !== dialog.given.kind || dialog.loaded)
                return
            const names = ({})
            for (let i = 0; i < Core.contacts.count; ++i)
                names[Core.contacts.at(i).id] = Core.contacts.at(i).title
            people.chosen = data.people.reduce((all, id) => { all[id] = names[id] || qsTr("Unknown contact"); return all }, {})
            dialog.loaded = true
        }
    }

    PeopleList {
        id: people
        x: -20
        width: parent.width + 40
        height: dialog.fitting(420)
        opacity: dialog.loaded ? 1 : 0.5
        choosing: true
        without: Core.state.me ? { [Core.state.me.id]: true } : {}
    }
}
