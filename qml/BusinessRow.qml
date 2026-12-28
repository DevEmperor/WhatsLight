import QtQuick
import WhatsLight

// Message of a business with buttons below
Bubble {
    id: row

    readonly property var card: message.extra.card || null
    readonly property var buttons: card ? card.buttons || [] : []
    readonly property var image: card && card.image ? card.image : null

    grows: !buttons.length && !image
    pictureCorner: image !== null
    contentWidth: buttons.length || image ? Math.min(maximumContentWidth, 330) : body.implicitWidth
    contentHeight: (image ? 176 : 0) + body.implicitHeight + (buttons.length ? 6 + buttons.length * 40 : 0)
    paddingBottom: buttons.length ? 0 : 8
    metaBottom: buttons.length ? buttons.length * 40 + 3 : 3

    RoundedImage {
        x: -6
        y: -3
        width: parent.width + 10
        height: 170
        visible: row.image !== null
        path: row.image ? row.image.path || "" : ""
    }
    BodyText {
        id: body
        y: row.image ? 176 : 0
        width: parent.width
        height: implicitHeight
        message: row.message
        maximumWidth: row.maximumContentWidth
        metaWidth: row.metaWidth
    }
    Column {
        x: -9
        y: body.y + body.height + 6
        width: parent.width + 16
        Repeater {
            model: row.buttons
            Item {
                id: button
                required property var modelData
                required property int index
                width: parent.width
                height: 40
                Accessible.role: Accessible.Button
                Accessible.name: modelData.label
                opacity: row.card.sending || !modelData.action ? 0.5 : 1
                Divider { width: parent.width }
                Row {
                    anchors.centerIn: parent
                    spacing: 6
                    Icon {
                        iconName: button.modelData.action === "open" ? "open-in-new" : button.modelData.action === "copy" ? "copy"
                                  : button.modelData.action === "select" ? "list" : button.modelData.action === "reply" ? "undo" : "phone"
                        size: 18
                        color: Theme.chatLink
                    }
                    Label { text: button.modelData.label; size: 14; strong: true; color: Theme.chatLink }
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        const id = row.message.messageId
                        const at = button.index
                        switch (button.modelData.action) {
                        case "open": Core.send({ do: "open_link", link: button.modelData.url }); break
                        case "copy": Desktop.copy(button.modelData.copy); Ui.toast(qsTr("Copied")); break
                        case "reply": Core.send({ do: "press_button", message: id, button: at }); break
                        case "select":
                            Ui.menu(button.modelData.options.map((option, choice) => ({
                                icon: "", text: option.title, run: () => Core.send({ do: "press_button", message: id, button: at, choice: choice })
                            })), button, 0, button.height)
                            break
                        default: Ui.toast(qsTr("This only works on your phone"))
                        }
                    }
                }
            }
        }
    }
}
