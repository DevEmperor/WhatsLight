import QtQuick
import WhatsLight

Item {
    PageHeader { id: header; title: qsTr("Settings") }

    Flickable {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: column
            width: parent.width
            PersonRow {
                width: parent.width
                height: 84
                person: Core.state.me ? Core.state.me.id || "" : ""
                title: Core.state.me ? Core.state.me.name || "" : ""
                text: Core.state.me ? Core.state.me.about || "" : ""
                onClicked: Ui.go("profile")
            }
            SettingRow { iconName: "laptop"; title: qsTr("General"); text: qsTr("Start with the desktop, tray, zoom"); onClicked: Ui.push("settings", { name: "general" }) }
            SettingRow { iconName: "lock"; title: qsTr("Privacy"); text: qsTr("Last seen, read receipts, blocked contacts"); onClicked: Ui.push("settings", { name: "privacy" }) }
            SettingRow { iconName: "chats"; title: qsTr("Chats"); text: qsTr("Theme, wallpaper, enter key"); onClicked: Ui.push("settings", { name: "chats" }) }
            SettingRow { iconName: "notifications"; title: qsTr("Notifications"); text: qsTr("Messages, sounds, calls"); onClicked: Ui.push("settings", { name: "notifications" }) }
            SettingRow { iconName: "video"; title: qsTr("Calls"); text: qsTr("Microphone, speaker, camera"); onClicked: Ui.push("settings", { name: "calls" }) }
            SettingRow { iconName: "transcribe"; visible: !!Core.state.speech && Core.state.speech.available; title: qsTr("Transcription"); text: qsTr("Voice messages as text, on this computer"); onClicked: Ui.push("settings", { name: "speech" }) }
            SettingRow { iconName: "folder"; title: qsTr("Storage"); text: qsTr("Downloads and space on this computer"); onClicked: Ui.push("settings", { name: "storage" }) }
            SettingRow { iconName: "keyboard"; title: qsTr("Keyboard shortcuts"); onClicked: Ui.dialog("shortcuts") }
            SettingRow { iconName: "help"; title: qsTr("About WhatsLight"); text: qsTr("Version %1").arg(Desktop.version); onClicked: Ui.dialog("about") }
            SettingRow { iconName: "logout"; title: qsTr("Log out"); danger: true; onClicked: Ui.dialog("unlink") }
        }
    }
}
