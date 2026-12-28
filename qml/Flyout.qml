import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Unfolds right where it was asked for and leaves everything around it usable, unlike a dialog: all emoji to choose one
// from, or who reacted to a message
Popup {
    id: flyout

    property string kind // "emoji" or "people"
    property var given: ({})
    // The place in the window it belongs to
    property rect at

    // What it takes the place of, such as the quick reactions, it covers
    function show(what, data, place, covering) {
        at = place
        kind = ""
        given = data
        kind = what
        width = Math.min(what === "emoji" ? 372 : 336, parent.width - 16)
        const low = what === "emoji" ? 408 : content.item.implicitHeight + 2 * padding
        height = Math.min(low, parent.height - 16)
        const under = covering ? at.y : at.y + at.height + 6
        const above = covering ? at.y + at.height - height : at.y - height - 6
        // Where there is room, and where there is more of it if it fits nowhere
        const down = under + height <= parent.height - 8 || at.y + at.height / 2 < parent.height / 2 && above < 8
        x = Math.round(Math.max(8, Math.min(covering ? at.x : at.x - 10, parent.width - width - 8)))
        y = Math.round(Math.max(8, Math.min(down ? under : above, parent.height - height - 8)))
        const far = at.x + at.width / 2 > x + width / 2
        transformOrigin = down ? (far ? Popup.TopRight : Popup.TopLeft) : (far ? Popup.BottomRight : Popup.BottomLeft)
        open()
        content.item.begin()
    }

    parent: Overlay.overlay
    padding: 6
    focus: true
    closePolicy: Popup.CloseOnEscape
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    onClosed: kind = ""
    PressOutside { id: outside; active: flyout.visible; inside: flyout.background; onPressed: flyout.close() }
    Binding { target: Ui; property: "folding"; value: outside.closing ? flyout.at : null }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.time(90) }
        NumberAnimation { property: "scale"; from: 0.85; to: 1; duration: Theme.time(130); easing.type: Easing.OutCubic }
    }
    background: Card { radius: 18 }

    contentItem: Loader {
        id: content
        focus: true
        sourceComponent: flyout.kind === "emoji" ? emoji : flyout.kind === "people" ? people : null
    }

    Component {
        id: emoji
        EmojiGrid {
            function begin() { focusSearch() }
            onChosen: emoji => { flyout.given.run(emoji); flyout.close() }
        }
    }

    Component {
        id: people
        FocusScope {
            id: page

            readonly property var all: flyout.given.people || []
            // The most frequent first: [{emoji, count}]
            readonly property var kinds: {
                const counts = {}
                for (const one of all)
                    counts[one.emoji] = (counts[one.emoji] || 0) + 1
                return Object.keys(counts).map(emoji => ({ emoji: emoji, count: counts[emoji] })).sort((a, b) => b.count - a.count)
            }
            property string only: ""
            readonly property var shown: only ? all.filter(one => one.emoji === only) : all
            readonly property string heading: all.length === 1 ? qsTr("1 reaction") : qsTr("%1 reactions").arg(all.length)

            function begin() { list.forceActiveFocus() }

            implicitHeight: list.y + Math.min(6, all.length) * 60 + 4
            Accessible.role: Accessible.Dialog
            Accessible.name: heading

            Label {
                x: 12
                y: 10
                visible: page.kinds.length < 2
                text: page.heading
                size: 14.5
                strong: true
            }
            Flickable {
                x: 6
                y: 4
                width: parent.width - 12
                height: 34
                visible: page.kinds.length > 1
                contentWidth: chips.width
                interactive: contentWidth > width
                boundsBehavior: Flickable.StopAtBounds
                clip: interactive
                Row {
                    id: chips
                    y: 1
                    spacing: 6
                    FilterChip { text: qsTr("All %1").arg(page.all.length); chosen: !page.only; onClicked: page.only = "" }
                    Repeater {
                        model: page.kinds
                        FilterChip {
                            required property var modelData
                            text: modelData.emoji + " " + modelData.count
                            chosen: page.only === modelData.emoji
                            onClicked: page.only = modelData.emoji
                        }
                    }
                }
            }
            SmoothList {
                id: list
                y: 42
                width: parent.width
                height: parent.height - y
                focus: true
                model: page.shown
                delegate: Item {
                    id: entry
                    required property var modelData
                    width: ListView.view.width
                    height: 60
                    PersonRow {
                        anchors.fill: parent
                        margin: 2
                        pictureSize: 40
                        person: entry.modelData.id
                        title: entry.modelData.name
                        text: entry.modelData.me ? qsTr("Click to remove") : ""
                        onClicked: {
                            flyout.close()
                            if (entry.modelData.me)
                                Core.send({ do: "react", message: flyout.given.message, emoji: "" })
                            else
                                Ui.showInfo(entry.modelData.id)
                        }
                    }
                    Text { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } text: entry.modelData.emoji; font.pointSize: Theme.points(21); renderType: Text.NativeRendering }
                }
            }
        }
    }
}
