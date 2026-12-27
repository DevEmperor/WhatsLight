import QtQuick
import QtQuick.Dialogs
import WhatsLight

// Colour of our own messages and what lies behind them, for all chats or for one
Dialog {
    id: dialog

    // {chat, title}, or nothing for all chats
    property var given: ({})
    readonly property string chat: given.chat || ""
    readonly property var look: Ui.lookOf(chat)

    function choose(theme, wallpaper) {
        if (chat) {
            Core.send({ do: "set_for", key: "looks", chat: chat, value: { theme: theme, wallpaper: wallpaper } })
        } else {
            Ui.set("chat_theme", theme)
            Ui.set("wallpaper", wallpaper)
        }
    }
    function reset() {
        if (chat)
            Core.send({ do: "set_for", key: "looks", chat: chat })
        else
            choose("default", "default")
    }

    title: chat ? qsTr("Theme of %1").arg(given.title) : qsTr("Default chat theme")
    text: qsTr("Only you see your chat themes")
    cancel: qsTr("Close")
    wide: 580

    component Heading: Label { topPadding: 10; bottomPadding: 4; size: 14; strong: true; dim: true }
    component Ring: Rectangle {
        anchors { fill: parent; margins: -3 }
        radius: parent.radius + 3
        color: "transparent"
        border { width: 2; color: Theme.accent }
    }

    LookPreview { width: parent.width; height: 132; theme: dialog.look.theme; wallpaper: dialog.look.wallpaper; doodles: Ui.settings.doodles }

    Heading { text: qsTr("Themes") }
    Flow {
        x: 3
        width: parent.width - x
        spacing: 11
        Repeater {
            model: Looks.themes
            LookPreview {
                id: tile
                required property var modelData
                readonly property bool chosen: dialog.look.theme === modelData.key
                width: 66
                height: 62
                small: true
                theme: modelData.key
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData.name
                Accessible.checked: chosen
                Keys.onSpacePressed: dialog.choose(modelData.key, "default")
                Ring { visible: tile.chosen || tile.activeFocus }
                Hint { text: tile.modelData.name; shown: over.hovered; x: (parent.width - width) / 2; y: parent.height + 6 }
                HoverHandler { id: over; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: dialog.choose(tile.modelData.key, "default") }
            }
        }
    }

    Heading { text: qsTr("Wallpaper") }
    Flow {
        x: 3
        width: parent.width - x
        spacing: 11
        Repeater {
            model: [["default", "default", qsTr("Color of the theme")]].concat(Looks.colours)
            Rectangle {
                id: swatch
                required property var modelData
                readonly property bool chosen: dialog.look.wallpaper === modelData[0]
                width: 40
                height: 40
                radius: 20
                color: modelData[0] === "default" ? Looks.theme(dialog.look.theme)[Theme.dark ? "dark" : "light"][1] : modelData[Theme.dark ? 1 : 0]
                border { width: modelData[0] === "default" ? 1 : 0; color: Theme.outline }
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData[2]
                Accessible.checked: chosen
                Keys.onSpacePressed: dialog.choose(dialog.look.theme, modelData[0])
                Icon { anchors.centerIn: parent; visible: swatch.modelData[0] === "default"; iconName: "palette"; size: 20 }
                Ring { visible: swatch.chosen || swatch.activeFocus }
                Hint { text: swatch.modelData[2]; shown: above.hovered; x: (parent.width - width) / 2; y: parent.height + 6 }
                HoverHandler { id: above; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: dialog.choose(dialog.look.theme, swatch.modelData[0]) }
            }
        }
    }
    SettingRow {
        margin: -16
        iconName: "image"
        title: qsTr("Picture of your own")
        text: Looks.isPicture(dialog.look.wallpaper) ? qsTr("In use, click to choose another one") : qsTr("Photo from this computer")
        arrow: true
        onClicked: picture.open()
    }
    SettingRow {
        margin: -16
        iconName: "brush"
        title: qsTr("Doodles")
        text: Looks.isPicture(dialog.look.wallpaper) ? qsTr("Not with a picture") : qsTr("In all chats")
        toggles: true
        available: !Looks.isPicture(dialog.look.wallpaper)
        on: Ui.settings.doodles
        onClicked: Ui.set("doodles", !on)
    }
    PushButton {
        x: -14
        flat: true
        visible: dialog.chat ? dialog.look.own : dialog.look.theme !== "default" || dialog.look.wallpaper !== "default"
        text: dialog.chat ? qsTr("Same as in all chats") : qsTr("Reset theme")
        onClicked: dialog.reset()
    }

    FileDialog {
        id: picture
        parentWindow: Ui.window
        nameFilters: [qsTr("Pictures (*.jpg *.jpeg *.png *.webp)")]
        onAccepted: Core.send({ do: "wallpaper_picture", path: Desktop.localFiles([selectedFile])[0], chat: dialog.chat })
    }
}
