import QtQuick
import WhatsLight

// What is said in a voice message or video. A click on a word plays from there
Item {
    id: root

    property string message
    property string text
    property var times: []  // start of every word in tenths of a second
    property bool working: false
    signal wordClicked(real seconds)

    readonly property int most: 420
    readonly property bool lengthy: text.length > most + 80
    readonly property bool open: !lengthy || !!Ui.openTranscripts[message]

    implicitHeight: words.implicitHeight + (lengthy ? 22 : 0)
    Accessible.role: Accessible.StaticText
    Accessible.name: qsTr("Transcript: %1").arg(text)

    // Number of the word at a place of the text
    function wordAt(position) {
        const before = text.slice(0, position)
        const count = before.split(/\s+/).filter(word => word).length
        return /\S$/.test(before) ? count - 1 : count
    }

    TextEdit {
        id: words
        Accessible.ignored: true
        width: parent.width
        text: root.open ? root.text : root.text.slice(0, root.most).replace(/\s+\S*$/, "") + " …"
        textFormat: TextEdit.PlainText
        wrapMode: TextEdit.Wrap
        readOnly: true
        selectByMouse: false
        color: root.working ? Theme.contentDim : Theme.content
        font.pointSize: Theme.points(14)
        renderType: Text.NativeRendering
    }
    HoverHandler { enabled: root.times.length > 0; cursorShape: Qt.PointingHandCursor }
    TapHandler {
        enabled: root.times.length > 0 && !Ui.selecting
        gesturePolicy: TapHandler.WithinBounds
        onTapped: point => {
            if (point.position.y > words.implicitHeight)
                return
            const at = root.wordAt(words.positionAt(point.position.x, point.position.y))
            root.wordClicked(root.times[Math.min(at, root.times.length - 1)] / 10)
        }
    }
    Label {
        y: words.implicitHeight + 2
        visible: root.lengthy
        text: root.open ? qsTr("Read less") : qsTr("Read more")
        size: 14
        color: Theme.chatLink
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: unfold()
        TapHandler { onTapped: parent.unfold() }
        function unfold() {
            const next = Object.assign({}, Ui.openTranscripts)
            next[root.message] = !next[root.message]
            Ui.openTranscripts = next
        }
    }
}
