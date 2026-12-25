import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Texts that wait for their time, in one chat or in all
Dialog {
    id: dialog

    property var given: ({})
    readonly property var waiting: Ui.more.scheduled.filter(one => !given.chat || one.chat === given.chat)

    title: qsTr("Scheduled messages")
    cancel: qsTr("Close")
    onWaitingChanged: if (!waiting.length) close()

    ListView {
        width: parent.width
        height: Math.min(420, contentHeight)
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: dialog.waiting
        Controls.ScrollBar.vertical: ThinScrollBar {}
        delegate: Item {
            id: entry
            required property var modelData
            width: ListView.view.width
            height: words.implicitHeight + 24
            Column {
                id: words
                y: 12
                width: parent.width - 60
                spacing: 3
                Label { width: parent.width; text: dialog.given.chat ? entry.modelData.time : entry.modelData.title + " · " + entry.modelData.time; size: 13; color: Theme.link }
                Label { width: parent.width; text: entry.modelData.text; size: 14.5; wrapMode: Text.Wrap; maximumLineCount: 4 }
            }
            IconButton {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                iconName: "delete"
                iconSize: 22
                tint: Theme.contentDim
                hint: qsTr("Cancel message")
                onClicked: Core.send({ do: "unschedule", chat: entry.modelData.chat, id: entry.modelData.id })
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.divider }
        }
    }
}
