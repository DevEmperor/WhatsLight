import QtQuick
import WhatsLight

Item {
    id: page

    readonly property bool looking: search.text.trim() !== ""
    readonly property bool speaks: !!Core.state.speech && Core.state.speech.available
    readonly property var parts: [
        { name: "general", icon: "laptop", title: qsTr("General"), text: qsTr("Start with the desktop, tray, zoom") },
        { name: "privacy", icon: "lock", title: qsTr("Privacy"), text: qsTr("Last seen, app lock, blocked contacts") },
        { name: "chats", icon: "chats", title: qsTr("Chats"), text: qsTr("Theme, wallpaper, enter key") },
        { name: "notifications", icon: "notifications", title: qsTr("Notifications"), text: qsTr("Messages, sounds, do not disturb") },
        { name: "calls", icon: "video", title: qsTr("Calls"), text: qsTr("Microphone, speaker, camera") },
        { name: "speech", icon: "transcribe", title: qsTr("Transcription"), text: qsTr("Voice messages as text, on this computer") },
        { name: "storage", icon: "folder", title: qsTr("Storage"), text: qsTr("Downloads and space on this computer") }
    ].filter(part => part.name !== "speech" || speaks)

    // The titles as the pages show them. The test "settings" compares them.
    readonly property var entries: ({
        general: [qsTr("Start with the desktop"), qsTr("Keep running in the tray"), qsTr("Start without a window"), qsTr("Zoom"), qsTr("Own title bar")].concat(GlobalKeys.available ? [qsTr("Global shortcuts")] : [], [qsTr("Proxy"), qsTr("GIPHY key")]),
        privacy: [qsTr("Default message timer"), qsTr("Link previews"), qsTr("Show when I am typing"), qsTr("Security notifications"), qsTr("App lock"), qsTr("Privacy screen"),
                  qsTr("Hide locked chats"), qsTr("Blocked contacts"), qsTr("Account information"), qsTr("Channels activity")].concat(((Core.state.privacy || {}).rows || []).map(row => row.label)),
        chats: [qsTr("Theme"), qsTr("Default chat theme"), qsTr("Enter is send"), qsTr("Replace text with emoji"), qsTr("Send photos in HD"), qsTr("Stickers"), qsTr("GIFs"), qsTr("Load them in the background"), qsTr("Keep chats archived")],
        notifications: [qsTr("Show notifications"), qsTr("Do not disturb"), qsTr("Groups"), qsTr("Quieter groups"), qsTr("Reactions"), qsTr("Incoming calls"), qsTr("Show previews"), qsTr("Tone for messages"), qsTr("Tone for groups"),
                        qsTr("Sent messages"), qsTr("Ringtone")],
        calls: [qsTr("Microphone"), qsTr("Speaker"), qsTr("Camera"), qsTr("Noise suppression"), qsTr("Pause other players"), qsTr("Always in front"), qsTr("Silence unknown callers")],
        speech: [],
        storage: [qsTr("Photos"), qsTr("Audio"), qsTr("Videos"), qsTr("Documents"), qsTr("Folder for saved files"), qsTr("Downloaded files"), qsTr("Upper limit"), qsTr("Large files"), qsTr("Back up chats"), qsTr("Restore backup")]
    })
    // Other words people look for
    readonly property var words: ({
        [qsTr("Zoom")]: qsTr("size font text scale"), [qsTr("Global shortcuts")]: qsTr("keys keyboard hotkey"), [qsTr("App lock")]: qsTr("password code pin"), [qsTr("Default message timer")]: qsTr("disappearing messages"),
        [qsTr("Default chat theme")]: qsTr("wallpaper background color colour doodles"), [qsTr("Theme")]: qsTr("dark light mode"), [qsTr("Do not disturb")]: qsTr("mute quiet silent"),
        [qsTr("Tone for messages")]: qsTr("sound"), [qsTr("Tone for groups")]: qsTr("sound"), [qsTr("Send photos in HD")]: qsTr("quality resolution pictures"),
        [qsTr("Start with the desktop")]: qsTr("autostart login"), [qsTr("Privacy screen")]: qsTr("blur hide"), [qsTr("Microphone")]: qsTr("audio device input"),
        [qsTr("Speaker")]: qsTr("audio device output"), [qsTr("Folder for saved files")]: qsTr("downloads"), [qsTr("Upper limit")]: qsTr("storage space cache delete"),
        [qsTr("Own title bar")]: qsTr("window frame decoration border"), [qsTr("Load them in the background")]: qsTr("older messages history"), [qsTr("Quieter groups")]: qsTr("mute calm"),
        [qsTr("Account information")]: qsTr("report request data gdpr"), [qsTr("Channels activity")]: qsTr("report request data gdpr"), [qsTr("Back up chats")]: qsTr("backup export save"), [qsTr("Restore backup")]: qsTr("backup import")
    })
    readonly property var found: {
        const looked = search.text.trim().toLowerCase().split(/\s+/).filter(word => word)
        if (!looked.length)
            return []
        const all = []
        for (const part of parts) {
            for (const title of [part.title].concat(entries[part.name])) {
                const text = (title + " " + (words[title] || "")).toLowerCase().split(/[\s-]+/)
                if (looked.every(word => text.some(known => known.startsWith(word))))
                    all.push({ part: part, title: title, row: title === part.title ? "" : title })
            }
        }
        return all
    }

    PageHeader { id: header; title: qsTr("Settings") }
    SearchField { id: search; anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 } placeholderText: qsTr("Search settings") }

    SmoothPage {
        anchors { top: search.bottom; topMargin: 10; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20
        Column {
            id: column
            width: parent.width
            Repeater {
                model: page.found
                SettingRow { required property var modelData; iconName: modelData.part.icon; title: modelData.title; text: modelData.row ? modelData.part.title : modelData.part.text; onClicked: Ui.push("settings", { name: modelData.part.name, row: modelData.row }) }
            }
            Label { x: 26; topPadding: 14; visible: page.looking && !page.found.length; text: qsTr("No settings found"); size: 14.5; dim: true }
            Column {
                width: parent.width
                visible: !page.looking
                PersonRow {
                    width: parent.width
                    height: 84
                    person: Core.state.me ? Core.state.me.id || "" : ""
                    title: Core.state.me ? Core.state.me.name || "" : ""
                    text: Core.state.me ? Core.state.me.about || "" : ""
                    onClicked: Ui.go("profile")
                }
                Repeater {
                    model: page.parts
                    SettingRow { required property var modelData; iconName: modelData.icon; title: modelData.title; text: modelData.text; onClicked: Ui.push("settings", { name: modelData.name }) }
                }
                SettingRow { iconName: "keyboard"; title: qsTr("Keyboard shortcuts"); onClicked: Ui.dialog("shortcuts") }
                SettingRow { iconName: "help"; title: qsTr("About WhatsLight"); text: qsTr("Version %1").arg(Desktop.version); onClicked: Ui.dialog("about") }
                SettingRow { iconName: "logout"; title: qsTr("Log out"); danger: true; onClicked: Ui.dialog("unlink") }
            }
        }
    }
}
