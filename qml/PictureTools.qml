import QtQuick
import WhatsLight

// A picture with tools to crop, turn and draw on it. The tools lie above it, the owner leaves room for them.
Item {
    id: tools

    property alias path: editor.path
    property string mode: "" // "", "crop", "draw", "text" or "emoji"
    property string kind: "pen"
    property color ink: "#ff3b30"
    property int size: 1
    // Only a square can be cut out
    property bool square: false
    readonly property bool changed: editor.canUndo
    // Room for a button of the owner beside the tools
    property int inset: 0
    readonly property int barHeight: options.visible ? options.y + options.height + 6 : 48
    readonly property var inks: ["#ffffff", "#000000", "#ff3b30", "#ff9500", "#ffcc00", "#34c759", "#1daa61", "#00a5f4", "#7f66ff", "#ff2e74"]

    // Applies what is open, and gives the changed file
    function save(transparent) {
        settle()
        return editor.save(transparent || false)
    }
    function settle() {
        if (mode === "crop")
            editor.crop(Qt.rect(frame.x, frame.y, frame.width, frame.height))
        drop()
        mode = ""
    }
    // The text or emoji becomes part of the picture
    function drop() {
        if (!floating.visible)
            return
        const at = floating.mapToItem(editor, words.x, words.y)
        editor.write(words.text, at, words.font.pixelSize)
        floating.visible = false
        words.text = ""
        words.focus = false
    }
    function choose(name) {
        const again = mode === name
        if (again && name === "crop")
            return settle()
        drop()
        mode = again ? "" : name
        if (mode === "crop")
            frame.reset()
    }
    function place(text, at, height) {
        drop()
        words.font.pixelSize = height
        words.text = text
        floating.x = at.x
        floating.y = at.y
        floating.visible = true
    }

    clip: true

    PictureEditor {
        id: editor
        anchors { fill: parent; topMargin: tools.barHeight + 8 }
        Accessible.role: Accessible.Graphic
        Accessible.name: qsTr("Photo")
        tool: tools.mode === "draw" ? tools.kind : ""
        ink: tools.ink
        thickness: [0.006, 0.012, 0.024][tools.size]
        onAreaChanged: frame.reset()
        TapHandler {
            enabled: tools.mode === "text"
            onTapped: point => {
                if (floating.visible)
                    return tools.drop()
                tools.place("", Qt.point(point.position.x, point.position.y - 20), 40)
                words.forceActiveFocus()
            }
        }

        // What is cut out
        Item {
            id: frame
            property rect area: editor.area
            function reset() {
                area = editor.area
                const edge = Math.min(area.width, area.height)
                width = tools.square ? edge : area.width
                height = tools.square ? edge : area.height
                x = area.x + (area.width - width) / 2
                y = area.y + (area.height - height) / 2
            }
            // Moves one corner, the opposite one stays
            function pull(right, bottom, to) {
                const fixed = Qt.point(right ? x : x + width, bottom ? y : y + height)
                let wide = Math.max(40, right ? Math.min(to.x, area.x + area.width) - fixed.x : fixed.x - Math.max(to.x, area.x))
                let high = Math.max(40, bottom ? Math.min(to.y, area.y + area.height) - fixed.y : fixed.y - Math.max(to.y, area.y))
                if (tools.square)
                    wide = high = Math.min(wide, high)
                x = right ? fixed.x : fixed.x - wide
                y = bottom ? fixed.y : fixed.y - high
                width = wide
                height = high
            }
            visible: tools.mode === "crop"
            Repeater {
                model: 4
                Rectangle {
                    required property int index
                    readonly property rect area: frame.area
                    color: Qt.rgba(0, 0, 0, 0.55)
                    x: area.x - frame.x + (index === 3 ? frame.x - area.x + frame.width : 0)
                    y: index === 0 ? area.y - frame.y : index === 1 ? frame.height : 0
                    width: index < 2 ? area.width : index === 2 ? frame.x - area.x : area.x + area.width - frame.x - frame.width
                    height: index === 0 ? frame.y - area.y : index === 1 ? area.y + area.height - frame.y - frame.height : frame.height
                }
            }
            Rectangle { anchors.fill: parent; color: "transparent"; border { width: 2; color: "white" } }
            Repeater {
                model: [1, 2]
                Item {
                    required property int modelData
                    anchors.fill: parent
                    Rectangle { x: parent.width * parent.modelData / 3; width: 1; height: parent.height; color: Qt.rgba(1, 1, 1, 0.4) }
                    Rectangle { y: parent.height * parent.modelData / 3; height: 1; width: parent.width; color: Qt.rgba(1, 1, 1, 0.4) }
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.SizeAllCursor
                drag { target: frame; minimumX: frame.area.x; maximumX: frame.area.x + frame.area.width - frame.width; minimumY: frame.area.y; maximumY: frame.area.y + frame.area.height - frame.height }
                onDoubleClicked: tools.settle()
            }
            Repeater {
                model: 4
                Rectangle {
                    id: corner
                    required property int index
                    readonly property bool atRight: index % 2 === 1
                    readonly property bool atBottom: index > 1
                    objectName: "corner" + index
                    x: atRight ? frame.width - 9 : -9
                    y: atBottom ? frame.height - 9 : -9
                    width: 18
                    height: 18
                    radius: 9
                    color: "white"
                    border { width: 1; color: Qt.rgba(0, 0, 0, 0.3) }
                    MouseArea {
                        anchors { fill: parent; margins: -8 }
                        cursorShape: corner.atRight === corner.atBottom ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
                        onPositionChanged: mouse => frame.pull(corner.atRight, corner.atBottom, mapToItem(editor, mouse.x, mouse.y))
                    }
                }
            }
        }

        // Text or an emoji before it is put down
        Item {
            id: floating
            visible: false
            width: Math.max(30, words.implicitWidth + 16)
            height: words.implicitHeight + 16
            Rectangle { anchors.fill: parent; radius: 6; color: "transparent"; border { width: 1; color: Qt.rgba(1, 1, 1, 0.9) } }
            Rectangle { anchors { fill: parent; margins: 1 } radius: 5; color: "transparent"; border { width: 1; color: Qt.rgba(0, 0, 0, 0.4) } }
            TextEdit {
                id: words
                x: 8
                y: 8
                color: tools.ink
                font { bold: true; pixelSize: 40 }
                readOnly: tools.mode !== "text"
                Keys.onPressed: event => {
                    if (event.key === Qt.Key_Escape) {
                        text = ""
                        floating.visible = false
                        event.accepted = true
                    } else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && !(event.modifiers & Qt.ShiftModifier)) {
                        tools.drop()
                        event.accepted = true
                    }
                }
            }
            DragHandler { target: floating }
            HoverHandler { cursorShape: Qt.SizeAllCursor }
            Rectangle {
                x: floating.width - 8
                y: floating.height - 8
                width: 16
                height: 16
                radius: 8
                color: "white"
                border { width: 1; color: Qt.rgba(0, 0, 0, 0.3) }
                MouseArea {
                    anchors { fill: parent; margins: -6 }
                    cursorShape: Qt.SizeFDiagCursor
                    preventStealing: true
                    property real start: 0
                    property real from: 0
                    onPressed: mouse => { start = mapToItem(editor, mouse.x, mouse.y).y; from = words.font.pixelSize }
                    onPositionChanged: mouse => words.font.pixelSize = Math.max(14, Math.min(400, from + mapToItem(editor, mouse.x, mouse.y).y - start))
                }
            }
        }
    }

    Row {
        id: bar
        anchors.horizontalCenter: parent.horizontalCenter
        y: 4
        readonly property real room: (tools.width - 2 * tools.inset) / 9
        spacing: room < 44 ? 0 : 4
        visible: editor.ready
        component Tool: IconButton {
            property bool on: false
            width: Math.min(40, Math.floor(bar.room))
            fill: on ? Theme.accent : "transparent"
            tint: on ? Theme.contentOnAccent : Theme.content
            iconSize: 22
        }
        Tool { iconName: "crop"; hint: qsTr("Crop"); on: tools.mode === "crop"; onClicked: tools.choose("crop") }
        Tool { iconName: "rotate"; hint: qsTr("Rotate"); onClicked: { tools.drop(); editor.turn() } }
        Tool { iconName: "flip"; hint: qsTr("Mirror"); onClicked: { tools.drop(); editor.mirror() } }
        Tool { iconName: "draw"; hint: qsTr("Draw"); on: tools.mode === "draw"; onClicked: tools.choose("draw") }
        Tool { iconName: "text"; hint: qsTr("Text"); on: tools.mode === "text"; onClicked: tools.choose("text") }
        Tool { iconName: "emoji"; hint: qsTr("Add emoji"); on: tools.mode === "emoji"; onClicked: tools.choose("emoji") }
        Tool { iconName: "undo"; hint: qsTr("Undo"); enabled: editor.canUndo; onClicked: editor.undo() }
        Tool { iconName: "redo"; hint: qsTr("Redo"); enabled: editor.canRedo; onClicked: editor.redo() }
        Tool { visible: tools.mode !== ""; iconName: "check"; hint: qsTr("Done"); onClicked: tools.settle() }
    }

    // In a narrow window they stand in several lines
    Flow {
        id: options
        anchors.horizontalCenter: parent.horizontalCenter
        y: 50
        width: Math.min(parent.width, (tools.mode === "draw" ? kinds.width + sizes.width + 2 * spacing : 0) + hues.width)
        spacing: 12
        visible: tools.mode === "draw" || tools.mode === "text"
        Row {
            id: kinds
            height: 40
            spacing: 2
            visible: tools.mode === "draw"
            Repeater {
                model: [
                    { kind: "pen", icon: "edit", text: qsTr("Pen") }, { kind: "marker", icon: "marker", text: qsTr("Marker") },
                    { kind: "blur", icon: "blur", text: qsTr("Make unreadable") }, { kind: "line", icon: "line", text: qsTr("Line") },
                    { kind: "arrow", icon: "arrow-line", text: qsTr("Arrow") }, { kind: "box", icon: "box", text: qsTr("Rectangle") },
                    { kind: "circle", icon: "circle", text: qsTr("Circle") }
                ]
                IconButton {
                    required property var modelData
                    width: 36
                    height: 36
                    anchors.verticalCenter: parent.verticalCenter
                    iconName: modelData.icon
                    iconSize: 20
                    hint: modelData.text
                    fill: tools.kind === modelData.kind ? Theme.surfacePressed : "transparent"
                    onClicked: tools.kind = modelData.kind
                }
            }
        }
        Row {
            id: sizes
            visible: tools.mode === "draw"
            Repeater {
                model: 3
                Item {
                    id: dot
                    required property int index
                    width: 32
                    height: 40
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: [qsTr("Thin"), qsTr("Medium"), qsTr("Thick")][index]
                    Accessible.checked: tools.size === index
                    Accessible.onPressAction: tools.size = index
                    Rectangle { anchors.centerIn: parent; width: 28; height: 28; radius: 14; color: Theme.surfacePressed; visible: tools.size === dot.index }
                    Rectangle { anchors.centerIn: parent; width: 6 + dot.index * 5; height: width; radius: width / 2; color: Theme.content }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: tools.size = dot.index }
                }
            }
        }
        Row {
            id: hues
            Repeater {
                model: tools.inks
                Item {
                    id: colour
                    required property color modelData
                    required property int index
                    width: Math.min(30, Math.floor(tools.width / tools.inks.length))
                    height: 40
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: qsTr("Color %1").arg(index + 1)
                    Accessible.checked: tools.ink === modelData
                    Accessible.onPressAction: tools.ink = modelData
                    Rectangle {
                        anchors.centerIn: parent
                        width: tools.ink === colour.modelData ? 26 : 20
                        height: width
                        radius: width / 2
                        color: colour.modelData
                        border { width: tools.ink === colour.modelData ? 3 : 1; color: tools.ink === colour.modelData ? Theme.accent : Theme.outline }
                    }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: tools.ink = colour.modelData }
                }
            }
        }
    }
    Card {
        visible: tools.mode === "emoji"
        anchors.horizontalCenter: parent.horizontalCenter
        y: 52
        width: Math.min(420, parent.width)
        height: Math.min(330, parent.height - y)
        MouseArea { anchors.fill: parent }
        Loader {
            anchors { fill: parent; margins: 6 }
            active: parent.visible
            sourceComponent: EmojiGrid {
                Component.onCompleted: focusSearch()
                onChosen: emoji => {
                    tools.mode = ""
                    tools.place(emoji, Qt.point(editor.width / 2 - 50, editor.height / 2 - 50), 90)
                }
            }
        }
    }
}
