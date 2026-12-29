pragma Singleton
import QtQuick

// The sounds a chat can have. The files are made by tools/sounds.py.
QtObject {
    readonly property var all: [
        { key: "message", label: qsTr("Default") },
        { key: "tone-chime", label: qsTr("Chime") },
        { key: "tone-marimba", label: qsTr("Marimba") },
        { key: "tone-glass", label: qsTr("Glass") },
        { key: "tone-knock", label: qsTr("Knock") },
        { key: "tone-bell", label: qsTr("Bell") },
        { key: "tone-pebble", label: qsTr("Pebble") },
        { key: "none", label: qsTr("None", "tone") }
    ]

    // A tone is the key of one of them or the path of a file
    function name(tone) {
        const known = all.find(entry => entry.key === tone)
        return known ? known.label : tone.slice(tone.lastIndexOf("/") + 1)
    }
}
