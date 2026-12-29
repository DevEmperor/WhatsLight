import QtQuick
import WhatsLight

// Words on a colour, in one of the fonts WhatsApp has for them
Dialog {
    id: dialog

    property var given: ({})
    property int font_: 0
    readonly property var look: Ui.statusFont(font_)

    title: qsTr("Text status")
    confirm: qsTr("Post")
    // The names of the fonts are longer in some languages
    wide: Math.max(480, fonts.implicitWidth + 48)
    ready: words.text.trim() !== ""
    onAboutToShow: words.forceActiveFocus()
    onConfirmed: Core.send({ do: "status_text", text: words.text.trim(), background: colours.number, font: font_ })

    Rectangle {
        width: parent.width
        height: 240
        radius: 16
        color: colours.colour
        clip: true
        TextEdit {
            id: words
            Accessible.name: qsTr("Type a status")
            anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 24 }
            horizontalAlignment: TextEdit.AlignHCenter
            wrapMode: TextEdit.Wrap
            color: "white"
            selectionColor: Qt.rgba(1, 1, 1, 0.35)
            font { family: dialog.look.family; bold: dialog.look.bold; pointSize: Theme.points(text.length > 120 ? 20 : 28) }
            // WhatsApp takes 700 letters
            onTextChanged: if (length > 700) remove(700, length)
            Label { anchors.centerIn: parent; visible: !words.text; text: qsTr("Type a status"); size: 28; color: Qt.rgba(1, 1, 1, 0.6) }
        }
    }
    ColourRow { id: colours; anchors.horizontalCenter: parent.horizontalCenter; topPadding: 6 }
    Row {
        id: fonts
        anchors.horizontalCenter: parent.horizontalCenter
        topPadding: 4
        spacing: 8
        Repeater {
            model: [{ font: 0, text: qsTr("Plain") }, { font: 6, text: qsTr("Bold") }, { font: 8, text: qsTr("Serif") }, { font: 2, text: qsTr("Script") }, { font: 10, text: qsTr("Typewriter") }]
            FilterChip { required property var modelData; text: modelData.text; chosen: dialog.font_ === modelData.font; onClicked: dialog.font_ = modelData.font }
        }
    }
    AudienceNote { anchors.horizontalCenter: parent.horizontalCenter; topPadding: 8 }
}
