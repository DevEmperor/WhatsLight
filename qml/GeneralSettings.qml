import QtQuick
import WhatsLight

// How the app starts, how large it is and how it reaches the internet
Column {
    id: page

    readonly property var settings: Ui.settings || ({})

    SettingTitle { text: qsTr("Language") }
    SettingRow {
        readonly property string wanted: page.settings.language || "system"
        // Everybody has to find the way back, so each one is named in itself
        readonly property var names: Object.assign({ system: qsTr("System default") }, ...Desktop.languages.map(one => ({ [one.code]: one.name })))
        iconName: "translate"
        title: qsTr("Language of the app")
        text: qsTr("Used from the next start")
        value: names[wanted] || wanted
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: qsTr("Language of the app"), chosen: wanted,
            choices: Object.keys(names).map(key => ({ key: key, label: names[key] })),
            run: key => {
                Ui.set("language", key)
                Ui.offer(qsTr("The language changes with the next start"), qsTr("Restart"), () => Desktop.restart())
            }
        })
    }
    SettingRow {
        iconName: "spellcheck"
        title: qsTr("Spelling")
        text: !page.settings.spelling ? qsTr("Off") : Spelling.used.length ? Spelling.used.map(code => Spelling.nameOf(code)).join(", ") : qsTr("There is no dictionary for your language yet")
        arrow: true
        onClicked: Ui.dialog("spelling")
    }

    SettingTitle { text: qsTr("Start") }
    SettingRow { iconName: "laptop"; title: qsTr("Start with the desktop"); toggles: true; on: Desktop.autostart; onClicked: { Desktop.autostart = !Desktop.autostart; Ui.set("autostart", Desktop.autostart) } }
    SettingRow { iconName: "eye-off"; title: qsTr("Start without a window"); text: qsTr("Only the tray icon appears when the desktop starts"); toggles: true; available: page.settings.tray && Desktop.autostart; on: Desktop.startsHidden; onClicked: Desktop.startsHidden = !on }

    SettingRow { iconName: "search"; title: qsTr("Find chats in the start menu"); text: qsTr("In KDE Plasma, typing the name of a chat there opens it, except for locked chats"); toggles: true; on: !!page.settings.desktop_search; onClicked: Ui.set("desktop_search", !on) }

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
    SettingRow { iconName: "title-bar"; title: qsTr("Own title bar"); text: qsTr("In the colors of WhatsLight instead of the one of your desktop"); toggles: true; on: page.settings.own_frame; onClicked: Ui.set("own_frame", !on) }

    SettingTitle { text: qsTr("New versions") }
    SettingRow {
        iconName: "download"
        title: qsTr("Check once a day")
        text: Updater.able ? qsTr("Asks GitHub for the newest version and installs nothing without your click") : qsTr("Asks GitHub for the newest version")
        toggles: true
        on: page.settings.updates
        onClicked: Ui.set("updates", !on)
    }
    SettingRow {
        readonly property bool found: Updater.version !== ""
        function moment(time) {
            const then = new Date(time), today = new Date()
            return then.toDateString() === today.toDateString() ? qsTr("today at %1").arg(Qt.formatTime(then, "hh:mm")) : then.toLocaleDateString(Ui.locale, qsTr("d MMMM", "date format"))
        }
        iconName: "refresh"
        title: found ? qsTr("New version %1").arg(Updater.version) : qsTr("Version %1").arg(Desktop.version)
        text: Updater.state === "failed" ? Updater.problem : Updater.state === "looking" ? qsTr("Asking GitHub")
              : Updater.state === "loading" ? qsTr("Loading") : Updater.state === "ready" ? qsTr("Ready for the next start")
              : found ? qsTr("You have version %1").arg(Desktop.version) : Updater.looked ? qsTr("The newest one, checked %1").arg(moment(Updater.looked)) : qsTr("Not checked yet")
        progress: Updater.state === "loading" ? Updater.progress : -1
        action: Updater.state === "ready" ? qsTr("Restart") : !found ? qsTr("Check now") : Updater.able ? qsTr("Update") : qsTr("Download")
        actionReady: Updater.state !== "looking" && Updater.state !== "loading"
        onActed: Updater.state === "ready" ? Updater.restart() : !found ? Updater.look() : Updater.able ? Updater.update() : Updater.openPage()
        onClicked: Ui.dialog("news")
    }
    SettingRow { iconName: "star"; title: qsTr("What is new"); text: qsTr("In this version and the ones before"); arrow: true; onClicked: Ui.dialog("news") }
    SettingRow {
        visible: Installation.portable
        iconName: "laptop"
        title: qsTr("Installation")
        text: Installation.problem || (Installation.settled ? qsTr("WhatsLight is in %1 and in the menu of your programs").arg(Installation.folder)
              : Installation.outdated ? qsTr("Another version is installed, this one runs from %1").arg(Installation.file) : qsTr("Not installed yet, it runs from %1").arg(Installation.file))
        action: Installation.settled ? qsTr("Remove") : Installation.outdated ? qsTr("Replace") : qsTr("Install")
        onActed: Ui.dialog(Installation.settled ? "uninstall" : "install")
        onClicked: acted()
    }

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
        text: page.settings.proxy ? page.settings.proxy.replace(/:[^:@/]*@/, ":•••@") : qsTr("None", "proxy")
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
