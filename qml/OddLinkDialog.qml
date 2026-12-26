import QtQuick
import WhatsLight

// Before opening an address that may only look like another one. The green button and Enter do not open it.
Dialog {
    id: dialog

    property var given: ({}) // {link, parts}: every second part is odd

    title: qsTr("Suspicious link")
    text: qsTr("This link contains unusual characters. It may be trying to appear as another site.")
    cancel: qsTr("Open link")
    confirm: qsTr("Cancel")
    onCancelled: Core.send({ do: "open_link", link: given.link, sure: true })

    Rectangle {
        width: parent.width
        height: address.implicitHeight + 24
        radius: 8
        color: Theme.hover
        Label {
            id: address
            x: 14
            y: 12
            width: parent.width - 28
            size: 15
            elide: Text.ElideNone
            wrapMode: Text.WrapAnywhere
            maximumLineCount: 6
            textFormat: Text.StyledText
            text: (dialog.given.parts || []).map((part, index) => {
                const plain = part.replace(/&/g, "&amp;").replace(/</g, "&lt;")
                return index % 2 ? "<b><font color=\"" + Theme.negative + "\">" + plain + "</font></b>" : plain
            }).join("")
            Accessible.role: Accessible.StaticText
            Accessible.name: (dialog.given.parts || []).join("")
        }
    }
}
