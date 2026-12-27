import QtQuick
import WhatsLight

// Below a voice message or video: what is said in it, or how far that is
Item {
    id: spoken

    required property MessageData message
    signal wordClicked(real seconds)

    readonly property var work: message.extra.transcribing || null
    readonly property bool written: message.extra.transcript !== undefined
    readonly property bool shown: work !== null || written
    readonly property string text: message.extra.transcript || (written ? qsTr("No words recognized") : "")

    implicitHeight: work ? 38 : written ? words.implicitHeight : 0
    visible: shown

    Transcript {
        id: words
        width: parent.width
        height: implicitHeight
        visible: !spoken.work && spoken.written
        message: spoken.message.messageId
        text: spoken.text
        times: spoken.message.extra.times || []
        dim: !spoken.message.extra.transcript
        ground: spoken.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming
        onWordClicked: seconds => spoken.wordClicked(seconds)
    }
    Lazy {
        width: parent.width
        wanted: spoken.work !== null
        sourceComponent: Item {
            id: panel

            readonly property var work: spoken.work || ({})
            readonly property bool measured: work.stage === "listening"
            property real done: 0

            // Nobody hears from the model while it listens to a part. So the bar moves as fast as the parts before went,
            // and the longer one takes beyond that, the slower it gets
            FrameAnimation {
                running: panel.visible && panel.measured
                onTriggered: {
                    const work = panel.work
                    const time = Math.max(0, Date.now() - work.since) / work.expected
                    const share = time < 1 ? 0.9 * time : 0.9 + 0.09 * (1 - Math.exp(1 - time))
                    panel.done = work.from + (work.to - work.from) * share
                }
            }
            onMeasuredChanged: if (!measured) done = 0

            implicitHeight: 38
            Accessible.role: Accessible.ProgressBar
            Accessible.name: stage.text

            Label {
                id: stage
                y: 3
                width: parent.width - 80
                text: ({ file: spoken.message.mediaState === "asking" ? qsTr("Asking your phone…") : qsTr("Loading the message…"),
                         model: qsTr("Loading the speech model…"), waiting: qsTr("Waiting…") })[panel.work.stage] || qsTr("Transcribing…")
                size: 13
                dim: true
            }
            Label {
                anchors { right: stop.left; rightMargin: 2; verticalCenter: stage.verticalCenter }
                visible: panel.measured
                text: Math.floor(panel.done * 100) + " %"
                size: 13
                dim: true
            }
            IconButton {
                id: stop
                anchors { right: parent.right; rightMargin: -4; verticalCenter: stage.verticalCenter }
                width: 26
                height: 26
                iconSize: 16
                iconName: "close"
                tint: Theme.contentDim
                hint: qsTr("Stop")
                onClicked: Core.send({ do: "stop_transcribing", message: spoken.message.messageId })
            }
            ProgressLine {
                y: 30
                width: parent.width
                progress: panel.measured ? panel.done : -1
            }
        }
    }
}
