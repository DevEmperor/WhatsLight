import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Finds chats, people and commands by a few letters
Popup {
    id: finder

    property var rows: []

    function refresh() {
        const words = field.text.trim().toLowerCase().split(/\s+/).filter(word => word)
        const fits = text => words.every(word => text.toLowerCase().split(/[\s-]+/).some(part => part.startsWith(word)))
        const chats = []
        const known = ({})
        for (let i = 0; i < Core.chats.count && chats.length < (words.length ? 8 : 5); ++i) {
            const row = Core.chats.at(i)
            if (row.kind !== "chat" || !fits(row.title))
                continue
            known[row.id] = true
            chats.push({ chat: row.id, text: row.title, group: !!row.group })
        }
        if (words.length) {
            for (let i = 0; i < Core.contacts.count && chats.length < 8; ++i) {
                const row = Core.contacts.at(i)
                if (!known[row.id] && fits(row.title))
                    chats.push({ chat: row.id, text: row.title, group: false })
            }
        }
        const commands = Ui.commands.filter(entry => entry.run && entry.palette !== false && (!entry.when || entry.when()) && fits(entry.text))
        rows = chats.concat(commands)
        list.currentIndex = rows.length ? 0 : -1
    }
    function run(row) {
        close()
        // The window has the keys again before something asks for them
        Qt.callLater(() => row.chat ? Ui.openChat(row.chat) : row.run())
    }

    parent: Overlay.overlay
    x: Math.round((parent.width - width) / 2)
    y: Math.round(Math.min(120, parent.height * 0.12))
    width: Math.min(560, parent.width - 40)
    padding: 0
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    Overlay.modal: Rectangle { color: Theme.shade }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.time(110) }
        NumberAnimation { property: "scale"; from: 0.97; to: 1; duration: Theme.time(110); easing.type: Easing.OutCubic }
    }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: Theme.time(80) } }
    background: Card { radius: 20 }
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    onAboutToShow: { field.clear(); refresh(); field.forceActiveFocus() }

    readonly property real room: parent ? parent.height - Math.min(120, parent.height * 0.12) - 110 : 440

    contentItem: Item {
        implicitHeight: 72 + Math.min(finder.rows.length * 46, 440, finder.room) + (finder.rows.length ? 10 : 48)
        SearchField {
            id: field
            anchors { top: parent.top; left: parent.left; right: parent.right; margins: 16 }
            placeholderText: qsTr("Search chats and commands")
            onTextChanged: finder.refresh()
            Keys.onUpPressed: list.decrementCurrentIndex()
            Keys.onDownPressed: list.incrementCurrentIndex()
            Keys.onReturnPressed: if (list.currentIndex >= 0) finder.run(finder.rows[list.currentIndex])
        }
        Label { x: 26; y: 78; visible: !finder.rows.length; text: qsTr("Nothing found"); size: 14.5; dim: true }
        SmoothList {
            id: list
            anchors { top: field.bottom; topMargin: 12; left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 10 }
            clip: true
            keyNavigationWraps: true
            highlightMoveDuration: 0
            model: finder.rows
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                width: ListView.view.width
                height: 46
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData.text
                Rectangle {
                    anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                    radius: 12
                    color: row.ListView.isCurrentItem ? Theme.surfaceSelected : over.hovered ? Theme.surfaceHighlight : "transparent"
                }
                Avatar { x: 22; anchors.verticalCenter: parent.verticalCenter; visible: !!row.modelData.chat; size: 30; person: row.modelData.chat || ""; group: !!row.modelData.group }
                Icon { x: 26; anchors.verticalCenter: parent.verticalCenter; visible: !row.modelData.chat; iconName: row.modelData.icon || ""; size: 22; color: Theme.contentDim }
                Label { x: 66; width: parent.width - x - keys.width - 34; anchors.verticalCenter: parent.verticalCenter; text: row.modelData.text; size: 15 }
                KeyCaps { id: keys; anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } keys: row.modelData.keys ? row.modelData.keys[0] : "" }
                HoverHandler { id: over; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: finder.run(row.modelData) }
            }
        }
    }
}
