import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Field for a longer text with lines of its own, such as a description. It grows with the text and then scrolls
Rectangle {
    id: box

    property alias text: area.text
    property alias placeholderText: area.placeholderText
    property string name: placeholderText // for a screen reader
    property int maximumLength: 2048
    // So many lines are there from the beginning, and so many at most
    property int least: 3
    property int most: 12
    readonly property alias writing: area.activeFocus
    signal accepted() // Ctrl+Enter, since Enter begins a new line

    function write() { area.forceActiveFocus() }

    implicitHeight: Math.ceil(Math.max(least * words.height, Math.min(area.contentHeight, most * words.height))) + 20
    radius: 8
    color: "transparent"
    border { width: area.activeFocus ? 2 : 1; color: area.activeFocus ? Theme.accent : Theme.outline }

    FontMetrics { id: words; font: area.font }
    Flickable {
        id: scroll
        anchors { fill: parent; margins: 2 }
        contentHeight: area.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ThinScrollBar {}
        SmoothScroll { target: scroll }

        TextArea.flickable: TextArea {
            id: area
            Accessible.name: box.name
            topPadding: 8
            bottomPadding: 8
            leftPadding: 10
            rightPadding: 14
            wrapMode: TextArea.Wrap
            textFormat: TextEdit.PlainText
            placeholderTextColor: Theme.contentDim
            color: Theme.content
            selectionColor: Theme.selection
            selectedTextColor: Theme.content
            font.pointSize: Theme.points(15.5)
            renderType: Text.NativeRendering
            background: null
            // Tab leaves the field as it leaves every other one
            KeyNavigation.priority: KeyNavigation.BeforeItem
            KeyNavigation.tab: nextItemInFocusChain(true)
            KeyNavigation.backtab: nextItemInFocusChain(false)
            onTextChanged: if (length > box.maximumLength) remove(box.maximumLength, length)
            Keys.onPressed: event => {
                const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
                event.accepted = enter && !!(event.modifiers & Qt.ControlModifier)
                if (event.accepted)
                    box.accepted()
            }
        }
    }
}
