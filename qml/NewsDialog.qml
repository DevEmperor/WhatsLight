import QtQuick
import WhatsLight

// What this version of WhatsLight and the ones before it brought, and above them what a newer one has
Dialog {
    id: dialog

    property var given: ({})
    readonly property bool offered: Updater.version !== "" && Updater.state !== "loading" && Updater.state !== "ready"

    title: qsTr("What is new")
    wide: 540
    cancel: offered ? qsTr("Later") : qsTr("Close")
    confirm: !offered ? "" : Updater.able ? qsTr("Update") : qsTr("Download")
    onConfirmed: Updater.able ? Updater.update() : Updater.openPage()

    Repeater {
        model: Updater.history()
        Column {
            id: one
            required property var modelData
            required property int index
            width: parent.width
            topPadding: index ? 14 : 0
            spacing: 6
            Row {
                spacing: 8
                Label { id: name; text: qsTr("Version %1").arg(one.modelData.version); size: 15.5; strong: true; color: one.modelData.offered ? Theme.link : Theme.content }
                Label { anchors.baseline: name.baseline; text: one.modelData.offered ? qsTr("available") : one.modelData.version === Desktop.version ? qsTr("installed, %1").arg(one.modelData.date) : one.modelData.date; size: 13; dim: true }
            }
            Repeater {
                model: one.modelData.notes
                Item {
                    id: note
                    required property string modelData
                    width: one.width
                    height: words.height
                    Rectangle { x: 5; y: 8; width: 5; height: 5; radius: 2.5; color: Theme.contentDim }
                    Paragraph { id: words; x: 20; width: parent.width - x; text: note.modelData; textFormat: Text.PlainText; size: 14.5 }
                }
            }
        }
    }
}
