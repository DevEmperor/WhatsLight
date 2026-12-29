import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// The field to write in, with reply, link preview, mentions, emoji, attachments and recording
Item {
    id: composer

    readonly property var chat: Ui.chat
    readonly property string chatId: chat ? chat.id : ""
    readonly property var recording: Core.state.voice ? Core.state.voice.recording || null : null
    readonly property bool recordingHere: recording !== null && recording.chat === chatId
    readonly property var linkPreview: Core.state.preview || null
    property var mentions: []       // [{id, name}] chosen so far
    property var suggestions: []    // people or emoji that fit the word before the cursor
    property int suggestion: 0
    property string panel: ""       // "", "emoji", "gif" or "sticker"
    property string before: ""      // the text of the message that is edited
    property bool restoring: false

    height: column.height + 10
    // The cursor stays in the text, so a screen reader has to be told
    onSuggestionChanged: tellSuggestion()
    onSuggestionsChanged: tellSuggestion()
    function tellSuggestion() {
        const chosen = suggestions[suggestion]
        if (chosen && Desktop.readAloud)
            field.Accessible.announce(chosen.name || chosen.emoji)
    }

    // Nobody writes in a chat they only look at
    readonly property bool looking: Ui.peeking
    onLookingChanged: if (looking) field.focus = false
    function focusField() { if (!looking) field.forceActiveFocus() }
    // Letters typed while nothing has the cursor
    function typed(text) {
        if (!field.visible || recordingHere)
            return false
        focusField()
        insert(text)
        return true
    }
    function insert(text) {
        field.remove(field.selectionStart, field.selectionEnd)
        field.insert(field.cursorPosition, text)
    }
    function setText(text) {
        restoring = true
        field.text = text
        field.cursorPosition = text.length
        restoring = false
        wrote = text.length
        kept = ""
        findSuggestions()
    }
    function replyRequest() {
        return Ui.reply ? { id: Ui.reply.id, chat: Ui.reply.chat } : undefined
    }
    function openAttachments() { attachments.open() }
    function sendRecording() {
        Core.send({ do: "send_recording", reply: replyRequest(), once: recorder.once })
        Ui.reply = null
    }
    function used(text) { return mentions.filter(person => text.includes("@" + person.name)) }

    function submit() {
        const last = emoticonBefore(field.text, field.text.length)
        const text = waits(last) && last !== kept ? field.text.slice(0, -last.length) + emoticons[last] : field.text
        if (!text.trim())
            return
        if (Ui.editing) {
            Core.send({ do: "edit", chat: chatId, message: Ui.editing, text: text, mentions: used(text) })
            Ui.editing = ""
        } else {
            Core.send({ do: "send_text", chat: chatId, text: text, reply: replyRequest(), mentions: used(text) })
        }
        Ui.reply = null
        mentions = []
        setText("")
    }
    // Whether escape has something to do here before it closes the chat
    readonly property bool cancellable: suggestions.length > 0 || panel !== "" || Ui.editing !== "" || Ui.reply !== null
    function cancel() {
        if (suggestions.length) {
            suggestions = []
        } else if (panel) {
            panel = ""
        } else if (Ui.editing) {
            Ui.editing = ""
            setText("")
        } else if (Ui.reply) {
            Ui.reply = null
        } else {
            return false
        }
        return true
    }

    // A name, an emoji or ":-)" begins at the start, after a space or right after an emoji
    readonly property string edge: "(?:^|[\\s\\u203c-\\u2bff\\u3030-\\u3299\\ufe0f\\udc00-\\udfff])"
    // "@An" or ":smi" before the cursor
    function findSuggestions() {
        suggestion = 0
        const before = field.text.slice(0, field.cursorPosition)
        const person = before.match(new RegExp(edge + "@([^\\s@]{0,30})$"))
        if (person && chat && chat.group) {
            const word = person[1].toLowerCase()
            const found = (chat.members || []).filter(member => member.name.toLowerCase().split(/\s+/).some(part => part.startsWith(word)))
            if (chat.everyone && "all".startsWith(word))
                found.unshift({ id: "mention-all", name: "all" })
            suggestions = found.slice(0, 40).map(member => ({ id: member.id, name: member.name, length: person[1].length + 1 }))
            return
        }
        const emoji = before.match(new RegExp(edge + ":([A-Za-z_\\u00c0-\\u1fff\\u3040-\\ud7ff]{2,20})$"))
        suggestions = emoji ? emojiNames.matching(emoji[1].replace(/_/g, " ")).map(text => ({ emoji: text, length: emoji[1].length + 1 })) : []
    }
    function take(entry) {
        const end = field.cursorPosition
        field.remove(end - entry.length, end)
        if (entry.emoji) {
            field.insert(field.cursorPosition, entry.emoji)
            Core.send({ do: "used_emoji", emoji: entry.emoji })
        } else {
            mentions = mentions.concat([{ id: entry.id, name: entry.name }])
            field.insert(field.cursorPosition, "@" + entry.name + " ")
        }
        suggestions = []
    }
    // Puts marks like * around the selection, or takes them away
    function mark(sign) {
        const from = field.selectionStart
        const to = field.selectionEnd
        const text = field.text.slice(from, to)
        if (!text)
            return
        const bare = text.length > 2 * sign.length && text.startsWith(sign) && text.endsWith(sign)
                   ? text.slice(sign.length, -sign.length) : sign + text + sign
        replace(from, to, bare)
        field.select(from, from + bare.length)
    }
    function replace(from, to, text) {
        field.remove(from, to)
        field.insert(from, text)
    }
    // Makes a list or a quote of the selected lines, or plain lines again
    function markLines(kind) {
        const all = field.text
        const from = all.lastIndexOf("\n", field.selectionStart - 1) + 1
        const next = all.indexOf("\n", field.selectionEnd)
        const to = next < 0 ? all.length : next
        const lines = all.slice(from, to).split("\n")
        const sign = { quote: /^> /, bullets: /^[-*] /, numbers: /^\d+\. / }[kind]
        const already = lines.every(line => sign.test(line))
        const text = lines.map((line, index) => {
            const bare = line.replace(/^(> |[-*] |\d+\. )/, "")
            return already ? bare : (kind === "quote" ? "> " : kind === "bullets" ? "- " : (index + 1) + ". ") + bare
        }).join("\n")
        replace(from, to, text)
        lines.length > 1 ? field.select(from, from + text.length) : field.cursorPosition = from + text.length
    }
    function format(kind) {
        const sign = { bold: "*", italic: "_", strike: "~", code: "`", block: "```" }[kind]
        sign ? mark(sign) : markLines(kind)
        focusField()
    }
    // A new line inside of a list goes on with the list. An empty entry ends it.
    function newLine() {
        const at = field.cursorPosition
        const line = field.text.slice(field.text.lastIndexOf("\n", at - 1) + 1, at)
        const entry = line.match(/^(> |[-*] |(\d+)\. )(.*)$/)
        if (!entry || field.selectedText)
            return false
        if (entry[3])
            field.insert(at, "\n" + (entry[2] ? (Number(entry[2]) + 1) + ". " : entry[1]))
        else
            field.remove(at - line.length, at)
        return true
    }
    // ":-)" and the like become emoji while they are typed
    readonly property var emoticons: ({
        ":-)": "🙂", ":)": "🙂", ";-)": "😉", ";)": "😉", ":-D": "😀", ":D": "😀", ":-(": "🙁", ":(": "🙁", ":'(": "😢", ":-P": "😛", ":P": "😛", ":-p": "😛", ":p": "😛",
        ":-O": "😮", ":O": "😮", ":-o": "😮", ":o": "😮", ":-*": "😘", ":*": "😘", ":-/": "😕", ":-|": "😐", ":|": "😐", "8-)": "😎", "B-)": "😎", "<3": "❤️", "(y)": "👍", "(Y)": "👍", "(n)": "👎", "(N)": "👎"
    })
    property int wrote: 0 // length of the text before the last change
    // The one that has just become an emoji, {at, typed, emoji, after}, until anything else changes
    property var replaced: null
    property string kept: "" // the last one that was taken back
    property bool takingBack: false
    // The one that ends there, or nothing
    function emoticonBefore(text, end) {
        if (Ui.settings && Ui.settings.emoticons === false)
            return ""
        return [3, 2].map(length => text.slice(Math.max(0, end - length), end))
                     .find(word => emoticons[word] && (word.length === end || new RegExp(edge).test(text[end - word.length - 1]))) || ""
    }
    // ":p" can still become ":party", so it stays until the word ends
    function waits(word) { return /^:[A-Za-z]$/.test(word) }
    function replaceEmoticon() {
        const typed = field.text.length === wrote + 1
        wrote = field.text.length
        replaced = null
        if (!typed || takingBack)
            return
        const at = field.cursorPosition
        const after = /\w/.test(field.text[at - 1]) || !waits(emoticonBefore(field.text, at - 1)) ? 0 : 1
        const word = emoticonBefore(field.text, at - after)
        if (!word || waits(word) && !after)
            return
        const from = at - after - word.length
        replace(from, at - after, emoticons[word])
        field.cursorPosition = from + emoticons[word].length + after
        replaced = { at: from, typed: word, emoji: emoticons[word], after: after }
    }
    // Backspace right after it brings back what was typed
    function keepEmoticon() {
        const last = replaced
        if (!last || field.selectedText || field.cursorPosition !== last.at + last.emoji.length + last.after)
            return false
        takingBack = true
        replace(last.at, last.at + last.emoji.length, last.typed)
        takingBack = false
        field.cursorPosition = last.at + last.typed.length + last.after
        kept = last.typed
        return true
    }
    function schedule() {
        const chat = chatId
        Ui.dialog("schedule", { chat: chat, text: field.text.trim(), done: () => { if (chat === composer.chatId) setText("") ; Core.send({ do: "compose", chat: chat, text: "" }) } })
    }
    // Addresses that were pasted lose the marks of who shared them. Whoever takes that back keeps them as they were
    property var untouched: []
    function look(pasted) {
        if (Ui.settings && Ui.settings.clean_links && /https?:\/\//.test(pasted))
            Core.send({ do: "pasted", text: pasted })
    }
    function clean(links) {
        const done = []
        for (const [link, cleaned] of links) {
            const at = field.text.lastIndexOf(link)
            if (at < 0 || untouched.includes(link))
                continue
            const cursor = field.cursorPosition
            replace(at, at + link.length, cleaned)
            field.cursorPosition = cursor <= at ? cursor : Math.max(at, cursor - link.length + cleaned.length)
            done.push([link, cleaned])
        }
        untouched = untouched.concat(done.map(pair => pair[0]))
        if (done.length)
            Ui.offer(qsTr("Tracking removed from %n links", "Tracking removed from the link", done.length), qsTr("Undo"), () => {
                for (const [link, cleaned] of done) {
                    const at = field.text.lastIndexOf(cleaned)
                    if (at >= 0)
                        replace(at, at + cleaned.length, link)
                }
            })
    }
    property alias attachments: attachments
    function attach(kind) { attachments.choose(kind) }

    onChatIdChanged: {
        panel = ""
        mentions = []
        suggestions = []
        untouched = []
    }
    EmojiModel {
        id: emojiNames
        recent: Ui.settings ? Ui.settings.recent_emoji || [] : []
        tone: Ui.settings ? Ui.settings.skin_tone || 0 : 0
    }

    Connections {
        target: Core
        function onHappened(name, data) {
            switch (name) {
            case "opened":
                Ui.reply = null
                Ui.editing = ""
                Ui.stopSelecting()
                composer.setText(data.draft)
                composer.focusField()
                break
            case "editing":
                if (data.refused && (data.chat !== composer.chatId || field.text || Ui.editing))
                    break
                Ui.reply = null
                Ui.editing = data.message
                composer.before = data.text
                composer.mentions = data.mentions || []
                composer.setText(data.refused || data.text)
                composer.focusField()
                break
            case "unsent":
                if (data.chat !== composer.chatId)
                    break
                Ui.editing = ""
                composer.mentions = composer.mentions.concat(data.mentions || [])
                if (data.reply)
                    Ui.reply = data.reply
                composer.setText(data.text)
                composer.focusField()
                break
            case "cleaned": composer.clean(data.links); break
            case "restore":
                if (data.chat === composer.chatId && !field.text)
                    composer.setText(data.text)
                break
            }
        }
    }
    Connections {
        target: Ui
        function onComposerFocusRequested() { composer.focusField() }
        function onInsertRequested(text) { composer.insert(text) }
    }

    Column {
        id: column
        anchors { left: parent.left; right: parent.right; leftMargin: 12; rightMargin: 12; top: parent.top }
        spacing: 0

        // Emoji to choose from, side by side. All that fit, so the row scrolls
        Rectangle {
            width: Math.min(parent.width, composer.suggestions.length * 44 + 12)
            height: visible ? 56 : 0
            visible: composer.suggestions.length > 0 && !!composer.suggestions[0].emoji
            radius: 16
            color: Theme.composer
            ListView {
                id: emojiRow
                anchors { fill: parent; margins: 6 }
                orientation: ListView.Horizontal
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                model: parent.visible ? composer.suggestions : []
                currentIndex: composer.suggestion
                // The arrow keys always show what comes next
                highlightRangeMode: ListView.ApplyRange
                preferredHighlightBegin: 44
                preferredHighlightEnd: width - 44
                highlightMoveDuration: Theme.time(90)
                SmoothScroll { target: emojiRow }
                delegate: Rectangle {
                    id: fitting
                    required property var modelData
                    required property int index
                    width: 44
                    height: 44
                    radius: 10
                    color: index === composer.suggestion || fittingHover.hovered ? Theme.surfaceHighlight : "transparent"
                    Accessible.role: Accessible.ListItem
                    Accessible.name: modelData.emoji || ""
                    Accessible.selected: index === composer.suggestion
                    Accessible.onPressAction: composer.take(modelData)
                    Text { anchors.centerIn: parent; text: fitting.modelData.emoji || ""; font.pointSize: Theme.points(24); renderType: Text.NativeRendering }
                    HoverHandler { id: fittingHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: composer.take(fitting.modelData) }
                }
            }
            EdgeFade { row: emojiRow; ground: Theme.composer }
            EdgeFade { row: emojiRow; ground: Theme.composer; atStart: true }
        }
        // People to choose from
        Rectangle {
            width: parent.width
            height: visible ? Math.min(list.contentHeight, 224) + 12 : 0
            visible: composer.suggestions.length > 0 && !composer.suggestions[0].emoji
            radius: 16
            color: Theme.composer
            ListView {
                id: list
                anchors { fill: parent; margins: 6 }
                clip: true
                model: composer.suggestions
                currentIndex: composer.suggestion
                ScrollBar.vertical: ThinScrollBar {}
                SmoothScroll { target: list }
                delegate: Rectangle {
                    id: suggested
                    required property var modelData
                    required property int index
                    width: ListView.view.width
                    height: 44
                    radius: 10
                    color: index === composer.suggestion || suggestedHover.hovered ? Theme.surfaceHighlight : "transparent"
                    Accessible.role: Accessible.ListItem
                    Accessible.name: modelData.name || ""
                    Accessible.selected: index === composer.suggestion
                    Accessible.onPressAction: composer.take(modelData)
                    Avatar { x: 10; anchors.verticalCenter: parent.verticalCenter; size: 30; person: suggested.modelData.id || ""; group: suggested.modelData.name === "all" }
                    Label { x: 54; anchors.verticalCenter: parent.verticalCenter; text: suggested.modelData.name || ""; size: 14.5 }
                    HoverHandler { id: suggestedHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: composer.take(suggested.modelData) }
                }
            }
        }
        Item { width: 1; height: composer.suggestions.length ? 6 : 0 }

        // Texts of this chat that wait for their time
        Rectangle {
            id: waiting
            readonly property int count: (Ui.more.scheduled || []).filter(one => one.chat === composer.chatId).length
            visible: count > 0
            width: parent.width
            height: 40
            radius: 20
            Accessible.role: Accessible.Button
            Accessible.name: scheduled.text
            Accessible.onPressAction: Ui.dialog("scheduled", { chat: composer.chatId })
            color: waitingHover.hovered ? Theme.surfaceHighlight : Theme.composer
            Icon { x: 16; anchors.verticalCenter: parent.verticalCenter; iconName: "schedule"; size: 20 }
            Label { id: scheduled; x: 48; width: parent.width - 100; anchors.verticalCenter: parent.verticalCenter; text: qsTr("%n scheduled messages", "1 scheduled message", waiting.count); size: 14 }
            Icon { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } iconName: "chevron-right"; size: 20 }
            HoverHandler { id: waitingHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Ui.dialog("scheduled", { chat: composer.chatId }) }
        }
        Item { width: 1; height: waiting.visible ? 6 : 0 }

        Rectangle {
            id: box
            width: parent.width
            height: extras.height + 52 + Math.max(0, field.visible ? scroll.height - 40 : 0)
            radius: 24
            color: Theme.composer

            Column {
                id: extras
                x: 8
                width: parent.width - 16
                // Not after its own height: that has the padding in it, which would keep itself up
                topPadding: replyBar.visible || linkBox.visible ? 8 : 0

                ReplyBar {
                    id: replyBar
                    width: parent.width
                    visible: Ui.reply !== null || Ui.editing !== ""
                    editing: Ui.editing !== ""
                    author: Ui.reply ? Ui.reply.author : ""
                    colour: Ui.reply ? Ui.reply.colour : 0
                    text: Ui.editing ? composer.before : Ui.reply ? Ui.reply.text : ""
                    symbol: Ui.reply && !Ui.editing ? Ui.reply.symbol || "" : ""
                    thumbnail: Ui.reply ? Ui.reply.thumbnail || "" : ""
                    onClosed: composer.cancel()
                }
                Item { width: 1; height: linkBox.visible ? 6 : 0; visible: linkBox.visible }
                Rectangle {
                    id: linkBox
                    width: parent.width
                    height: 60
                    radius: 10
                    visible: composer.linkPreview !== null && !!composer.linkPreview.title && !Ui.editing
                    color: Theme.bubbleOverlay
                    Image {
                        id: linkPicture
                        width: source.toString() ? 60 : 0
                        height: 60
                        source: composer.linkPreview && composer.linkPreview.thumbnail ? Pictures.preview(composer.linkPreview.thumbnail, 10) : ""
                        sourceSize: Qt.size(60 * Screen.devicePixelRatio, 60 * Screen.devicePixelRatio)
                    }
                    Column {
                        anchors { left: linkPicture.right; leftMargin: 12; right: linkClose.left; verticalCenter: parent.verticalCenter }
                        Label { width: parent.width; text: composer.linkPreview ? composer.linkPreview.title || "" : ""; size: 14; strong: true }
                        Label { width: parent.width; text: composer.linkPreview ? composer.linkPreview.host || "" : ""; size: 12.5; dim: true }
                    }
                    IconButton {
                        id: linkClose
                        anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                        width: 32
                        height: 32
                        iconName: "close"
                        iconSize: 18
                        tint: Theme.contentDim
                        hint: qsTr("Remove preview")
                        onClicked: Core.send({ do: "drop_preview" })
                    }
                }
            }

            IconButton {
                id: plus
                x: 6
                anchors { bottom: parent.bottom; bottomMargin: 6 }
                // A channel of our own takes text only
                visible: !composer.recordingHere && !(composer.chat && composer.chat.channel)
                enabled: !Ui.editing
                iconName: "add"
                hint: qsTr("Attach")
                rotation: attachments.visible ? 45 : 0
                Behavior on rotation { NumberAnimation { duration: Theme.time(120) } }
                onClicked: attachments.toggle()
            }
            // Not inside the button, or it would turn away with it
            AttachMenu { id: attachments; x: 0; y: plus.y - height - 14 }
            IconButton {
                id: emojiButton
                x: plus.visible ? 48 : 6
                anchors { bottom: parent.bottom; bottomMargin: 6 }
                visible: !composer.recordingHere
                iconName: composer.panel ? "keyboard" : "emoji"
                hint: qsTr("Emoji, GIFs and stickers")
                onClicked: {
                    composer.panel = composer.panel ? "" : "emoji"
                    if (!composer.panel)
                        composer.focusField()
                }
            }

            Flickable {
                id: scroll
                x: emojiButton.x + 46
                anchors { bottom: parent.bottom; bottomMargin: 6 }
                width: parent.width - x - 58
                // As high as the buttons beside it, so that one line is in the middle of both
                height: Math.max(40, Math.min(field.implicitHeight, 160))
                visible: !composer.recordingHere
                contentHeight: field.implicitHeight
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ThinScrollBar {}
                SmoothScroll { target: scroll }

                TextArea.flickable: TextArea {
                    id: field
                    objectName: "composer"
                    Accessible.name: placeholderText
                    // An emoji makes its line higher, the words stay where they are
                    FontMetrics { id: words; font: field.font }
                    topPadding: Math.max(10, (40 - words.height) / 2) - spelling.drop
                    bottomPadding: Math.max(lineCount > 1 ? 10 : 0, 40 - topPadding - contentHeight)
                    leftPadding: 0
                    rightPadding: 8
                    wrapMode: TextArea.Wrap
                    textFormat: TextEdit.PlainText
                    placeholderText: qsTr("Type a message")
                    placeholderTextColor: Theme.contentDim
                    color: Theme.content
                    selectionColor: Theme.selection
                    selectedTextColor: Theme.content
                    font.pointSize: Theme.points(15)
                    renderType: Text.NativeRendering
                    background: null
                    persistentSelection: true

                    onTextChanged: {
                        // A new field says once that it is empty, which would throw away the draft
                        if (composer.restoring || !text && !composer.wrote)
                            return
                        const more = text.length - composer.wrote
                        composer.replaceEmoticon()
                        composer.findSuggestions()
                        // Nobody types that much at once
                        if (more > 12)
                            composer.look(text.slice(Math.max(0, cursorPosition - more), cursorPosition))
                        if (!Ui.editing)
                            Core.send({ do: "compose", chat: composer.chatId, text: text })
                    }
                    Keys.priority: Keys.BeforeItem
                    Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape && composer.cancellable
                    Keys.onPressed: event => {
                        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
                        const control = (event.modifiers & (Qt.ControlModifier | Qt.AltModifier)) === Qt.ControlModifier
                        const shift = !!(event.modifiers & Qt.ShiftModifier)
                        // Shift changes what a digit or the dot is, each keyboard in its own way. The place stays.
                        const place = shift ? event.nativeScanCode : 0
                        event.accepted = true
                        const beside = composer.suggestions.length && composer.suggestions[0].emoji && !shift && !control
                        const back = event.key === Qt.Key_Up || beside && event.key === Qt.Key_Left
                        if (composer.suggestions.length && (back || event.key === Qt.Key_Down || beside && event.key === Qt.Key_Right)) {
                            const count = composer.suggestions.length
                            composer.suggestion = (composer.suggestion + (back ? count - 1 : 1)) % count
                        } else if (composer.suggestions.length && (enter || event.key === Qt.Key_Tab)) {
                            composer.take(composer.suggestions[composer.suggestion])
                        } else if (enter && !(event.modifiers & Qt.ShiftModifier)
                                   && (!Ui.settings || Ui.settings.enter_sends || event.modifiers & Qt.ControlModifier)) {
                            composer.submit()
                        } else if (enter && composer.newLine()) {
                            // Went on with the list
                        } else if (event.key === Qt.Key_Escape && composer.cancel()) {
                            // Done
                        } else if (event.key === Qt.Key_Backspace && event.modifiers === Qt.NoModifier && composer.keepEmoticon()) {
                            // The emoji is ":-)" again
                        } else if (event.key === Qt.Key_Up && (!text || control) && Core.timeline.lastEditable()) {
                            Core.send({ do: "edit_source", message: Core.timeline.lastEditable() })
                        } else if (control && shift && event.key === Qt.Key_V) {
                            paste()
                        } else if (event.matches(StandardKey.Paste)) {
                            const files = Desktop.clipboardFiles()
                            if (files.length)
                                Ui.filesRequested(files, false)
                            else
                                event.accepted = false
                        } else if (event.matches(StandardKey.Undo) && !text && !canUndo && Core.timeline.waits()) {
                            Core.send({ do: "unsend" })
                        } else if (event.matches(StandardKey.Copy) && !selectedText && Desktop.copySelection()) {
                            // Text of a message was selected
                        } else if (control && event.key === Qt.Key_B) {
                            composer.format("bold")
                        } else if (control && event.key === Qt.Key_I) {
                            composer.format(shift ? "code" : "italic")
                        } else if (control && shift && event.key === Qt.Key_X) {
                            composer.format("strike")
                        } else if (control && shift && event.key === Qt.Key_K) {
                            composer.format("block")
                        } else if (control && shift && (place === 60 || event.key === Qt.Key_Greater || event.key === Qt.Key_Period)) {
                            composer.format("quote")
                        } else if (control && shift && (place === 16 || event.key === Qt.Key_7 || event.key === Qt.Key_Ampersand)) {
                            composer.format("numbers")
                        } else if (control && shift && (place === 17 || event.key === Qt.Key_8 || event.key === Qt.Key_Asterisk)) {
                            composer.format("bullets")
                        } else {
                            event.accepted = false
                        }
                    }
                    TapHandler {
                        acceptedButtons: Qt.RightButton
                        onTapped: point => composer.fieldMenu(point.position)
                    }
                }
            }
            FormatBar {
                id: formats
                // Only once the selection is complete
                property bool shown: false
                readonly property bool wanted: field.selectedText !== "" && field.activeFocus && !composer.recordingHere
                readonly property rect start: field.positionToRectangle(field.selectionStart)
                onWantedChanged: { shown = false; wanted ? appear.restart() : appear.stop() }
                Timer { id: appear; interval: 350; onTriggered: formats.shown = true }
                visible: shown && wanted
                x: Math.max(8, Math.min(parent.width - width - 8, scroll.x + start.x - 20))
                y: Math.max(scroll.y, scroll.y + start.y - scroll.contentY) - height - 2
                onChosen: kind => composer.format(kind)
            }
            ComposerFormat {
                id: spelling
                textDocument: field.textDocument
                mentions: composer.mentions.map(person => person.name)
                linkColor: Theme.link
                markColor: Theme.contentDim
                emojiSize: Theme.points(21)
            }

            RecordingBar {
                id: recorder
                anchors { left: parent.left; right: action.left; bottom: parent.bottom; leftMargin: 6; rightMargin: 6; bottomMargin: 6 }
                visible: composer.recordingHere
                recording: composer.recordingHere ? composer.recording : null
            }

            IconButton {
                id: action
                readonly property bool sends: field.text.trim() !== "" || composer.recordingHere || Ui.editing !== "" || !plus.visible
                anchors { right: parent.right; bottom: parent.bottom; rightMargin: 6; bottomMargin: 6 }
                // Channels take no voice messages, so there is nothing to do without words
                enabled: plus.visible || field.text.trim() !== "" || composer.recordingHere || Ui.editing !== ""
                fill: sends ? Theme.accent : "transparent"
                tint: sends ? Theme.contentOnAccent : Theme.content
                iconName: Ui.editing ? "check" : sends ? "send" : "mic"
                iconSize: sends ? 22 : 24
                hint: Ui.editing ? qsTr("Save") : sends ? qsTr("Send") : qsTr("Voice message")
                onClicked: {
                    if (composer.recordingHere) {
                        composer.sendRecording()
                    } else if (sends) {
                        composer.submit()
                    } else {
                        Core.send({ do: "record" })
                    }
                }
                onMenuRequested: {
                    if (sends && !composer.recordingHere && !Ui.editing)
                        Ui.menu([
                            { icon: "send", text: qsTr("Send"), run: () => composer.submit() },
                            { icon: "schedule", text: qsTr("Schedule message"), run: () => composer.schedule() }
                        ], action, 0, 0)
                }
            }
        }

        Loader {
            width: parent.width
            height: active ? 330 : 0
            active: composer.panel !== ""
            sourceComponent: MediaPanel {
                page: composer.panel
                onPageChosen: name => composer.panel = name
                onEmojiChosen: emoji => composer.insert(emoji)
                onClosed: { composer.panel = ""; composer.focusField() }
                reply: composer.replyRequest()
            }
        }
    }

    function fieldMenu(at) {
        const entries = []
        const found = spelling.correctionsAt(field.positionAt(at.x, at.y))
        if (found.word) {
            for (const word of found.suggestions)
                entries.push({ icon: "check", text: word, run: () => { field.remove(found.from, found.to); field.insert(found.from, word) } })
            entries.push({ icon: "add", text: qsTr("Add to dictionary"), run: () => spelling.addWord(found.word) })
            entries.push({ icon: "spellcheck", text: qsTr("Spelling languages"), run: () => Ui.dialog("spelling") })
            entries.push({ separator: true })
        } else if (found.learned) {
            entries.push({ icon: "close", text: qsTr("Remove from dictionary"), run: () => spelling.removeWord(found.learned) })
            entries.push({ separator: true })
        }
        if (field.selectedText) {
            entries.push({ icon: "bold", text: qsTr("Bold"), run: () => composer.format("bold") })
            entries.push({ icon: "italic", text: qsTr("Italic"), run: () => composer.format("italic") })
            entries.push({ icon: "strike", text: qsTr("Strikethrough"), run: () => composer.format("strike") })
            entries.push({ icon: "code", text: qsTr("Code"), run: () => composer.format("code") })
            entries.push({ separator: true })
            entries.push({ icon: "cut", text: qsTr("Cut"), run: () => field.cut() })
            entries.push({ icon: "copy", text: qsTr("Copy"), run: () => field.copy() })
        }
        entries.push({ icon: "paste", text: qsTr("Paste"), run: () => {
            const files = Desktop.clipboardFiles()
            files.length ? Ui.filesRequested(files, false) : field.paste()
        } })
        Ui.menu(entries, field, at.x, at.y)
    }
}
