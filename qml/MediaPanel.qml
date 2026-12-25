import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Emoji, GIFs and stickers below the text field
Item {
    id: panel

    property string page: "emoji"
    property var reply
    signal pageChosen(string name)
    signal emojiChosen(string emoji)
    signal closed()

    readonly property string chatId: Ui.chat ? Ui.chat.id : ""
    readonly property var gifs: Core.state.gifs || ({ found: [] })
    readonly property var stickers: Core.state.stickers || ({ favorites: [], recent: [], received: [], packs: [] })

    onPageChanged: load()
    Component.onCompleted: load()
    function load() {
        if (page === "sticker")
            Core.send({ do: "stickers" })
        if (page === "gif")
            Core.send({ do: "search_gifs", query: "" })
    }

    Rectangle {
        anchors { fill: parent; topMargin: 8 }
        radius: 16
        color: Theme.surfaceElevated
        clip: true

        EmojiGrid {
            anchors { fill: parent; bottomMargin: 46 }
            visible: panel.page === "emoji"
            onChosen: emoji => panel.emojiChosen(emoji)
        }

        Item {
            anchors { fill: parent; bottomMargin: 46 }
            visible: panel.page === "gif"
            SearchField {
                id: gifSearch
                anchors { left: parent.left; right: parent.right; top: parent.top; margins: 10 }
                placeholderText: qsTr("Search GIFs")
                onTextChanged: gifTimer.restart()
                Timer { id: gifTimer; interval: 350; onTriggered: Core.send({ do: "search_gifs", query: gifSearch.text }) }
            }
            GridView {
                anchors { top: gifSearch.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 10 }
                clip: true
                cellWidth: Math.floor(width / Math.max(2, Math.floor(width / 190)))
                cellHeight: 130
                model: panel.gifs.found || []
                Controls.ScrollBar.vertical: ThinScrollBar {}
                delegate: Item {
                    id: gif
                    required property var modelData
                    width: GridView.view.cellWidth
                    height: 130
                    Rectangle { anchors { fill: parent; rightMargin: 6; bottomMargin: 6 } radius: 8; color: Theme.bubbleOverlay }
                    Image {
                        anchors { fill: parent; rightMargin: 6; bottomMargin: 6 }
                        source: Pictures.file(gif.modelData.still || "", Math.round(8 * Screen.devicePixelRatio))
                        sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
                        asynchronous: true
                    }
                    Loader {
                        anchors { fill: parent; rightMargin: 6; bottomMargin: 6 }
                        active: gifHover.hovered && !!gif.modelData.animated
                        sourceComponent: InlineVideo { path: gif.modelData.animated }
                    }
                    HoverHandler { id: gifHover; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) Core.send({ do: "gif_preview", id: gif.modelData.id }) }
                    TapHandler { onTapped: { Core.send({ do: "send_gif", chat: panel.chatId, id: gif.modelData.id, reply: panel.reply }); Ui.reply = null; panel.closed() } }
                }
                onAtYEndChanged: if (atYEnd && count && panel.gifs.more) Core.send({ do: "search_gifs", query: gifSearch.text, more: true })
                Label {
                    anchors.centerIn: parent
                    width: parent.width - 60
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.Wrap
                    visible: !parent.count
                    text: panel.gifs.waiting ? qsTr("Searching")
                        : panel.gifs.error === "key" ? qsTr("GIFs come from GIPHY and need a free key. You can enter it in the settings under Chats.")
                        : panel.gifs.error || qsTr("No GIFs found")
                    size: 14
                    dim: true
                }
            }
        }

        SmoothList {
            anchors { fill: parent; bottomMargin: 46; leftMargin: 12; topMargin: 6 }
            visible: panel.page === "sticker"
            readonly property int columns: Math.max(3, Math.floor(width / 92))
            model: {
                const rows = []
                const add = (title, list) => {
                    if (!list || !list.length)
                        return
                    rows.push({ title: title, list: [] })
                    for (let i = 0; i < list.length; i += columns)
                        rows.push({ title: "", list: list.slice(i, i + columns) })
                }
                add(qsTr("Favorites"), panel.stickers.favorites)
                add(qsTr("Recent"), panel.stickers.recent)
                for (const pack of panel.stickers.packs || [])
                    add(pack.name, pack.stickers)
                add(qsTr("Received"), panel.stickers.received)
                return rows
            }
            delegate: Item {
                id: line
                required property var modelData
                width: ListView.view.width
                height: modelData.title ? 34 : 92
                Label { visible: line.modelData.title; anchors.verticalCenter: parent.verticalCenter; text: line.modelData.title; size: 13; strong: true; dim: true }
                Row {
                    Repeater {
                        model: line.modelData.list
                        Item {
                            id: sticker
                            required property string modelData
                            width: 92
                            height: 92
                            Rectangle { anchors { fill: parent; margins: 2 } radius: 10; color: Theme.surfaceHighlight; visible: stickerHover.hovered }
                            AnimatedPicture { anchors { fill: parent; margins: 8 } path: sticker.modelData; playing: stickerHover.hovered }
                            HoverHandler { id: stickerHover; cursorShape: Qt.PointingHandCursor }
                            TapHandler { onTapped: { Core.send({ do: "send_sticker", chat: panel.chatId, path: sticker.modelData, reply: panel.reply }); Ui.reply = null; panel.closed() } }
                            TapHandler {
                                acceptedButtons: Qt.RightButton
                                onTapped: point => {
                                    const favorite = panel.stickers.favorites.includes(sticker.modelData)
                                    Ui.menu([
                                        { icon: favorite ? "star-off" : "star", text: favorite ? qsTr("Remove from favorites") : qsTr("Add to favorites"),
                                          run: () => Core.send({ do: "favorite_sticker", path: sticker.modelData, on: !favorite }) },
                                        { icon: "delete", text: qsTr("Remove from the list"), danger: true, run: () => Core.send({ do: "forget_sticker", path: sticker.modelData }) }
                                    ], sticker, point.position.x, point.position.y)
                                }
                            }
                        }
                    }
                }
            }
            Label {
                anchors.centerIn: parent
                visible: !parent.count
                text: qsTr("Stickers you receive or favorite appear here")
                size: 14
                dim: true
            }
        }

        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 46
            color: Theme.surfaceElevated
            Rectangle { width: parent.width; height: 1; color: Theme.divider }
            Row {
                anchors.centerIn: parent
                spacing: 8
                Repeater {
                    model: [{ name: "emoji", icon: "emoji", text: qsTr("Emoji") }, { name: "gif", icon: "gif", text: qsTr("GIFs") }, { name: "sticker", icon: "sticker", text: qsTr("Stickers") }]
                    Rectangle {
                        id: tab
                        required property var modelData
                        width: 62
                        height: 34
                        radius: 17
                        color: panel.page === modelData.name ? Theme.surfaceSelected : tabHover.hovered ? Theme.surfaceHighlight : "transparent"
                        Icon { anchors.centerIn: parent; iconName: tab.modelData.icon; size: 22; color: panel.page === tab.modelData.name ? Theme.content : Theme.contentDim }
                        HoverHandler { id: tabHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: panel.pageChosen(tab.modelData.name) }
                        Hint { text: tab.modelData.text; shown: tabHover.hovered; y: -height - 6 }
                    }
                }
            }
        }
    }
}
