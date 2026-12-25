import QtQuick
import WhatsLight

// Everything shared in a chat, by month
Item {
    id: shared

    property var info: ({ media: [], docs: [], links: [] })
    property string tab: "media"
    readonly property int columns: Math.max(3, Math.floor((width - 20) / 118))

    function months(list, group) {
        const rows = []
        let month = null
        for (const item of list) {
            if (item.month !== month) {
                month = item.month
                rows.push({ heading: month || "" })
            }
            const last = rows[rows.length - 1]
            if (group && last.items && last.items.length < columns)
                last.items.push(item)
            else
                rows.push(group ? { items: [item] } : { item: item })
        }
        return rows
    }

    Row {
        id: tabs
        width: parent.width
        height: 46
        Repeater {
            model: [{ name: "media", text: qsTr("Media") }, { name: "docs", text: qsTr("Docs") }, { name: "links", text: qsTr("Links") }]
            Item {
                id: entry
                required property var modelData
                width: tabs.width / 3
                height: 46
                Label { anchors.centerIn: parent; text: entry.modelData.text; size: 15; strong: true; color: shared.tab === entry.modelData.name ? Theme.content : Theme.contentDim }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 3; color: Theme.accent; visible: shared.tab === entry.modelData.name }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shared.tab = entry.modelData.name }
            }
        }
    }
    SmoothList {
        id: list
        anchors { top: tabs.bottom; topMargin: 6; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: shared.tab === "media" ? shared.months(shared.info.media, true)
               : shared.tab === "docs" ? shared.months(shared.info.docs, false) : shared.info.links.map(link => ({ link: link }))
        delegate: Loader {
            id: line
            required property var modelData
            width: ListView.view.width
            sourceComponent: modelData.heading !== undefined ? heading : modelData.items ? tiles : modelData.item ? document : link

            Component { id: heading; Label { x: 20; height: line.modelData.heading ? 38 : 4; leftPadding: 20; verticalAlignment: Text.AlignVCenter; text: line.modelData.heading; size: 13; strong: true; dim: true } }
            Component {
                id: tiles
                Row {
                    leftPadding: 10
                    bottomPadding: 6
                    spacing: 6
                    Repeater {
                        model: line.modelData.items
                        MediaTile { required property var modelData; item: modelData; width: (shared.width - 20 - (shared.columns - 1) * 6) / shared.columns; height: width }
                    }
                }
            }
            Component {
                id: document
                SettingRow {
                    readonly property var file: line.modelData.item
                    iconName: "document"
                    title: file.name
                    text: [file.ending, file.size, file.time].filter(part => part).join(" • ")
                    onClicked: Core.send({ do: "open", message: file.message })
                }
            }
            Component {
                id: link
                SettingRow {
                    readonly property var page: line.modelData.link
                    iconName: "link"
                    title: page.title || page.url
                    text: page.title ? page.url : page.time
                    onClicked: Core.send({ do: "open_link", link: page.url })
                }
            }
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 70 }
            visible: !list.count
            text: !shared.info.loaded ? qsTr("Loading") : shared.tab === "media" ? qsTr("No media") : shared.tab === "docs" ? qsTr("No docs") : qsTr("No links")
            size: 14.5
            dim: true
        }
    }
}
