import QtQuick
import WhatsLight

// Who is in the call, who waits to be let in, and calling more people. Stands beside the call.
Rectangle {
    id: panel

    property var call: ({})
    property bool adding: false
    readonly property var joined: call.people.filter(person => person.joined)
    readonly property var missing: call.people.filter(person => !person.joined)
    readonly property var waiting: call.waiting || ({})
    readonly property var guests: waiting.people || []
    signal closed()

    color: Theme.surface

    component Heading: Label {
        x: 20
        topPadding: 16
        bottomPadding: 6
        size: 14
        strong: true
        color: Theme.link
    }

    PageHeader {
        id: header
        title: panel.adding ? qsTr("Add people") : qsTr("People")
        back: panel.adding
        onBackClicked: panel.adding = false
        actions: IconButton { iconName: "close"; hint: qsTr("Close"); onClicked: panel.closed() }
    }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: !panel.adding
        contentHeight: column.height + 16
        Column {
            id: column
            width: parent.width

            SettingRow { iconName: "person-add"; title: qsTr("Add people"); onClicked: panel.adding = true }
            SettingRow {
                visible: !!panel.waiting.admin
                iconName: "door"
                title: qsTr("Waiting room")
                text: qsTr("You let everybody in who joins with the link")
                toggles: true
                on: !!panel.waiting.on
                onClicked: Core.send({ do: "call_approval", on: !on })
            }

            Heading { visible: panel.guests.length > 0; text: qsTr("Waiting to join") }
            Repeater {
                model: panel.guests
                Item {
                    id: guest
                    required property var modelData
                    width: column.width
                    height: 68
                    PersonRow { width: parent.width; person: guest.modelData.id; title: guest.modelData.name }
                    Row {
                        anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter }
                        spacing: 4
                        IconButton { iconName: "close"; tint: Theme.negative; hint: qsTr("Turn away"); onClicked: Core.send({ do: "admit_to_call", person: guest.modelData.id, on: false }) }
                        IconButton { iconName: "check"; tint: Theme.accent; hint: qsTr("Let in"); onClicked: Core.send({ do: "admit_to_call", person: guest.modelData.id, on: true }) }
                    }
                }
            }

            Heading { text: qsTr("In the call") }
            Repeater {
                model: [{ id: Core.state.me ? Core.state.me.id : "", name: qsTr("You"), muted: panel.call.muted, hand: panel.call.hand, screen: panel.call.screen }].concat(panel.joined)
                Item {
                    id: there
                    required property var modelData
                    width: column.width
                    height: 68
                    PersonRow { width: parent.width; person: there.modelData.id; title: there.modelData.name }
                    Row {
                        anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter }
                        spacing: 10
                        Icon { visible: !!there.modelData.hand; iconName: "hand-filled"; size: 20; color: "#f7b928" }
                        Icon { visible: !!there.modelData.screen; iconName: "screen"; size: 20 }
                        Icon { iconName: there.modelData.muted ? "mic-off" : "mic"; size: 20 }
                    }
                }
            }

            Heading { visible: panel.missing.length > 0; text: qsTr("Not in the call") }
            Repeater {
                model: panel.missing
                Item {
                    id: absent
                    required property var modelData
                    width: column.width
                    height: 68
                    PersonRow { width: parent.width; person: absent.modelData.id; title: absent.modelData.name }
                    PushButton {
                        anchors { right: parent.right; rightMargin: 22; verticalCenter: parent.verticalCenter }
                        height: 34
                        outlined: true
                        text: qsTr("Ring")
                        onClicked: Core.send({ do: "add_to_call", people: [absent.modelData.id] })
                    }
                }
            }
        }
    }

    Loader {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        active: panel.adding
        sourceComponent: Item {
            PeopleList {
                id: list
                anchors { fill: parent; bottomMargin: 72 }
                choosing: true
                without: panel.call.people.reduce((all, person) => { all[person.id] = true; return all }, { [Core.state.me ? Core.state.me.id : ""]: true, [panel.call.group ? "" : panel.call.chat]: true })
            }
            PushButton {
                anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 16 }
                enabled: list.chosenIds.length > 0
                iconName: "call"
                text: qsTr("Call")
                onClicked: { Core.send({ do: "add_to_call", people: list.chosenIds }); panel.adding = false }
            }
        }
    }
}
