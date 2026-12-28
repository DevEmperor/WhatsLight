import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// What is said in a voice message or video. A click on a word plays from there, and a long one scrolls in a small area
Item {
    id: root

    property string message
    property string text
    property var times: []  // start of every word in tenths of a second
    property bool dim: false
    property color ground   // of the bubble
    signal wordClicked(real seconds)

    readonly property real line: words.lineCount ? words.implicitHeight / words.lineCount : 0
    // An area for a line or two more than fit would not be worth it
    readonly property bool lengthy: words.lineCount > 10

    onMessageChanged: area.contentY = 0

    // On whole pixels of the screen, or the lines at the edges are blurred
    implicitHeight: lengthy ? Math.round(line * 8) : words.implicitHeight
    Accessible.role: Accessible.StaticText
    Accessible.name: qsTr("Transcript: %1").arg(text)

    // Number of the word at a place of the text
    function wordAt(position) {
        const before = text.slice(0, position)
        const count = before.split(/\s+/).filter(word => word).length
        return /\S$/.test(before) ? count - 1 : count
    }

    Flickable {
        id: area
        anchors.fill: parent
        contentHeight: words.implicitHeight
        clip: root.lengthy
        interactive: root.lengthy
        // A mouse marks messages here as everywhere in the chat
        acceptedButtons: Qt.NoButton
        boundsBehavior: Flickable.StopAtBounds
        // Beside the text, in the rim of the bubble
        ScrollBar.vertical: ThinScrollBar {
            parent: root
            x: root.width + 1
            width: 8
            height: root.height
        }
        SmoothScroll { target: root.lengthy ? area : null; inside: true }

        Item {
            width: area.width
            height: words.implicitHeight

            TextEdit {
                id: words
                Accessible.ignored: true
                // It would keep the click for itself and take the keys from the composer
                enabled: false
                width: parent.width
                text: root.text
                textFormat: TextEdit.PlainText
                wrapMode: TextEdit.Wrap
                readOnly: true
                color: root.dim ? Theme.contentDim : Theme.content
                font.pointSize: Theme.points(14)
                renderType: Text.NativeRendering
            }
            HoverHandler { enabled: root.times.length > 0; cursorShape: Qt.PointingHandCursor }
            TapHandler {
                enabled: root.times.length > 0 && !Ui.selecting
                gesturePolicy: TapHandler.WithinBounds
                onTapped: point => {
                    const at = root.wordAt(words.positionAt(point.position.x, point.position.y))
                    root.wordClicked(root.times[Math.min(at, root.times.length - 1)] / 10)
                }
            }
        }
    }

    // The text fades where it goes on
    component Fade: Rectangle {
        id: fade
        property color ground
        property bool below: false
        property bool shown: false
        opacity: shown ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: Theme.time(120) } }
        gradient: Gradient {
            GradientStop { position: 0; color: fade.below ? Qt.alpha(fade.ground, 0) : fade.ground }
            GradientStop { position: 1; color: fade.below ? fade.ground : Qt.alpha(fade.ground, 0) }
        }
    }
    Fade {
        width: parent.width
        height: root.line * 1.4
        ground: root.ground
        shown: root.lengthy && area.contentY > 1
    }
    Fade {
        anchors.bottom: parent.bottom
        width: parent.width
        height: root.line * 1.4
        ground: root.ground
        below: true
        shown: root.lengthy && area.contentY < area.contentHeight - area.height - 1
    }
}
