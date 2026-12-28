import QtQuick
import WhatsLight

// Everything shared in a chat or in all of them, by month. Several can be chosen
Item {
    id: shared

    property var info: ({ media: [], docs: [], links: [] })
    property string tab: "media"
    property bool choosing: false
    property var chosen: ({}) // message ids
    readonly property var chosenIds: Object.keys(chosen)
    readonly property int columns: Math.max(3, Math.floor((width - 20) / 118))
    // The end of the list comes into view
    signal moreWanted()

    onTabChanged: stop()
    onVisibleChanged: if (!visible) stop()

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
    function toggle(message) {
        const next = Object.assign({}, chosen)
        next[message] ? delete next[message] : next[message] = true
        chosen = next
        choosing = Object.keys(next).length > 0
    }
    function stop() { choosing = false; chosen = ({}) }
    function finish(request) {
        Core.send(Object.assign({ messages: chosenIds }, request))
        stop()
    }
    function showMenu(item, x, y, from) {
        const message = item.message
        const chat = item.chat || info.id
        const send = request => () => Core.send(Object.assign({ message: message }, request))
        const entries = [
            { icon: "chats", text: qsTr("Go to message"), run: () => Ui.openChat(chat, message) },
            { icon: "forwarded", text: qsTr("Forward"), run: () => Ui.dialog("forward", { messages: [message] }) },
            { icon: "star", text: qsTr("Star"), run: () => Core.send({ do: "star", messages: [message], on: true }) }
        ]
        if (item.url) {
            entries.push({ icon: "copy", text: qsTr("Copy link"), run: () => { Desktop.copy(item.url); Ui.toast(qsTr("Link copied")) } })
        } else {
            entries.push({ icon: "save", text: qsTr("Save as…"), run: send({ do: "save_as" }) })
            if (item.path)
                entries.push({ icon: "folder", text: qsTr("Show in folder"), run: send({ do: "show_in_folder" }) })
            entries.push({ separator: true })
            entries.push({ icon: "select", text: qsTr("Select"), run: () => toggle(message) })
        }
        Ui.menu(entries, from, x, y)
    }

    Row {
        id: tabs
        width: parent.width
        height: 46
        visible: !shared.choosing
        Repeater {
            model: [{ name: "media", text: qsTr("Media") }, { name: "docs", text: qsTr("Docs") }, { name: "links", text: qsTr("Links") }]
            Item {
                id: entry
                required property var modelData
                width: tabs.width / 3
                height: 46
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.text
                Accessible.selected: shared.tab === modelData.name
                Accessible.onPressAction: shared.tab = modelData.name
                Label { anchors.centerIn: parent; text: entry.modelData.text; size: 15; strong: true; color: shared.tab === entry.modelData.name ? Theme.content : Theme.contentDim }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 3; color: Theme.accent; visible: shared.tab === entry.modelData.name }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: shared.tab = entry.modelData.name }
            }
        }
    }
    Item {
        width: parent.width
        height: 46
        visible: shared.choosing
        IconButton { id: leave; x: 14; anchors.verticalCenter: parent.verticalCenter; iconName: "close"; hint: qsTr("Cancel"); onClicked: shared.stop() }
        Label { anchors { left: leave.right; leftMargin: 10; verticalCenter: parent.verticalCenter } text: qsTr("%1 selected").arg(shared.chosenIds.length); size: 15 }
        Row {
            anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
            spacing: 2
            IconButton { iconName: "star"; hint: qsTr("Star"); onClicked: shared.finish({ do: "star", on: true }) }
            IconButton { iconName: "save"; hint: qsTr("Save files"); onClicked: shared.finish({ do: "save_many" }) }
            IconButton { iconName: "delete"; hint: qsTr("Delete"); onClicked: { Ui.dialog("deleteMessages", { messages: shared.chosenIds, everyone: false }); shared.stop() } }
            IconButton { iconName: "forwarded"; hint: qsTr("Forward"); onClicked: { Ui.dialog("forward", { messages: shared.chosenIds }); shared.stop() } }
        }
    }
    SmoothList {
        id: list
        anchors { top: tabs.bottom; topMargin: 6; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: shared.tab === "media" ? shared.months(shared.info.media, true)
               : shared.tab === "docs" ? shared.months(shared.info.docs, false) : shared.info.links.map(link => ({ link: link }))
        onAtYEndChanged: if (atYEnd && count) shared.moreWanted()
        delegate: Loader {
            id: line
            required property var modelData
            width: ListView.view.width
            sourceComponent: modelData.heading !== undefined ? heading : modelData.items ? tiles : modelData.item ? document : link

            Component { id: heading; Label { height: line.modelData.heading ? 38 : 4; leftPadding: shared.tab === "media" ? 12 : 26; verticalAlignment: Text.AlignVCenter; text: line.modelData.heading; size: 13; strong: true; dim: true } }
            Component {
                id: tiles
                Row {
                    leftPadding: 10
                    bottomPadding: 6
                    spacing: 6
                    Repeater {
                        model: line.modelData.items
                        MediaTile {
                            required property var modelData
                            item: modelData
                            width: (shared.width - 20 - (shared.columns - 1) * 6) / shared.columns
                            height: width
                            choosing: shared.choosing
                            checked: !!shared.chosen[modelData.message]
                            onToggled: shared.toggle(modelData.message)
                            onMenuWanted: (x, y, from) => shared.showMenu(modelData, x, y, from)
                        }
                    }
                }
            }
            Component {
                id: document
                SettingRow {
                    readonly property var file: line.modelData.item
                    iconName: shared.chosen[file.message] ? "check-circle" : "document"
                    brief: true
                    title: file.name
                    text: [file.chatName, file.ending, file.size, file.time].filter(part => part).join(" • ")
                    onClicked: shared.choosing ? shared.toggle(file.message) : Core.send({ do: "open", message: file.message })
                    TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => shared.showMenu(parent.file, point.position.x, point.position.y, parent) }
                }
            }
            Component {
                id: link
                SettingRow {
                    readonly property var page: line.modelData.link
                    iconName: "link"
                    brief: true
                    title: page.title || page.url
                    // The menu copies all of it
                    text: [page.title ? page.url.replace(/^https?:\/\/(www\.)?/, "").replace(/[/?#].*$/, "") : "", page.chatName, page.chatName || !page.title ? page.time : ""].filter(part => part).join(" • ")
                    onClicked: Core.send({ do: "open_link", link: page.url })
                    TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => shared.showMenu(parent.page, point.position.x, point.position.y, parent) }
                }
            }
        }
        EmptyNote {
            anchors.fill: parent
            visible: !list.count
            iconName: shared.tab === "media" ? "image" : shared.tab === "docs" ? "document" : "link"
            title: !shared.info.loaded ? qsTr("Loading") : shared.tab === "media" ? qsTr("No media") : shared.tab === "docs" ? qsTr("No docs") : qsTr("No links")
            text: !shared.info.loaded ? "" : shared.tab === "media" ? qsTr("Photos, videos and GIFs appear here") : shared.tab === "docs" ? qsTr("Files appear here") : qsTr("Links from messages appear here")
        }
    }
}
