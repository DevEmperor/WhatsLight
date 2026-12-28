import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// The one menu of the window. Entries: {icon, colour, text, note, on, danger, separator, heading, run}. The colour is one
// of a tag, the note stands at the right, and what is "on" has a tick there.
Popup {
    id: menu

    property var entries: []
    property var header: null
    readonly property bool alone: header !== null && entries.length === 0
    property int current: -1
    property bool elsewhere: false // in another window than the one with the chats

    property point lastAt

    // Opens next to a point of the window and stays inside it
    function show(list, at, top) {
        // The press on its button closed it already, the click that follows is not to open it again
        if (outside.closing && at.x === lastAt.x && at.y === lastAt.y)
            return
        lastAt = at
        // A line only stands between two entries, whatever is left out before or behind it
        entries = list.filter((entry, index) => !entry.separator || index > 0 && !list[index - 1].separator && list.slice(index).some(other => !other.separator))
        header = top || null
        current = -1
        // Otherwise the size of the menu before counts
        column.forceLayout()
        const width = column.implicitWidth + 2 * padding
        const height = Math.min(column.implicitHeight + 2 * padding, most)
        page.contentY = 0
        const left = at.x + width > parent.width - 8
        const up = at.y + height > parent.height - 8
        x = Math.max(8, left ? at.x - width : at.x)
        y = Math.max(8, up ? Math.min(at.y - 4, parent.height - 8) - height : at.y)
        // It grows from where it was asked for
        transformOrigin = up ? (left ? Popup.BottomRight : Popup.BottomLeft) : (left ? Popup.TopRight : Popup.TopLeft)
        open()
        // The keys belong to the menu, not to an entry of the time before that is gone
        page.forceActiveFocus()
    }
    function run(entry) {
        close()
        entry.run()
    }
    function move(step) {
        // Up from nowhere is the last one
        for (let i = 0, next = current < 0 && step < 0 ? 0 : current; i < entries.length; ++i) {
            next = (next + step + entries.length) % entries.length
            if (entries[next].run) {
                current = next
                // Tells a screen reader where we are
                const row = rows.itemAt(next)
                row.forceActiveFocus()
                page.contentY = Math.max(Math.min(page.contentY, row.y), row.y + row.height - page.height)
                return
            }
        }
    }

    parent: Overlay.overlay
    // In a low window a long menu scrolls
    readonly property real most: parent ? parent.height - 16 : 800
    height: Math.min(implicitHeight, most)
    padding: 8
    focus: true
    onVisibleChanged: if (!elsewhere) Ui.covers += visible ? 1 : -1
    closePolicy: Popup.CloseOnEscape
    // No fading out, so that the press that closes it reaches what lies beside it
    PressOutside { id: outside; active: menu.visible; inside: menu.background; onPressed: menu.close() }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.time(90) }
        NumberAnimation { property: "scale"; from: 0.9; to: 1; duration: Theme.time(120); easing.type: Easing.OutCubic }
    }
    background: Card { radius: menu.alone ? height / 2 : 16 }

    contentItem: SmoothPage {
        id: page
        focus: true
        implicitWidth: column.implicitWidth
        implicitHeight: column.implicitHeight
        contentHeight: column.implicitHeight
        interactive: contentHeight > height
        clip: interactive
        Accessible.role: Accessible.PopupMenu
        Keys.onUpPressed: menu.move(-1)
        Keys.onDownPressed: menu.move(1)
        Keys.onReturnPressed: if (menu.current >= 0) menu.run(menu.entries[menu.current])
        Keys.onPressed: event => {
            if (event.key !== Qt.Key_Home && event.key !== Qt.Key_End)
                return
            menu.current = -1
            menu.move(event.key === Qt.Key_Home ? 1 : -1)
            event.accepted = true
        }

        Column {
            id: column

            Loader {
                active: menu.header !== null
                visible: active
                sourceComponent: ReactionBar {
                    message: menu.header
                    // Only before entries, alone it has the same room on every side
                    bottomPadding: menu.alone ? 0 : 6
                    onDone: menu.close()
                }
            }
            Repeater {
                id: rows
                model: menu.entries
                Item {
                    id: entry

                    required property var modelData
                    required property int index
                    readonly property bool marked: menu.current === index && !!modelData.run

                    Accessible.role: modelData.separator ? Accessible.Separator : modelData.heading ? Accessible.Heading : Accessible.MenuItem
                    Accessible.name: [modelData.text, modelData.note, modelData.on ? qsTr("On") : ""].filter(part => part).join(", ")
                    Accessible.focusable: !!modelData.run
                    Accessible.onPressAction: if (modelData.run) menu.run(modelData)

                    implicitWidth: modelData.separator ? 0 : Math.max(196, label.implicitWidth + 68 + (side.visible ? side.implicitWidth + 12 : 0) + (tick.visible ? 28 : 0))
                    width: Math.max(implicitWidth, menu.availableWidth)
                    implicitHeight: modelData.separator ? 13 : modelData.heading ? 32 : 40

                    Divider {
                        visible: !!entry.modelData.separator
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: 8
                        color: entry.modelData.danger ? Qt.alpha(Theme.negative, 0.1) : Theme.surfaceHighlight
                        visible: entry.marked
                    }
                    Icon {
                        x: 12
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !!entry.modelData.icon
                        iconName: entry.modelData.icon || ""
                        size: 20
                        color: entry.modelData.colour ? Theme.tag(entry.modelData.colour) : entry.modelData.danger && entry.marked ? Theme.negative : Theme.contentDim
                    }
                    Label {
                        id: side
                        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        visible: text !== ""
                        text: entry.modelData.note || ""
                        size: 13
                        dim: true
                    }
                    Icon {
                        id: tick
                        anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
                        visible: !!entry.modelData.on
                        iconName: "check"
                        size: 20
                        color: Theme.link
                    }
                    Label {
                        id: label
                        x: entry.modelData.heading ? 12 : 44
                        anchors.verticalCenter: parent.verticalCenter
                        text: entry.modelData.text || ""
                        size: entry.modelData.heading ? 13 : 14.5
                        strong: !!entry.modelData.heading
                        color: entry.modelData.heading ? Theme.contentDimSolid : entry.modelData.danger && entry.marked ? Theme.negative : Theme.content
                    }
                    // The entry the pointer comes to often hears of it before the one it leaves
                    HoverHandler { onHoveredChanged: if (hovered) menu.current = entry.index; else if (menu.current === entry.index) menu.current = -1 }
                    TapHandler { enabled: !!entry.modelData.run; onTapped: menu.run(entry.modelData) }
                }
            }
        }
    }
}
