import QtQuick
import WhatsLight

// The address book with a search field, to open a chat or to choose several people
Item {
    id: people

    property bool choosing: false
    property bool chats: false      // also groups and chats, for forwarding
    property bool numbers: false    // with chats also numbers that are in neither
    property int most: 0            // how many can be chosen, 0 for any number
    property var chosen: ({})
    property var without: ({})      // people who are in the group already
    property alias header: above.data
    readonly property var chosenIds: Object.keys(chosen)
    signal picked(var person)

    function toggle(person) {
        const next = Object.assign({}, chosen)
        if (next[person.id])
            delete next[person.id]
        else if (!most || Object.keys(next).length < most)
            next[person.id] = person.title
        else
            return Ui.toast(qsTr("You can choose up to %1 chats").arg(most))
        chosen = next
    }
    function refresh() {
        const words = field.text.trim().toLowerCase().split(/\s+/).filter(word => word)
        const digits = field.text.replace(/\D/g, "")
        const fits = person => {
            if (without[person.id])
                return false
            const parts = (person.title || "").toLowerCase()
            return words.every(word => parts.includes(word))
                || (digits.length > 2 && (person.text || "").replace(/\D/g, "").includes(digits))
        }
        const rows = []
        if (chats) {
            const recent = []
            for (let i = 0; i < Core.chats.count; ++i) {
                const row = Core.chats.at(i)
                if (row.kind === "chat" && !row.channel && fits(row))
                    recent.push({ kind: "person", id: row.id, title: row.title, text: "", group: !!row.group })
            }
            if (recent.length)
                rows.push({ kind: "heading", title: qsTr("Recent chats") }, ...recent)
        }
        const known = ({})
        for (const row of rows)
            known[row.id] = true
        let letter = ""
        const contacts = []
        for (let i = 0; i < Core.contacts.count; ++i) {
            const row = Core.contacts.at(i)
            if (known[row.id] || !fits(row))
                continue
            if (!chats && !words.length && row.letter !== letter) {
                letter = row.letter
                contacts.push({ kind: "heading", title: letter })
            }
            contacts.push({ kind: "person", id: row.id, title: row.title, text: row.text || "", me: !!row.me })
        }
        if (chats && contacts.length)
            rows.push({ kind: "heading", title: qsTr("Contacts") })
        // Somebody who is not in the address book
        const number = field.text.trim()
        if ((!chats || numbers) && !rows.length && !contacts.length && /^[+\d][\d\s()\/.-]{5,}$/.test(number))
            contacts.push({ kind: "number", title: number, text: looking ? qsTr("Looking for the number…") : wrongNumber || qsTr("Not in your contacts") })
        list.model = rows.concat(contacts)
    }
    // WhatsApp gets asked who uses the number
    property bool looking: false
    property string lookedFor
    property string wrongNumber
    function look(number) {
        if (looking)
            return
        looking = true
        lookedFor = number
        refresh()
        Core.send({ do: "new_contact", phone: number, stay: true })
    }
    Connections {
        target: Core
        enabled: people.looking
        function onHappened(name, data) {
            if (name !== "contact")
                return
            people.looking = false
            people.wrongNumber = data.error || ""
            const person = { id: data.chat, title: people.lookedFor }
            people.refresh()
            if (data.error)
                return
            if (people.choosing)
                people.toggle(person)
            else
                people.picked(person)
        }
    }
    function focusSearch() { field.forceActiveFocus() }

    onWithoutChanged: refresh()
    Component.onCompleted: { refresh(); field.forceActiveFocus() }
    Connections { target: Core.contacts; function onCountChanged() { people.refresh() } }

    SearchField {
        id: field
        anchors { top: parent.top; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search name or number")
        onTextChanged: { people.wrongNumber = ""; people.refresh() }
        Keys.onReturnPressed: {
            const first = list.model.find(row => row.kind !== "heading")
            if (!first)
                return
            if (first.kind === "number")
                people.look(first.title)
            else if (people.choosing)
                people.toggle(first)
            else
                people.picked(first)
        }
    }

    Flow {
        id: chips
        anchors { top: field.bottom; topMargin: visible ? 10 : 0; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        height: visible ? Math.min(implicitHeight, 120) : 0
        clip: true
        visible: people.choosing && people.chosenIds.length
        spacing: 6
        Repeater {
            model: people.chosenIds
            Rectangle {
                id: chip
                required property string modelData
                width: name.width + 62
                height: 32
                radius: 16
                color: Theme.surfaceEmphasized
                Avatar { x: 3; anchors.verticalCenter: parent.verticalCenter; size: 26; person: chip.modelData; group: person.endsWith("@g.us") }
                Label { id: name; x: 36; width: Math.min(implicitWidth, 150); anchors.verticalCenter: parent.verticalCenter; text: people.chosen[chip.modelData] || ""; size: 13.5 }
                IconButton {
                    anchors { right: parent.right; rightMargin: 3; verticalCenter: parent.verticalCenter }
                    width: 24
                    height: 24
                    iconName: "close"
                    iconSize: 15
                    tint: Theme.contentDim
                    Accessible.name: qsTr("Remove %1").arg(name.text)
                    onClicked: people.toggle({ id: chip.modelData })
                }
            }
        }
    }

    SmoothList {
        id: list
        anchors { top: chips.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
        header: Column { width: list.width; children: [above] }
        onHeaderItemChanged: positionViewAtBeginning()
        onOriginYChanged: if (contentY - originY < 200) positionViewAtBeginning()
        delegate: Item {
            id: entry
            required property var modelData
            readonly property bool heading: modelData.kind === "heading"
            width: ListView.view.width
            height: heading ? 40 : 68
            Label { visible: entry.heading; x: 24; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData.title; size: 14.5; color: Theme.link; strong: true }
            Loader {
                anchors.fill: parent
                active: !entry.heading
                sourceComponent: PersonRow {
                    person: entry.modelData.id || ""
                    title: entry.modelData.title
                    text: entry.modelData.text || ""
                    group: !!entry.modelData.group
                    iconName: entry.modelData.kind === "number" ? "person-add" : ""
                    choosing: people.choosing && !iconName
                    checked: !!people.chosen[entry.modelData.id]
                    onClicked: iconName ? people.look(entry.modelData.title) : people.choosing ? people.toggle(entry.modelData) : people.picked(entry.modelData)
                }
            }
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 90 }
            visible: !list.count
            text: qsTr("No contacts found")
            size: 14.5
            dim: true
        }
    }
    Column { id: above; width: list.width; visible: !field.text }
}
