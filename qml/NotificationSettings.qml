import QtQuick
import WhatsLight

// What the desktop tells about, and with which sound
Column {
    id: page

    readonly property var settings: Ui.settings || ({})
    readonly property bool wanted: !!settings.notifications

    component Tone: SettingRow {
        property string key
        iconName: "music"
        value: Tones.name(page.settings[key] || "message")
        arrow: true
        onClicked: Ui.dialog("tone", { title: title, chosen: page.settings[key], run: tone => Ui.set(key, tone) })
    }

    SettingRow { iconName: "notifications"; title: qsTr("Show notifications"); toggles: true; on: page.wanted; onClicked: Ui.set("notifications", !on) }
    SettingRow {
        iconName: "do-not-disturb"
        title: qsTr("Do not disturb")
        text: Ui.more.quietText || qsTr("No notifications and no sounds for a while")
        toggles: true
        on: !!Ui.more.quiet
        onClicked: {
            if (on)
                return Ui.quiet("")
            Ui.dialog("choose", {
                title: title, chosen: "",
                choices: [{ key: "hour", label: qsTr("For 1 hour") }, { key: "tomorrow", label: qsTr("Until tomorrow") }, { key: "always", label: qsTr("Until you turn it off") }],
                run: key => Ui.quiet(key)
            })
        }
    }

    SettingTitle { text: qsTr("Tell me about") }
    SettingRow { iconName: "group"; title: qsTr("Groups"); available: page.wanted; toggles: true; on: page.settings.notify_groups; onClicked: Ui.set("notify_groups", !on) }
    SettingRow { iconName: "timer"; title: qsTr("Quieter groups"); text: qsTr("After a notification a group stays quiet for 10 minutes, unless you are mentioned"); available: page.wanted && !!page.settings.notify_groups; toggles: true; on: page.settings.calm_groups; onClicked: Ui.set("calm_groups", !on) }
    SettingRow { iconName: "emoji"; title: qsTr("Reactions"); text: qsTr("To your own messages"); available: page.wanted; toggles: true; on: page.settings.notify_reactions; onClicked: Ui.set("notify_reactions", !on) }
    SettingRow { iconName: "call"; title: qsTr("Incoming calls"); text: qsTr("With buttons to accept and decline"); available: page.wanted; toggles: true; on: page.settings.notify_calls; onClicked: Ui.set("notify_calls", !on) }
    SettingRow { iconName: "eye"; title: qsTr("Show previews"); text: qsTr("Name and text of the message"); available: page.wanted; toggles: true; on: page.settings.previews; onClicked: Ui.set("previews", !on) }

    SettingRow {
        id: thumb
        readonly property string emoji: page.settings.quick_reaction || ""
        readonly property var usual: ["👍", "❤️", "😂", "😮", "😢", "🙏"]
        readonly property var all: !emoji || usual.includes(emoji) ? usual : usual.concat(emoji)
        iconName: "thumb"
        title: qsTr("Button to react")
        text: qsTr("Answers a message with an emoji, right from its notification")
        available: page.wanted
        value: emoji || qsTr("Off")
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: emoji,
            choices: [{ key: "", label: qsTr("Off") }].concat(all.map(one => ({ key: one, label: one })), [{ key: "more", label: qsTr("Another emoji…") }]),
            run: key => key === "more" ? Ui.pickEmoji(thumb, one => Ui.set("quick_reaction", one)) : Ui.set("quick_reaction", key)
        })
    }

    SettingTitle { text: qsTr("Sounds") }
    Tone { title: qsTr("Tone for messages"); key: "message_tone" }
    Tone { title: qsTr("Tone for groups"); key: "group_tone" }
    SettingRow { iconName: "send"; title: qsTr("Sent messages"); toggles: true; on: page.settings.outgoing_sound; onClicked: Ui.set("outgoing_sound", !on) }
    SettingRow { iconName: "speaker"; title: qsTr("Ringtone"); toggles: true; on: page.settings.ringtone; onClicked: Ui.set("ringtone", !on) }
}
