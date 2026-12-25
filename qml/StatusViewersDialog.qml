import QtQuick
import WhatsLight

// Who saw a status of ours, and what they reacted with
Dialog {
    id: dialog

    property var given: ({}) // {id}
    property var people: null

    title: !people ? qsTr("Loading") : people.length === 1 ? qsTr("Viewed by 1 person") : qsTr("Viewed by %1 people").arg(people.length)
    text: people && !people.length ? qsTr("Nobody has seen this status yet") : ""
    wide: 420
    cancel: qsTr("Close")
    onOpened: Core.send({ do: "load_status_viewers", id: given.id })

    Connections {
        target: Core
        function onHappened(name, data) { if (name === "status_viewers" && data.id === dialog.given.id) dialog.people = data.people }
    }
    SmoothList {
        width: parent.width
        height: Math.min(380, contentHeight)
        visible: count > 0
        model: dialog.people || []
        delegate: PersonRow {
            id: entry
            required property var modelData
            width: ListView.view.width
            margin: 0
            person: modelData.id
            title: modelData.name
            text: modelData.time
            onClicked: { dialog.close(); Ui.openChat(modelData.id) }
            Text { anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } text: entry.modelData.reaction; font.pointSize: Theme.points(20); renderType: Text.NativeRendering }
        }
    }
}
