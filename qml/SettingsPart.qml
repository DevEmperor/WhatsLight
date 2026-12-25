import QtQuick
import QtQuick.Dialogs
import WhatsLight

// The pages behind the entries of the settings
Item {
    id: page

    property string name
    readonly property var settings: Ui.settings || ({})
    readonly property var privacy: Core.state.privacy || ({ rows: [], blocked: [] })
    readonly property var titles: ({
        general: qsTr("General"), privacy: qsTr("Privacy"), chats: qsTr("Chats"), notifications: qsTr("Notifications"),
        calls: qsTr("Calls"), storage: qsTr("Storage"), speech: qsTr("Transcription"), blocked: qsTr("Blocked contacts")
    })

    onNameChanged: {
        if (name === "privacy" || name === "blocked")
            Core.send({ do: "load_privacy" })
        if (name === "calls")
            Core.send({ do: "devices" })
        if (name === "storage")
            Core.send({ do: "storage" })
    }

    component Section: Label {
        x: 26
        topPadding: 18
        bottomPadding: 6
        size: 14
        strong: true
        color: Theme.link
    }

    PageHeader { id: header; title: page.titles[page.name] || ""; back: true; onBackClicked: Ui.pop() }

    Flickable {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: loader.height + 24
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Loader {
            id: loader
            width: parent.width
            sourceComponent: {
                switch (page.name) {
                case "general": return general
                case "privacy": return privacyPage
                case "blocked": return blocked
                case "chats": return chats
                case "notifications": return notifications
                case "calls": return calls
                case "storage": return storage
                case "speech": return speech
                }
                return null
            }
        }
    }

    Component {
        id: general
        Column {
            width: page.width
            SettingRow { title: qsTr("Start with the desktop"); toggles: true; on: Desktop.autostart; onClicked: { Desktop.autostart = !Desktop.autostart; Ui.set("autostart", Desktop.autostart) } }
            SettingRow { title: qsTr("Keep running in the tray"); text: qsTr("Closing the window leaves WhatsLight connected"); toggles: true; on: page.settings.tray; onClicked: Ui.set("tray", !on) }
            SettingRow { title: qsTr("Start without a window"); text: qsTr("Only the tray icon appears"); toggles: true; available: page.settings.tray; on: page.settings.start_hidden; onClicked: Ui.set("start_hidden", !on) }
            SettingRow {
                title: qsTr("Zoom")
                text: qsTr("Used from the next start")
                value: Math.round((page.settings.zoom || 1) * 100) + " %"
                onClicked: Ui.dialog("choose", {
                    title: qsTr("Zoom"), chosen: String(page.settings.zoom),
                    choices: [0.8, 0.9, 1, 1.1, 1.25, 1.5].map(zoom => ({ key: String(zoom), label: Math.round(zoom * 100) + " %" })),
                    run: key => Ui.set("zoom", Number(key))
                })
            }
            SettingRow {
                title: qsTr("Proxy")
                text: page.settings.proxy || qsTr("None")
                onClicked: Ui.dialog("input", { title: qsTr("Proxy"), text: page.settings.proxy, hint: "socks5://127.0.0.1:9050", empty: true, run: text => Ui.set("proxy", text.trim()) })
            }
            SettingRow {
                title: qsTr("GIPHY key")
                text: page.settings.giphy_key ? qsTr("Set") : qsTr("Needed to search for GIFs")
                onClicked: Ui.dialog("input", { title: qsTr("GIPHY key"), text: page.settings.giphy_key, hint: qsTr("Key"), empty: true, run: text => Ui.set("giphy_key", text.trim()) })
            }
        }
    }
    Component {
        id: privacyPage
        Column {
            width: page.width
            Label { x: 26; width: parent.width - 52; topPadding: 20; visible: !page.privacy.loaded; text: qsTr("Loading"); size: 14.5; dim: true }
            Section { text: qsTr("Who can see my personal info"); visible: !!page.privacy.loaded }
            Repeater {
                model: page.privacy.rows || []
                SettingRow {
                    id: privacyRow
                    required property var modelData
                    title: modelData.label
                    text: modelData.saving ? qsTr("Saving") : modelData.value
                    arrow: true
                    available: !!page.privacy.editable && !modelData.saving
                    onClicked: Ui.dialog("choose", {
                        title: modelData.label, chosen: modelData.chosen, choices: modelData.choices,
                        run: key => Core.send({ do: "privacy", kind: privacyRow.modelData.kind, choice: key })
                    })
                }
            }
            Section { text: qsTr("On this computer") }
            SettingRow { title: qsTr("Show when I am typing"); toggles: true; on: page.settings.typing; onClicked: Ui.set("typing", !on) }
            SettingRow { title: qsTr("Blocked contacts"); value: (page.privacy.blocked || []).length || qsTr("None"); onClicked: Ui.push("settings", { name: "blocked" }) }
        }
    }
    Component {
        id: blocked
        Column {
            width: page.width
            Repeater {
                model: page.privacy.blocked || []
                PersonRow {
                    required property var modelData
                    width: page.width
                    person: modelData.id
                    title: modelData.name
                    note: qsTr("Unblock")
                    onClicked: Core.send({ do: "block", chat: modelData.id, on: false })
                }
            }
            Label { x: 26; topPadding: 20; visible: !(page.privacy.blocked || []).length; text: qsTr("No blocked contacts"); size: 14.5; dim: true }
        }
    }
    Component {
        id: chats
        Column {
            width: page.width
            Section { text: qsTr("Display") }
            SettingRow {
                readonly property var names: ({ system: qsTr("System default"), light: qsTr("Light"), dark: qsTr("Dark") })
                title: qsTr("Theme")
                value: names[page.settings.theme] || ""
                onClicked: Ui.dialog("choose", {
                    title: qsTr("Theme"), chosen: page.settings.theme,
                    choices: Object.keys(names).map(key => ({ key: key, label: names[key] })),
                    run: key => Ui.set("theme", key)
                })
            }
            SettingRow { title: qsTr("Wallpaper"); arrow: true; onClicked: Ui.dialog("wallpaper") }
            Section { text: qsTr("Writing") }
            SettingRow { title: qsTr("Enter is send"); text: qsTr("Shift and enter starts a new line"); toggles: true; on: page.settings.enter_sends; onClicked: Ui.set("enter_sends", !on) }
            Section { text: qsTr("Archive") }
            SettingRow { title: qsTr("Keep chats archived"); text: qsTr("Archived chats stay archived when a new message arrives"); toggles: true; on: page.settings.keep_archived; onClicked: Ui.set("keep_archived", !on) }
        }
    }
    Component {
        id: notifications
        Column {
            width: page.width
            SettingRow { title: qsTr("Show notifications"); toggles: true; on: page.settings.notifications; onClicked: Ui.set("notifications", !on) }
            SettingRow { title: qsTr("Show previews"); text: qsTr("Name and text of the message"); toggles: true; available: page.settings.notifications; on: page.settings.previews; onClicked: Ui.set("previews", !on) }
            Section { text: qsTr("Sounds") }
            SettingRow { title: qsTr("Messages"); toggles: true; on: page.settings.message_sound; onClicked: Ui.set("message_sound", !on) }
            SettingRow { title: qsTr("Groups"); toggles: true; on: page.settings.group_sound; onClicked: Ui.set("group_sound", !on) }
            SettingRow { title: qsTr("Sent messages"); toggles: true; on: page.settings.outgoing_sound; onClicked: Ui.set("outgoing_sound", !on) }
            SettingRow { title: qsTr("Calls"); toggles: true; on: page.settings.ringtone; onClicked: Ui.set("ringtone", !on) }
        }
    }
    Component {
        id: calls
        Column {
            id: callColumn
            readonly property var devices: Core.state.devices || ({ microphones: [], speakers: [], cameras: [] })
            readonly property var chosen: page.settings.devices || ({})
            width: page.width
            component Device: SettingRow {
                id: device
                property string kind
                property var list: []
                readonly property string current: callColumn.chosen[kind] || ""
                text: current ? callColumn.chosen[kind + "_name"] || current : qsTr("System default")
                arrow: true
                onClicked: Ui.dialog("choose", {
                    title: title, chosen: current,
                    choices: [{ key: "", label: qsTr("System default") }].concat(list.map(entry => ({ key: entry.id, label: entry.name }))),
                    run: key => {
                        const entry = device.list.find(entry => entry.id === key)
                        Core.send({ do: "call_device", kind: device.kind, id: entry ? entry.id : undefined, name: entry ? entry.name : undefined })
                    }
                })
            }
            Device { iconName: "mic"; title: qsTr("Microphone"); kind: "microphone"; list: callColumn.devices.microphones }
            Device { iconName: "speaker"; title: qsTr("Speaker"); kind: "speaker"; list: callColumn.devices.speakers }
            Device { iconName: "camera"; title: qsTr("Camera"); kind: "camera"; list: callColumn.devices.cameras }
        }
    }
    Component {
        id: storage
        Column {
            width: page.width
            Section { text: qsTr("Download automatically") }
            SettingRow { title: qsTr("Photos"); text: qsTr("Only in the chat you are reading"); toggles: true; on: page.settings.auto_photos; onClicked: Ui.set("auto_photos", !on) }
            SettingRow { title: qsTr("Audio"); text: qsTr("Voice messages are always included"); toggles: true; on: page.settings.auto_audio; onClicked: Ui.set("auto_audio", !on) }
            SettingRow { title: qsTr("Videos"); toggles: true; on: page.settings.auto_videos; onClicked: Ui.set("auto_videos", !on) }
            SettingRow { title: qsTr("Documents"); toggles: true; on: page.settings.auto_documents; onClicked: Ui.set("auto_documents", !on) }
            Section { text: qsTr("Saved files") }
            SettingRow { title: qsTr("Folder for saved files"); text: page.settings.download_folder || qsTr("Downloads"); arrow: true; onClicked: folder.open() }
            Section { text: qsTr("Space on this computer") }
            Repeater {
                model: Core.state.storage || []
                SettingRow { required property var modelData; title: modelData.label; text: qsTr("%1 files").arg(modelData.files); value: modelData.size }
            }
            Item { width: 1; height: 10 }
            PushButton { x: 26; outlined: true; text: qsTr("Delete downloaded files"); onClicked: Ui.dialog("clearCache") }
        }
    }
    Component {
        id: speech
        Column {
            id: part
            readonly property var state_: Core.state.speech
            width: page.width
            Label {
                x: 26
                width: parent.width - 52
                topPadding: 14
                text: qsTr("Move the pointer over a voice message and click the button beside it. The text is made on this computer and never sent anywhere.")
                size: 14
                dim: true
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
            Section { text: qsTr("Speech model") }
            Repeater {
                model: part.state_.models
                Item {
                    id: option
                    required property var modelData
                    readonly property bool loading: modelData.percent !== null
                    width: parent.width
                    height: words.height + 48
                    SettingRow {
                        id: words
                        title: option.modelData.name
                        text: option.modelData.text + "\n" + option.modelData.size + (option.modelData.installed ? ", " + qsTr("downloaded") : "")
                        value: part.state_.model === option.modelData.id ? qsTr("Chosen") : ""
                        onClicked: Ui.set("speech_model", option.modelData.id)
                    }
                    PushButton {
                        x: 26
                        y: words.height + 2
                        height: 36
                        outlined: true
                        text: option.loading ? qsTr("Stop, %1 %").arg(option.modelData.percent) : option.modelData.installed ? qsTr("Delete") : qsTr("Download")
                        onClicked: option.loading ? Core.send({ do: "cancel_model" })
                                 : Core.send({ do: option.modelData.installed ? "delete_model" : "load_model", model: option.modelData.id })
                    }
                }
            }
            SettingRow {
                visible: part.state_.languages.length > 0
                title: qsTr("Language of the voice messages")
                text: qsTr("The chosen model cannot detect it by itself")
                value: part.state_.languageName
                onClicked: Ui.dialog("choose", { title: title, chosen: part.state_.language, choices: part.state_.languages, run: key => Ui.set("speech_language", key) })
            }
            Item { width: 1; height: 10 }
            PushButton { x: 26; outlined: true; enabled: part.state_.kept > 0; text: qsTr("Delete all transcripts"); onClicked: Core.send({ do: "forget_transcripts" }) }
        }
    }
    FolderDialog {
        id: folder
        onAccepted: Ui.set("download_folder", Desktop.localFiles([selectedFolder])[0] || null)
    }
}
