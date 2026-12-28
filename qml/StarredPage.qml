import QtQuick
import WhatsLight

// Messages somebody keeps: starred ones, those with a reminder and those with a tag
Item {
    id: page

    readonly property var keep: Core.state.keep || ({ marks: [], kind: "", reminders: 0, due: 0 })
    readonly property var mark: keep.marks.find(mark => mark.id === keep.kind) || null

    function markMenu(mark, item) {
        Ui.menu([
            { icon: "edit", text: qsTr("Edit tag"), run: () => Ui.dialog("tag", mark) },
            { icon: "delete", text: qsTr("Delete tag"), danger: true, run: () => Ui.dialog("deleteTag", mark) }
        ], item, 0, item.height + 4)
    }

    PageHeader {
        id: header
        title: page.mark ? page.mark.name : page.keep.kind === "reminders" ? qsTr("Reminders") : qsTr("Starred messages")
        back: true
        onBackClicked: Ui.pop()
        actions: IconButton { visible: !!page.mark; iconName: "more"; hint: qsTr("Menu"); onClicked: page.markMenu(page.mark, this) }
    }

    Flickable {
        id: chips
        anchors { top: header.bottom; left: parent.left; right: parent.right }
        height: 32
        contentWidth: chipRow.width + 40
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        SmoothScroll { target: chips }
        Row {
            id: chipRow
            x: 20
            spacing: 8
            FilterChip { text: qsTr("Starred"); chosen: page.keep.kind === ""; onClicked: Ui.showKept("") }
            FilterChip {
                text: qsTr("Reminders") + (page.keep.reminders ? " " + page.keep.reminders : "")
                chosen: page.keep.kind === "reminders"
                onClicked: Ui.showKept("reminders")
            }
            Repeater {
                model: page.keep.marks
                FilterChip {
                    id: chip
                    required property var modelData
                    text: modelData.name + (modelData.count ? " " + modelData.count : "")
                    dot: Theme.tag(modelData.colour)
                    chosen: page.keep.kind === modelData.id
                    onClicked: Ui.showKept(modelData.id)
                    onMenuRequested: page.markMenu(modelData, chip)
                }
            }
            IconButton { width: 32; height: 32; iconName: "add"; iconSize: 20; tint: Theme.contentDim; hint: qsTr("New tag"); onClicked: Ui.dialog("tag") }
        }
    }
    EdgeFade { row: chips }
    EdgeFade { row: chips; atStart: true }

    SmoothList {
        id: list
        anchors { top: chips.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: count > 0
        model: Core.starred
        delegate: StarredRow { width: ListView.view.width }
    }
    EmptyNote {
        readonly property var words: page.mark ? ["tag", qsTr("No messages with this tag"), qsTr("Tag a message in its menu to find it again here")]
            : page.keep.kind === "reminders" ? ["alarm", qsTr("No reminders"), qsTr("Choose \"Remind me\" in the menu of a message or a chat, and it comes back at the right time")]
            : ["star", qsTr("No starred messages"), qsTr("Star a message in its menu to find it again here")]
        anchors.fill: list
        visible: !Core.starred.count
        iconName: words[0]
        title: words[1]
        text: words[2]
    }
}
