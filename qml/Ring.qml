import QtQuick
import QtQuick.Shapes

// Something loads: a ring that fills, or an arc that runs around and breathes as long as nobody knows how far it is
Item {
    id: ring

    property int percent: -1
    property color color: Theme.contentDim
    property real size: 34
    property real thickness: 3

    readonly property bool measured: percent >= 0
    property real filled: measured ? Math.max(8, Math.min(100, percent) * 3.6) : 0
    Behavior on filled { enabled: ring.measured; NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }

    // The arc turns all the time. In the first half of a round its head runs ahead, in the second its tail follows.
    // After three rounds it is back where it was
    property real at: 0
    readonly property int round: Math.floor(at)
    readonly property real head: eased(Math.min(1, (at - round) * 2))
    readonly property real tail: eased(Math.max(0, (at - round) * 2 - 1))
    function eased(x) { return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(2 - 2 * x, 3) / 2 }
    NumberAnimation on at { running: ring.visible && !ring.measured; from: 0; to: 3; duration: 4200; loops: Animation.Infinite }

    width: size
    height: size

    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: Qt.alpha(ring.color, ring.color.a * 0.25)
            strokeWidth: ring.thickness
            fillColor: "transparent"
            PathAngleArc {
                centerX: ring.size / 2; centerY: ring.size / 2
                radiusX: (ring.size - ring.thickness) / 2; radiusY: radiusX
                startAngle: 0
                sweepAngle: 360
            }
        }
        ShapePath {
            strokeColor: ring.color
            strokeWidth: ring.thickness
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            PathAngleArc {
                centerX: ring.size / 2; centerY: ring.size / 2
                radiusX: (ring.size - ring.thickness) / 2; radiusY: radiusX
                startAngle: ring.measured ? -90 : 240 * (ring.at + ring.round + ring.tail) - 90
                sweepAngle: ring.measured ? ring.filled : 30 + 240 * (ring.head - ring.tail)
            }
        }
    }
}
