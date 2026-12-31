import QtQuick
import WhatsLight

// Everything the bubbles have in common: place, tail, author, forwarded label, quote, time, reactions and the menu.
// Kinds of messages put their content inside and say how large it is.
// All sizes are bound directly instead of using Column or Row, since those only settle a frame later.
Item {
    id: row

    required property MessageData message
    // Size of the content, without the padding of the bubble
    property real contentWidth: 0
    property real contentHeight: 0
    property int paddingTop: 6
    property int paddingRight: 7
    property int paddingBottom: 8
    property int paddingLeft: 9
    property int metaBottom: 3
    property int metaRight: 7
    property bool background: true
    property bool lightMeta: false // white time on a picture
    property bool metaChip: false  // time on its own ground, for stickers
    // What lies in the upper right corner, where the menu opens: a picture or a box in a darker shade
    property bool pictureCorner: false
    property bool boxCorner: false
    property bool canTranscribe: false
    // A text can be wider for the sake of the message it answers to, a picture cannot
    property bool grows: false
    // Between the name, or another line above, and the content. A text has that room in its line
    property real headGap: 5

    default property alias content: contentItem.data
    readonly property alias bubble: bubble
    readonly property real metaWidth: meta.width
    // In a picture of several messages, see Excerpt
    readonly property bool still: !!message.extra.still
    // Smaller windows leave less room beside the bubbles, in the steps of WhatsApp Web
    readonly property int side: still || width < 460 ? 42 : 63
    readonly property real maximumBubbleWidth: Math.floor((width - 2 * side) * (still ? 0.92 : Window.width > 1300 ? 0.65 : Window.width > 1024 ? 0.75 : 0.85))
    readonly property real widest: grows ? maximumBubbleWidth : Math.min(maximumBubbleWidth, Math.max(200, contentWidth + paddingLeft + paddingRight))
    readonly property real maximumContentWidth: maximumBubbleWidth - paddingLeft - paddingRight
    readonly property bool hasQuote: message.quoteId.length > 0
    readonly property bool selected: Ui.selecting && !!Ui.selected[message.messageId]
    // Makes room for the boxes to tick
    readonly property real shift: Ui.selecting ? 32 : 0

    // Tags stand below the bubble, since only we see them: [{id, name, colour}]
    readonly property var marks: message.extra.marks || []
    readonly property int marksRoom: marks.length ? 23 : 0
    // It is not sent yet and can be taken back: {ends, wait, symbol}
    readonly property var held: message.extra.held || null
    readonly property int heldRoom: held ? 30 : 0
    // Somebody deleted it, but it was here before: {shown, time}
    readonly property var gone: message.extra.deleted || null

    // What hangs below it lies over the next message
    z: readers.below && readers.wanted ? 1 : 0
    implicitHeight: bubble.height + (message.reactionCount ? 22 : 0) + marksRoom + heldRoom + (message.lastInGroup ? 12 : 2)
    Accessible.role: Accessible.ListItem
    Accessible.name: Desktop.readAloud ? Ui.spoken(message) : ""
    Accessible.onPressAction: showMenu(bubble.x, 30, row)

    function leave() {
        if (Ui.pointed === row)
            Ui.pointed = null
    }
    // The message as an answer in another chat shows it
    function quoted() {
        return { id: message.messageId, chat: Ui.chat.id, author: message.author, colour: message.authorColor, text: Ui.summary(message), symbol: Ui.symbolOf(message), thumbnail: message.thumbnail }
    }
    // For the shortcuts: "reply", "private", "forward", "star" or "keep_in_mind"
    function act(what) {
        const can = message.can
        const id = message.messageId
        if (!can.includes(what))
            return
        switch (what) {
        case "reply": Ui.answer(message); break
        case "private": Ui.answerIn(message.sender, quoted()); break
        case "forward": Ui.dialog("forward", { messages: [id] }); break
        case "star": Core.send({ do: "star", messages: [id], on: !message.starred }); break
        case "keep_in_mind": Ui.remindMenu(id, Ui.chat.id, message.extra.reminder, bubble.mapToItem(null, 0, Math.min(30, bubble.height))); break
        }
    }
    function showInfo(id) {
        Core.send({ do: "receipts", message: id || message.messageId })
        Ui.drawer = "receipts"
    }
    function showMenu(x, y, from) {
        const id = message.messageId
        const can = message.can
        const send = request => () => Core.send(Object.assign({ message: id }, request))
        const text = Desktop.selection()
        const entries = []
        const data = { id: id, mine: message.myReaction }
        const outgoing = message.outgoing
        const reply = { messageId: id, outgoing: outgoing, author: message.author, authorColor: message.authorColor,
                        text: message.text, kind: message.kind, extra: message.extra, thumbnail: message.thumbnail }
        const chat = Ui.chat.id
        if (can.includes("retry"))
            entries.push({ icon: "refresh", text: qsTr("Try again"), run: () => Core.send({ do: "retry", chat: chat, id: id }) })
        if (can.includes("info"))
            entries.push({ icon: "info", text: qsTr("Message info"), run: () => showInfo(id) })
        if (can.includes("reply"))
            entries.push({ icon: "undo", text: qsTr("Reply"), run: () => Ui.answer(reply) })
        if (can.includes("comment"))
            entries.push({ icon: "chats", text: qsTr("Comment"), run: () => Ui.dialog("input", { title: qsTr("Comment on this announcement"), hint: qsTr("Everybody in the community can read it"), confirm: qsTr("Send"), run: text => Core.send({ do: "comment", chat: chat, id: id, text: text.trim() }) }) })
        if (can.includes("private")) {
            const sender = message.sender
            const quote = quoted()
            entries.push({ icon: "undo", text: qsTr("Reply privately"), run: () => Ui.answerIn(sender, quote) })
            entries.push({ icon: "chats", text: qsTr("Message %1").arg(message.author.replace(/^~/, "")), run: () => Ui.openChat(sender) })
        }
        if (text)
            entries.push({ icon: "copy", text: qsTr("Copy selection"), run: () => Desktop.copy(text) })
        if (can.includes("copy"))
            entries.push({ icon: "copy", text: qsTr("Copy"), run: () => Core.send({ do: "copy", messages: [id] }) })
        if (canTranscribe)
            entries.push({ icon: "transcribe", text: qsTr("Transcribe"), run: () => Ui.transcribe(id) })
        if ([MessageKind.Voice, MessageKind.Audio, MessageKind.Video].includes(message.kind) && message.extra.transcript) {
            const words = message.extra.transcript
            entries.push({ icon: "copy", text: qsTr("Copy transcript"), run: () => Desktop.copy(words) })
        }
        if (message.kind === MessageKind.Image && message.media) {
            const path = message.media
            entries.push({ icon: "image", text: qsTr("Copy image"), run: () => Desktop.copyPicture(path) })
        }
        if (can.includes("save"))
            entries.push({ icon: "save", text: qsTr("Save as…"), run: send({ do: "save_as" }) })
        if (message.media)
            entries.push({ icon: "folder", text: qsTr("Show in folder"), run: send({ do: "show_in_folder" }) })
        if (message.kind === MessageKind.Sticker && message.media)
            entries.push({ icon: "star", text: qsTr("Add to favorites"), run: send({ do: "favorite_sticker_of" }) })
        if (can.includes("edit"))
            entries.push({ icon: "edit", text: qsTr("Edit"), run: send({ do: "edit_source" }) })
        if (can.includes("forward"))
            entries.push({ icon: "forwarded", text: qsTr("Forward"), run: () => Ui.dialog("forward", { messages: [id] }) })
        if (can.includes("pin"))
            entries.push(message.pinned ? { icon: "pin", text: qsTr("Unpin"), run: send({ do: "pin_message", on: false }) }
                                        : { icon: "pin", text: qsTr("Pin"), run: () => Ui.dialog("pinMessage", { message: id }) })
        if (can.includes("keep"))
            entries.push({ icon: "keep", text: qsTr("Keep"), run: () => Core.send({ do: "keep", chat: chat, id: id, on: true }) })
        if (can.includes("unkeep"))
            entries.push({ icon: "keep-filled", text: qsTr("Unkeep"), run: () => Core.send({ do: "keep", chat: chat, id: id, on: false }) })
        if (can.includes("star"))
            entries.push(message.starred ? { icon: "star-off", text: qsTr("Unstar"), run: () => Core.send({ do: "star", messages: [id], on: false }) }
                                         : { icon: "star", text: qsTr("Star"), run: () => Core.send({ do: "star", messages: [id], on: true }) })
        if (can.includes("keep_in_mind")) {
            const point = from.mapToItem(null, x, y)
            const reminder = message.extra.reminder
            const marks = row.marks.map(mark => mark.id)
            entries.push({ icon: "alarm", text: reminder ? qsTr("Reminder") : qsTr("Remind me"), run: () => Ui.remindMenu(id, chat, reminder, point) })
            entries.push({ icon: "tag", text: qsTr("Tag"), run: () => Ui.tagMenu([{ id: id, marks: marks }], point) })
        }
        if (can.includes("versions"))
            entries.push({ icon: "history", text: qsTr("Edit history"), run: send({ do: "versions" }) })
        if (row.gone)
            entries.push(row.gone.shown ? { icon: "eye-off", text: qsTr("Hide deleted message"), run: send({ do: "show_deleted", on: false }) }
                                        : { icon: "eye", text: qsTr("Show deleted message"), run: send({ do: "show_deleted", on: true }) })
        entries.push({ separator: true })
        entries.push({ icon: "select", text: qsTr("Select"), run: () => Ui.select(id) })
        if (row.background && message.kind !== MessageKind.Deleted)
            entries.push({ icon: "wallpaper", text: qsTr("Copy as image"), run: () => bubble.grabToImage(result => { Desktop.copyImage(result.image); Ui.toast(qsTr("Message copied as an image")) }) })
        if (can.includes("report"))
            entries.push({ icon: "report", text: qsTr("Report"), run: () => Ui.dialog("report", { chat: chat, messages: [id] }) })
        entries.push({ icon: "delete", text: qsTr("Delete"), danger: true, run: () => Ui.dialog("deleteMessages", { messages: [id], everyone: can.includes("revoke"), admin: can.includes("remove") }) })
        Ui.menu(entries, from, x, y, can.includes("react") ? data : null)
    }

    Rectangle {
        anchors { fill: parent; bottomMargin: row.message.lastInGroup ? 10 : 0 }
        visible: opacity > 0
        opacity: row.selected || Ui.highlighted !== "" && Ui.highlighted === row.message.messageId && !row.still ? 1 : 0
        color: Qt.alpha(Theme.accent, 0.16)
        Behavior on opacity { NumberAnimation { duration: Theme.time(220) } }
    }

    HoverHandler { id: hover; onHoveredChanged: hovered ? Ui.pointed = row : row.leave() }
    Component.onDestruction: leave()
    TapHandler {
        enabled: !Ui.selecting
        acceptedButtons: Qt.RightButton
        onTapped: point => row.showMenu(point.position.x, point.position.y, row)
    }
    TapHandler {
        enabled: !Ui.selecting && row.message.can.includes("reply")
        gesturePolicy: TapHandler.DragThreshold
        onDoubleTapped: point => {
            // Beside the bubble, inside it a double click selects a word
            if (point.position.x < bubble.x || point.position.x > bubble.x + bubble.width)
                Ui.answer(row.message)
        }
    }

    Lazy {
        x: 20
        y: (bubble.height - 20) / 2
        wanted: Ui.selecting
        sourceComponent: CheckMark { checked: row.selected }
    }

    Item {
        id: bubble

        // Parts above the content, from top to bottom
        readonly property real authorBottom: author.visible ? row.paddingTop + author.height : row.paddingTop
        readonly property real deletedBottom: authorBottom + (deleted.visible ? 20 : 0)
        readonly property real forwardedBottom: deletedBottom + (forwarded.visible ? 20 : 0)
        readonly property bool headed: author.visible || deleted.visible || forwarded.visible
        readonly property real quoteTop: headed ? forwardedBottom + 5 : 4
        readonly property real quoteBottom: quote.visible ? quoteTop + quote.height + 6 : forwardedBottom + (headed ? row.headGap : 0)
        readonly property real contentTop: quoteBottom + (oddLinks.visible ? 24 : 0)

        // Beside it, up to the edge of the chat
        readonly property real room: row.message.outgoing ? x : row.width - x - width
        x: row.message.outgoing ? row.width - row.side - width : row.side + row.shift
        width: Math.min(row.maximumBubbleWidth,
                        Math.max(row.contentWidth + row.paddingLeft + row.paddingRight,
                                 author.visible ? Math.min(row.widest, author.implicitWidth + 18 + (tag.visible ? tag.width + 8 : 0)) : 0,
                                 deleted.visible && deleted.item ? deleted.item.implicitWidth + 18 : 0,
                                 forwarded.visible ? (row.message.extra.often ? 190 : 118) : 0,
                                 oddLinks.visible && oddLinks.item ? oddLinks.item.implicitWidth + 18 : 0,
                                 quote.visible && quote.item ? quote.item.naturalWidth + 8 : 0))
        height: contentTop + row.contentHeight + row.paddingBottom

        Rectangle {
            y: 1
            width: parent.width
            height: parent.height
            radius: Theme.bubbleRadius
            color: Theme.bubbleShadow
            visible: row.background
        }

        Icon {
            iconName: "tail"
            size: 13
            sourceSize: Qt.size(8, 13)
            mirror: row.message.outgoing
            x: row.message.outgoing ? parent.width : -8
            color: surface.color
            visible: row.background && row.message.firstInGroup
        }

        Rectangle {
            id: surface
            anchors.fill: parent
            radius: Theme.bubbleRadius
            topLeftRadius: row.message.firstInGroup && !row.message.outgoing ? 0 : radius
            topRightRadius: row.message.firstInGroup && row.message.outgoing ? 0 : radius
            color: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming
            visible: row.background
        }

        Text {
            id: author
            x: 9
            y: row.paddingTop - 1
            width: Math.min(implicitWidth, parent.width - 18 - (tag.visible ? tag.width + 8 : 0))
            height: 22
            visible: row.message.showAuthor
            text: row.message.author
            textFormat: Text.PlainText
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
            color: Theme.person(row.message.authorColor)
            font { pointSize: Theme.authorSize; weight: Font.Medium }
            renderType: Text.NativeRendering
            Accessible.role: Accessible.Button
            Accessible.name: text
            Accessible.onPressAction: Ui.personRequested(row.message.sender, row.message.author)
            TapHandler { onTapped: Ui.personRequested(row.message.sender, row.message.author) }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
        }

        // What a member of a group calls themself there
        Label {
            id: tag
            anchors { left: author.right; leftMargin: 8; verticalCenter: author.verticalCenter }
            width: Math.min(implicitWidth, 160)
            visible: author.visible && text !== ""
            text: row.message.extra.tag || ""
            size: 12
            dim: true
        }

        // The others see "This message was deleted" instead
        Lazy {
            id: deleted
            x: 9
            y: bubble.authorBottom
            wanted: row.gone !== null && row.gone.shown
            sourceComponent: Item {
                implicitWidth: hide.x + hide.implicitWidth
                implicitHeight: 20
                Icon { iconName: "deleted"; size: 16 }
                Text {
                    id: when
                    x: 20
                    text: row.gone && row.gone.time ? qsTr("Deleted · %1").arg(row.gone.time) : qsTr("Deleted")
                    color: Theme.contentDim
                    font { pointSize: Theme.smallSize; italic: true }
                    renderType: Text.NativeRendering
                }
                BubbleLink {
                    id: hide
                    visible: !row.still
                    x: when.x + when.implicitWidth + 10
                    text: qsTr("Hide")
                    size: 13
                    onActivated: Core.send({ do: "show_deleted", message: row.message.messageId, on: false })
                }
            }
        }

        Lazy {
            id: forwarded
            x: 9
            y: bubble.deletedBottom
            wanted: row.message.forwarded
            sourceComponent: Item {
                implicitHeight: 20
                Icon { id: arrow; iconName: "forwarded"; size: 16; y: 1 }
                Text {
                    x: 20
                    text: row.message.extra.often ? qsTr("Forwarded many times") : qsTr("Forwarded")
                    color: Theme.contentDim
                    font { pointSize: Theme.smallSize; italic: true }
                    renderType: Text.NativeRendering
                }
            }
        }

        Lazy {
            id: quote
            x: 4
            y: bubble.quoteTop
            width: parent.width - 8
            wanted: row.hasQuote
            sourceComponent: Quote { message: row.message; maximumWidth: row.widest - 8 }
        }

        // An address in the text that may only look like another one
        Lazy {
            id: oddLinks
            x: 9
            y: bubble.quoteBottom + 1
            wanted: !!row.message.extra.odd
            sourceComponent: Rectangle {
                readonly property var odd: row.message.extra.odd || ({})
                implicitWidth: oddText.x + oddText.implicitWidth + 8
                implicitHeight: 19
                width: implicitWidth
                radius: 4
                color: Qt.rgba(241 / 255, 92 / 255, 109 / 255, 0.8)
                Icon { x: 7; anchors.verticalCenter: parent.verticalCenter; iconName: "warning"; size: 12; color: "white" }
                Label {
                    id: oddText
                    x: 23
                    anchors.verticalCenter: parent.verticalCenter
                    text: odd.only ? qsTr("Suspicious link") : qsTr("%n suspicious links", "1 suspicious link", odd.count || 0)
                    size: 11
                    color: "white"
                }
            }
        }

        Item {
            id: contentItem
            x: row.paddingLeft
            y: bubble.contentTop
            width: parent.width - row.paddingLeft - row.paddingRight
            height: row.contentHeight
        }

        Rectangle {
            visible: row.metaChip
            anchors { fill: meta; topMargin: -2; bottomMargin: -3; rightMargin: -7; leftMargin: -3 }
            radius: Theme.bubbleRadius
            color: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming
        }

        Item {
            id: meta

            readonly property color tint: row.lightMeta ? "white" : Theme.contentDim

            x: parent.width - width - row.metaRight
            y: parent.height - row.metaBottom - 15
            readonly property var reminder: row.message.extra.reminder || null
            readonly property int alarmAt: 4 + (pin.visible ? 15 : 0) + (star.visible ? 15 : 0)
            readonly property int keptAt: alarmAt + (alarm.wanted ? 16 : 0)
            readonly property int viewsAt: keptAt + (kept.visible ? 15 : 0)
            width: viewsAt + (views.visible ? views.implicitWidth + 22 : 0) + (edited.visible ? edited.implicitWidth + 4 : 0)
                   + time.implicitWidth + (ticks.visible ? 19 : 0)
            height: 15

            // In colour once its time has come and nobody has ticked it off
            Lazy {
                id: alarm
                x: meta.alarmAt - 1
                wanted: !!meta.reminder
                sourceComponent: Icon {
                    id: clock
                    y: 1
                    iconName: "alarm"
                    size: 14
                    color: !meta.reminder || !meta.reminder.due ? meta.tint : row.lightMeta ? Theme.accentOnDark : Theme.link
                    Accessible.role: Accessible.Button
                    Accessible.name: remindHint.text
                    Accessible.onPressAction: open()
                    function open() { Ui.remindMenu(row.message.messageId, Ui.chat.id, meta.reminder, mapToItem(null, 0, 18)) }
                    Hint { id: remindHint; shown: over.hovered; text: meta.reminder ? qsTr("Reminder: %1").arg(meta.reminder.time) : "" }
                    HoverHandler { id: over; margin: 3; cursorShape: Qt.PointingHandCursor }
                    TapHandler { enabled: !Ui.selecting; margin: 3; onTapped: clock.open() }
                }
            }
            Icon {
                id: kept
                x: meta.keptAt
                y: 2
                iconName: "keep-filled"
                size: 12
                color: meta.tint
                visible: !!row.message.extra.kept
            }
            Icon { x: meta.viewsAt; y: 1; iconName: "eye"; size: 14; color: meta.tint; visible: views.visible }
            Text {
                id: views
                x: meta.viewsAt + 17
                visible: text !== ""
                text: row.message.extra.views || ""
                textFormat: Text.PlainText
                color: meta.tint
                font: time.font
                renderType: Text.NativeRendering
            }

            Icon {
                id: pin
                x: 4
                y: 2
                iconName: "pin-filled"
                size: 12
                color: meta.tint
                visible: row.message.pinned
            }
            Icon {
                id: star
                x: 4 + (pin.visible ? 15 : 0)
                y: 2
                iconName: "star-filled"
                size: 11
                color: meta.tint
                visible: row.message.starred
            }
            Text {
                id: edited
                x: meta.viewsAt + (views.visible ? views.implicitWidth + 22 : 0)
                visible: row.message.edited
                text: qsTr("Edited")
                color: meta.tint
                font { pointSize: Theme.metaSize; underline: before.hovered }
                renderType: Text.NativeRendering
                Accessible.role: before.enabled ? Accessible.Button : Accessible.StaticText
                Accessible.name: before.enabled ? qsTr("Edited, show the edit history") : text
                Accessible.onPressAction: Core.send({ do: "versions", message: row.message.messageId })
                HoverHandler { id: before; enabled: !Ui.selecting && row.message.can.includes("versions"); cursorShape: Qt.PointingHandCursor }
                TapHandler { enabled: before.enabled; onTapped: Core.send({ do: "versions", message: row.message.messageId }) }
            }
            Text {
                id: time
                x: parent.width - implicitWidth - (ticks.visible ? 19 : 0)
                text: row.message.time
                textFormat: Text.PlainText
                color: meta.tint
                font.pointSize: Theme.metaSize
                renderType: Text.NativeRendering
            }
            Icon {
                id: ticks
                x: parent.width - 16
                y: row.message.status === MessageStatus.Failed ? -1 : 2
                sourceSize: row.message.status === MessageStatus.Failed ? Qt.size(16, 16) : Qt.size(16, 11)
                iconName: row.message.status === MessageStatus.Pending ? "tick-pending"
                          : row.message.status === MessageStatus.Sent ? "tick-single"
                          : row.message.status === MessageStatus.Failed ? "error" : "tick-double"
                color: row.message.status === MessageStatus.Read ? Theme.read
                       : row.message.status === MessageStatus.Failed ? Theme.negative : meta.tint
                visible: row.message.outgoing && row.message.status !== MessageStatus.None
            }
        }
        Lazy {
            x: -38
            y: (parent.height - 30) / 2
            wanted: row.retries
            sourceComponent: SideButton {
                iconName: "refresh"
                tint: Theme.negative
                fill: Theme.bubbleIncoming
                hint: qsTr("Try again")
                onClicked: Core.send({ do: "retry", chat: Ui.chat.id, id: row.message.messageId })
            }
        }

        // Opens the menu, appears with the pointer. In a single line the time is in its place, so it stands outside then
        Lazy {
            id: inner
            anchors { right: parent.right; top: parent.top }
            z: 2
            readonly property bool usable: hover.hovered && !Ui.selecting && row.message.can.length > 0
            readonly property bool apart: row.background && bubble.height < 40 && row.buttonsEnd + 36 <= bubble.room
            wanted: usable && !apart
            sourceComponent: Item {
                id: opener
                // Three grounds: a dark disc on pictures, none above the time of a single line, otherwise the text fades out
                readonly property bool above: bubble.contentTop < 12
                readonly property bool onPicture: !row.background || above && (row.lightMeta || row.pictureCorner)
                readonly property bool low: !onPicture && bubble.height < 40
                readonly property bool onBox: above && row.boxCorner || quote.visible && bubble.quoteTop < 12
                readonly property color ground: onBox ? Qt.tint(surface.color, Theme.bubbleOverlay) : surface.color

                width: 34
                height: low ? 20 : 28
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Menu")
                Accessible.onPressAction: row.showMenu(0, 30, this)
                Rectangle {
                    anchors { right: parent.right; top: parent.top; rightMargin: 5; topMargin: 5 }
                    width: 24
                    height: 24
                    radius: 12
                    color: Qt.rgba(0, 0, 0, 0.4)
                    visible: opener.onPicture
                }
                Rectangle {
                    anchors { right: parent.right; top: parent.top; rightMargin: opener.onBox ? 4 : 0; topMargin: opener.onBox ? 4 : 0 }
                    width: 52
                    // A picture below the first line keeps its corner
                    height: bubble.contentTop > 16 ? Math.min(26, bubble.contentTop) : 26
                    topRightRadius: opener.onBox ? 6 : surface.topRightRadius
                    visible: !opener.onPicture && !opener.low
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop { position: 0; color: Qt.alpha(opener.ground, 0) }
                        GradientStop { position: 0.5; color: opener.ground }
                    }
                }
                Icon {
                    x: parent.width - (opener.onPicture ? 27 : 25)
                    y: opener.onPicture ? 7 : opener.low ? -1 : 5
                    iconName: "chevron-down"
                    size: 20
                    color: opener.onPicture ? "white" : Theme.contentDim
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: point => row.showMenu(point.position.x, 30, parent) }
            }
        }
    }

    component SideButton: IconButton {
        width: 30
        height: 30
        iconSize: 20
        tint: Theme.dark ? Theme.contentDim : "white"
        fill: Theme.dark ? Theme.bubbleIncoming : Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.35)
    }

    // Buttons beside the bubble: sends again, turns a voice message into text, reacts, opens the menu
    readonly property bool retries: message.outgoing && message.status === MessageStatus.Failed && message.can.includes("retry")
    readonly property int afterText: (retries ? 36 : 0) + (canTranscribe ? 36 : 0)
    readonly property int buttonsEnd: afterText + (message.can.includes("react") ? 36 : 0) + 8
    function besides(before) { return message.outgoing ? bubble.x - 38 - before : bubble.x + bubble.width + 8 + before }
    Lazy {
        x: row.besides(row.retries ? 36 : 0)
        y: Math.max(0, (bubble.height - 30) / 2)
        wanted: hover.hovered && !Ui.selecting && row.canTranscribe
        sourceComponent: SideButton {
            iconName: "transcribe"
            iconSize: 18
            hint: qsTr("Transcribe")
            onClicked: Ui.transcribe(row.message.messageId)
        }
    }
    Lazy {
        x: row.besides(row.afterText)
        y: Math.max(0, (bubble.height - 30) / 2)
        wanted: hover.hovered && !Ui.selecting && row.message.can.includes("react")
        sourceComponent: SideButton {
            iconName: "emoji"
            hint: qsTr("React")
            onClicked: Ui.menu([], this, row.message.outgoing ? -330 : 0, -60, { id: row.message.messageId, mine: row.message.myReaction })
        }
    }

    Lazy {
        x: row.besides(row.buttonsEnd - 8)
        y: Math.max(0, (bubble.height - 30) / 2)
        wanted: inner.usable && inner.apart
        sourceComponent: SideButton {
            iconName: "chevron-down"
            iconSize: 22
            hint: qsTr("Message menu")
            onClicked: row.showMenu(0, 34, this)
        }
    }

    // Who read our message in a group. Without room beside it, it hangs from its lower edge
    Lazy {
        id: readers
        readonly property real edge: bubble.x - row.buttonsEnd - (inner.apart ? 36 : 0)
        readonly property bool below: edge < 150
        x: (below ? bubble.x + bubble.width : edge) - width
        y: below ? bubble.height + 3 : Math.max(0, (bubble.height - height) / 2)
        z: 3
        // The pointer may go on to it, although it lies outside of its message then
        property bool held: false
        readonly property bool shown: (hover.hovered || held) && !Ui.selecting && row.message.can.includes("readers")
        // It stays until it has faded away
        wanted: shown || item !== null && item.opacity > 0
        sourceComponent: Readers {
            message: row.message.messageId
            chat: Ui.chat ? Ui.chat.id : ""
            room: readers.below ? Math.min(300, row.width - 40) : readers.edge - 12
            shown: readers.shown
            hangs: readers.below
            onPointedChanged: readers.held = pointed
            onMore: row.showInfo()
        }
    }

    Lazy {
        x: row.side - 38 + row.shift
        wanted: row.message.showAuthor
        sourceComponent: Avatar {
            size: 28
            person: row.message.sender
            Accessible.role: Accessible.Graphic
            Accessible.name: qsTr("Photo of %1").arg(row.message.author)
            TapHandler { onTapped: Ui.personRequested(row.message.sender, row.message.author) }
        }
    }

    Lazy {
        id: reactions
        // Reactions overlap the lower edge of the bubble
        x: row.message.outgoing ? bubble.x + bubble.width - width - 8 : bubble.x + 8
        y: bubble.height - 4
        wanted: row.message.reactionCount > 0
        // It pops up when somebody reacts, but not when the row is used again for a message that had its reactions before
        readonly property string now: row.message.messageId + " " + row.message.reactions
        property string whose
        onNowChanged: {
            if (whose === row.message.messageId && row.message.reactionCount)
                pop.restart()
            whose = row.message.messageId
        }
        NumberAnimation { id: pop; target: reactions; property: "scale"; from: 0.5; to: 1; duration: Theme.time(170); easing.type: Easing.OutBack }
        sourceComponent: Rectangle {
            id: badge
            implicitWidth: emoji.implicitWidth + (number.visible ? number.implicitWidth + 4 : 0) + 12
            implicitHeight: 24
            radius: 12
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Reactions: %1").arg(row.message.reactions)
            Accessible.onPressAction: Ui.whoReacted(row.message.messageId, badge)
            color: Theme.bubbleIncoming
            border { width: 1; color: Theme.wallpaper }
            Text {
                id: emoji
                x: 6
                anchors.verticalCenter: parent.verticalCenter
                text: row.message.reactions
                color: "black" // a transparent colour would also fade the emoji
                font.pointSize: Theme.points(15)
                renderType: Text.NativeRendering
            }
            Text {
                id: number
                anchors { right: parent.right; rightMargin: 7; verticalCenter: parent.verticalCenter }
                visible: row.message.reactionCount > 1
                text: row.message.reactionCount
                color: Theme.contentDim
                font.pointSize: Theme.points(12)
                renderType: Text.NativeRendering
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Ui.whoReacted(row.message.messageId, badge) }
        }
    }

    Lazy {
        x: row.message.outgoing ? bubble.x + bubble.width - width : bubble.x
        y: bubble.height + (row.message.reactionCount ? 22 : 0) + 4
        wanted: row.marks.length > 0
        sourceComponent: Row {
            id: tagRow
            // More than fit beside each other are only counted
            readonly property int most: row.maximumBubbleWidth > 380 ? 4 : 2
            spacing: 4
            Repeater {
                model: row.marks.slice(0, tagRow.most)
                TagLabel {
                    required property var modelData
                    text: modelData.name
                    colour: modelData.colour
                    most: 110
                    onClicked: Ui.showKept(modelData.id)
                }
            }
            TagLabel {
                visible: row.marks.length > tagRow.most
                text: "+" + (row.marks.length - tagRow.most)
                colour: "grey"
                onClicked: Ui.tagMenu([{ id: row.message.messageId, marks: row.marks.map(mark => mark.id) }], mapToItem(null, 0, height + 4))
            }
        }
    }

    Lazy {
        x: bubble.x + bubble.width - width
        y: bubble.height + 4
        wanted: row.held !== null && row.held.ends > 0
        sourceComponent: HeldBar { messageId: row.message.messageId; held: row.held || ({}) }
    }

    // While messages are chosen, a click anywhere in the row counts
    Lazy {
        anchors.fill: parent
        z: 10
        wanted: Ui.selecting && row.message.can.length > 0
        sourceComponent: MouseArea {
            cursorShape: Qt.PointingHandCursor
            onClicked: Ui.select(row.message.messageId)
        }
    }
}
