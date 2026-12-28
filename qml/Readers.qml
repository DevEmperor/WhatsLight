import QtQuick
import WhatsLight

// Beside our own message in a group while the pointer is on it: small pictures of those who read it, and of those who
// only got it so far
Rectangle {
    id: strip

    required property string message
    property string chat
    // There is that much room beside the message
    property real room: 300
    property bool shown: false
    property var told: null         // {read, readCount, delivered, deliveredCount}
    readonly property bool some: told !== null && told.readCount + told.deliveredCount > 0
    readonly property int sorts: !some ? 1 : (told.readCount > 0) + (told.deliveredCount > 0)
    // Every kind needs its ticks, one whole picture and perhaps a number
    readonly property int most: Math.max(1, Math.min(6, Math.floor((room - 18) / sorts / 16) - 3))

    signal more()

    implicitWidth: kinds.width + 18
    implicitHeight: 30
    radius: 15
    color: Theme.bubbleIncoming
    visible: opacity > 0
    opacity: shown && some ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.time(120) } }

    Accessible.role: Accessible.Button
    Accessible.name: some ? [told.readCount ? qsTr("Read by %1").arg(names(told.read)) : "",
                             told.deliveredCount ? qsTr("Delivered to %1").arg(names(told.delivered)) : ""].filter(part => part).join(". ") : ""
    Accessible.onPressAction: more()

    function names(people) { return people.map(person => person.name).join(", ") }
    function ask() { Core.send({ do: "readers", chat: chat, message: message }) }
    onMessageChanged: told = null
    onShownChanged: if (!shown) told = null

    // Not for every message the pointer only passes. Then it stays up to date
    Timer { interval: 180; running: strip.shown && strip.told === null; onTriggered: strip.ask() }
    Timer { interval: 3000; repeat: true; running: strip.shown && strip.told !== null; onTriggered: strip.ask() }
    Connections {
        target: Core
        enabled: strip.shown
        function onHappened(name, data) {
            if (name === "readers" && data.message === strip.message)
                strip.told = data
        }
    }
    // Over the message below, that one must not answer to the pointer too
    readonly property alias pointed: pointer.hovered
    property bool hangs: false
    HoverHandler { id: pointer; blocking: strip.hangs; cursorShape: Qt.PointingHandCursor }
    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: strip.more() }

    component Kind: Row {
        id: kind
        property var people: []
        property int count: 0
        property color tint
        property string words
        // A number for one more would take as much room as their picture
        readonly property int faces: count <= strip.most + 1 ? count : strip.most
        anchors.verticalCenter: parent.verticalCenter
        spacing: 5
        visible: count > 0
        Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "tick-double"; sourceSize: Qt.size(16, 11); color: kind.tint }
        Item {
            anchors.verticalCenter: parent.verticalCenter
            width: kind.faces * 16 + 8
            height: 24
            Repeater {
                model: kind.people.slice(0, kind.faces)
                // The ring in the colour of the ground keeps them apart
                Rectangle {
                    id: face
                    required property var modelData
                    required property int index
                    x: index * 16
                    z: over.hovered ? 100 : -index
                    width: 24
                    height: 24
                    radius: 12
                    color: strip.color
                    Avatar { anchors.centerIn: parent; size: 20; person: face.modelData.id }
                    HoverHandler { id: over }
                    Hint { shown: over.hovered; delay: 150; text: kind.words.arg(face.modelData.name).arg(face.modelData.time) }
                }
            }
        }
        Label {
            id: rest
            anchors.verticalCenter: parent.verticalCenter
            visible: kind.count > kind.faces
            text: "+" + (kind.count - kind.faces)
            size: 12
            dim: true
            HoverHandler { id: overRest }
            Hint { shown: overRest.hovered; delay: 150; widest: 260; text: strip.names(kind.people.slice(kind.faces)) }
        }
    }

    Row {
        id: kinds
        x: 9
        height: parent.height
        spacing: 10
        Kind { people: strip.some ? strip.told.read : []; count: strip.some ? strip.told.readCount : 0; tint: Theme.read; words: qsTr("%1 · Read %2") }
        Kind { people: strip.some ? strip.told.delivered : []; count: strip.some ? strip.told.deliveredCount : 0; tint: Theme.contentDim; words: qsTr("%1 · Delivered %2") }
    }
}
