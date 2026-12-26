import QtQuick
import WhatsLight

// All emoji with search, groups and skin tones
Item {
    id: grid

    signal chosen(string emoji)
    readonly property var icons: ["schedule", "emoji", "emoji-nature", "emoji-food", "emoji-activity", "emoji-travel", "emoji-objects", "emoji-symbols", "emoji-flags"]

    function focusSearch() { field.forceActiveFocus() }
    function choose(emoji) {
        Core.send({ do: "used_emoji", emoji: emoji })
        chosen(emoji)
    }

    EmojiModel {
        id: emoji
        columns: Math.max(6, Math.floor((grid.width - 24) / 42))
        search: field.text
        recent: Ui.settings ? Ui.settings.recent_emoji || [] : []
        tone: Ui.settings ? Ui.settings.skin_tone || 0 : 0
    }

    Row {
        id: groups
        x: 10
        y: 4
        height: 40
        Repeater {
            model: emoji.groups
            Item {
                id: group
                required property int index
                required property string modelData
                readonly property bool current: emoji.groupOfRow(list.indexAt(10, list.contentY + 20)) === index
                width: Math.min(44, (grid.width - 62) / emoji.groups.length)
                height: 40
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData
                Accessible.selected: current
                Accessible.onPressAction: list.positionViewAtIndex(emoji.rowOfGroup(index), ListView.Beginning)
                Icon { anchors.centerIn: parent; iconName: grid.icons[group.index + (emoji.groups.length < 9 ? 1 : 0)] || "emoji"; size: 21; color: group.current ? Theme.content : Theme.contentDim }
                Rectangle { anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter } width: 32; height: 3; radius: 1.5; color: Theme.accent; visible: group.current }
                HoverHandler { id: groupHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: list.positionViewAtIndex(emoji.rowOfGroup(group.index), ListView.Beginning) }
                Hint { text: group.modelData; shown: groupHover.hovered }
            }
        }
    }
    SearchField {
        id: field
        anchors { right: parent.right; rightMargin: 58; left: groups.right; leftMargin: 12 }
        y: 6
        height: 34
        visible: width > 90
        placeholderText: qsTr("Search emoji")
    }
    Rectangle {
        anchors { right: parent.right; rightMargin: 12 }
        y: 7
        width: 34
        height: 34
        radius: 17
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Skin tone")
        Accessible.onPressAction: Ui.set("skin_tone", (emoji.tone + 1) % 6)
        color: toneHover.hovered ? Theme.surfaceHighlight : "transparent"
        Text { anchors.centerIn: parent; text: emoji.tones("👋")[emoji.tone] || "👋"; font.pointSize: Theme.points(19); renderType: Text.NativeRendering }
        HoverHandler { id: toneHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: Ui.set("skin_tone", (emoji.tone + 1) % 6) }
        Hint { text: qsTr("Skin tone"); shown: toneHover.hovered }
    }
    SmoothList {
        id: list
        anchors { top: groups.bottom; topMargin: 2; left: parent.left; leftMargin: 12; right: parent.right; bottom: parent.bottom }
        model: emoji
        delegate: Item {
            id: line
            required property string heading
            required property var emoji
            width: ListView.view.width
            height: heading ? 32 : 42
            Label { visible: line.heading; x: 4; anchors.verticalCenter: parent.verticalCenter; text: line.heading; size: 13; strong: true; dim: true }
            Row {
                Repeater {
                    model: line.emoji
                    Rectangle {
                        id: cell
                        required property string modelData
                        width: 42
                        height: 42
                        radius: 8
                        Accessible.role: Accessible.Button
                        Accessible.name: modelData
                        Accessible.onPressAction: grid.choose(modelData)
                        color: cellHover.hovered ? Theme.surfaceHighlight : "transparent"
                        Text { anchors.centerIn: parent; text: cell.modelData; font.pointSize: Theme.points(25); renderType: Text.NativeRendering }
                        HoverHandler { id: cellHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: grid.choose(cell.modelData) }
                    }
                }
            }
        }
    }
}
