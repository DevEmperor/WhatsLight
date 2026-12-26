import QtQuick
import WhatsLight

// The colour of everything that is green in WhatsApp: one of a row, or a mixed one
Dialog {
    id: dialog

    property var given: ({})
    readonly property string chosen: Ui.settings.accent || ""
    readonly property bool own: !Looks.accents.some(accent => accent.key === chosen)
    property bool mixing: own
    // Of the mixed colour
    property real hue: 0
    property real depth: 0.8
    property real brightness: 0.8

    function choose(key) { later.stop(); Ui.set("accent", key) }
    function take(colour) {
        if (colour.hsvHue >= 0)
            hue = colour.hsvHue
        depth = colour.hsvSaturation
        brightness = colour.hsvValue
        hex.text = String(colour)
    }
    function mix() {
        hex.text = String(Qt.hsva(hue, depth, brightness, 1))
        later.restart()
    }

    title: qsTr("Accent color")
    text: qsTr("For buttons, badges, links and your own messages")
    cancel: qsTr("Close")
    wide: 480
    Component.onCompleted: take(Theme.accentChoice ? Qt.color(Theme.accentChoice) : Theme.accent)
    onClosed: if (later.running) { later.stop(); Ui.set("accent", hex.text) }

    // Not with every step of the pointer
    Timer { id: later; interval: 60; onTriggered: Ui.set("accent", hex.text) }

    LookPreview { width: parent.width; height: 120; theme: Ui.settings.chat_theme; wallpaper: Ui.settings.wallpaper; doodles: Ui.settings.doodles }
    Paragraph {
        width: parent.width
        visible: Ui.settings.chat_theme !== "default"
        text: qsTr("Your messages have the color of your chat theme")
        size: 13.5
        dim: true
    }

    component Swatch: Rectangle {
        id: swatch
        property string name
        property bool chosen: false
        signal picked()
        width: 42
        height: 42
        radius: 21
        activeFocusOnTab: true
        Accessible.role: Accessible.RadioButton
        Accessible.name: name
        Accessible.checked: chosen
        Accessible.onPressAction: picked()
        Keys.onSpacePressed: picked()
        Rectangle {
            anchors { fill: parent; margins: -4 }
            radius: width / 2
            color: "transparent"
            visible: swatch.chosen || swatch.activeFocus
            border { width: 2; color: swatch.color }
        }
        Icon { anchors.centerIn: parent; visible: swatch.chosen; iconName: "check"; size: 22; color: "white" }
        Hint { text: swatch.name; shown: over.hovered; x: (parent.width - width) / 2; y: parent.height + 6 }
        HoverHandler { id: over; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: swatch.picked() }
    }

    Item { width: 1; height: 4 }
    Flow {
        x: 4
        width: parent.width - 8
        spacing: 18
        Repeater {
            model: Looks.accents
            Swatch {
                required property var modelData
                name: modelData.name
                color: modelData.key || (Theme.dark ? "#21c063" : "#1daa61")
                chosen: dialog.chosen === modelData.key
                onPicked: { dialog.mixing = false; dialog.choose(modelData.key); dialog.take(color) }
            }
        }
        // A colour of one's own
        Swatch {
            id: mixed
            name: qsTr("Your own color")
            chosen: dialog.own
            color: dialog.own ? dialog.chosen : Theme.surfaceElevatedEmphasized
            border { width: dialog.own ? 0 : 1; color: Theme.outline }
            onPicked: { dialog.mixing = true; dialog.mix() }
            Icon { anchors.centerIn: parent; visible: !mixed.chosen; iconName: "tune"; size: 20; color: Theme.contentDim }
        }
    }

    Column {
        width: parent.width
        visible: dialog.mixing
        topPadding: 10
        spacing: 16

        Item {
            id: field
            width: parent.width
            height: 150
            Rectangle {
                anchors.fill: parent
                radius: 12
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0; color: "white" }
                    GradientStop { position: 1; color: Qt.hsva(dialog.hue, 1, 1, 1) }
                }
            }
            Rectangle {
                anchors.fill: parent
                radius: 12
                gradient: Gradient {
                    GradientStop { position: 0; color: "transparent" }
                    GradientStop { position: 1; color: "black" }
                }
            }
            Rectangle {
                x: dialog.depth * field.width - 11
                y: (1 - dialog.brightness) * field.height - 11
                width: 22
                height: 22
                radius: 11
                color: Qt.hsva(dialog.hue, dialog.depth, dialog.brightness, 1)
                border { width: 3; color: "white" }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.CrossCursor
                preventStealing: true
                function pick(mouse) {
                    dialog.depth = Math.max(0, Math.min(1, mouse.x / width))
                    dialog.brightness = 1 - Math.max(0, Math.min(1, mouse.y / height))
                    dialog.mix()
                }
                onPressed: mouse => pick(mouse)
                onPositionChanged: mouse => pick(mouse)
            }
        }
        Rectangle {
            id: hues
            width: parent.width
            height: 16
            radius: 8
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: "#ff0000" }
                GradientStop { position: 1 / 6; color: "#ffff00" }
                GradientStop { position: 2 / 6; color: "#00ff00" }
                GradientStop { position: 3 / 6; color: "#00ffff" }
                GradientStop { position: 4 / 6; color: "#0000ff" }
                GradientStop { position: 5 / 6; color: "#ff00ff" }
                GradientStop { position: 1; color: "#ff0000" }
            }
            Rectangle {
                x: dialog.hue * hues.width - 11
                y: -3
                width: 22
                height: 22
                radius: 11
                color: Qt.hsva(dialog.hue, 1, 1, 1)
                border { width: 3; color: "white" }
            }
            MouseArea {
                anchors { fill: parent; topMargin: -6; bottomMargin: -6 }
                cursorShape: Qt.PointingHandCursor
                preventStealing: true
                // The end is the same red as the beginning
                function pick(mouse) { dialog.hue = Math.max(0, Math.min(0.999, mouse.x / width)); dialog.mix() }
                onPressed: mouse => pick(mouse)
                onPositionChanged: mouse => pick(mouse)
            }
        }
        LineField {
            id: hex
            width: 130
            maximumLength: 7
            Accessible.name: qsTr("Color as a number")
            wrong: !fits(text)
            function fits(text) { return /^#[0-9a-fA-F]{6}$/.test(text) }
            onTextEdited: if (fits(text)) { const written = text; dialog.take(Qt.color(written)); text = written; dialog.choose(written.toLowerCase()) }
        }
    }
}
