import QtQuick
import WhatsLight

// Creates a group inside a community
Dialog {
    id: dialog

    property var given: ({}) // {community, title}

    title: qsTr("New group in %1").arg(given.title || "")
    confirm: qsTr("Create group")
    ready: name.text.trim() !== ""
    onAboutToShow: name.forceActiveFocus()
    onConfirmed: Core.send({ do: "create_subgroup", community: given.community, name: name.text.trim(), members: people.chosenIds })

    LineField { id: name; width: parent.width; maximumLength: 100; placeholderText: qsTr("Group subject") }
    PeopleList { id: people; x: -20; width: parent.width + 40; height: dialog.fitting(340, name.height + 6); choosing: true; without: Core.state.me ? { [Core.state.me.id]: true } : ({}) }
}
