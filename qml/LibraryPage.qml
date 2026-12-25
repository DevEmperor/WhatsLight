import QtQuick
import WhatsLight

// Media, docs and links from all chats
Item {
    id: page

    readonly property var library: Core.state.library || ({ items: [], loaded: false })
    readonly property var kinds: ({ media: "media", docs: "document", links: "link" })
    readonly property var orders: ({ "": qsTr("Newest first"), old: qsTr("Oldest first"), big: qsTr("Largest first") })
    property string order: ""
    property var sender: null // {id, title}
    // What was loaded before belongs to another tab
    readonly property bool current: library.kind === kinds[shared.tab] && library.order === order && library.sender === (sender ? sender.id : "")

    function load() { Core.send({ do: "library", kind: kinds[shared.tab], sender: sender ? sender.id : "", order: shared.tab === "links" && order === "big" ? "" : order }) }

    Component.onCompleted: load()

    PageHeader {
        id: header
        title: qsTr("Media")
        actions: [
            IconButton { iconName: "person"; tint: page.sender ? Theme.link : Theme.content; hint: qsTr("Choose a sender"); onClicked: Ui.dialog("person", { title: qsTr("Media from"), run: person => { page.sender = { id: person.id, title: person.title }; page.load() } }) },
            IconButton {
                iconName: "filter"
                tint: page.order ? Theme.link : Theme.content
                hint: qsTr("Sort")
                onClicked: Ui.menu(Object.keys(page.orders).map(key => ({ icon: page.order === key ? "check" : "", text: page.orders[key], run: () => { page.order = key; page.load() } })), this, 0, 44)
            }
        ]
    }
    Row {
        id: chips
        anchors { top: header.bottom; left: parent.left; leftMargin: 20 }
        height: visible ? 42 : 0
        visible: !!page.sender || page.order !== ""
        spacing: 8
        FilterChip { visible: !!page.sender; chosen: true; text: page.sender ? page.sender.title + "  ×" : ""; onClicked: { page.sender = null; page.load() } }
        FilterChip { visible: page.order !== ""; chosen: true; text: page.orders[page.order] + "  ×"; onClicked: { page.order = ""; page.load() } }
    }
    SharedMedia {
        id: shared
        anchors { top: chips.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        info: {
            const items = !page.current ? [] : page.library.order === "big" ? page.library.items.map(item => Object.assign({}, item, { month: "" })) : page.library.items
            return { loaded: page.current && page.library.loaded, media: tab === "media" ? items : [], docs: tab === "docs" ? items : [], links: tab === "links" ? items : [] }
        }
        onTabChanged: page.load()
        onMoreWanted: Core.send({ do: "library_more" })
    }
}
