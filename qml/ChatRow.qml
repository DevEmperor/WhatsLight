import QtQuick
import WhatsLight

// One chat in the list, also a contact, a found message or a heading between them
Item {
    id: item

    required property var row
    property bool current: Ui.chat !== null && Ui.chat.id === row.id && row.kind === "chat"
    property bool plain: false // without menu
    property bool choosing: false
    property bool chosen: false
    property bool narrow: false // only the picture and what is unread
    signal clicked()

    readonly property bool heading: row.kind === "heading"

    height: heading ? 48 : 74
    Accessible.role: heading ? Accessible.Heading : choosing ? Accessible.CheckBox : Accessible.ListItem
    Accessible.name: row.title || ""
    Accessible.description: [row.unread === 1 ? qsTr("1 unread message") : row.unread ? qsTr("%1 unread messages").arg(row.unread) : "", row.time,
                             row.activity || [row.sender, row.text].filter(part => part).join(" "), row.muted ? qsTr("Muted") : "", row.pinned ? qsTr("Pinned") : ""].filter(part => part).join(", ")
    Accessible.checkable: choosing
    Accessible.checked: chosen
    Accessible.selected: current
    Accessible.onPressAction: if (!heading) clicked()

    Label {
        visible: item.heading
        x: 24
        anchors.verticalCenter: parent.verticalCenter
        text: item.row.title || ""
        size: 15
        color: Theme.link
        strong: true
    }

    Rectangle {
        visible: !item.heading
        anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 }
        radius: 12
        color: item.current || item.chosen ? Theme.surfaceSelected : hover.hovered ? Theme.surfaceHighlight : "transparent"
        border { width: drop.containsDrag ? 2 : 0; color: Theme.accent }

        CheckMark { x: 12; anchors.verticalCenter: parent.verticalCenter; visible: item.choosing; checked: item.chosen }
        Avatar {
            id: avatar
            x: item.narrow ? (parent.width - width) / 2 : item.choosing ? 44 : 10
            anchors.verticalCenter: parent.verticalCenter
            person: item.heading ? "" : item.row.id || ""
            group: !!item.row.group
            symbol: item.row.channel ? "channels" : group ? "group-filled" : "person-filled"
        }

        Rectangle {
            visible: item.narrow && (item.row.unread > 0 || !!item.row.marked)
            anchors { right: avatar.right; rightMargin: -6; top: avatar.top; topMargin: -4 }
            width: Math.max(20, few.implicitWidth + 11)
            height: 20
            radius: 10
            color: item.row.muted ? Theme.contentDisabled : Theme.accent
            border { width: 2; color: Theme.surface }
            Label { id: few; anchors.centerIn: parent; text: item.row.unread > 99 ? "99+" : item.row.unread || ""; size: 11; strong: true; color: Theme.contentOnAccent }
        }

        Item {
            id: words
            visible: !item.narrow
            anchors { left: avatar.right; leftMargin: 14; right: parent.right; rightMargin: 14; top: parent.top; bottom: parent.bottom }

            Label {
                id: title
                y: 13
                width: parent.width - time.width - 8
                text: item.row.title || ""
                size: 16
                strong: item.row.unread > 0
            }
            Label {
                id: time
                anchors { right: parent.right; baseline: title.baseline }
                text: item.row.time || ""
                size: 12
                strong: item.row.unread > 0 || !!item.row.marked
                color: item.row.unread > 0 || item.row.marked ? Theme.link : Theme.contentDim
            }

            Row {
                id: line
                y: 37
                width: parent.width - badges.width - (badges.width ? 8 : 0)
                height: 20
                spacing: 3

                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !!item.row.status && !item.row.activity && !item.row.draft
                    sourceSize: item.row.status === "failed" ? Qt.size(16, 16) : Qt.size(16, 11)
                    iconName: item.row.status === "pending" ? "tick-pending" : item.row.status === "sent" ? "tick-single"
                              : item.row.status === "failed" ? "error" : "tick-double"
                    color: item.row.status === "read" ? Theme.read : item.row.status === "failed" ? Theme.negative : Theme.contentDim
                }
                Label {
                    id: sender
                    anchors.verticalCenter: parent.verticalCenter
                    visible: text && !item.row.activity
                    text: item.row.sender || ""
                    size: 14
                    color: item.row.draft ? Theme.link : Theme.contentDimSolid
                }
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !!item.row.symbol && !item.row.activity
                    iconName: item.symbolIcon(item.row.symbol)
                    size: 17
                    color: item.row.symbol && item.row.symbol.endsWith("missed") ? Theme.negative : Theme.contentDim
                }
                Label {
                    id: last
                    anchors.verticalCenter: parent.verticalCenter
                    width: line.width - x
                    text: item.row.activity ? item.row.activity
                          : item.row.found ? Ui.marked(item.row.text, item.row.found) : item.row.text || ""
                    textFormat: item.row.found && !item.row.activity ? Text.StyledText : Text.PlainText
                    size: 14
                    color: item.row.activity ? Theme.link : Theme.contentDimSolid
                }
            }

            Row {
                id: badges
                anchors.right: parent.right
                y: 37
                height: 20
                spacing: 5

                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !!item.row.muted
                    iconName: "mute"
                    size: 18
                }
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !!item.row.pinned
                    iconName: "pin-filled"
                    size: 17
                    rotation: 45
                }
                Rectangle {
                    visible: !!item.row.mentioned && item.row.unread > 0
                    width: 20
                    height: 20
                    radius: 10
                    color: Theme.accent
                    Label { anchors.centerIn: parent; anchors.verticalCenterOffset: -1; text: "@"; size: 13; strong: true; color: Theme.contentOnAccent }
                }
                Rectangle {
                    visible: item.row.unread > 0
                    width: Math.max(20, count.implicitWidth + 12)
                    height: 20
                    radius: 10
                    color: item.row.muted ? Theme.contentDisabled : Theme.accent
                    Label { id: count; anchors.centerIn: parent; text: item.row.unread > 999 ? "999+" : item.row.unread || ""; size: 12; strong: true; color: Theme.contentOnAccent }
                }
                Rectangle {
                    visible: !!item.row.marked
                    width: 12
                    height: 12
                    radius: 6
                    anchors.verticalCenter: parent.verticalCenter
                    color: Theme.accent
                }
                Icon {
                    visible: hover.hovered && !item.plain && !item.choosing && item.row.kind === "chat"
                    iconName: "chevron-down"
                    size: 20
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Menu")
                    Accessible.onPressAction: item.showMenu(0, height, this)
                    TapHandler { onTapped: (point) => item.showMenu(point.position.x, point.position.y, parent) }
                }
            }
        }

        HoverHandler { id: hover }
        // What does not fit into the line, for somebody who does not want to open the chat yet
        Loader {
            id: preview
            anchors.fill: parent
            // Inside, "item" is what the loader has loaded
            readonly property bool beside: item.narrow
            readonly property string title: item.row.title || ""
            readonly property string text: [item.row.sender, String(item.row.text || "").slice(0, 600)].filter(part => part).join(" ")
            active: hover.hovered && item.row.kind === "chat" && (beside || last.truncated && !item.row.activity)
            sourceComponent: Item {
                Timer { running: true; interval: preview.beside ? 400 : 900; onTriggered: details.shown = Qt.binding(() => Ui.covers === 0) }
                Hint {
                    id: details
                    text: preview.beside ? preview.title + (preview.text ? "\n" + preview.text : "") : preview.text
                    delay: 0
                    widest: 360
                    x: preview.beside ? preview.width + 4 : avatar.x + avatar.width + 14
                    y: preview.beside ? 8 : preview.height - 8
                }
            }
        }
        TapHandler { enabled: !item.heading; onTapped: item.clicked() }
        TapHandler {
            enabled: !item.plain && !item.choosing && item.row.kind === "chat"
            acceptedButtons: Qt.RightButton
            onTapped: point => item.showMenu(point.position.x, point.position.y, parent)
        }
        DropArea {
            id: drop
            anchors.fill: parent
            enabled: item.row.kind === "chat" && !item.row.channel
            onEntered: drag => drag.accepted = drag.hasUrls
            onDropped: event => Ui.openWith(item.row.id, Desktop.localFiles(event.urls))
        }
    }

    function showMenu(x, y, from) { Ui.menu(Ui.chatEntries(row, false), from, x, y) }

    function symbolIcon(name) {
        switch (name) {
        case undefined:
        case "": return ""
        case "photo": return "camera-filled"
        case "video": return "video-filled"
        case "videocall": return "video-filled"
        case "videocall-missed": return "video-filled"
        case "call": return "call-filled"
        case "call-missed": return "call-filled"
        case "gif": return "gif"
        case "mic": return "mic-filled"
        case "headphones": return "headphones"
        case "document": return "document-filled"
        case "sticker": return "sticker"
        case "location": return "location-filled"
        case "person": return "person-filled"
        case "poll": return "poll-filled"
        case "deleted": return "deleted"
        case "view-once": return "view-once"
        case "phone": return "phone"
        case "timer": return "timer"
        }
        return ""
    }
}
