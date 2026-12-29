import QtQuick
import WhatsLight

// Cuts a video to the length a status can have, and posts it
Dialog {
    id: dialog

    property var given: ({}) // {path}
    property bool mute: false
    readonly property int most: 90
    readonly property real seconds: trim.last - trim.from

    title: qsTr("Video status")
    text: trim.length > most ? qsTr("A status video can last %1 seconds. Choose the part to post with the handles.").arg(most) : ""
    wide: 560
    confirm: qsTr("Post")
    ready: trim.length > 0 && seconds <= most + 0.5
    onConfirmed: Desktop.sendFiles({
        do: "status_files", caption: words.text.trim(), files: [{ path: given.path, from: trim.from, to: trim.to, mute: mute }]
    })

    VideoTrim {
        id: trim
        width: parent.width
        height: 360
        path: dialog.given.path || ""
        mute: dialog.mute
        onLengthChanged: if (length > dialog.most && !to) to = dialog.most
        onCut: (start, end) => { from = start; to = end }
    }
    Row {
        spacing: 12
        Label { anchors.verticalCenter: parent.verticalCenter; text: qsTr("%n seconds", "1 second", Math.max(0, Math.round(dialog.seconds))); size: 14; color: dialog.ready ? Theme.contentDim : Theme.negative }
        Choice { width: 180; box: true; text: qsTr("Without sound"); checked: dialog.mute; onClicked: dialog.mute = !dialog.mute }
    }
    LineField { id: words; width: parent.width; maximumLength: 1024; placeholderText: qsTr("Add a caption") }
    AudienceNote { topPadding: 8 }
}
