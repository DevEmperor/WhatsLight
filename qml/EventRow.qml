import QtQuick
import WhatsLight

// An event with day, place and the answers of the people
Bubble {
    id: row

    readonly property var event: message.extra
    readonly property bool open: !event.canceled && !event.past
    readonly property var going: (event.answers || []).filter(answer => answer.answer === "going")

    paddingTop: 8
    paddingBottom: 0
    paddingLeft: 0
    paddingRight: 0
    metaBottom: 45
    contentWidth: Math.min(maximumContentWidth, 330)
    contentHeight: column.implicitHeight + 70

    function respond(answer, guests) {
        Core.send({ do: "answer_event", chat: Ui.chat.id, id: message.messageId, answer: answer, guests: guests || 0 })
    }
    function answers(item) {
        const entry = (icon, text, answer, guests) => ({ icon: event.mine === answer && (event.my_guests || 0) === (guests || 0) ? "check" : icon, text: text, run: () => row.respond(answer, guests) })
        const entries = [entry("", qsTr("Going"), "going", 0)]
        if (event.guests)
            entries.push(entry("", qsTr("Going, with one guest"), "going", 1))
        entries.push(entry("", qsTr("Maybe"), "maybe"), entry("", qsTr("Can't go"), "not_going"))
        Ui.menu(entries, item, item.width / 2 - 100, item.height)
    }

    Component.onCompleted: Core.send({ do: "want", message: message.messageId })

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
                Icon { anchors.centerIn: parent; iconName: "calendar-filled"; size: 24; color: row.event.canceled ? Theme.contentDisabled : Theme.accent }
            }
            Column {
                id: words
                x: 58
                width: parent.width - x
                spacing: 2
                Label { width: parent.width; text: row.event.name || ""; size: 15.5; strong: true; wrapMode: Text.Wrap; elide: Text.ElideNone; font.strikeout: !!row.event.canceled }
                Label { width: parent.width; text: row.event.canceled ? qsTr("Event canceled") : row.event.when || ""; size: 13; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
            }
        }
        Label { width: parent.width; visible: text; text: row.event.text || ""; size: 14; wrapMode: Text.Wrap; maximumLineCount: 6 }
        Row {
            visible: !!row.event.place
            width: parent.width
            spacing: 6
            Icon { iconName: "location"; size: 17; color: Theme.contentDim }
            Label { width: parent.width - 24; text: row.event.place || ""; size: 13.5; dim: true }
        }
        Row {
            readonly property bool video: (row.event.link || "").includes("/video/")
            id: online
            visible: !!row.event.link || !!row.event.call
            width: parent.width
            spacing: 6
            Icon { iconName: online.video ? "video" : "call"; size: 17; color: Theme.contentDim }
            Label {
                width: parent.width - 24
                text: online.video ? qsTr("WhatsApp video call") : qsTr("WhatsApp voice call")
                size: 13.5
                color: row.event.link ? Theme.chatLink : Theme.contentDim
                Accessible.role: row.event.link ? Accessible.Link : Accessible.StaticText
                Accessible.name: text
                Accessible.onPressAction: if (row.event.link) Core.send({ do: "open_link", link: row.event.link })
                HoverHandler { enabled: !!row.event.link; cursorShape: Qt.PointingHandCursor }
                TapHandler { enabled: !!row.event.link; onTapped: Core.send({ do: "open_link", link: row.event.link }) }
            }
        }
        Item {
            width: parent.width
            height: 22
            Row {
                spacing: -7
                Repeater {
                    model: row.going.slice(0, 4)
                    Avatar { required property var modelData; size: 22; person: modelData.id }
                }
            }
            Label {
                x: row.going.length ? Math.min(4, row.going.length) * 15 + 14 : 0
                anchors.verticalCenter: parent.verticalCenter
                text: row.event.going === 1 ? qsTr("1 going") : qsTr("%1 going").arg(row.event.going || 0)
                size: 13
                dim: true
            }
        }
    }
    CardActions {
        y: parent.height - 39
        width: parent.width
        entries: [
            { text: row.event.mine === "going" ? qsTr("Going") : row.event.mine === "maybe" ? qsTr("Maybe") : row.event.mine === "not_going" ? qsTr("Can't go") : qsTr("Respond"), off: !row.open, run: item => row.answers(item) },
            { text: qsTr("View details"), run: () => Ui.dialog("event", Object.assign({ message: row.message.messageId, own: row.message.outgoing }, row.event)) }
        ]
    }
}
