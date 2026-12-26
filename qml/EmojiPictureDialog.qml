import QtQuick
import WhatsLight

// A group picture made of an emoji on a colour. given.run gets the path of the picture.
Dialog {
    id: dialog

    property var given: ({})
    property string emoji: "🎉"

    title: qsTr("Emoji as group icon")
    confirm: qsTr("Use")
    // Wide enough for the search beside the groups
    wide: 600
    onAboutToShow: grid.focusSearch()
    onConfirmed: {
        const run = given.run
        // The size WhatsApp gives group pictures
        icon.grabToImage(result => {
            const file = Desktop.newFile("Image", "jpg")
            result.saveToFile(file) ? run(file) : Ui.toast(qsTr("The picture could not be saved"), true)
        }, Qt.size(640, 640))
    }

    Item {
        width: parent.width
        height: 148
        // What is sent is a square, only the way it is shown is round
        Rectangle {
            id: icon
            anchors.centerIn: parent
            width: 132
            height: 132
            color: colours.colour
            layer { enabled: true; textureSize: Qt.size(640, 640); smooth: true }
            Text { anchors.centerIn: parent; text: dialog.emoji; font.pixelSize: 74 }
        }
        // Lies over the corners
        Rectangle { anchors.centerIn: parent; width: 192; height: 192; radius: 96; color: "transparent"; border { width: 30; color: dialog.background.color } }
        Accessible.role: Accessible.Graphic
        Accessible.name: qsTr("Group icon with %1").arg(dialog.emoji)
    }
    ColourRow { id: colours; anchors.horizontalCenter: parent.horizontalCenter; bottomPadding: 8 }
    EmojiGrid { id: grid; width: parent.width; height: 260; onChosen: emoji => dialog.emoji = emoji }
}
