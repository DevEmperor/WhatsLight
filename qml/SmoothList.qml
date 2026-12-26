import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// List that starts and stops softly with wheel and touchpad and keeps its rows for reuse
ListView {
    id: list

    clip: true
    reuseItems: true
    cacheBuffer: 400
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ThinScrollBar {}
    SmoothScroll { id: smooth; target: list }
    function scrollBy(pixels) { smooth.by(pixels) }
}
