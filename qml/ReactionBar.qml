import QtQuick
import WhatsLight

// Six quick reactions and the way to all others
Row {
    id: bar

    required property var message
    signal done()

    readonly property var quick: ["👍", "❤️", "😂", "😮", "😢", "🙏"]
    readonly property bool other: message.mine && !quick.includes(message.mine)

    function react(emoji) {
        Core.send({ do: "react", message: message.id, emoji: emoji === message.mine ? "" : emoji })
        done()
    }

    spacing: 2

    Repeater {
        model: bar.other ? bar.quick.concat([bar.message.mine]) : bar.quick
        Rectangle {
            id: choice
            required property string modelData
            width: 38
            height: 38
            radius: 19
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("React with %1").arg(modelData)
            Accessible.onPressAction: bar.react(modelData)
            color: modelData === bar.message.mine ? Theme.surfaceSelected : hover.hovered ? Theme.surfaceHighlight : "transparent"
            Emoji { anchors.centerIn: parent; text: choice.modelData; grown: hover.hovered }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: bar.react(choice.modelData) }
        }
    }
    IconButton {
        width: 38
        height: 38
        iconName: "add"
        tint: Theme.contentDim
        hint: qsTr("More reactions")
        // They unfold in the place of the bar
        onClicked: {
            const id = bar.message.id
            Ui.pickEmoji(bar, emoji => Core.send({ do: "react", message: id, emoji: emoji }), true)
            bar.done()
        }
    }
}
