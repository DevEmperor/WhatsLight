import QtQuick
import WhatsLight

// How the app starts, how large it is and how it reaches the internet
Column {
    id: page

    readonly property var settings: Ui.settings || ({})

    SettingTitle { text: qsTr("Start") }
    SettingRow { iconName: "laptop"; title: qsTr("Start with the desktop"); toggles: true; on: Desktop.autostart; onClicked: { Desktop.autostart = !Desktop.autostart; Ui.set("autostart", Desktop.autostart) } }
    SettingRow { iconName: "eye-off"; title: qsTr("Start without a window"); text: qsTr("Only the tray icon appears when the desktop starts"); toggles: true; available: page.settings.tray && Desktop.autostart; on: Desktop.startsHidden; onClicked: Desktop.startsHidden = !on }

    SettingTitle { text: qsTr("Tray") }
    SettingRow {
        iconName: "save"
        title: qsTr("Keep running in the tray")
        text: qsTr("Closing the window leaves WhatsLight connected")
        toggles: true
        on: page.settings.tray
        onClicked: {
            // Without the icon nothing at all would show up
            if (on)
                Desktop.startsHidden = false
            Ui.set("tray", !on)
        }
    }
    SettingRow { iconName: "contrast"; title: qsTr("Tray icon in one color"); text: qsTr("Fits the other icons of your panel, light or dark"); toggles: true; available: page.settings.tray; on: page.settings.tray_plain; onClicked: Ui.set("tray_plain", !on) }
    SettingRow { iconName: "mail-unread"; title: qsTr("Dot only for new messages"); text: qsTr("Goes when you open WhatsLight, even if chats stay unread"); toggles: true; available: page.settings.tray; on: page.settings.tray_new; onClicked: Ui.set("tray_new", !on) }

    SettingTitle { text: qsTr("Window") }
    SettingRow {
        iconName: "zoom-in"
        title: qsTr("Zoom")
        text: qsTr("Used from the next start")
        value: Math.round((page.settings.zoom || 1) * 100) + " %"
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: qsTr("Zoom"), chosen: String(page.settings.zoom),
            choices: [0.8, 0.9, 1, 1.1, 1.25, 1.5].map(zoom => ({ key: String(zoom), label: Math.round(zoom * 100) + " %" })),
            run: key => {
                Ui.set("zoom", Number(key))
                Ui.offer(qsTr("Zoom %1 % from the next start").arg(Math.round(Number(key) * 100)), qsTr("Restart"), () => Desktop.restart())
            }
        })
    }
    SettingRow {
        iconName: "tune"
        title: qsTr("Scroll speed")
        text: qsTr("For the mouse wheel and the touchpad")
        value: Math.round((page.settings.scroll_speed || 1) * 100) + " %"
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: qsTr("Scroll speed"), chosen: String(page.settings.scroll_speed),
            choices: [0.5, 0.75, 1, 1.25, 1.5, 2, 3].map(speed => ({ key: String(speed), label: Math.round(speed * 100) + " %" })),
            run: key => Ui.set("scroll_speed", Number(key))
        })
    }
    SettingRow { iconName: "window-maximize"; title: qsTr("Own title bar"); text: qsTr("In the colors of WhatsLight instead of the one of your desktop"); toggles: true; on: page.settings.own_frame; onClicked: Ui.set("own_frame", !on) }

    SettingTitle { text: qsTr("Connections") }
    SettingRow {
        iconName: "command"
        title: qsTr("Global shortcuts")
        text: qsTr("One key to start, show and hide WhatsLight, others for calls")
        visible: GlobalKeys.available
        arrow: true
        onClicked: GlobalKeys.openSettings()
    }
    SettingRow {
        iconName: "globe"
        title: qsTr("Proxy")
        text: page.settings.proxy ? page.settings.proxy.replace(/:[^:@/]*@/, ":•••@") : qsTr("None")
        arrow: true
        onClicked: Ui.dialog("proxy")
    }
    SettingRow {
        iconName: "gif"
        title: qsTr("KLIPY key")
        text: page.settings.klipy_key ? qsTr("Set") : (Core.state.gifs || {}).included ? qsTr("Included, your own key replaces it") : qsTr("Needed to search for GIFs")
        arrow: true
        onClicked: Ui.askGifKey()
    }
}
