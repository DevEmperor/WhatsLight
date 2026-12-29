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
            readonly property var icons: ({ last: "schedule", online: "eye", profile: "person", status: "info", groupadd: "group-add", readreceipts: "mail-read", calladd: "call" })
            iconName: icons[modelData.kind] || "lock"
            title: modelData.label
            text: modelData.saving ? qsTr("Saving") : modelData.value || ""
            arrow: true
            available: !!page.privacy.editable && !modelData.saving
            onClicked: page.choose(modelData)
        }
    }

    SettingTitle { text: qsTr("Messages") }
    SettingRow {
        iconName: "timer"
        title: qsTr("Default message timer")
        text: qsTr("New chats start with disappearing messages")
        value: Ui.more.timerText || qsTr("Off")
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(Ui.more.timer || 0),
            choices: [{ key: "86400", label: qsTr("24 hours") }, { key: "604800", label: qsTr("7 days") }, { key: "7776000", label: qsTr("90 days") }, { key: "0", label: qsTr("Off") }],
            run: key => Core.send({ do: "default_timer", seconds: Number(key) })
        })
    }
    SettingRow {
        iconName: "link"
        title: qsTr("Link previews")
        text: qsTr("Loading a preview shows your IP address to the website")
        toggles: true
        on: !Ui.more.noPreviews
        onClicked: Core.send({ do: "link_previews", on: !on })
    }
    SettingRow {
        readonly property var row: (page.privacy.rows || []).find(row => row.kind === "messages") || ({})
        visible: !!row.chosen
        iconName: "person-remove"
        title: row.label || ""
        text: qsTr("If unknown accounts send very many messages, WhatsApp holds them back")
        toggles: true
        available: !!page.privacy.editable && !row.saving
        on: row.chosen === "Contacts"
        onClicked: Core.send({ do: "privacy", kind: row.kind, choice: on ? "Everyone" : "Contacts" })
    }
    SettingRow { iconName: "shield"; title: qsTr("Security notifications"); text: qsTr("Tells you in the chat when the security code of a contact changes"); toggles: true; on: page.settings.security_notices; onClicked: Ui.set("security_notices", !on) }

    // Only counts here, the phone does what it always does
    SettingTitle { text: qsTr("What others notice from this computer") }
    SettingRow {
        iconName: "mail-read"
        title: qsTr("Send read receipts")
        // With them off in the account, WhatsApp does not say either who has read our messages
        readonly property bool blind: (page.privacy.rows || []).some(row => row.kind === "readreceipts" && row.chosen === "Nobody")
        text: page.settings.receipts === "opened" ? qsTr("When you open the chat")
              : page.settings.receipts === "answered" ? qsTr("With an answer, nobody sees that you have read their message until you write back")
              : blind ? qsTr("Never. Turn on Read receipts further up, or WhatsApp doesn't tell you when others have read your messages.")
              : qsTr("Never, but you still see when others have read your messages")
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: page.settings.receipts,
            choices: [{ key: "opened", label: qsTr("When I open the chat") }, { key: "answered", label: qsTr("With an answer") }, { key: "never", label: qsTr("Never") }],
            run: key => Ui.set("receipts", key)
        })
    }
    SettingRow { iconName: "mic"; title: qsTr("Show that I listened to voice messages"); toggles: true; on: page.settings.played_receipts; onClicked: Ui.set("played_receipts", !on) }
    SettingRow { iconName: "status"; title: qsTr("Show that I viewed a status"); toggles: true; on: page.settings.status_receipts; onClicked: Ui.set("status_receipts", !on) }
    SettingRow { iconName: "keyboard"; title: qsTr("Show when I am typing"); toggles: true; on: page.settings.typing; onClicked: Ui.set("typing", !on) }
    SettingRow {
        iconName: "eye"
        title: qsTr("Appear online")
        text: qsTr("Without it you do not see who else is online or typing, and your phone keeps notifying you")
        toggles: true
        on: page.settings.appear_online
        onClicked: Ui.set("appear_online", !on)
    }

    SettingTitle { text: qsTr("On this computer") }
    SettingRow {
        iconName: "lock"
        title: qsTr("App lock")
        text: qsTr("Asks for a code when WhatsLight starts")
        toggles: true
        on: page.settings.app_lock
        onClicked: Ui.dialog("code", { kind: "app_lock", remove: on })
    }
    SettingRow { visible: page.settings.app_lock; iconName: "key"; title: qsTr("Change the code"); arrow: true; onClicked: Ui.dialog("code", { kind: "app_lock" }) }
    SettingRow {
        visible: page.settings.app_lock
        iconName: "schedule"
        title: qsTr("Lock by itself")
        text: qsTr("After a while without use, and always together with the screen")
        value: page.times[page.settings.lock_after] || ""
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(page.settings.lock_after),
            choices: Object.keys(page.times).map(key => ({ key: key, label: page.times[key] })),
            run: key => Ui.set("lock_after", Number(key))
        })
    }
    SettingRow { iconName: "blur"; title: qsTr("Privacy screen"); text: qsTr("Blurs the chats while you use another window"); toggles: true; on: page.settings.privacy_screen; onClicked: Ui.set("privacy_screen", !on) }
    SettingRow {
        iconName: "eye-off"
        title: qsTr("Hide locked chats")
        text: qsTr("They leave the chat list. Type your secret code into the search to open them.")
        toggles: true
        available: page.settings.chat_lock
        on: page.settings.locked_hidden
        onClicked: Ui.set("locked_hidden", !on)
    }

    SettingTitle { text: qsTr("People") }
    SettingRow { iconName: "block"; title: qsTr("Blocked contacts"); value: (page.privacy.blocked || []).length || qsTr("None", "contacts"); arrow: true; onClicked: Ui.push("settings", { name: "blocked" }) }

    SettingTitle { text: qsTr("Reports from WhatsApp") }
    Repeater {
        model: [{ kind: "account", title: qsTr("Account information"), text: qsTr("Your account and its settings, without your messages") },
                { kind: "channels", title: qsTr("Channels activity"), text: qsTr("Updates and information from the channels you follow or run") }]
        SettingRow {
            id: report
            required property var modelData
            readonly property var known: (Ui.more.reports || {})[modelData.kind] || ({})
            iconName: modelData.kind === "account" ? "document" : "channels"
            arrow: true
            title: modelData.title
            text: known.state === "pending" ? qsTr("Request sent, ready by %1").arg(known.time || "")
                                            : known.state === "ready" ? qsTr("Ready to download until %1").arg(known.time || "") : modelData.text
            value: known.state === "ready" ? known.size || "" : ""
            onClicked: known.state === "ready" || known.state === "pending" ? Ui.menu(entries(), report, 60, height - 8)
                                                                            : Ui.dialog("requestReport", { kind: modelData.kind, title: modelData.title })
            Component.onCompleted: Core.send({ do: "account_report", kind: modelData.kind, action: "status" })

            function entries() {
                const away = { icon: "delete", text: known.state === "ready" ? qsTr("Delete report") : qsTr("Cancel request"), danger: true,
                               run: () => Core.send({ do: "account_report", kind: modelData.kind, action: "delete" }) }
                return known.state === "ready" ? [{ icon: "download", text: qsTr("Download report"), run: () => Core.send({ do: "save_report", kind: modelData.kind }) }, away] : [away]
            }
        }
    }
}
