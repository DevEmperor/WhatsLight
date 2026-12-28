pragma Singleton
import QtQuick

// Colours and sizes of WhatsApp Web, see docs/DESIGN.md
QtObject {
    id: theme

    enum Mode { System, Light, Dark }
    property int mode: Theme.System
    readonly property bool dark: mode === Theme.Dark
                                 || (mode === Theme.System && Application.styleHints.colorScheme === Qt.Dark)

    readonly property color surface: dark ? "#161717" : "#ffffff"
    readonly property color surfaceEmphasized: dark ? "#1d1f1f" : "#f7f5f3"
    readonly property color surfaceElevated: dark ? "#1d1f1f" : "#ffffff"
    readonly property color surfaceElevatedEmphasized: dark ? "#242626" : "#f7f5f3"
    readonly property color surfaceHighlight: dark ? Qt.rgba(1, 1, 1, 0.1) : Qt.rgba(194 / 255, 189 / 255, 184 / 255, 0.15)
    readonly property color surfaceSelected: dark ? Qt.rgba(1, 1, 1, 0.1) : Qt.rgba(194 / 255, 189 / 255, 184 / 255, 0.3)
    readonly property color surfacePressed: dark ? Qt.rgba(1, 1, 1, 0.2) : Qt.rgba(0, 0, 0, 0.2)
    readonly property color surfaceInverse: dark ? "#eeeeee" : "#242626"
    readonly property color navBar: dark ? "#1d1f1f" : "#f7f5f3"
    // Between two parts of a page
    readonly property color gap: dark ? "#101111" : surfaceEmphasized
    readonly property color hover: dark ? Qt.rgba(1, 1, 1, 0.06) : Qt.rgba(0, 0, 0, 0.045)
    readonly property color content: dark ? "#fafafa" : "#0a0a0a"
    readonly property color contentDim: dark ? Qt.rgba(1, 1, 1, 0.6) : Qt.rgba(0, 0, 0, 0.6)
    // The same without transparency, so that emojis in a dim text keep their colours
    readonly property color contentDimSolid: dark ? "#a2a3a3" : "#666666"
    readonly property color contentDisabled: dark ? "#424445" : "#bdbdbd"
    readonly property color contentOnAccent: dark ? "#0a0a0a" : "#ffffff"
    readonly property color contentInverse: dark ? "#0a0a0a" : "#fafafa"

    // The greens, or what takes their place with a colour of one's own: #rrggbb, or nothing
    property string accentChoice
    readonly property var ownShades: accentChoice ? Looks.shades(accentChoice) : null
    readonly property var shades: ownShades ? ownShades[dark ? "dark" : "light"] : null
    readonly property color link: shades ? shades.link : dark ? "#21c063" : "#1b8755"
    readonly property color linkInverse: ownShades ? ownShades[dark ? "light" : "dark"].link : dark ? "#1b8755" : "#21c063"
    readonly property color accent: shades ? shades.accent : dark ? "#21c063" : "#1daa61"
    readonly property color accentDim: shades ? shades.dim : dark ? "#103529" : "#d9fdd3"
    readonly property color accentEmphasized: shades ? shades.strong : dark ? "#d9fdd3" : "#15603e"
    // In windows that are dark in every theme, such as calls
    readonly property color accentOnDark: ownShades ? ownShades.dark.accent : "#21c063"

    readonly property color read: dark ? "#53bdeb" : "#007bfc"
    readonly property color negative: dark ? "#fb5061" : "#ea0038"
    readonly property color divider: dark ? Qt.rgba(1, 1, 1, 0.1) : Qt.rgba(0, 0, 0, 0.1)
    readonly property color outline: dark ? Qt.rgba(1, 1, 1, 0.2) : Qt.rgba(0, 0, 0, 0.18)
    readonly property color shade: dark ? Qt.rgba(0, 0, 0, 0.6) : Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.45)
    readonly property color shadow: dark ? Qt.rgba(0, 0, 0, 0.5) : Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.22)
    readonly property color selection: dark ? Qt.rgba(83 / 255, 189 / 255, 235 / 255, 0.35) : Qt.rgba(0, 123 / 255, 252 / 255, 0.25)

    readonly property color bubbleIncoming: dark ? "#242626" : "#ffffff"
    // Of the open chat, set from the settings: a theme of Looks.qml and "default", a colour or a picture behind it
    property string chatTheme: "default"
    property string chatWallpaper: "default"
    readonly property var chatColours: coloursOf(chatTheme)
    readonly property bool wallpaperPicture: Looks.isPicture(chatWallpaper)
    readonly property bool wallpaperPlain: chatWallpaper !== "default" && !wallpaperPicture

    readonly property color bubbleOutgoing: chatColours[0]
    readonly property color chatLink: chatColours[3]
    readonly property color bubbleSystem: dark ? "#1d1f1f" : Qt.rgba(1, 1, 1, 0.9)
    readonly property color bubbleEncryption: dark ? "#1d1f1f" : "#fff0d4"
    readonly property color contentEncryption: dark ? "#ffd279" : Qt.rgba(0, 0, 0, 0.6)
    readonly property color bubbleOverlay: dark ? Qt.rgba(0, 0, 0, 0.2) : Qt.rgba(194 / 255, 189 / 255, 184 / 255, 0.15)
    readonly property color bubbleShadow: Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.13)
    readonly property color wallpaper: wallpaperPlain ? Looks.colour(chatWallpaper, dark) : chatColours[1]
    readonly property color wallpaperPattern: wallpaperPlain ? patternOn(wallpaper) : chatColours[2]
    readonly property color composer: dark ? "#242626" : "#ffffff"

    // Names in groups and pictures of people without one, strong enough on both bubble colours
    readonly property list<color> people: dark
        ? ["#e39a6f", "#4fc3a1", "#a99cf0", "#e0b04a", "#e88bb4", "#62b5e5",
           "#8fc76a", "#ef8a85", "#5fc8c8", "#c6a0e8", "#d6a35c", "#7fa8f2"]
        : ["#b4572a", "#0f7d63", "#6a4fc4", "#8f6500", "#b83d78", "#1a6fa8",
           "#4c7a1c", "#c03a34", "#12777a", "#8a45b0", "#94591a", "#3a62c4"]

    // Of tags, by the names the core stores
    readonly property list<string> tagNames: ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink", "grey"]
    readonly property var tags: dark
        ? ({ red: "#ef8a85", orange: "#eb9c63", yellow: "#e0b83f", green: "#8fc76a", teal: "#4fc3a1", blue: "#62b5e5", purple: "#b0a3f5", pink: "#e88bb4", grey: "#a8adb0" })
        : ({ red: "#c62f2a", orange: "#b9530f", yellow: "#8a6400", green: "#3f7a1a", teal: "#0b7a60", blue: "#1a6fa8", purple: "#6a4fc4", pink: "#b83d78", grey: "#5c6367" })

    // Font sizes are fractions of a pixel, which QML only accepts in points (96 points per inch of a pixel grid)
    readonly property real textSize: points(14.2)
    readonly property real smallSize: points(13)
    readonly property real authorSize: points(12.8)
    readonly property real quoteSize: points(13.2)
    readonly property real metaSize: points(11)
    readonly property int textLineHeight: 20
    readonly property real bubbleRadius: 7.5

    // Every window lies this much off the grid. With a scale such as 125 or 137 % much would otherwise lie exactly
    // between two pixels of the screen, where the corners of a letter round to different sides and it loses a row.
    readonly property real nudge: 0.004

    readonly property int headerHeight: 64
    readonly property int navWidth: 64

    // Whether the window may move at all. Every animation in it that is not itself the message, like a ring that turns
    // while something loads, takes its milliseconds from here. They only change places, sizes and transparency, which
    // costs next to nothing, and they are over before anybody waits for them.
    property bool lively: true
    function time(milliseconds) { return lively ? milliseconds : 0 }

    // Of a chat theme as in Looks.qml. The usual one goes with the accent.
    function coloursOf(name) {
        const theme = Looks.theme(name)
        const colours = theme[dark ? "dark" : "light"]
        return theme.key === "default" && shades ? [shades.bubble, colours[1], colours[2], shades.link] : colours
    }
    function points(pixels) { return pixels * 72 / 96 }
    // 255 is our own name
    function person(colour) { return colour === 255 ? link : people[colour % people.length] }
    function tag(name) { return tags[name] || tags.grey }
    // Dark lines on a light ground and the other way round
    function patternOn(ground) {
        return 0.299 * ground.r + 0.587 * ground.g + 0.114 * ground.b > 0.55 ? Qt.rgba(0, 0, 0, 0.07) : Qt.rgba(1, 1, 1, 0.08)
    }
}
