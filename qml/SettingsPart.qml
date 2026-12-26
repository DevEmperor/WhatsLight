import QtQuick
import WhatsLight

// The pages behind the entries of the settings
Item {
    id: page

    property string name
    // Title of the entry somebody looked for. The page scrolls there.
    property string wanted
    readonly property var privacy: Core.state.privacy || ({ rows: [], blocked: [] })
    readonly property var titles: ({
        general: qsTr("General"), privacy: qsTr("Privacy"), chats: qsTr("Chats"), notifications: qsTr("Notifications"),
        calls: qsTr("Calls"), storage: qsTr("Storage"), speech: qsTr("Transcription"), blocked: qsTr("Blocked contacts")
    })

    onNameChanged: {
        if (name === "privacy" || name === "blocked")
            Core.send({ do: "load_privacy" })
        if (name === "calls")
            Core.send({ do: "devices" })
    }
    function find(item, title) {
        for (const child of item.children) {
            if (child.title === title && child.lightUp)
                return child
            const found = find(child, title)
            if (found)
                return found
        }
        return null
    }
    function show(title) {
        const row = loader.item && find(loader.item, title)
        if (!row)
            return false
        const y = row.mapToItem(loader, 0, 0).y
        scroll.contentY = Math.max(0, Math.min(scroll.contentHeight - scroll.height, y - 80))
        row.lightUp()
        return true
    }

    PageHeader { id: header; title: page.titles[page.name] || ""; back: true; onBackClicked: Ui.pop() }

    SmoothPage {
        id: scroll
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: loader.height + 24
        Loader {
            id: loader
            width: parent.width
            sourceComponent: {
                switch (page.name) {
                case "general": return general
                case "privacy": return privacyPage
                case "blocked": return blocked
                case "chats": return chats
                case "notifications": return notifications
                case "calls": return calls
                case "storage": return storage
                case "speech": return speech
                }
                return null
            }
        }
    }
    // Once the rows have their places
    Timer { interval: 60; running: page.wanted !== ""; onTriggered: page.show(page.wanted) }

    Component { id: general; GeneralSettings { width: page.width } }
    Component { id: privacyPage; PrivacySettings { width: page.width } }
    Component { id: chats; ChatSettings { width: page.width } }
    Component { id: notifications; NotificationSettings { width: page.width } }
    Component { id: calls; CallSettings { width: page.width } }
    Component { id: storage; StorageSettings { width: page.width } }
    Component { id: speech; SpeechSettings { width: page.width } }
    Component {
        id: blocked
        Column {
            width: page.width
            Repeater {
                model: page.privacy.blocked || []
                PersonRow {
                    required property var modelData
                    width: page.width
                    person: modelData.id
                    title: modelData.name
                    note: qsTr("Unblock")
                    onClicked: Core.send({ do: "block", chat: modelData.id, on: false })
                }
            }
            EmptyNote {
                width: parent.width
                height: 320
                visible: !(page.privacy.blocked || []).length
                iconName: "block"
                title: qsTr("No blocked contacts")
                text: qsTr("You can block somebody from the menu of their chat. They can no longer call you or send you messages.")
            }
        }
    }
}
