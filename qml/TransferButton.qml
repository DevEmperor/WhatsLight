import QtQuick
import WhatsLight

// In the middle of a picture or file: download, progress, try again or play
Rectangle {
    id: button

    property string state_ // "", "loading", "asking" or "failed"
    property string error
    property int percent: -1
    property bool here: false // the file is on this computer
    property bool play: false
    property string size_
    property bool onPicture: true
    signal download()
    signal activated()

    // WhatsApp keeps files for some weeks only, older ones come from the phone
    readonly property bool asking: state_ === "asking"
    readonly property bool loading: state_ === "loading" || asking
    readonly property color ink: onPicture ? "white" : Theme.contentDim

    visible: !here || play
    Accessible.role: Accessible.Button
    Accessible.name: here ? qsTr("Play") : loading ? qsTr("Loading") : state_ === "failed" ? qsTr("Try again") : qsTr("Download")
    Accessible.description: error || size_
    Accessible.onPressAction: if (!loading) here ? activated() : download()
    width: label.visible ? label.implicitWidth + 62 : 48
    height: 48
    radius: 24
    color: onPicture ? Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.5) : "transparent"

    Icon {
        id: icon
        x: label.visible ? 16 : (parent.width - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        visible: !button.loading
        iconName: button.here ? "play" : button.state_ === "failed" ? "refresh" : "download"
        size: button.here ? 34 : 24
        color: button.ink
    }
    Lazy {
        anchors.centerIn: parent
        wanted: button.loading
        sourceComponent: Ring { percent: button.percent; color: button.ink }
    }
    Label {
        id: label
        x: 46
        anchors.verticalCenter: parent.verticalCenter
        visible: !button.here && !button.loading && button.size_
        text: button.size_
        size: 13.5
        color: button.ink
    }
    HoverHandler { id: hover; cursorShape: button.loading ? Qt.ArrowCursor : Qt.PointingHandCursor }
    Hint {
        text: button.asking ? qsTr("Asking your phone for it") : button.state_ === "failed" ? button.error : ""
        shown: hover.hovered
        widest: 260
    }
    TapHandler {
        enabled: !button.loading
        onTapped: button.here ? button.activated() : button.download()
    }
}
