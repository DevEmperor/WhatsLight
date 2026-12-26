import QtQuick
import WhatsLight

// Whoever scans this can write to you without typing the number
Dialog {
    id: dialog

    property var given: ({})
    readonly property var me: Core.state.me || ({})
    readonly property var code: me.qr || ({ size: 0, bits: "" })

    title: qsTr("Your QR code")
    text: qsTr("Someone who scans it with the camera of a phone can write to you. The code contains your phone number.")
    cancel: qsTr("Close")
    wide: 420

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        width: 260
        height: 260
        radius: 16
        color: "white"
        border { width: 1; color: Theme.divider }
        Image {
            anchors.centerIn: parent
            width: dialog.code.size ? Math.floor(224 / dialog.code.size) * dialog.code.size : 0
            height: width
            smooth: false
            source: dialog.code.bits ? Pictures.qr(dialog.code.bits, "#122e31") : ""
            sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
        }
    }
    Label { width: parent.width; topPadding: 10; horizontalAlignment: Text.AlignHCenter; text: dialog.me.name || ""; size: 17; strong: true }
    Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: dialog.me.phone || ""; size: 14; dim: true }
}
