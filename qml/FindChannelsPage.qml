import QtQuick
import WhatsLight

// The directory of WhatsApp: channels to follow, by words, view and category
Item {
    id: page

    property var channels: []
    property string view: "RECOMMENDED"
    property string category
    property string next // where the next page starts
    property bool loading: true
    property bool failed: false
    readonly property var views: [{ key: "RECOMMENDED", text: qsTr("Recommended") }, { key: "TRENDING", text: qsTr("Trending") }, { key: "POPULAR", text: qsTr("Most popular") }, { key: "NEW", text: qsTr("New") }]
    readonly property var categories: [{ key: "", text: qsTr("All categories") }, { key: "NEWS", text: qsTr("News & information") }, { key: "ENTERTAINMENT", text: qsTr("Entertainment") }, { key: "SPORTS", text: qsTr("Sports") },
                                       { key: "LIFESTYLE", text: qsTr("Lifestyle") }, { key: "PEOPLE", text: qsTr("People") }, { key: "BUSINESS", text: qsTr("Business") }, { key: "ORGANIZATIONS", text: qsTr("Organizations") }]

    function load(after) {
        const words = search.text.trim()
        // The link of a channel leads straight to it
        if (words.includes("whatsapp.com/channel/"))
            return Core.send({ do: "find_channel", link: words })
        typing.stop()
        // What is there stays until the answer comes, so the list does not flicker with every letter
        loading = true
        failed = false
        if (!after)
            next = ""
        Core.send({ do: "browse_channels", text: words, view: view, category: category, after: after || null })
    }
    Component.onCompleted: load()
    onViewChanged: load()
    onCategoryChanged: load()

    // A channel opens as soon as it is followed
    property var mine: ({})
    Connections {
        target: Ui
        function onChatChanged() { if (Ui.chat && Ui.chat.channel) page.mine = Object.assign({}, page.mine, { [Ui.chat.id]: true }) }
    }
    Connections {
        target: Core
        function onHappened(name, data) {
            if (name === "channels_found" && data.text === search.text.trim() && data.view === page.view && data.category === page.category) {
                // A page may bring some of the one before again
                const known = data.after ? page.channels : []
                const all = known.concat((data.channels || []).filter(channel => !known.some(other => other.id === channel.id)))
                if (JSON.stringify(all) !== JSON.stringify(page.channels))
                    page.channels = all
                page.next = data.next || ""
                page.failed = !!data.failed
                page.loading = false
            }
        }
    }

    PageHeader { id: header; title: qsTr("Find channels"); back: true; onBackClicked: Ui.pop() }
    SearchField {
        id: search
        anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search or paste a link")
        onTextChanged: typing.restart()
        Keys.onReturnPressed: page.load()
        Timer { id: typing; interval: 250; onTriggered: page.load() }
    }
    Row {
        id: chips
        anchors { top: search.bottom; topMargin: 10 }
        x: 20
        spacing: 8
        FilterChip {
            id: viewChip
            readonly property var chosenView: page.views.find(view => view.key === page.view)
            visible: search.text.trim() === ""
            text: chosenView.text + "  ▾"
            Accessible.name: qsTr("Show %1").arg(chosenView.text)
            chosen: true
            onClicked: Ui.menu(page.views.map(view => ({ icon: view.key === page.view ? "check" : "", text: view.text, run: () => page.view = view.key })), viewChip, 0, height + 4)
        }
        FilterChip {
            id: categoryChip
            readonly property var chosenCategory: page.categories.find(category => category.key === page.category)
            text: chosenCategory.text + "  ▾"
            Accessible.name: qsTr("Category %1").arg(chosenCategory.text)
            chosen: page.category !== ""
            onClicked: Ui.menu(page.categories.map(category => ({ icon: category.key === page.category ? "check" : "", text: category.text, run: () => page.category = category.key })), categoryChip, 0, height + 4)
        }
    }

    SmoothList {
        id: list
        anchors { top: chips.bottom; topMargin: 10; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: page.channels
        onAtYEndChanged: if (atYEnd && page.next && !page.loading) page.load(page.next)
        delegate: PersonRow {
            required property var modelData
            readonly property bool followed: modelData.role !== "" || !!page.mine[modelData.id]
            width: ListView.view.width
            person: modelData.id
            symbol: "channels"
            title: modelData.name
            text: modelData.count === "1" ? qsTr("1 follower") : qsTr("%1 followers").arg(modelData.count)
            note: followed ? qsTr("Following") : ""
            verified: !!modelData.verified
            onClicked: Ui.dialog("channel", modelData)
        }
        footer: Item {
            width: list.width
            height: words.visible ? words.height + 60 : 0
            Paragraph {
                id: words
                anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: page.channels.length ? 14 : 60 }
                width: parent.width - 60
                visible: text !== ""
                horizontalAlignment: Text.AlignHCenter
                text: page.failed ? qsTr("The channels can't be loaded right now, please try again later") : page.channels.length ? "" : page.loading ? qsTr("Loading") : qsTr("No channels found")
                size: 14.5
                dim: true
            }
        }
    }
}
