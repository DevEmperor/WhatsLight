import QtQuick
import WhatsLight

// Text that stands for itself and may take several lines. A screen reader finds it, unlike a label inside a row or a
// button, whose name says the same.
Label {
    wrapMode: Text.Wrap
    elide: Text.ElideNone
    lineHeight: lineCount > 1 ? 1.12 : 1
    Accessible.role: Accessible.StaticText
    Accessible.name: text
}
