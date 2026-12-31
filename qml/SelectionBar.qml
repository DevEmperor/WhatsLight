import QtQuick
import WhatsLight

// Instead of the composer while messages are chosen
Rectangle {
    id: bar

    readonly property var chosen: Object.keys(Ui.selected)
    // Gets the result of a grab, see MessagesPicture.qml
    signal pictureWanted(var messages, var run)

    function finish(request) {
        Core.send(Object.assign({ messages: chosen }, request))
        Ui.stopSelecting()
    }
    // The boxes to tick must not be in the picture
    function draw(run) {
        const messages = chosen
        Ui.stopSelecting()
        pictureWanted(messages, run)
    }
    function copyPicture() {
        draw(result => { Desktop.copyImage(result.image); Ui.toast(qsTr("Messages copied as one picture")) })
    }
    function sendPicture() {
        draw(result => {
            const path = Desktop.newFile("Image", "png")
            if (!result.saveToFile(path))
                return Ui.toast(qsTr("The picture could not be made"), true)
            Ui.dialog("person", { title: qsTr("Send to"), chats: true, run: person => Ui.openWith(person.id, [path]) })
        })
    }

    height: 62
    color: Theme.surface

    IconButton { x: 14; anchors.verticalCenter: parent.verticalCenter; iconName: "close"; hint: qsTr("Cancel"); onClicked: Ui.stopSelecting() }
    Label { x: 68; anchors.verticalCenter: parent.verticalCenter; text: qsTr("%1 selected").arg(bar.chosen.length); size: 16 }
    Row {
        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        spacing: 6
        IconButton { enabled: bar.chosen.length; iconName: "copy"; hint: qsTr("Copy"); onClicked: bar.finish({ do: "copy" }) }
        IconButton {
            enabled: bar.chosen.length
            iconName: "wallpaper"
            hint: qsTr("As one picture")
            onClicked: Ui.menu([{ icon: "copy", text: qsTr("Copy as one picture"), run: bar.copyPicture },
                                { icon: "send", text: qsTr("Send as one picture"), run: bar.sendPicture }], this, 0, -4)
        }
        IconButton { enabled: bar.chosen.length; iconName: "star"; hint: qsTr("Star"); onClicked: bar.finish({ do: "star", on: true }) }
        IconButton {
            enabled: bar.chosen.length
            iconName: "tag"
            hint: qsTr("Tag")
            onClicked: Ui.tagMenu(bar.chosen.map(id => ({ id: id, marks: Core.timeline.tagsOf(id) })), mapToItem(null, 0, -4), () => Ui.stopSelecting())
        }
        IconButton { enabled: bar.chosen.length; iconName: "save"; hint: qsTr("Save files"); onClicked: bar.finish({ do: "save_many" }) }
        IconButton { enabled: bar.chosen.length; iconName: "report"; hint: qsTr("Report"); onClicked: Ui.dialog("report", { chat: Ui.chat.id, messages: bar.chosen }) }
        IconButton {
            enabled: bar.chosen.length
            iconName: "delete"
            hint: qsTr("Delete")
            onClicked: Ui.dialog("deleteMessages", { messages: bar.chosen, everyone: false })
        }
        IconButton { enabled: bar.chosen.length; iconName: "forwarded"; hint: qsTr("Forward"); onClicked: Ui.dialog("forward", { messages: bar.chosen }) }
    }
}
