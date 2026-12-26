import QtQuick
import WhatsLight

// Who sees what, and what keeps others away from this computer
Column {
    id: page

    readonly property var settings: Ui.settings || ({})
    readonly property var privacy: Core.state.privacy || ({ rows: [], blocked: [] })
    readonly property var times: ({ 0: qsTr("Only when you lock it"), 1: qsTr("After 1 minute"), 15: qsTr("After 15 minutes"), 60: qsTr("After 1 hour"), 480: qsTr("After 8 hours") })

    // Someone who left out before stays left out until the list is saved again
    function choose(row) {
        const except = { key: "Except", label: qsTr("My contacts except…") }
        const choices = row.choices.slice()
        if (row.exceptions && !choices.some(choice => choice.key === except.key))
            choices.splice(Math.min(2, choices.length), 0, except)
        Ui.dialog("choose", {
            title: row.label, chosen: row.chosen, choices: choices,
            run: key => key === except.key ? Ui.dialog("except", { kind: row.kind, title: row.label }) : Core.send({ do: "privacy", kind: row.kind, choice: key })
        })
    }

    Label { x: 26; width: parent.width - 52; topPadding: 20; visible: !page.privacy.loaded; text: qsTr("Loading"); size: 14.5; dim: true }
    SettingTitle { text: qsTr("Who can see my personal info"); visible: !!page.privacy.loaded }
    Repeater {
        model: (page.privacy.rows || []).filter(row => row.kind !== "messages")
        SettingRow {
            required property var modelData
            title: modelData.label
            text: modelData.saving ? qsTr("Saving") : modelData.value || ""
            arrow: true
            available: !!page.privacy.editable && !modelData.saving
            onClicked: page.choose(modelData)
        }
    }

    SettingTitle { text: qsTr("Messages") }
    SettingRow {
        title: qsTr("Default message timer")
        text: qsTr("New chats start with disappearing messages")
        value: Ui.more.timerText || qsTr("Off")
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(Ui.more.timer || 0),
            choices: [{ key: "86400", label: qsTr("24 hours") }, { key: "604800", label: qsTr("7 days") }, { key: "7776000", label: qsTr("90 days") }, { key: "0", label: qsTr("Off") }],
            run: key => Core.send({ do: "default_timer", seconds: Number(key) })
        })
    }
    SettingRow {
        title: qsTr("Link previews")
        text: qsTr("Loading a preview shows your IP address to the website")
        toggles: true
        on: !Ui.more.noPreviews
        onClicked: Core.send({ do: "link_previews", on: !on })
    }
    SettingRow {
        readonly property var row: (page.privacy.rows || []).find(row => row.kind === "messages") || ({})
        visible: !!row.chosen
        title: row.label || ""
        text: qsTr("If unknown accounts send very many messages, WhatsApp holds them back")
        toggles: true
        available: !!page.privacy.editable && !row.saving
        on: row.chosen === "Contacts"
        onClicked: Core.send({ do: "privacy", kind: row.kind, choice: on ? "Everyone" : "Contacts" })
    }
    SettingRow { title: qsTr("Show when I am typing"); toggles: true; on: page.settings.typing; onClicked: Ui.set("typing", !on) }
    SettingRow { title: qsTr("Security notifications"); text: qsTr("Tells you in the chat when the security code of a contact changes"); toggles: true; on: page.settings.security_notices; onClicked: Ui.set("security_notices", !on) }

    SettingTitle { text: qsTr("On this computer") }
    SettingRow {
        title: qsTr("App lock")
        text: qsTr("Asks for a code when WhatsLight starts")
        toggles: true
        on: page.settings.app_lock
        onClicked: Ui.dialog("code", { kind: "app_lock", remove: on })
    }
    SettingRow { visible: page.settings.app_lock; title: qsTr("Change the code"); arrow: true; onClicked: Ui.dialog("code", { kind: "app_lock" }) }
    SettingRow {
        visible: page.settings.app_lock
        title: qsTr("Lock by itself")
        text: qsTr("After a while without use, and always together with the screen")
        value: page.times[page.settings.lock_after] || ""
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(page.settings.lock_after),
            choices: Object.keys(page.times).map(key => ({ key: key, label: page.times[key] })),
            run: key => Ui.set("lock_after", Number(key))
        })
    }
    SettingRow { title: qsTr("Privacy screen"); text: qsTr("Blurs the chats while you use another window"); toggles: true; on: page.settings.privacy_screen; onClicked: Ui.set("privacy_screen", !on) }
    SettingRow {
        title: qsTr("Hide locked chats")
        text: qsTr("They leave the chat list. Type your secret code into the search to open them.")
        toggles: true
        available: page.settings.chat_lock
        on: page.settings.locked_hidden
        onClicked: Ui.set("locked_hidden", !on)
    }

    SettingTitle { text: qsTr("People") }
    SettingRow { title: qsTr("Blocked contacts"); value: (page.privacy.blocked || []).length || qsTr("None"); onClicked: Ui.push("settings", { name: "blocked" }) }
}
