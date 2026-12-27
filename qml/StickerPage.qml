import QtQuick
import QtQuick.Dialogs
import WhatsLight

// Stickers to choose from: favorites, recent ones, packs and those others sent
Item {
    id: page

    signal chosen(string path)
    readonly property var stickers: Core.state.stickers || ({ favorites: [], recent: [], received: [], packs: [], emojis: {} })
    readonly property var ownPacks: (stickers.packs || []).filter(pack => pack.own)

    // Stickers are found by what they show, and packs by their name
    function matches(path, emoji) { return ((stickers.emojis || {})[path] || []).some(one => emoji.has(one.replace(/\uFE0F/g, ""))) }

    function addMenu(item) {
        Ui.menu([
            { icon: "sticker", text: qsTr("New sticker"), run: () => Ui.dialog("newSticker") },
            { separator: true },
            { icon: "add", text: qsTr("New pack"), run: () => Ui.dialog("input", { title: qsTr("New sticker pack"), hint: qsTr("Name"), run: name => Core.send({ do: "create_pack", name: name.trim() }) }) },
            { icon: "folder", text: qsTr("Add pack from a file"), run: () => files.open() },
            { icon: "link", text: qsTr("Add pack from Signal"), run: () => Ui.dialog("input", { title: qsTr("Add pack from Signal"), hint: "https://signal.art/addstickers/…", run: link => Core.send({ do: "import_pack_link", link: link.trim() }) }) }
        ], item, 0, item.height)
    }
    function packMenu(pack, item, x, y) {
        const entries = []
        if (Ui.chat && pack.stickers.length)
            entries.push({ icon: "send", text: qsTr("Send pack to this chat"), run: () => Core.send({ do: "send_pack", chat: Ui.chat.id, dir: pack.dir }) })
        const order = stickers.packs.map(known => known.dir)
        const place = order.indexOf(pack.dir)
        const move = to => { order.splice(to, 0, order.splice(place, 1)[0]); Ui.set("pack_order", order) }
        if (place > 0)
            entries.push({ icon: "chevron-up", text: qsTr("Move up"), run: () => move(place - 1) })
        if (place < order.length - 1)
            entries.push({ icon: "chevron-down", text: qsTr("Move down"), run: () => move(place + 1) })
        entries.push({ icon: "delete", text: qsTr("Delete pack"), danger: true, run: () => Core.send({ do: "delete_pack", dir: pack.dir }) })
        Ui.menu(entries, item, x, y)
    }
    function stickerMenu(path, item, x, y) {
        const favorite = stickers.favorites.includes(path)
        const entries = [{ icon: favorite ? "star-off" : "star", text: favorite ? qsTr("Remove from favorites") : qsTr("Add to favorites"),
                           run: () => Core.send({ do: "favorite_sticker", path: path, on: !favorite }) }]
        for (const pack of ownPacks) {
            const inside = pack.stickers.includes(path)
            entries.push({ icon: inside ? "check" : "add", text: (inside ? qsTr("Remove from “%1”") : qsTr("Add to “%1”")).arg(pack.name),
                           run: () => Core.send({ do: "file_sticker", pack: pack.dir, path: path, on: !inside }) })
        }
        if (stickers.recent.includes(path))
            entries.push({ icon: "delete", text: qsTr("Remove from the list"), danger: true, run: () => Core.send({ do: "forget_sticker", path: path }) })
        Ui.menu(entries, item, x, y)
    }

    EmojiModel { id: names }
    SearchField {
        id: search
        anchors { left: parent.left; right: add.left; top: parent.top; margins: 10; rightMargin: 6 }
        placeholderText: qsTr("Search stickers")
    }
    IconButton {
        id: add
        anchors { right: parent.right; rightMargin: 8; verticalCenter: search.verticalCenter }
        iconName: "add"
        hint: qsTr("New sticker or pack")
        onClicked: page.addMenu(add)
    }

    SmoothList {
        id: list
        anchors { top: search.bottom; topMargin: 6; left: parent.left; leftMargin: 12; right: parent.right; bottom: parent.bottom }
        clip: true
        readonly property int columns: Math.max(3, Math.floor(width / 92))
        model: {
            const rows = []
            const word = search.text.trim().toLowerCase()
            const emoji = new Set(word ? names.matching(word, 300).map(one => one.replace(/\uFE0F/g, "")) : [])
            const add = (title, list, pack) => {
                const found = !word || pack && title.toLowerCase().includes(word) ? list || [] : (list || []).filter(path => page.matches(path, emoji))
                if (!found.length && (!pack || word))
                    return
                rows.push({ title: title, pack: pack || null, list: [] })
                for (let i = 0; i < found.length; i += columns)
                    rows.push({ title: "", pack: null, list: found.slice(i, i + columns), from: i })
            }
            add(qsTr("Favorites"), page.stickers.favorites)
            add(qsTr("Recent"), page.stickers.recent)
            for (const pack of page.stickers.packs || [])
                add(pack.name, pack.stickers, pack)
            add(qsTr("Received"), page.stickers.received)
            return rows
        }
        delegate: Item {
            id: line
            required property var modelData
            width: ListView.view.width
            height: modelData.title ? 34 : 92
            Label { visible: line.modelData.title; width: parent.width - 60; anchors.verticalCenter: parent.verticalCenter; text: line.modelData.title; size: 13; strong: true; dim: true }
            IconButton {
                id: more
                anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                visible: line.modelData.pack !== null
                width: 30
                height: 30
                iconName: "more"
                iconSize: 18
                tint: Theme.contentDim
                hint: line.modelData.pack ? qsTr("Menu of %1").arg(line.modelData.title) : ""
                onClicked: page.packMenu(line.modelData.pack, more, 0, more.height)
            }
            Row {
                Repeater {
                    model: line.modelData.list
                    Item {
                        id: sticker
                        required property string modelData
                        required property int index
                        width: 92
                        height: 92
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Sticker %1").arg(line.modelData.from + index + 1)
                        Accessible.onPressAction: page.chosen(modelData)
                        Rectangle { anchors { fill: parent; margins: 2 } radius: 10; color: Theme.surfaceHighlight; visible: hover.hovered }
                        AnimatedPicture { anchors { fill: parent; margins: 8 } path: sticker.modelData; playing: hover.hovered }
                        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: page.chosen(sticker.modelData) }
                        TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => page.stickerMenu(sticker.modelData, sticker, point.position.x, point.position.y) }
                    }
                }
            }
        }
        EmptyNote {
            anchors.fill: parent
            visible: !list.count
            iconName: "sticker"
            title: search.text ? qsTr("No stickers found") : qsTr("No stickers yet")
            text: search.text ? qsTr("Try another word") : qsTr("Stickers you receive or favorite appear here")
        }
    }

    FileDialog {
        id: files
        parentWindow: Ui.window
        title: qsTr("Add pack from a file")
        nameFilters: [qsTr("Sticker packs (%1)").arg("*.wastickers *.zip")]
        onAccepted: { const paths = Desktop.localFiles([selectedFile]); if (paths.length) Core.send({ do: "import_pack", path: paths[0] }) }
    }
}
