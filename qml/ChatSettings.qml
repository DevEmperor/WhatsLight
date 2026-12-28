import QtQuick
import WhatsLight

// How chats look, what the field to write in does and what moves
Column {
    id: page

    readonly property var settings: Ui.settings || ({})

    SettingTitle { text: qsTr("Display") }
    SettingRow {
        readonly property var names: ({ system: qsTr("System default"), light: qsTr("Light"), dark: qsTr("Dark") })
        iconName: "contrast"
        title: qsTr("Theme")
        value: names[page.settings.theme] || ""
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: qsTr("Theme"), chosen: page.settings.theme,
            choices: Object.keys(names).map(key => ({ key: key, label: names[key] })),
            run: key => Ui.set("theme", key)
        })
    }
    SettingRow {
        iconName: "palette"
        title: qsTr("Accent color")
        text: qsTr("Buttons, badges, links and your messages")
        swatch: String(Theme.accent)
        arrow: true
        onClicked: Ui.dialog("accent")
    }
    SettingRow { iconName: "list"; title: qsTr("Compact chat list"); text: qsTr("Lower rows, so you see more chats at once"); toggles: true; on: !!page.settings.compact_list; onClicked: Ui.set("compact_list", !on) }
    SettingRow { iconName: "wallpaper"; title: qsTr("Default chat theme"); text: qsTr("Color of your messages and what is behind them"); arrow: true; onClicked: Ui.dialog("chatTheme") }

    SettingTitle { text: qsTr("Writing") }
    SettingRow { iconName: "send"; title: qsTr("Enter is send"); text: qsTr("Shift and enter starts a new line"); toggles: true; on: page.settings.enter_sends; onClicked: Ui.set("enter_sends", !on) }
    SettingRow { iconName: "emoji"; title: qsTr("Replace text with emoji"); text: qsTr("For example :-) with 🙂"); toggles: true; on: page.settings.emoticons; onClicked: Ui.set("emoticons", !on) }
    SettingRow {
        iconName: "undo"
        title: qsTr("Undo sending")
        text: qsTr("Messages wait this long before they go out, so you can still take them back")
        value: amount === 0 ? qsTr("Off") : amount === 1 ? qsTr("1 second") : qsTr("%1 seconds").arg(amount)
        most: 30
        number: page.settings.undo_send || 0
        onPicked: number => Ui.set("undo_send", number)
    }
    SettingRow { iconName: "link"; title: qsTr("Remove tracking from links"); text: qsTr("Takes out what only says who shared or clicked a link, when you paste or open one"); toggles: true; on: !!page.settings.clean_links; onClicked: Ui.set("clean_links", !on) }
    SettingRow { iconName: "hd"; title: qsTr("Send photos in HD"); text: qsTr("Sharper pictures that take longer to send"); toggles: true; on: page.settings.hd; onClicked: Ui.set("hd", !on) }

    SettingTitle { text: qsTr("Animations") }
    SettingRow { iconName: "motion"; title: qsTr("Window"); text: qsTr("Chats, menus and dialogs slide and fade in"); toggles: true; on: page.settings.motion !== false; onClicked: Ui.set("motion", !on) }
    SettingRow { iconName: "sticker"; title: qsTr("Stickers"); text: qsTr("Otherwise they only move under the pointer"); toggles: true; on: page.settings.animations; onClicked: Ui.set("animations", !on) }
    SettingRow { iconName: "gif"; title: qsTr("GIFs"); text: qsTr("They play as soon as you see them"); toggles: true; on: page.settings.auto_gifs; onClicked: Ui.set("auto_gifs", !on) }

    SettingTitle { text: qsTr("Chat history") }
    SettingRow { iconName: "history"; title: qsTr("Load older messages"); text: qsTr("Asks your phone for a few of them every 5 minutes, so the search finds more"); toggles: true; on: page.settings.fill_archive; onClicked: Ui.set("fill_archive", !on) }
    SettingRow { iconName: "deleted"; title: qsTr("Keep deleted messages"); text: qsTr("What others delete for everyone can still be shown here, if it had arrived before"); toggles: true; on: page.settings.keep_deleted !== false; onClicked: Ui.set("keep_deleted", !on) }
    SettingRow { iconName: "person"; title: qsTr("Keep earlier profile photos"); text: qsTr("When somebody changes their photo, the one before stays in their contact info"); toggles: true; on: page.settings.keep_portraits !== false; onClicked: Ui.set("keep_portraits", !on) }
    SettingRow { iconName: "archive"; title: qsTr("Keep chats archived"); text: qsTr("Archived chats stay archived when a new message arrives"); toggles: true; on: page.settings.keep_archived; onClicked: Ui.set("keep_archived", !on) }
}
