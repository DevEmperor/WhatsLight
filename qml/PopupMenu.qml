import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// The one menu of the window. Entries: {icon, text, danger, separator, heading, run}
Popup {
    id: menu

    property var entries: []
    property var header: null
    property int current: -1
    property bool elsewhere: false // in another window than the one with the chats

    // Opens next to a point of the window and stays inside it
    function show(list, at, top) {
        entries = list
        header = top
        current = -1
        // Otherwise the size of the menu before counts
        column.forceLayout()
        const width = column.implicitWidth + 2 * padding
        const height = column.implicitHeight + 2 * padding
        x = Math.max(8, at.x + width > parent.width - 8 ? at.x - width : at.x)
        y = Math.max(8, at.y + height > parent.height - 8 ? Math.min(at.y - 4, parent.height - 8) - height : at.y)
        open()
    }
    function run(entry) {
        close()
        entry.run()
    }
    function move(step) {
        for (let i = 0, next = current; i < entries.length; ++i) {
            next = (next + step + entries.length) % entries.length
            if (entries[next].run) {
                current = next
                // Tells a screen reader where we are
                rows.itemAt(next).forceActiveFocus()
                return
            }
        }
    }

    parent: Overlay.overlay
    padding: 8
    focus: true
    onVisibleChanged: if (!elsewhere) Ui.covers += visible ? 1 : -1
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 90 }
        NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: 90 }
    }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 80 } }
    background: Card {}

    contentItem: Column {
        id: column
        focus: true
        Accessible.role: Accessible.PopupMenu
        Keys.onUpPressed: menu.move(-1)
        Keys.onDownPressed: menu.move(1)
        Keys.onReturnPressed: if (menu.current >= 0) menu.run(menu.entries[menu.current])

        Loader {
            active: menu.header !== null
            visible: active
            sourceComponent: ReactionBar {
                message: menu.header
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

                Accessible.role: modelData.separator ? Accessible.Separator : modelData.heading ? Accessible.Heading : Accessible.MenuItem
                Accessible.name: modelData.text || ""
                Accessible.focusable: !!modelData.run
                Accessible.onPressAction: if (modelData.run) menu.run(modelData)

                implicitWidth: modelData.separator ? 0 : Math.max(196, label.implicitWidth + 68)
                width: Math.max(implicitWidth, menu.availableWidth)
                implicitHeight: modelData.separator ? 13 : modelData.heading ? 32 : 40

                Rectangle {
                    visible: !!entry.modelData.separator
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    height: 1
                    color: Theme.divider
                }
                Rectangle {
                    anchors.fill: parent
                    radius: 8
                    color: entry.modelData.danger ? Qt.alpha(Theme.negative, 0.1) : Theme.surfaceHighlight
                    visible: menu.current === entry.index && !!entry.modelData.run
                }
                Icon {
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !!entry.modelData.icon
                    iconName: entry.modelData.icon || ""
                    size: 20
                    color: entry.modelData.danger && menu.current === entry.index ? Theme.negative : Theme.contentDim
                }
                Label {
                    id: label
                    x: entry.modelData.heading ? 12 : 44
                    anchors.verticalCenter: parent.verticalCenter
                    text: entry.modelData.text || ""
                    size: entry.modelData.heading ? 13 : 14.5
                    strong: !!entry.modelData.heading
                    color: entry.modelData.heading ? Theme.contentDimSolid : entry.modelData.danger && menu.current === entry.index ? Theme.negative : Theme.content
                }
                HoverHandler { onHoveredChanged: menu.current = hovered ? entry.index : -1 }
                TapHandler { enabled: !!entry.modelData.run; onTapped: menu.run(entry.modelData) }
            }
        }
    }
}
