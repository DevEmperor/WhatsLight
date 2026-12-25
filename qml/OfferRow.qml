import QtQuick
import WhatsLight

// A product, an order or a planned call. Buying happens on the phone.
Bubble {
    id: row

    readonly property var offer: message.extra
    readonly property bool call: offer.what === "planned_call"

    paddingTop: 8
    paddingBottom: 0
    paddingLeft: 0
    paddingRight: 0
    metaBottom: actions.visible ? 45 : 4
    contentWidth: Math.min(maximumContentWidth, 320)
    contentHeight: column.implicitHeight + (actions.visible ? 64 : 26)

    Column {
        id: column
        x: 12
        width: parent.width - 24
        spacing: 7
        Item {
            width: parent.width
            height: Math.max(46, words.implicitHeight)
            Rectangle {
                width: 46
                height: 46
                radius: 10
                color: Theme.bubbleOverlay
                Icon { anchors.centerIn: parent; iconName: row.call ? (row.offer.video ? "video-filled" : "call-filled") : "storefront"; size: 24; color: Theme.accent }
            }
            Column {
                id: words
                x: 58
                width: parent.width - x
                spacing: 2
                Label {
                    width: parent.width
                    text: row.offer.name || row.offer.title || (row.call ? (row.offer.video ? qsTr("Video call") : qsTr("Voice call")) : row.offer.what === "order" ? qsTr("Order") : qsTr("Product"))
                    size: 15.5
                    strong: true
                    wrapMode: Text.Wrap
                    maximumLineCount: 3
                }
                Label { width: parent.width; visible: text; text: row.call ? row.offer.when || "" : row.offer.price || ""; size: 13.5; dim: true; wrapMode: Text.Wrap }
                Label { width: parent.width; visible: !!row.offer.items; text: row.offer.items === 1 ? qsTr("1 item") : qsTr("%1 items").arg(row.offer.items || 0); size: 13.5; dim: true }
            }
        }
        Label { width: parent.width; visible: text; text: row.offer.text || ""; size: 14; wrapMode: Text.Wrap; maximumLineCount: 5 }
    }
    CardActions {
        id: actions
        y: parent.height - 39
        width: parent.width
        visible: entries.length > 0
        entries: {
            const list = []
            if (row.offer.link)
                list.push({ text: qsTr("View"), run: () => Core.send({ do: "open_link", link: row.offer.link }) })
            if (row.offer.seller && !row.message.outgoing)
                list.push({ text: qsTr("Message business"), run: () => Ui.openChat(row.offer.seller) })
            return list
        }
    }
}
