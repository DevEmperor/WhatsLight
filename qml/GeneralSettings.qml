import QtQuick
import WhatsLight

// How the app starts, how large it is and how it reaches the internet
Column {
    readonly property var settings: Ui.settings || ({})

    SettingRow { title: qsTr("Start with the desktop"); toggles: true; on: Desktop.autostart; onClicked: { Desktop.autostart = !Desktop.autostart; Ui.set("autostart", Desktop.autostart) } }
    SettingRow { title: qsTr("Keep running in the tray"); text: qsTr("Closing the window leaves WhatsLight connected"); toggles: true; on: settings.tray; onClicked: Ui.set("tray", !on) }
    SettingRow { title: qsTr("Start without a window"); text: qsTr("Only the tray icon appears"); toggles: true; available: settings.tray; on: settings.start_hidden; onClicked: Ui.set("start_hidden", !on) }
    SettingRow {
        title: qsTr("Zoom")
        text: qsTr("Used from the next start")
        value: Math.round((settings.zoom || 1) * 100) + " %"
        onClicked: Ui.dialog("choose", {
            title: qsTr("Zoom"), chosen: String(settings.zoom),
            choices: [0.8, 0.9, 1, 1.1, 1.25, 1.5].map(zoom => ({ key: String(zoom), label: Math.round(zoom * 100) + " %" })),
            run: key => {
                Ui.set("zoom", Number(key))
                Ui.offer(qsTr("Zoom %1 % from the next start").arg(Math.round(Number(key) * 100)), qsTr("Restart"), () => Desktop.restart())
            }
        })
    }
    SettingRow { title: qsTr("Own title bar"); text: qsTr("In the colors of WhatsLight instead of the one of your desktop"); toggles: true; on: settings.own_frame; onClicked: Ui.set("own_frame", !on) }
    SettingRow {
        title: qsTr("Global shortcuts")
        text: qsTr("Show the window, mute, accept or end a call from any program")
        visible: GlobalKeys.available
        arrow: true
        onClicked: GlobalKeys.openSettings()
    }
    SettingRow {
        title: qsTr("Proxy")
        text: settings.proxy ? settings.proxy.replace(/:[^:@/]*@/, ":•••@") : qsTr("None")
        arrow: true
        onClicked: Ui.dialog("proxy")
    }
    SettingRow {
        title: qsTr("GIPHY key")
        text: settings.giphy_key ? qsTr("Set") : qsTr("Needed to search for GIFs")
        onClicked: Ui.dialog("input", { title: qsTr("GIPHY key"), text: settings.giphy_key, hint: qsTr("Key"), empty: true, run: text => Ui.set("giphy_key", text.trim()) })
    }
}
