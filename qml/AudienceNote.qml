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
        text: note.audience.mode === "only" ? qsTr("Shared with %n contacts", "Shared with 1 contact", note.people)
              : note.audience.mode === "except" && note.people ? qsTr("Shared with your contacts except %n", "Shared with your contacts except 1", note.people)
              : qsTr("Shared with your contacts")
    }
}
