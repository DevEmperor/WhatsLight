import QtQuick
import WhatsLight

// Adds a tag, or changes the name and colour of one
Dialog {
    id: dialog

    property var given: ({}) // {id, name, colour, messages}, all of it optional
    property string colour: "teal"
    readonly property var marks: Core.state.keep ? Core.state.keep.marks : []

    title: given.id ? qsTr("Edit tag") : qsTr("New tag")
    text: given.id ? "" : qsTr("Tags are only for you and stay on this computer")
    confirm: given.id ? qsTr("Save") : qsTr("Create tag")
    ready: name.text.trim() !== ""
    onAboutToShow: {
        // A new one gets a colour nobody has yet
        colour = given.colour || Theme.tagNames.find(name => !marks.some(mark => mark.colour === name)) || "teal"
        name.text = given.name || ""
        name.forceActiveFocus()
    }
    onConfirmed: Core.send({ do: "save_mark", id: given.id || "", name: name.text.trim(), colour: colour, messages: given.messages || [] })

    LineField { id: name; width: parent.width; placeholderText: qsTr("Name, for example To pay or Ideas"); maximumLength: 40 }
    Row {
        topPadding: 14
        spacing: 8
        Repeater {
            model: Theme.tagNames
            Rectangle {
                id: swatch
                required property string modelData
                readonly property bool chosen: dialog.colour === modelData
                width: 34
                height: 34
                radius: 17
                color: "transparent"
                border { width: chosen || activeFocus ? 2 : 0; color: chosen ? Theme.tag(modelData) : Theme.outline }
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData
                Accessible.checked: chosen
                Accessible.onPressAction: dialog.colour = modelData
                Keys.onSpacePressed: dialog.colour = modelData
                Rectangle { anchors { fill: parent; margins: 5 } radius: 12; color: Theme.tag(swatch.modelData) }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: dialog.colour = swatch.modelData }
            }
        }
    }
}
