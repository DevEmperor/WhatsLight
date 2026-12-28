import QtQuick
import WhatsLight

// What an edited message said before, with the newest words on top
Dialog {
    id: dialog

    property var given: ({}) // {message, versions: [{time, words: [[kind, text]]}]}
    readonly property var versions: (given.versions || []).slice().reverse()

    title: qsTr("Edit history")
    cancel: qsTr("Close")
    text: versions.length > 1 ? "" : qsTr("What this message said before is not known. WhatsLight keeps the earlier words of edits that arrive while it is linked.")

    // New words in green, words that are gone crossed out
    function marked(words) {
        const safe = text => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/\n/g, "<br>")
        // A word that is gone and the one in its place do not touch each other
        const apart = at => at > 0 && words[at - 1][0] === "gone" && !/\s$/.test(words[at - 1][1]) && /^[^\s.,;:!?]/.test(words[at][1]) ? " " : ""
        return words.map(([kind, text], at) => apart(at) + (kind === "new" ? "<font color='" + Theme.link + "'>" + safe(text) + "</font>"
                                         : kind === "gone" ? "<font color='" + Theme.contentDimSolid + "'><s>" + safe(text) + "</s></font>" : safe(text))).join("")
    }
    // A screen reader says what a colour shows
    function spoken(words) {
        return words.map(([kind, text]) => kind === "new" ? qsTr("added %1").arg(text) : kind === "gone" ? qsTr("removed %1").arg(text) : text).join(" ")
    }

    Repeater {
        model: dialog.versions.length > 1 ? dialog.versions : []
        Item {
            id: version
            required property var modelData
            required property int index
            readonly property bool first: index === dialog.versions.length - 1
            width: parent.width
            height: words.implicitHeight + 42
            Accessible.role: Accessible.StaticText
            Accessible.name: when.text + ": " + dialog.spoken(modelData.words)
            Label {
                id: when
                y: 10
                width: parent.width
                text: [version.index === 0 ? qsTr("Now") : version.first ? qsTr("First") : "", version.modelData.time].filter(part => part).join(" · ") || qsTr("Earlier")
                size: 12.5
                color: version.index === 0 ? Theme.link : Theme.contentDim
            }
            Label {
                id: words
                y: 30
                width: parent.width
                text: dialog.marked(version.modelData.words)
                textFormat: Text.StyledText
                size: 14.5
                wrapMode: Text.Wrap
                elide: Text.ElideNone
            }
            Divider { anchors.bottom: parent.bottom; width: parent.width; visible: !version.first }
        }
    }
}
