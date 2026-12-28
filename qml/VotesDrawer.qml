import QtQuick
import WhatsLight

// How a poll stands: every answer with its bar, those with the most votes first, and who chose it. Stays up to date.
Item {
    id: drawer

    // Still to be seen for a moment when it closes
    property var poll: ({ options: [] })
    readonly property var told: Core.state.votes || null
    onToldChanged: if (told) take(told)
    Component.onCompleted: if (told) take(told)

    property string message
    // Answers keep their place while votes come in, or they would jump away from below the pointer
    property var order: []
    property var unfolded: ({})
    readonly property int most: poll.options.reduce((most, option) => Math.max(most, option.votes), 0)

    function take(next) {
        if (next.message !== message || next.options.length !== order.length) {
            const people = next.options.reduce((sum, option) => sum + option.people.length, 0)
            order = next.options.map((_, index) => index).sort((a, b) => next.options[b].votes - next.options[a].votes || a - b)
            // A few names fit all at once. With more of them the answers come first, and a click shows who it was
            unfolded = Object.assign({}, people <= 12 ? next.options.map(() => true) : [])
            scroller.contentY = 0
        }
        message = next.message
        poll = next
    }
    function fold(index) {
        const next = Object.assign({}, unfolded)
        next[index] = !next[index]
        unfolded = next
    }
    function count(votes) { return votes === 1 ? qsTr("1 vote") : qsTr("%1 votes").arg(votes) }

    DrawerHeader { id: header; title: drawer.poll.quiz ? qsTr("Quiz answers") : qsTr("Poll details"); onClosed: Ui.closeDrawer() }
    SmoothPage {
        id: scroller
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 24
        Column {
            id: column
            width: parent.width

            Label { x: 24; width: parent.width - 48; topPadding: 6; text: drawer.poll.question || ""; size: 17; strong: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Label {
                x: 24
                width: parent.width - 48
                topPadding: 6
                bottomPadding: 16
                readonly property int voters: drawer.poll.voters || 0
                text: [drawer.poll.members ? qsTr("%1 of %2 members voted").arg(voters).arg(drawer.poll.members)
                                           : voters === 1 ? qsTr("1 person voted") : qsTr("%1 people voted").arg(voters),
                       drawer.poll.endText || "", drawer.poll.hidden ? qsTr("Names are hidden") : ""].filter(part => part).join(" · ")
                size: 13.5
                dim: true
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }

            Repeater {
                model: drawer.order.length
                Item {
                    id: option

                    required property int index
                    readonly property int which: drawer.order[index]
                    readonly property var data_: drawer.poll.options[which] || ({ text: "", votes: 0, people: [] })
                    readonly property var people: data_.people
                    readonly property bool open: people.length > 0 && !!drawer.unfolded[which]
                    readonly property bool leads: data_.votes > 0 && data_.votes === drawer.most

                    width: column.width
                    height: head.height + names.height
                    clip: names.moving

                    Divider { width: parent.width }
                    Item {
                        id: head
                        width: parent.width
                        height: folded.y + (option.people.length ? folded.height + 12 : 6)
                        activeFocusOnTab: option.people.length > 0
                        Accessible.role: Accessible.Button
                        Accessible.name: option.data_.text + ", " + drawer.count(option.data_.votes)
                        Accessible.description: option.open ? qsTr("Hide who voted for it") : qsTr("Show who voted for it")
                        Accessible.onPressAction: toggle()
                        Keys.onSpacePressed: toggle()
                        Keys.onReturnPressed: toggle()
                        function toggle() { if (option.people.length) drawer.fold(option.which) }

                        Rectangle {
                            anchors { fill: parent; leftMargin: 8; rightMargin: 8; topMargin: 5; bottomMargin: 4 }
                            radius: 12
                            color: hover.hovered && option.people.length ? Theme.hover : "transparent"
                            border { width: head.activeFocus ? 2 : 0; color: Theme.accent }
                        }
                        Label {
                            id: words
                            x: 24
                            y: 16
                            width: parent.width - 48 - votes.width - 12
                            text: option.data_.text
                            size: 15
                            wrapMode: Text.Wrap
                            elide: Text.ElideNone
                        }
                        // The one in front has a star, the right answer of a quiz a tick
                        Rectangle {
                            id: votes
                            readonly property bool special: drawer.poll.quiz ? !!option.data_.correct : option.leads
                            anchors { right: parent.right; rightMargin: 24 }
                            y: 14
                            width: inside.width + 16
                            height: 22
                            radius: 6
                            color: special ? Theme.accentDim : Theme.surfaceHighlight
                            Row {
                                id: inside
                                x: 8
                                height: parent.height
                                spacing: 4
                                Icon { anchors.verticalCenter: parent.verticalCenter; visible: votes.special; iconName: drawer.poll.quiz ? "check" : "star-filled"; size: 13; color: Theme.accentEmphasized }
                                Label { anchors.verticalCenter: parent.verticalCenter; text: drawer.count(option.data_.votes); size: 12.5; strong: true; color: votes.special ? Theme.accentEmphasized : Theme.content }
                            }
                        }
                        VoteBar {
                            id: bar
                            x: 24
                            y: words.y + words.height + 9
                            width: parent.width - 48
                            height: 6
                            radius: 3
                            share: option.data_.share || 0
                        }
                        Item {
                            id: folded
                            x: 24
                            y: bar.y + bar.height + 8
                            width: parent.width - 48
                            height: 26
                            visible: option.people.length > 0
                            readonly property int room: Math.max(1, Math.floor((width - 80) / 17))
                            readonly property int faces: option.people.length <= room ? option.people.length : room - 1
                            FacePile {
                                id: pile
                                anchors.verticalCenter: parent.verticalCenter
                                size: 24
                                ring: 2
                                people: option.people.slice(0, folded.faces).map(person => person.id)
                                opacity: option.open ? 0 : 1
                                visible: opacity > 0
                                Behavior on opacity { NumberAnimation { duration: Theme.time(120) } }
                            }
                            Label {
                                anchors { left: pile.right; leftMargin: 8; verticalCenter: parent.verticalCenter }
                                visible: pile.visible && option.people.length > folded.faces
                                opacity: pile.opacity
                                text: "+" + (option.people.length - folded.faces)
                                size: 13
                                dim: true
                            }
                            Label { anchors.verticalCenter: parent.verticalCenter; visible: !pile.visible; text: qsTr("Hide names"); size: 13; dim: true }
                            Icon { anchors { right: parent.right; verticalCenter: parent.verticalCenter } iconName: option.open ? "chevron-up" : "chevron-down"; size: 20 }
                        }
                        HoverHandler { id: hover; enabled: option.people.length > 0; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: head.toggle() }
                    }
                    Item {
                        id: names
                        readonly property bool moving: height !== wanted
                        readonly property real wanted: option.open ? option.people.length * 48 + 8 : 0
                        y: head.height - 4
                        width: parent.width
                        height: wanted
                        clip: true
                        Behavior on height { NumberAnimation { duration: Theme.time(160); easing.type: Easing.OutCubic } }
                        Loader {
                            width: parent.width
                            active: names.height > 0 || option.open
                            sourceComponent: Column {
                                Repeater {
                                    model: option.people
                                    Item {
                                        id: person
                                        required property var modelData
                                        width: names.width
                                        height: 48
                                        Accessible.role: Accessible.ListItem
                                        Accessible.name: modelData.name + ", " + modelData.time
                                        Avatar { x: 24; anchors.verticalCenter: parent.verticalCenter; size: 34; person: person.modelData.id }
                                        Label { x: 70; width: time.x - x - 10; anchors.verticalCenter: parent.verticalCenter; text: person.modelData.name; size: 14.5 }
                                        Label { id: time; anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } text: person.modelData.time; size: 12.5; dim: true }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
