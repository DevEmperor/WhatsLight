import QtQuick
import WhatsLight

Bubble {
    id: row

    readonly property var poll: message.extra
    readonly property var options: poll.options || []

    paddingTop: 7
    paddingBottom: 0
    paddingRight: 9
    metaBottom: 44
    contentWidth: Math.min(maximumContentWidth, 330)
    contentHeight: column.implicitHeight + 62

    function vote(index) {
        if (!poll.open || poll.sending)
            return
        const chosen = []
        for (let i = 0; i < options.length; ++i) {
            const mine = !!options[i].mine
            if (i === index ? !mine : mine && poll.several)
                chosen.push(i)
        }
        Core.send({ do: "vote", message: message.messageId, choices: chosen })
    }

    Component.onCompleted: Core.send({ do: "want", message: message.messageId })

    Column {
        id: column
        width: parent.width
        spacing: 4

        Label { width: parent.width; text: row.poll.question || ""; size: 15.5; strong: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Row {
            spacing: 4
            bottomPadding: 4
            Icon { iconName: "check-circle"; size: 15; anchors.verticalCenter: parent.verticalCenter }
            Label { text: row.poll.several ? qsTr("Select one or more") : qsTr("Select one"); size: 12.5; dim: true }
        }
        Repeater {
            model: row.options.length
            Item {
                id: option
                required property int index
                readonly property var data_: row.options[index] || ({})
                width: column.width
                height: Math.max(20, name.implicitHeight) + 22

                CheckMark { y: 1; width: 21; height: 21; round: false; radius: row.poll.several ? 4 : 11; checked: !!option.data_.mine; opacity: row.poll.sending ? 0.5 : 1 }
                Label {
                    id: name
                    x: 32
                    width: parent.width - x - votes.width - 34
                    text: option.data_.text || ""
                    size: 14.2
                    wrapMode: Text.Wrap
                    elide: Text.ElideNone
                }
                Row {
                    anchors { right: votes.left; rightMargin: 5 }
                    y: 2
                    spacing: -6
                    Repeater {
                        model: (option.data_.voters || []).slice(0, 2)
                        Avatar { required property string modelData; size: 17; person: modelData }
                    }
                }
                Label { id: votes; anchors.right: parent.right; text: option.data_.votes || 0; size: 13; dim: true }
                Rectangle {
                    x: 32
                    y: name.implicitHeight + 6
                    width: parent.width - x
                    height: 7
                    radius: 3.5
                    color: Theme.bubbleOverlay
                    Rectangle {
                        width: parent.width * (option.data_.votes ? option.data_.share : 0)
                        height: 7
                        radius: 3.5
                        color: Theme.accent
                        Behavior on width { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
                    }
                }
                HoverHandler { cursorShape: row.poll.open ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { onTapped: row.vote(option.index) }
            }
        }
    }
    Rectangle { x: -9; y: parent.height - 38; width: parent.width + 18; height: 1; color: Theme.divider }
    Item {
        y: parent.height - 38
        width: parent.width
        height: 38
        Label { anchors.centerIn: parent; text: qsTr("View votes"); size: 14; strong: true; color: Theme.link; opacity: row.poll.voters ? 1 : 0.5 }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: if (row.poll.voters) Core.send({ do: "votes", message: row.message.messageId }) }
    }
}
