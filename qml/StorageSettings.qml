import QtQuick
import QtQuick.Dialogs
import WhatsLight

// What is downloaded, where it goes and how much room it takes
Column {
    id: page

    readonly property var settings: Ui.settings || ({})
    readonly property var files: Core.state.files || ({ total: "", bytes: 0, chats: [], large: [] })
    readonly property real gigabyte: 1024 * 1024 * 1024
    property bool all: false

    Component.onCompleted: Core.send({ do: "load_storage" })

    SettingTitle { text: qsTr("Download automatically") }
    SettingRow { iconName: "image"; title: qsTr("Photos"); text: qsTr("Only in the chat you are reading"); toggles: true; on: page.settings.auto_photos; onClicked: Ui.set("auto_photos", !on) }
    SettingRow { iconName: "headphones"; title: qsTr("Audio"); text: qsTr("Voice messages are always included"); toggles: true; on: page.settings.auto_audio; onClicked: Ui.set("auto_audio", !on) }
    SettingRow { iconName: "video"; title: qsTr("Videos"); toggles: true; on: page.settings.auto_videos; onClicked: Ui.set("auto_videos", !on) }
    SettingRow { iconName: "document"; title: qsTr("Documents"); toggles: true; on: page.settings.auto_documents; onClicked: Ui.set("auto_documents", !on) }

    SettingTitle { text: qsTr("Saved files") }
    SettingRow { iconName: "folder"; title: qsTr("Folder for saved files"); text: page.settings.download_folder || qsTr("Downloads"); arrow: true; onClicked: folder.open() }
    Repeater {
        model: Object.keys(page.settings.folders || {})
        SettingRow {
            required property string modelData
            readonly property var chat: { const at = Core.chats.find(modelData); return at < 0 ? null : Core.chats.at(at) }
            iconName: "chats"
            title: chat ? qsTr("Only for %1").arg(chat.title) : modelData
            text: page.settings.folders[modelData]
            action: qsTr("Save like all others")
            actionIcon: "close"
            onClicked: Desktop.showFile(text)
            onActed: Core.send({ do: "set_for", key: "folders", chat: modelData, value: null })
        }
    }

    SettingTitle { text: qsTr("Space on this computer") }
    SettingRow { iconName: "storage"; title: qsTr("Downloaded files"); value: page.files.total; onClicked: Core.send({ do: "load_storage" }) }
    SettingRow { iconName: "document"; title: qsTr("Large files"); text: qsTr("Over 5 MB"); value: page.files.large.length || qsTr("None"); arrow: true; onClicked: Ui.push("settings", { name: "large" }) }
    SettingRow {
        iconName: "tune"
        arrow: true
        readonly property var names: [0, 1, 2, 5, 10, 20, 50].reduce((all, size) => { all[size * page.gigabyte] = size ? qsTr("%1 GB").arg(size) : qsTr("None"); return all }, {})
        title: qsTr("Upper limit")
        text: qsTr("The oldest files are deleted when it is reached")
        value: names[page.settings.storage_limit || 0] || Desktop.formatSize(page.settings.storage_limit)
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(page.settings.storage_limit || 0),
            choices: Object.keys(names).map(key => ({ key: key, label: names[key] })),
            run: key => Ui.set("storage_limit", Number(key))
        })
    }
    SettingRow { iconName: "delete"; danger: true; visible: page.files.bytes > 0; title: qsTr("Delete downloaded files"); onClicked: Ui.dialog("clearCache") }

    SettingTitle { visible: page.files.chats.length > 0; text: qsTr("Chats with the most files") }
    Repeater {
        model: page.all ? page.files.chats : page.files.chats.slice(0, 8)
        PersonRow {
            required property var modelData
            width: page.width
            person: modelData.id
            group: modelData.group
            title: modelData.title
            text: modelData.size + " • " + (modelData.files === 1 ? qsTr("1 file") : qsTr("%1 files").arg(modelData.files))
            onClicked: Ui.dialog("chatFiles", { chat: modelData.id, title: modelData.title })
        }
    }
    PushButton { x: 12; visible: !page.all && page.files.chats.length > 8; flat: true; text: qsTr("Show all %1 chats").arg(page.files.chats.length); onClicked: page.all = true }

    SettingTitle { text: qsTr("Backup") }
    SettingRow {
        iconName: "backup"
        arrow: true
        title: qsTr("Back up chats")
        text: Ui.more.backedUp ? qsTr("Last one: %1").arg(Ui.more.backedUp) : qsTr("In one file that only your password opens")
        value: Ui.more.backup === "saving" ? qsTr("Saving") : ""
        onClicked: if (!Ui.more.backup) Ui.dialog("backup", { run: password => { save.password = password; save.open() } })
    }
    SettingRow {
        iconName: "restore"
        arrow: true
        title: qsTr("Restore backup")
        text: qsTr("Adds the messages that are missing here")
        value: Ui.more.backup === "restoring" ? qsTr("Adding the messages") : ""
        onClicked: if (!Ui.more.backup) open.open()
    }

    FileDialog {
        id: save
        parentWindow: Ui.window
        property string password
        title: qsTr("Back up chats")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "whatslight"
        nameFilters: [qsTr("Backups of WhatsLight (%1)").arg("*.whatslight")]
        currentFile: currentFolder + "/" + qsTr("Chats %1").arg(Qt.formatDate(new Date(), "yyyy-MM-dd")) + ".whatslight"
        onAccepted: { Core.send({ do: "backup", path: Desktop.localPath(selectedFile), password: password }); password = "" }
        onRejected: password = ""
    }
    FileDialog {
        id: open
        parentWindow: Ui.window
        title: qsTr("Restore backup")
        nameFilters: [qsTr("Backups of WhatsLight (%1)").arg("*.whatslight"), qsTr("All files (%1)").arg("*")]
        onAccepted: Ui.dialog("backup", { path: Desktop.localFiles([selectedFile])[0] })
    }
    FolderDialog {
        id: folder
        parentWindow: Ui.window
        onAccepted: Ui.set("download_folder", Desktop.localPath(selectedFolder) || null)
    }
}
