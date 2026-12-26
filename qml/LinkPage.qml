import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Before an account is linked: QR code, or a code to enter on the phone
Rectangle {
    id: page

    readonly property var link: Core.state.link || ({ state: "starting" })
    property bool byPhone: false
    // The archive cannot be opened, or there is no connection
    readonly property bool closed: link.state === "locked" || link.state === "key_missing"
    readonly property bool failed: closed || link.state === "failed" || link.state === "disconnected"

    color: Theme.dark ? Theme.surface : "#fcf5eb"

    Row {
        x: 40
        y: 28
        spacing: 12
        Image { source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(34, 34); anchors.verticalCenter: parent.verticalCenter }
        Label { text: "WhatsLight"; size: 20; strong: true; color: Theme.dark ? Theme.content : "#1daa61"; anchors.verticalCenter: parent.verticalCenter }
    }

    // The way back from an account that was only going to be added
    PushButton {
        readonly property var account: Ui.accounts.find(account => account.shown)
        anchors { right: parent.right; rightMargin: 40; top: parent.top; topMargin: 26 }
        visible: Ui.otherAccounts.length > 0
        outlined: true
        text: qsTr("Back to %1").arg(Ui.otherAccounts.length ? Ui.accountName(Ui.otherAccounts[0]) : "")
        // One that is linked and only cannot be opened right now keeps its messages
        onClicked: account.linked ? Ui.showAccount(Ui.otherAccounts[0].id) : Core.send({ do: "remove_account", account: account.id })
    }

    // Between the name at the top and the rows at the bottom, in the middle of the window if there is room
    Rectangle {
        id: card
        readonly property real room: page.height - 84 - 112
        readonly property int space: room < 440 || page.width < 900 ? 28 : 48
        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.min((page.height - height) / 2, 84 + room - height)
        width: Math.min(parent.width - 80, 860)
        height: Math.min(440, room)
        radius: 28
        color: Theme.surfaceElevated
        border { width: 1; color: Theme.dark ? Theme.divider : "#0a0a0a" }

        Column {
            anchors { left: parent.left; leftMargin: card.space; top: parent.top; topMargin: card.space; right: parent.right; rightMargin: card.space }
            visible: page.failed
            spacing: 18
            Label {
                text: page.link.state === "locked" ? qsTr("The password store is locked")
                      : page.link.state === "key_missing" ? qsTr("The key to your messages is missing") : qsTr("No connection to WhatsApp")
                size: 28
            }
            Paragraph {
                width: parent.width
                text: page.link.state === "locked"
                      ? qsTr("WhatsLight stores your messages encrypted and keeps the key in the password store of your desktop, for example KWallet or GNOME Keyring. Unlock it or set it up, then try again.")
                      : page.link.state === "key_missing"
                      ? qsTr("Your messages on this computer are encrypted, and their key is no longer in the password store of your desktop. Restore the password store and try again, or start over and link your phone once more.")
                      : page.link.reason || qsTr("Check your internet connection")
                size: 15
                dim: true
            }
            Row {
                spacing: 12
                PushButton { text: qsTr("Try again"); onClicked: Core.send({ do: "reconnect" }) }
                PushButton { visible: page.link.state === "key_missing"; outlined: true; text: qsTr("Start over"); onClicked: Core.send({ do: "start_over" }) }
            }
            Paragraph { width: parent.width; visible: page.closed; text: page.link.reason || ""; size: 12.5; dim: true }
        }

        // QR code
        Item {
            anchors { fill: parent; margins: card.space }
            visible: !page.byPhone && !page.failed

            Column {
                id: steps
                width: parent.width - frame.width - 26
                spacing: card.height < 440 ? 13 : 22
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
                        Paragraph { width: Math.min(implicitWidth, steps.width - 40); anchors.verticalCenter: parent.verticalCenter; text: step.modelData; size: 16 }
                    }
                }
                PushButton { flat: true; x: -14; text: qsTr("Log in with phone number"); onClicked: page.byPhone = true }
            }
            Rectangle {
                id: frame
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                width: Math.min(304, parent.height)
                height: width
                radius: 12
                color: "white"
                Image {
                    id: code
                    anchors.centerIn: parent
                    readonly property var qr: page.link.qr || ({ size: 0, bits: "" })
                    // Whole pixels for every module, so the camera sees sharp edges
                    width: qr.size ? Math.floor((frame.width - 24) / qr.size) * qr.size : 260
                    height: width
                    smooth: false
                    source: Pictures.qr(qr.bits || "", "#122e31")
                    sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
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
                    width: 46
                    height: 46
                    radius: 23
                    color: "white"
                    Image { anchors.centerIn: parent; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(36, 36) }
                }
            }
        }

        // Phone number
        Column {
            anchors { fill: parent; margins: card.space }
            visible: page.byPhone && !page.failed
            spacing: card.height < 440 ? 16 : 24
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
            Paragraph {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !!page.link.code
                width: 520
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
    // What has to be known before the phone is linked
    Row {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: note.top; bottomMargin: 10 }
        spacing: 12
        Choice {
            width: 330
            visible: !page.failed
            box: true
            text: qsTr("Load my whole chat history")
            checked: !!Ui.settings && Ui.settings.full_history
            onClicked: Ui.set("full_history", !checked)
        }
        PushButton { flat: true; text: Ui.settings && Ui.settings.proxy ? qsTr("Proxy is on") : qsTr("Use a proxy"); onClicked: Ui.dialog("proxy") }
    }
    Row {
        id: note
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 24 }
        spacing: 6
        Icon { iconName: "lock"; size: 15; anchors.verticalCenter: parent.verticalCenter }
        Label { text: qsTr("Your personal messages are end-to-end encrypted"); size: 13.5; dim: true }
    }
}
