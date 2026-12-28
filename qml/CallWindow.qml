import QtQuick
import WhatsLight

// A call has its own window, like in WhatsApp for the desktop. The chats stay usable beside it. While somebody calls
// there is only the small IncomingCall.
Window {
    id: window

    property var call: null
    readonly property var latest: Core.state.call || null
    readonly property bool running: !!latest && latest.live && !latest.incoming
    readonly property var settings: Core.state.settings || ({})
    readonly property bool group: !!call && call.group
    readonly property bool active_: !!call && call.active
    readonly property bool sees: !!call && !call.group && call.remoteVideo && remote.active
    // Small enough to lie in a corner of the screen
    readonly property bool tiny: width < 440 || height < 330
    readonly property bool narrow: width - (people.visible ? people.width : 0) < 640
    readonly property bool resting: (sees || tiny) && !stir.running && !menu.visible && !tray.visible && !controlsHover.hovered
    property bool peopleShown: false
    property real level: 0
    property bool full: visibility === Window.FullScreen
    contentItem { x: Theme.nudge; y: Theme.nudge }

    // The last state stays for a moment, so the window can say why the call ended
    onLatestChanged: {
        if (latest && !latest.incoming) {
            if (!latest.live && (!call || call.incoming))
                return
            call = latest
            if (latest.live) {
                gone.stop()
                visible = true
            } else {
                gone.restart()
            }
        } else if (call) {
            if (call.live)
                call = Object.assign({}, call, { live: false, active: false, text: qsTr("Call ended") })
            if (visible && !gone.running)
                gone.restart()
        }
    }
    function toggleFull() { full ? showNormal() : showFullScreen() }
    function choice(kind, list, current) {
        const entries = [{ id: "", name: qsTr("System default") }].concat(list)
        return entries.map(entry => ({
            icon: (current || "") === entry.id ? "check" : "", text: entry.name,
            run: () => Core.send({ do: "call_device", kind: kind, id: entry.id || undefined, name: entry.id ? entry.name : undefined })
        }))
    }
    function openMenu(entries, item) {
        const at = item.mapToItem(null, 0, 0)
        menu.show(entries, Qt.point(at.x, at.y))
    }
    function soundMenu(item) {
        const devices = Core.state.devices || { microphones: [], speakers: [] }
        openMenu([{ heading: true, text: qsTr("Microphone") }]
            .concat(choice("microphone", devices.microphones, call.microphone))
            .concat([{ separator: true }, { heading: true, text: qsTr("Speaker") }])
            .concat(choice("speaker", devices.speakers, call.speaker))
            .concat([{ separator: true }, {
                icon: settings.noise_suppression ? "check" : "", text: qsTr("Noise suppression"),
                run: () => Ui.set("noise_suppression", !settings.noise_suppression)
            }]), item)
    }
    function moreMenu(item) {
        const entries = [
            { icon: call.screen ? "screen-off" : "screen", text: call.screen ? qsTr("Stop sharing") : qsTr("Share screen"), run: () => share() },
            { icon: "group", text: qsTr("People"), run: () => window.peopleShown = true }
        ]
        if (group)
            entries.push({ icon: call.hand ? "hand-filled" : "hand", text: call.hand ? qsTr("Lower hand") : qsTr("Raise hand"), run: () => Core.send({ do: "raise_hand", on: !call.hand }) })
        entries.push({ icon: "emoji", text: qsTr("React"), run: () => tray.visible = true })
        openMenu(entries, item)
    }
    function share() { Core.send({ do: "share_screen", on: !call.screen }) }

    Timer {
        id: gone
        interval: 1600
        onTriggered: { window.visible = false; window.call = null; window.peopleShown = false; stage.pinned = ""; tray.visible = false }
    }
    // The buttons hide some time after the pointer rests
    Timer { id: stir; interval: 3000 }
    onSeesChanged: stir.restart()

    width: 940
    height: 640
    minimumWidth: 280
    minimumHeight: 200
    title: call ? call.title : ""
    color: "#0b1014"
    visible: false
    onClosing: if (call && call.live) Core.send({ do: "hang_up" })
    onVisibleChanged: {
        if (visible) {
            Core.send({ do: "devices" })
            above.restart()
        } else if (full) {
            showNormal()
            visible = false
        }
    }

    // The desktop has to know the window before it can keep it in front
    Timer { id: above; interval: 300; onTriggered: if (window.settings.call_on_top) Desktop.keepAbove(window, true) }
    readonly property bool onTop: !!settings.call_on_top
    onOnTopChanged: if (visible) Desktop.keepAbove(window, onTop)

    readonly property bool listens: visible && active_ && !call.muted
    onListensChanged: { level = 0; Core.send({ do: "watch_level", on: listens }) }
    Connections {
        target: Core
        function onHappened(name, data) { if (name === "call_level") window.level = data.level }
    }
    Shortcut { sequence: "F11"; onActivated: window.toggleFull() }
    Shortcut { sequence: "Escape"; enabled: window.full; onActivated: window.showNormal() }
    // Also while the chats have the keys
    component Key: Shortcut { context: Qt.ApplicationShortcut; enabled: window.active_ }
    Key { sequence: "Ctrl+Alt+M"; onActivated: Core.send({ do: "mute_call", on: !window.call.muted }) }
    Key { sequence: "Ctrl+Alt+V"; onActivated: Core.send({ do: "camera", on: !window.call.camera }) }
    Key { sequence: "Ctrl+Alt+S"; onActivated: window.share() }
    Key { sequence: "Ctrl+Alt+H"; enabled: window.active_ && window.group; onActivated: Core.send({ do: "raise_hand", on: !window.call.hand }) }
    Key { sequence: "Ctrl+Alt+W"; onActivated: Core.send({ do: "hang_up" }) }
    Shortcut { sequence: "Ctrl+Alt+R"; enabled: window.active_; onActivated: tray.visible = !tray.visible }

    PopupMenu { id: menu; elsewhere: true }
    onActiveChanged: if (!active) menu.close()

    Item {
        id: main
        anchors { fill: parent; rightMargin: people.visible ? people.width : 0 }
        // A menu above keeps the clicks for itself
        enabled: !menu.visible

        HoverHandler { onPointChanged: stir.restart() }

        CallVideo {
            id: remote
            property bool swapped: false
            anchors.fill: parent
            visible: !!window.call && !window.call.group && window.call.remoteVideo && active
            slot: swapped ? "local" : "remote"
            mirrored: swapped && !!window.call && !window.call.screen
            fill: false
        }

        CallStage {
            id: stage
            anchors { fill: parent; margins: window.tiny ? 6 : 14; topMargin: window.tiny ? 6 : 60; bottomMargin: window.tiny ? 60 : 96 }
            visible: window.group
            people: !window.group ? [] : [{
                id: window.call.me || "", name: qsTr("You"), own: true,
                video: window.call.camera, muted: window.call.muted, hand: window.call.hand, screen: window.call.screen
            }].concat(window.call.people.filter(person => person.joined))
        }

        // A direct call without a picture
        Column {
            anchors { horizontalCenter: parent.horizontalCenter; verticalCenter: parent.verticalCenter; verticalCenterOffset: window.tiny ? -24 : -36 }
            visible: !window.group && !window.sees
            spacing: window.tiny ? 6 : 12
            Avatar {
                anchors.horizontalCenter: parent.horizontalCenter
                size: window.tiny ? Math.max(48, Math.min(84, main.height * 0.32)) : 148
                person: window.call ? window.call.chat : ""
                group: window.group
            }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: window.call ? window.call.title : ""; size: window.tiny ? 17 : 26; color: "white" }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: window.call ? window.call.text : ""; size: window.tiny ? 13 : 15.5; color: Qt.rgba(1, 1, 1, 0.7) }
            Note { shown: !window.tiny && !!window.call && window.call.active && window.call.peerMuted; iconName: "mic-off"; text: window.call ? qsTr("%1 is muted").arg(window.call.title) : "" }
        }

        // One's own picture in the corner, a click makes it the big one
        Rectangle {
            id: own
            anchors { right: parent.right; bottom: parent.bottom; rightMargin: window.tiny ? 8 : 18; bottomMargin: window.tiny ? 8 : window.resting ? 18 : 104 }
            width: window.tiny ? 84 : Math.max(150, Math.min(240, main.width * 0.24))
            height: width * 9 / 16
            radius: 10
            color: "#1c2529"
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Swap pictures")
            Accessible.onPressAction: if (window.sees) remote.swapped = !remote.swapped
            visible: !!window.call && !window.group && window.call.camera && preview.active
            Behavior on anchors.bottomMargin { NumberAnimation { duration: Theme.time(160) } }
            RoundedCallVideo {
                id: preview
                anchors.fill: parent
                radius: parent.radius
                slot: remote.swapped ? "remote" : "local"
                mirrored: !remote.swapped && !!window.call && !window.call.screen
                fill: !!window.call && !window.call.screen
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { enabled: window.sees; onTapped: remote.swapped = !remote.swapped }
        }
        Connections { target: window; function onSeesChanged() { if (!window.sees && !window.call?.remoteVideo) remote.swapped = false } }

        // Title, with the picture of the others below it
        Rectangle {
            width: parent.width
            height: 72
            visible: window.sees && !window.tiny
            opacity: window.resting ? 0 : 1
            Behavior on opacity { NumberAnimation { duration: Theme.time(160) } }
            gradient: Gradient {
                GradientStop { position: 0; color: Qt.rgba(0, 0, 0, 0.55) }
                GradientStop { position: 1; color: "transparent" }
            }
        }
        Label {
            anchors { left: parent.left; leftMargin: 20; top: parent.top; topMargin: 19 }
            width: Math.min(implicitWidth, corner.x - 32)
            visible: !window.tiny && (window.group || window.sees)
            opacity: window.resting ? 0 : 1
            text: window.call ? window.call.title + "  ·  " + window.call.text : ""
            size: 15.5
            color: "white"
        }
        Row {
            id: corner
            anchors { right: parent.right; top: parent.top; margins: window.tiny ? 4 : 10 }
            opacity: window.resting ? 0 : 1
            Behavior on opacity { NumberAnimation { duration: Theme.time(160) } }
            IconButton {
                iconName: "picture-in-picture"
                iconSize: 21
                tint: window.onTop ? Theme.accentOnDark : "white"
                hint: window.onTop ? qsTr("Not always in front") : qsTr("Always in front")
                onClicked: Ui.set("call_on_top", !window.onTop)
            }
            IconButton { visible: !window.tiny; iconName: "fullscreen"; iconSize: 22; tint: "white"; hint: window.full ? qsTr("Leave full screen") : qsTr("Full screen"); onClicked: window.toggleFull() }
        }

        component Note: Rectangle {
            property bool shown: false
            property string text
            property string iconName
            anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
            visible: shown
            width: noteRow.width + 28
            height: 34
            radius: 17
            color: Qt.rgba(0, 0, 0, 0.55)
            Row {
                id: noteRow
                anchors.centerIn: parent
                spacing: 8
                Icon { anchors.verticalCenter: parent.verticalCenter; visible: iconName; iconName: parent.parent.iconName; size: 18; color: "white" }
                Label { anchors.verticalCenter: parent.verticalCenter; text: parent.parent.text; size: 14; color: "white" }
            }
        }
        Column {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: window.tiny ? 8 : 62 }
            spacing: 8
            z: 1

            // Somebody else calls
            Rectangle {
                id: second
                readonly property var other: window.latest && window.latest.second || null
                property var shown: null
                onOtherChanged: if (other) { shown = other; Desktop.play("message") }
                anchors.horizontalCenter: parent.horizontalCenter
                visible: other !== null
                width: Math.min(main.width - 24, 440)
                height: 72
                radius: 16
                color: "#242f35"
                Avatar { id: face; x: 14; anchors.verticalCenter: parent.verticalCenter; size: 44; person: second.shown ? second.shown.chat : ""; group: !!second.shown && second.shown.group }
                Column {
                    anchors { left: face.right; leftMargin: 12; right: answers.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    Label { width: parent.width; text: second.shown ? second.shown.title : ""; size: 15.5; color: "white" }
                    Label { width: parent.width; text: second.shown ? second.shown.text : ""; size: 13; color: Qt.rgba(1, 1, 1, 0.7) }
                }
                Row {
                    id: answers
                    anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                    spacing: 10
                    CallButton { small: true; ground: "#ea0038"; iconName: "call-end"; hint: qsTr("Decline"); onClicked: Core.send({ do: "second_call", on: false }) }
                    CallButton { small: true; ground: "#1daa61"; iconName: "call-filled"; hint: qsTr("End this call and accept"); onClicked: Core.send({ do: "second_call", on: true }) }
                }
            }
            Note { shown: !!window.call && window.call.live && window.call.screen; iconName: "screen"; text: qsTr("You are sharing your screen") }
            Note { shown: !!window.call && window.call.live && window.call.lost.length > 0; iconName: "error"; text: window.call && window.call.lost.length ? qsTr("%1 is no longer connected").arg(window.call.lost[0]) : "" }
            Note { shown: !window.tiny && !!window.call && !!window.call.waiting && !!window.call.waiting.people && window.call.waiting.people.length > 0 && !people.visible; iconName: "door"; text: qsTr("Somebody waits to be let in"); TapHandler { onTapped: window.peopleShown = true } }
            // The other side asks to turn on video
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !!window.call && window.call.videoRequested && !window.call.camera
                width: ask.width + 32
                height: 52
                radius: 26
                color: Qt.rgba(0, 0, 0, 0.55)
                Row {
                    id: ask
                    anchors.centerIn: parent
                    spacing: 12
                    Label { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Switch to video call?"); size: 14.5; color: "white" }
                    PushButton { height: 36; text: qsTr("Switch"); onClicked: Core.send({ do: "camera", on: true }) }
                }
            }
        }

        // Reactions rise at the left and are gone
        Repeater {
            model: window.call ? window.call.reactions.length : 0
            Rectangle {
                id: flying
                required property int index
                readonly property var reaction: window.call && window.call.reactions[index] || ({})
                x: 24
                readonly property real place: main.height - (window.tiny ? 146 : 190) - index * 48
                y: place
                width: flyingRow.width + 24
                height: 42
                radius: 21
                color: Qt.rgba(0, 0, 0, 0.55)
                Row {
                    id: flyingRow
                    anchors.centerIn: parent
                    spacing: 8
                    Label { anchors.verticalCenter: parent.verticalCenter; text: flying.reaction.emoji || ""; size: 22 }
                    Label { anchors.verticalCenter: parent.verticalCenter; text: flying.reaction.name || ""; size: 13.5; color: "white" }
                }
                NumberAnimation on y { from: flying.place + 60; to: flying.place; duration: Theme.time(350); easing.type: Easing.OutCubic }
            }
        }

        // What one can react with
        Rectangle {
            id: tray
            anchors { horizontalCenter: parent.horizontalCenter; bottom: controls.top; bottomMargin: 14 }
            visible: false
            width: trayRow.width + 20
            height: 52
            radius: 26
            color: "#242f35"
            Row {
                id: trayRow
                anchors.centerIn: parent
                spacing: 2
                Repeater {
                    model: ["👍", "❤️", "😂", "😮", "😢", "🙏", "👏", "🎉"]
                    Rectangle {
                        id: emoji
                        required property string modelData
                        width: 40
                        height: 40
                        radius: 20
                        color: emojiHover.hovered ? Qt.rgba(1, 1, 1, 0.14) : "transparent"
                        Emoji { anchors.centerIn: parent; text: emoji.modelData; grown: emojiHover.hovered }
                        HoverHandler { id: emojiHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: { Core.send({ do: "call_reaction", emoji: emoji.modelData }); tray.visible = false } }
                    }
                }
            }
        }

        Row {
            id: controls
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: window.tiny ? 10 : 24 }
            spacing: window.tiny ? 8 : window.narrow ? 10 : 14
            visible: !!window.call && window.call.live
            opacity: window.resting ? 0 : 1
            Behavior on opacity { NumberAnimation { duration: Theme.time(160) } }
            HoverHandler { id: controlsHover }

            CallButton {
                small: window.tiny
                iconName: window.call && window.call.camera && !window.call.screen ? "video-filled" : "video-off"
                strong: !!window.call && window.call.camera && !window.call.screen
                hint: strong ? qsTr("Turn camera off") : qsTr("Turn camera on")
                choices: !window.tiny && !!Core.state.devices && Core.state.devices.cameras.length > 1
                onClicked: Core.send({ do: "camera", on: !strong })
                onChosen: item => window.openMenu(window.choice("camera", Core.state.devices.cameras, window.call.cameraDevice), item)
            }
            CallButton {
                small: window.tiny
                iconName: window.call && window.call.muted ? "mic-off" : "mic-filled"
                strong: !!window.call && window.call.muted
                hint: strong ? qsTr("Unmute") : qsTr("Mute")
                level: window.listens ? window.level : 0
                choices: !window.tiny
                onClicked: Core.send({ do: "mute_call", on: !strong })
                onChosen: item => window.soundMenu(item)
            }
            CallButton {
                visible: !window.tiny
                iconName: window.call && window.call.speakerMuted ? "speaker-off" : "speaker"
                strong: !!window.call && window.call.speakerMuted
                hint: strong ? qsTr("Turn sound on") : qsTr("Turn sound off")
                onClicked: Core.send({ do: "mute_speaker", on: !strong })
            }
            CallButton {
                visible: !window.narrow && window.active_
                iconName: strong ? "screen-off" : "screen"
                strong: !!window.call && window.call.screen
                hint: strong ? qsTr("Stop sharing") : qsTr("Share screen")
                onClicked: window.share()
            }
            CallButton {
                visible: !window.narrow && window.active_ && window.group
                iconName: strong ? "hand-filled" : "hand"
                strong: !!window.call && window.call.hand
                hint: strong ? qsTr("Lower hand") : qsTr("Raise hand")
                onClicked: Core.send({ do: "raise_hand", on: !strong })
            }
            CallButton {
                visible: !window.narrow && window.active_
                iconName: "emoji"
                strong: tray.visible
                hint: qsTr("React")
                onClicked: tray.visible = !tray.visible
            }
            CallButton {
                visible: !window.narrow && window.active_
                iconName: "group"
                strong: people.visible
                hint: qsTr("People")
                onClicked: window.peopleShown = !window.peopleShown
            }
            CallButton { visible: window.narrow && !window.tiny && window.active_; iconName: "more"; hint: qsTr("More"); onClicked: window.moreMenu(this) }
            CallButton { small: window.tiny; ground: "#ea0038"; iconName: "call-end"; hint: qsTr("End call"); onClicked: Core.send({ do: "hang_up" }) }
        }
    }

    CallPeople {
        id: people
        // Above the call if there is no room beside it
        anchors { right: parent.right; top: parent.top; bottom: parent.bottom }
        visible: window.peopleShown && !!window.call && window.call.live
        width: Math.min(window.width, 340)
        call: window.call || ({ people: [], group: false })
        enabled: !menu.visible
        onClosed: window.peopleShown = false
    }
}
