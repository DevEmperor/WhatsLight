import QtQuick
import QtQuick.Controls.Basic
import Homilia

// Before an account is linked: QR code, or a code to enter on the phone
Rectangle {
    id: page

    readonly property var link: Core.state.link || ({ state: "starting" })
    property bool byPhone: false

    color: Theme.dark ? Theme.surface : "#fcf5eb"

    Row {
        x: 40
        y: 28
        spacing: 12
        Image { source: "../icons/app/homilia.svg"; sourceSize: Qt.size(34, 34); anchors.verticalCenter: parent.verticalCenter }
        Label { text: "Homilia"; size: 20; strong: true; color: Theme.dark ? Theme.content : "#1daa61"; anchors.verticalCenter: parent.verticalCenter }
    }

    Rectangle {
        anchors.centerIn: parent
        width: Math.min(parent.width - 80, 860)
        height: 440
        radius: 28
        color: Theme.surfaceElevated
        border { width: 1; color: Theme.dark ? Theme.divider : "#0a0a0a" }

        Column {
            anchors { left: parent.left; leftMargin: 48; top: parent.top; topMargin: 48; right: parent.right; rightMargin: 48 }
            visible: page.link.state === "failed" || page.link.state === "disconnected"
            spacing: 18
            Label { text: qsTr("No connection to WhatsApp"); size: 28 }
            Label { width: parent.width; wrapMode: Text.Wrap; text: page.link.reason || qsTr("Check your internet connection"); size: 15; dim: true }
            PushButton { text: qsTr("Try again"); onClicked: Core.send({ do: "reconnect" }) }
        }

        // QR code
        Item {
            anchors { fill: parent; margins: 48 }
            visible: !page.byPhone && page.link.state !== "failed" && page.link.state !== "disconnected"

            Column {
                width: parent.width - 310
                spacing: 22
                Label { text: qsTr("Scan to log in"); size: 28 }
                Repeater {
                    model: [
                        qsTr("Open WhatsApp on your phone"),
                        qsTr("On Android tap Menu · On iPhone tap Settings"),
                        qsTr("Tap Linked devices, then Link device"),
                        qsTr("Scan the QR code to confirm")
                    ]
                    Row {
                        id: step
                        required property string modelData
                        required property int index
                        spacing: 14
                        Rectangle {
                            width: 26
                            height: 26
                            radius: 13
                            color: "transparent"
                            border { width: 1; color: Theme.content }
                            Label { anchors.centerIn: parent; text: step.index + 1; size: 13 }
                        }
                        Label { anchors.verticalCenter: parent.verticalCenter; text: step.modelData; size: 16 }
                    }
                }
                PushButton { flat: true; x: -14; text: qsTr("Log in with phone number"); onClicked: page.byPhone = true }
            }
            Rectangle {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                width: 276
                height: 276
                radius: 12
                color: "white"
                Image {
                    id: code
                    anchors.centerIn: parent
                    readonly property var qr: page.link.qr || ({ size: 0, bits: "" })
                    width: 252
                    height: 252
                    smooth: false
                    source: Pictures.qr(qr.bits || "", "#122e31")
                    sourceSize: Qt.size(252 * Screen.devicePixelRatio, 252 * Screen.devicePixelRatio)
                }
                Icon {
                    anchors.centerIn: parent
                    visible: !code.source.toString()
                    iconName: "refresh"
                    size: 36
                    color: "#1daa61"
                    RotationAnimation on rotation { running: !code.source.toString() && page.visible; from: 0; to: 360; duration: 1200; loops: Animation.Infinite }
                }
                Rectangle {
                    anchors.centerIn: parent
                    visible: !!code.source.toString()
                    width: 52
                    height: 52
                    radius: 26
                    color: "white"
                    Image { anchors.centerIn: parent; source: "../icons/app/homilia.svg"; sourceSize: Qt.size(40, 40) }
                }
            }
        }

        // Phone number
        Column {
            anchors { fill: parent; margins: 48 }
            visible: page.byPhone && page.link.state !== "failed" && page.link.state !== "disconnected"
            spacing: 24
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: page.link.code ? qsTr("Enter code on phone") : qsTr("Enter phone number"); size: 28 }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                text: page.link.code ? qsTr("Linking %1").arg(page.link.phone || "") : qsTr("With its country code, for example +49 for Germany")
                size: 15
                dim: true
            }
            LineField {
                id: phone
                anchors.horizontalCenter: parent.horizontalCenter
                width: 280
                visible: !page.link.code
                horizontalAlignment: TextInput.AlignHCenter
                placeholderText: "+49 151 23456789"
                inputMethodHints: Qt.ImhDialableCharactersOnly
                onAccepted: next.clicked()
                onVisibleChanged: if (visible) forceActiveFocus()
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !!page.link.code
                spacing: 8
                Repeater {
                    model: (page.link.code || "").replace(/-/g, "").split("")
                    Row {
                        id: letter
                        required property string modelData
                        required property int index
                        spacing: 8
                        Label { visible: letter.index === 4; anchors.verticalCenter: parent.verticalCenter; text: "–"; size: 24; dim: true }
                        Rectangle {
                            width: 46
                            height: 56
                            radius: 8
                            color: "transparent"
                            border { width: 1; color: Theme.outline }
                            Label { anchors.centerIn: parent; text: letter.modelData; size: 26; strong: true }
                        }
                    }
                }
            }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !!page.link.code
                width: 520
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
                text: qsTr("On your phone, open WhatsApp → Linked devices → Link device → Link with phone number instead, then enter this code")
                size: 14.5
                dim: true
            }
            PushButton {
                id: next
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !page.link.code
                enabled: phone.text.replace(/\D/g, "").length >= 7
                text: qsTr("Next")
                onClicked: if (enabled) Core.send({ do: "pair_phone", phone: phone.text })
            }
            PushButton {
                anchors.horizontalCenter: parent.horizontalCenter
                flat: true
                text: qsTr("Log in with QR code")
                onClicked: { page.byPhone = false; if (page.link.code) Core.send({ do: "relink" }) }
            }
        }
    }
    Row {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 28 }
        spacing: 6
        Icon { iconName: "lock"; size: 15; anchors.verticalCenter: parent.verticalCenter }
        Label { text: qsTr("Your personal messages are end-to-end encrypted"); size: 13.5; dim: true }
    }
}
