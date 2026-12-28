import QtQuick
import WhatsLight

// Colours, wallpaper and scrolling as the settings want them. Every window with chats has one, as each has a Theme of
// its own.
Item {
    id: look

    // Stands above the settings, for tests
    property string themeName
    readonly property var settings: Core.state.settings || null
    readonly property var chosen: Ui.lookOf(Ui.chat ? Ui.chat.id : "")

    function apply() {
        const name = themeName || (settings ? settings.theme : "system")
        Theme.mode = name === "dark" ? Theme.Dark : name === "light" ? Theme.Light : Theme.System
    }
    onSettingsChanged: apply()
    Component.onCompleted: apply()

    Binding { target: Theme; property: "accentChoice"; value: look.settings && look.settings.accent || "" }
    Binding { target: Theme; property: "lively"; value: !look.settings || look.settings.motion !== false }
    Binding { target: Theme; property: "chatTheme"; value: look.chosen.theme }
    Binding { target: Theme; property: "chatWallpaper"; value: look.chosen.wallpaper }
    SmoothScroll { speed: look.settings && look.settings.scroll_speed || 1 }
}
