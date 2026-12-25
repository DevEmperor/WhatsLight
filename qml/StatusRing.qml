import QtQuick
import QtQuick.Shapes
import WhatsLight

// Circle around a picture with one part per status, green while it is new
Item {
    id: ring

    property int parts: 0
    property int seen: 0

    width: 50
    height: 50

    Repeater {
        model: ring.parts
        Shape {
            id: part
            required property int index
            readonly property real gap: ring.parts > 1 ? Math.min(10, 180 / ring.parts) : 0
            anchors.fill: parent
            preferredRendererType: Shape.CurveRenderer
            ShapePath {
                strokeColor: part.index < ring.seen ? Theme.contentDisabled : Theme.accent
                strokeWidth: 2
                fillColor: "transparent"
                capStyle: ShapePath.FlatCap
                PathAngleArc {
                    centerX: 25; centerY: 25; radiusX: 23.5; radiusY: 23.5
                    startAngle: -90 + part.index * 360 / ring.parts + part.gap / 2
                    sweepAngle: 360 / ring.parts - part.gap
                }
            }
        }
    }
}
