pragma Singleton
import QtQuick

// The chat themes and wallpapers of WhatsApp Web with their colours, see docs/DESIGN.md
QtObject {
    // Bubble of our own messages, wallpaper, its pattern and links, each for light and dark
    readonly property var themes: [
        { key: "default", name: qsTr("Default"), light: ["#d9fdd3", "#f5f1eb", "#eae0d3", "#1b8755"], dark: ["#144d37", "#161717", "#13ffffff", "#21c063"] },
        { key: "purple", name: qsTr("Purple"), light: ["#e8e0ff", "#ffebf1", "#e4dbff", "#5e47de"], dark: ["#2c2a5b", "#0a0a0a", "#1d1d3a", "#a791ff"] },
        { key: "magenta", name: qsTr("Magenta"), light: ["#f1d9f7", "#ffebe6", "#f1d9f7", "#c15add"], dark: ["#4b215a", "#0a0a0a", "#27162c", "#d184e6"] },
        { key: "pink", name: qsTr("Pink"), light: ["#ffdae7", "#ffebf1", "#ffdae7", "#e63371"], dark: ["#571e35", "#0a0a0a", "#2b1221", "#ff518b"] },
        { key: "plum", name: qsTr("Plum"), light: ["#fdced9", "#f1ede7", "#e7dfd4", "#731a2f"], dark: ["#531323", "#0a0a0a", "#2a131c", "#cf4a69"] },
        { key: "red", name: qsTr("Red"), light: ["#fbd8dc", "#fde8eb", "#fbd8dc", "#d10335"], dark: ["#61182e", "#0a0a0a", "#221118", "#ef3345"] },
        { key: "sunrise", name: qsTr("Sunrise"), light: ["#ffdbcc", "#ffede6", "#ffdbcc", "#cb2910"], dark: ["#57140a", "#0a0a0a", "#290e0a", "#ff553b"] },
        { key: "sunset", name: qsTr("Sunset"), light: ["#fee2d8", "#fcf4e5", "#fae4de", "#e56d53"], dark: ["#4c2c24", "#0a0a0a", "#2a1b18", "#e56d53"] },
        { key: "brown", name: qsTr("Brown"), light: ["#f4ded1", "#fcede3", "#edd4c5", "#855538"], dark: ["#35271e", "#0a0a0a", "#191310", "#c0835d"] },
        { key: "cream", name: qsTr("Cream"), light: ["#efe9e0", "#faf8f5", "#efe9e0", "#7b654c"], dark: ["#3b342b", "#0a0a0a", "#1e1a15", "#c1a886"] },
        { key: "yellow", name: qsTr("Warm yellow"), light: ["#fff0d4", "#fff7e5", "#ffeac2", "#b79115"], dark: ["#514224", "#0a0a0a", "#292419", "#fdc85d"] },
        { key: "lemon", name: qsTr("Lemon"), light: ["#fdf8af", "#fefde6", "#0d000000", "#bfa40d"], dark: ["#5c5100", "#0a0a0a", "#242100", "#fbeb1e"] },
        { key: "lime", name: qsTr("Lime"), light: ["#e3ffbd", "#f4fee6", "#0d000000", "#496920"], dark: ["#2e4214", "#0a0a0a", "#1e2a0e", "#89cc33"] },
        { key: "olive", name: qsTr("Olive"), light: ["#dfe8df", "#f4f5f0", "#dfe8df", "#3c503a"], dark: ["#293328", "#0b0a0a", "#1d251c", "#84a082"] },
        { key: "emerald", name: qsTr("Emerald"), light: ["#d5fded", "#f0fff9", "#0d000000", "#008069"], dark: ["#0e493d", "#0a0a0a", "#07221d", "#06cf9c"] },
        { key: "teal", name: qsTr("Teal"), light: ["#cbf2ee", "#f5f1eb", "#d4e7e6", "#028377"], dark: ["#0a3e3e", "#0a0a0a", "#072527", "#02a698"] },
        { key: "sky", name: qsTr("Sky blue"), light: ["#d3e3ee", "#f2fafe", "#caecfa", "#009de2"], dark: ["#08344e", "#05151d", "#092c3d", "#009de2"] },
        { key: "navy", name: qsTr("Navy"), light: ["#d3e3ee", "#edf3f7", "#d3e3ee", "#0b4b79"], dark: ["#08344e", "#0a0a0a", "#05202e", "#1591ea"] },
        { key: "blue", name: qsTr("Blue"), light: ["#d2e8fe", "#e6effa", "#c4d9fd", "#2d68eb"], dark: ["#072f5a", "#0a0a0a", "#071c31", "#53a6fd"] },
        { key: "grey", name: qsTr("Grey"), light: ["#dadcdc", "#fafafa", "#e3e3e3", "#333536"], dark: ["#333333", "#101111", "#242626", "#bdbdbd"] }
    ]
    // Plain wallpapers: light, dark, name
    readonly property var colours: [
        ["#c7e9eb", "#2e7b80", qsTr("Soft teal")], ["#ccebdc", "#587d6b", qsTr("Soft mint")], ["#aed8c7", "#39765d", qsTr("Sage")],
        ["#a9dbd8", "#30726e", qsTr("Pale teal")], ["#68d5d9", "#0f6e72", qsTr("Sky cyan")], ["#6ec3d4", "#297a8b", qsTr("Muted cyan")],
        ["#7acba5", "#2e7553", qsTr("Emerald")], ["#73c780", "#327c3d", qsTr("Soft green")], ["#d0deb1", "#657c34", qsTr("Olive")],
        ["#dee0b4", "#767932", qsTr("Pale olive")], ["#e6dfa8", "#686543", qsTr("Warm tan")], ["#f7e9a8", "#846f0c", qsTr("Pale yellow")],
        ["#e6e365", "#817e00", qsTr("Yellow green")], ["#ffd1a4", "#a54733", qsTr("Peach")], ["#f2dad5", "#933f2e", qsTr("Blush")],
        ["#f2d5e1", "#9d315e", qsTr("Rose blush")], ["#d7d3eb", "#5f4faf", qsTr("Lavender")], ["#cbdaec", "#3f70ac", qsTr("Periwinkle")],
        ["#e5c0eb", "#8f329e", qsTr("Orchid")], ["#fbcad2", "#6e2a38", qsTr("Baby pink")], ["#ffa7a8", "#63202b", qsTr("Coral")],
        ["#ff8a8c", "#4d0808", qsTr("Salmon")], ["#f56056", "#5a1916", qsTr("Warm red")], ["#ff5978", "#570f1d", qsTr("Rose red")],
        ["#dc6e4f", "#571800", qsTr("Terracotta")], ["#48324d", "#36263a", qsTr("Dark plum")], ["#74676a", "#2a2627", qsTr("Gray brown")],
        ["#7e90a3", "#2c3136", qsTr("Steel blue")], ["#7a77d9", "#2c2a63", qsTr("Indigo")], ["#2b5aa6", "#122747", qsTr("Royal blue")],
        ["#219ed9", "#00405e", qsTr("Sky blue")], ["#2293a4", "#003c40", qsTr("Deep teal")], ["#55626f", "#1e262f", qsTr("Blue gray")],
        ["#c0c1c4", "#4e4b4b", qsTr("Light gray")], ["#d9dade", "#6d6d6e", qsTr("Silver")], ["#243640", "#1b262d", qsTr("Charcoal")]
    ]

    // To choose from for everything that is green otherwise
    readonly property var accents: [
        { key: "", name: qsTr("Green") }, { key: "#00a3a3", name: qsTr("Teal") }, { key: "#0a8fd6", name: qsTr("Sky blue") }, { key: "#2f6fed", name: qsTr("Blue") },
        { key: "#5d5fef", name: qsTr("Indigo") }, { key: "#8b52e0", name: qsTr("Purple") }, { key: "#c044b8", name: qsTr("Magenta") }, { key: "#e5447a", name: qsTr("Pink") },
        { key: "#dc3340", name: qsTr("Red") }, { key: "#e8702a", name: qsTr("Orange") }, { key: "#d9a514", name: qsTr("Yellow") }, { key: "#8f6b4f", name: qsTr("Brown") },
        { key: "#6c7782", name: qsTr("Grey") }
    ]

    function luminance(colour) {
        const part = value => value <= 0.04045 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)
        return 0.2126 * part(colour.r) + 0.7152 * part(colour.g) + 0.0722 * part(colour.b)
    }
    function contrast(one, other) {
        const [dark, light] = [luminance(one), luminance(other)].sort((a, b) => a - b)
        return (light + 0.05) / (dark + 0.05)
    }
    // The colour, or a darker or lighter one of its kind that stands out enough from the ground
    function against(colour, ground, least) {
        const hue = Math.max(0, colour.hslHue)
        const step = luminance(ground) < 0.2 ? 0.01 : -0.01
        let lightness = colour.hslLightness
        let result = colour
        while (contrast(result, ground) < least && (step > 0 ? lightness < 1 : lightness > 0)) {
            lightness = Math.max(0, Math.min(1, lightness + step))
            result = Qt.hsla(hue, colour.hslSaturation, lightness, 1)
        }
        return result
    }
    // What Theme.qml needs of a colour, as far from the ground as the greens of WhatsApp are
    function shades(name) {
        const chosen = Qt.color(name)
        const of = (most, lightness) => Qt.hsla(Math.max(0, chosen.hslHue), Math.min(chosen.hslSaturation, most), lightness, 1)
        const white = Qt.color("#ffffff"), black = Qt.color("#161717")
        const bright = against(chosen, black, 5)
        return {
            light: { accent: against(chosen, white, 3), link: against(chosen, white, 4.5), dim: of(0.9, 0.92), strong: against(of(0.65, 0.24), of(0.9, 0.92), 7), bubble: of(0.9, 0.92) },
            dark: { accent: bright, link: bright, dim: against(of(0.55, 0.13), black, 1.35), strong: of(0.9, 0.92), bubble: against(of(0.6, 0.19), black, 1.75) }
        }
    }

    function theme(key) { return themes.find(theme => theme.key === key) || themes[0] }
    // A wallpaper is "default", the light colour of a pair, or the path of a picture
    function isPicture(wallpaper) { return wallpaper.startsWith("/") }
    function colour(wallpaper, dark) {
        const pair = colours.find(pair => pair[0] === wallpaper)
        return pair ? pair[dark ? 1 : 0] : wallpaper
    }
}
