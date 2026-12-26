import QtQuick
import QtQuick.Shapes
import WhatsLight

// In the middle of a picture or file: download, progress, try again or play
Rectangle {
    id: button

    property string state_ // "", "loading" or "failed"
    property int percent: -1
    property bool here: false // the file is on this computer
    property bool play: false
    property string size_
    property bool onPicture: true
    signal download()
    signal activated()

    readonly property bool loading: state_ === "loading"
    readonly property color ink: onPicture ? "white" : Theme.contentDim

    visible: !here || play
    Accessible.role: Accessible.Button
    Accessible.name: here ? qsTr("Play") : loading ? qsTr("Loading") : state_ === "failed" ? qsTr("Try again") : qsTr("Download")
    Accessible.description: size_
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
    Shape {
        anchors.centerIn: parent
        width: 34
        height: 34
        visible: button.loading
        ShapePath {
            strokeColor: button.ink
            strokeWidth: 3
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            PathAngleArc {
                centerX: 17; centerY: 17; radiusX: 15; radiusY: 15
                startAngle: -90
                sweepAngle: button.percent < 0 ? 80 : Math.max(12, button.percent * 3.6)
            }
        }
        RotationAnimation on rotation { running: button.loading && button.percent < 0; from: 0; to: 360; duration: 1000; loops: Animation.Infinite }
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
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler {
        enabled: !button.loading
        onTapped: button.here ? button.activated() : button.download()
    }
}
