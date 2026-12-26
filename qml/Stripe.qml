import QtQuick

// The coloured edge on the left of a quote. It is cut out of a box as round as the one it belongs to, since a rectangle
// of this width cannot be rounder than half of it and would stick out at the corners.
Item {
    id: stripe

    property alias color: box.color
    property alias radius: box.radius

    width: 4
    clip: true
    Rectangle { id: box; width: 4 * radius; height: stripe.height; radius: 6 }
}
