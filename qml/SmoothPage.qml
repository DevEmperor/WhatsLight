import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Page that scrolls like SmoothList. A click right after the wheel counts, which it does not while a Flickable rolls
// by itself
Flickable {
    id: page

    clip: true
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ThinScrollBar {}
    SmoothScroll { target: page }
}
