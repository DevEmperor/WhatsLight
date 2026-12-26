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
    bottomPadding: 6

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
            Text {
                anchors.centerIn: parent
                text: choice.modelData
                font.pointSize: Theme.points(23)
                renderType: Text.NativeRendering
                scale: hover.hovered ? 1.15 : 1
                Behavior on scale { NumberAnimation { duration: 90 } }
            }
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
        onClicked: {
            const id = bar.message.id
            bar.done()
            Ui.dialog("reaction", { message: id })
        }
    }
}
