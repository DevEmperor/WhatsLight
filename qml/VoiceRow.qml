import QtQuick
import Homilia

Bubble {
    id: row

    paddingTop: 6
    paddingRight: 6
    paddingBottom: 6
    paddingLeft: 6
    metaBottom: 4
    metaRight: message.outgoing ? 7 : 85
    contentWidth: Math.min(maximumContentWidth, 324)
    contentHeight: 55

    function clock(seconds) {
        return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0")
    }

    Image {
        id: avatar
        // The picture is on the outer side of the bubble
        x: row.message.outgoing ? 4 : parent.width - width - 4
        y: 0
        width: 55
        height: 55
        sourceSize: Qt.size(55 * Screen.devicePixelRatio, 55 * Screen.devicePixelRatio)
        source: "image://demo/" + (row.message.avatar || "person/6")
        asynchronous: true
    }
    Icon {
        x: row.message.outgoing ? avatar.x + 41 : avatar.x - 6
        y: 34
        iconName: "mic-badge"
        size: 20
        color: row.message.played ? Theme.read : Theme.accent
    }
    Item {
        id: player
        x: row.message.outgoing ? 71 : 4
        width: parent.width - 55 - 24
        height: parent.height

        Icon {
            y: 10
            iconName: "play"
            size: 34
            color: Theme.contentDim
        }
        Waveform {
            x: 46
            y: 13
            width: parent.width - 52
            height: 28
            samples: row.message.waveform
            color: Theme.dark ? Qt.rgba(1, 1, 1, 0.35) : Qt.rgba(0, 0, 0, 0.25)
            playedColor: row.message.played ? Theme.read : Theme.contentDim
        }
        Text {
            x: 46
            y: 42
            text: row.clock(row.message.duration)
            color: Theme.contentDim
            font.pointSize: Theme.metaSize
            renderType: Text.NativeRendering
        }
    }
}
