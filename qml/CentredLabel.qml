import QtQuick
import WhatsLight

// A number or a sign in the middle of its parent. It goes by the shape that is drawn: a line of text also has room for
// letters that reach below it, so its middle lies lower than the middle of a number.
Label {
    id: label

    // The empty edges on the left and right are parts of a pixel but only known in whole ones, so they are measured
    // much larger. The height is that of the small letters, they are fitted to the pixels.
    readonly property real larger: 32
    readonly property real before: wide.tightBoundingRect.x / larger
    readonly property real after: (wide.advanceWidth - wide.tightBoundingRect.x - wide.tightBoundingRect.width) / larger

    x: (parent.width - implicitWidth - before + after) / 2
    y: parent.height / 2 - tall.tightBoundingRect.y - tall.tightBoundingRect.height / 2 - baselineOffset
    elide: Text.ElideNone

    TextMetrics { id: tall; font: label.font; text: label.text }
    TextMetrics {
        id: wide
        font { family: label.font.family; weight: label.font.weight; pointSize: label.font.pointSize * label.larger }
        text: label.text
    }
}
