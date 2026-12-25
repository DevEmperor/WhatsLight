import QtQuick
import WhatsLight

// Says below a new status who is going to see it
Row {
    id: note

    readonly property var audience: Ui.more.audience || ({})
    readonly property int people: (audience.people || []).length

    spacing: 6
    Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "status"; size: 16; color: Theme.contentDim }
    Label {
        anchors.verticalCenter: parent.verticalCenter
        size: 13.5
        dim: true
        text: note.audience.mode === "only" ? (note.people === 1 ? qsTr("Shared with 1 contact") : qsTr("Shared with %1 contacts").arg(note.people))
              : note.audience.mode === "except" && note.people ? (note.people === 1 ? qsTr("Shared with your contacts except 1") : qsTr("Shared with your contacts except %1").arg(note.people))
              : qsTr("Shared with your contacts")
    }
}
