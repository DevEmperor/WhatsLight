import QtQuick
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

    function send(request) {
        Core.send(Object.assign({ chat: chatId, reply: reply }, request))
        Ui.reply = null
        closed()
    }

    onPageChanged: { load(); turned.restart() }
    Component.onCompleted: { load(); entrance.restart() }
    transform: entrance.shift
    Entrance { id: entrance; item: panel; fromY: 40; time: 160 }
    Entrance { id: turned; item: pages; time: 110 }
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

        Item {
            id: pages
            anchors { fill: parent; bottomMargin: 46 }
            EmojiGrid {
                anchors.fill: parent
                visible: panel.page === "emoji"
                onChosen: emoji => panel.emojiChosen(emoji)
            }
            Loader {
                anchors.fill: parent
                active: panel.page === "gif"
                sourceComponent: GifPage { onChosen: id => panel.send({ do: "send_gif", id: id }) }
            }
            Loader {
                anchors.fill: parent
                active: panel.page === "sticker"
                sourceComponent: StickerPage { onChosen: path => panel.send({ do: "send_sticker", path: path }) }
            }
        }

        Item {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 46
            Divider { width: parent.width }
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
                        Accessible.role: Accessible.PageTab
                        Accessible.name: modelData.text
                        Accessible.selected: panel.page === modelData.name
                        Accessible.onPressAction: panel.pageChosen(modelData.name)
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
