import QtQuick
import WhatsLight

Bubble {
    id: row

    readonly property var poll: message.extra
    readonly property var options: poll.options || []
    readonly property bool answered: !!poll.quiz && (options.some(option => option.mine) || !!poll.over)
    readonly property bool open: !!poll.open && !poll.over && !(poll.quiz && answered)

    paddingTop: 7
    paddingBottom: 0
    paddingRight: 9
    metaBottom: 44
    contentWidth: Math.min(maximumContentWidth, 330)
    contentHeight: column.implicitHeight + 62

    function vote(index) {
        if (!open || poll.sending)
            return
        const chosen = []
        for (let i = 0; i < options.length; ++i) {
            const mine = !!options[i].mine
            if (i === index ? !mine : mine && poll.several)
                chosen.push(i)
        }
        Core.send({ do: "vote", message: message.messageId, choices: chosen })
    }

    function showVotes() {
        if (!poll.voters)
            return
        Core.send({ do: "votes", message: message.messageId })
        Ui.drawer = "votes"
    }

    Component.onCompleted: Core.send({ do: "want", message: message.messageId })

    Column {
        id: column
        width: parent.width
        spacing: 4

        Label { width: parent.width; text: row.poll.question || ""; size: 15.5; strong: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Row {
            spacing: 4
            bottomPadding: 6
            Icon { iconName: row.poll.quiz ? "quiz" : "check-circle"; size: 15; anchors.verticalCenter: parent.verticalCenter }
            Label { text: row.poll.quiz ? qsTr("Quiz · Select one") : row.poll.several ? qsTr("Select one or more") : qsTr("Select one"); size: 12.5; dim: true }
        }
        Label { visible: text; bottomPadding: 4; text: row.poll.endText || ""; size: 12.5; dim: true }
        Repeater {
            model: row.options.length
            Item {
                id: option
                required property int index
                readonly property var data_: row.options[index] || ({})
                // Box, first line of the text, pictures and number are in the middle of the same 20 pixels
                readonly property real lineTop: Math.round((20 - name.implicitHeight / Math.max(1, name.lineCount)) / 2)
                width: column.width
                height: bar.y + bar.height + 12
                Accessible.role: row.poll.several ? Accessible.CheckBox : Accessible.RadioButton
                Accessible.name: data_.text || ""
                Accessible.description: data_.votes === 1 ? qsTr("1 vote") : qsTr("%1 votes").arg(data_.votes || 0)
                Accessible.checkable: true
                Accessible.checked: !!data_.mine
                Accessible.onPressAction: row.vote(index)
                Accessible.onToggleAction: row.vote(index)

                // The right answer shows after voting, a wrong one of mine gets a cross
                readonly property bool correct: row.answered && row.poll.correct === index
                readonly property bool wrong: row.answered && !correct && !!data_.mine

                CheckMark { circle: true; tick: "transparent"; checked: !!option.data_.mine || option.correct; wrong: option.wrong; opacity: row.poll.sending ? 0.5 : 1 }
                Label {
                    id: name
                    x: 30
                    y: option.lineTop
                    width: parent.width - x - votes.width - 12 - (faces.width ? faces.width + 6 : 0)
                    text: option.data_.text || ""
                    size: 14.2
                    wrapMode: Text.Wrap
                    elide: Text.ElideNone
                }
                FacePile {
                    id: faces
                    anchors { right: votes.left; rightMargin: 6 }
                    y: 1
                    people: (option.data_.voters || []).slice(0, 2)
                    ground: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming
                }
                Label { id: votes; anchors.right: parent.right; height: 20; verticalAlignment: Text.AlignVCenter; text: option.data_.votes || 0; size: 13; dim: true }
                VoteBar {
                    id: bar
                    x: name.x
                    y: Math.max(20, name.y + name.implicitHeight) + 5
                    width: parent.width - x
                    share: option.data_.votes ? option.data_.share : 0
                    wrong: option.wrong
                }
                HoverHandler { cursorShape: row.open ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { onTapped: row.vote(option.index) }
            }
        }
    }
    Divider { x: -9; y: parent.height - 38; width: parent.width + 18 }
    Item {
        y: parent.height - 38
        width: parent.width
        height: 38
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("View votes")
        Accessible.onPressAction: row.showVotes()
        Label { anchors.centerIn: parent; text: qsTr("View votes"); size: 14; strong: true; color: Theme.chatLink; opacity: row.poll.voters ? 1 : 0.5 }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: row.showVotes() }
    }
}
