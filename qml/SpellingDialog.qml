import QtQuick
import WhatsLight

// The languages somebody writes in, whatever the language of the app is. What the system has no dictionary for can be
// downloaded.
Dialog {
    id: dialog

    property var given: ({})
    readonly property bool on: !!Ui.settings && Ui.settings.spelling
    readonly property var used: on ? Spelling.used : []
    // Why the last download went wrong, by code
    property var problems: ({})

    function choose(code) {
        const next = used.includes(code) ? used.filter(one => one !== code) : used.concat(code)
        if (next.length)
            Ui.set("spelling_languages", next)
        if (on !== next.length > 0)
            Ui.set("spelling", !on)
    }
    function remove(code) {
        if (used.includes(code))
            choose(code)
        Spelling.remove(code)
    }
    // The list stays where it is when one of them moves up
    function refresh() {
        const wanted = field.text.trim().toLowerCase()
        const fits = Spelling.languages.filter(one => one.name.toLowerCase().includes(wanted) || one.code.toLowerCase().startsWith(wanted))
        const here = fits.filter(one => one.here), others = fits.filter(one => !one.here)
        const at = list.contentY
        list.model = [
            ...(here.length ? [{ heading: qsTr("On this computer") }] : []), ...here,
            ...(others.length ? [{ heading: qsTr("To download") }] : []), ...others.filter(one => one.near), ...others.filter(one => !one.near)
        ]
        list.contentY = Math.max(0, Math.min(at, list.contentHeight - list.height))
    }

    title: qsTr("Spelling")
    text: qsTr("Words that none of these languages knows get a wavy line, whatever the language of the app is")
    cancel: qsTr("Close")
    Component.onCompleted: refresh()
    onAboutToShow: field.forceActiveFocus()
    Connections {
        target: Spelling
        function onListed() { dialog.refresh() }
        function onFailed(code, why) { dialog.problems = Object.assign({}, dialog.problems, { [code]: why }) }
    }

    SettingRow { id: all; margin: -16; title: qsTr("Check spelling"); toggles: true; on: dialog.on; onClicked: Ui.set("spelling", !on) }
    SearchField { id: field; width: parent.width; placeholderText: qsTr("Search languages"); onTextChanged: { list.contentY = 0; dialog.refresh() } }
    SmoothList {
        id: list
        x: -12
        width: parent.width + 24
        height: dialog.fitting(430, all.height + field.height + 12)
        reuseItems: false
        delegate: Item {
            id: row
            required property var modelData
            readonly property string code: modelData.code || ""
            readonly property bool here: !!modelData.here
            readonly property bool checked: dialog.used.includes(code)
            readonly property real progress: code in Spelling.downloads ? Spelling.downloads[code] : -1
            readonly property bool loading: progress >= 0
            readonly property string problem: here || loading ? "" : dialog.problems[code] || ""

            function act() {
                if (here)
                    dialog.choose(code)
                else if (!loading)
                    Spelling.download(code)
            }

            width: ListView.view.width
            height: !code ? 38 : here ? 44 : Math.max(54, words.height + 16)
            activeFocusOnTab: code !== ""
            Accessible.role: !code ? Accessible.Heading : here ? Accessible.CheckBox : Accessible.Button
            Accessible.name: !code ? modelData.heading : here ? modelData.name : qsTr("Download %1").arg(modelData.name)
            Accessible.checkable: here
            Accessible.checked: checked
            Accessible.onPressAction: act()
            Accessible.onToggleAction: act()
            Keys.onSpacePressed: act()
            Keys.onReturnPressed: act()

            Label { visible: !row.code; x: 12; anchors { bottom: parent.bottom; bottomMargin: 6 } text: row.modelData.heading || ""; size: 13.5; strong: true; dim: true }
            Rectangle {
                anchors.fill: parent
                visible: row.code !== "" && (hover.hovered || row.activeFocus)
                radius: 12
                color: Theme.surfaceHighlight
                border { width: row.activeFocus ? 2 : 0; color: Theme.accent }
            }
            CheckMark { x: 12; anchors.verticalCenter: parent.verticalCenter; visible: row.here; checked: row.checked }
            Column {
                id: words
                x: row.here ? 48 : 12
                width: parent.width - x - 60
                anchors.verticalCenter: parent.verticalCenter
                visible: row.code !== ""
                spacing: row.loading ? 7 : 1
                Label { width: parent.width; text: row.modelData.name || ""; size: 15 }
                Label {
                    width: parent.width
                    visible: !row.here && !row.loading
                    text: row.problem || row.modelData.size || ""
                    size: 13
                    color: row.problem ? Theme.negative : Theme.contentDimSolid
                    wrapMode: Text.Wrap
                    elide: Text.ElideNone
                }
                ProgressLine { visible: row.loading; width: parent.width; progress: row.progress }
            }
            HoverHandler { id: hover; enabled: row.code !== ""; cursorShape: Qt.PointingHandCursor }
            TapHandler { enabled: row.code !== ""; onTapped: row.act() }
            IconButton {
                anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                visible: row.code !== "" && (!row.here || !!row.modelData.own)
                iconName: row.here ? "delete" : row.loading ? "close" : "download"
                iconSize: 20
                tint: Theme.contentDim
                hint: (row.here ? qsTr("Delete the dictionary for %1") : row.loading ? qsTr("Stop") : qsTr("Download %1")).arg(row.modelData.name || "")
                onClicked: row.here ? dialog.remove(row.code) : row.loading ? Spelling.cancel(row.code) : Spelling.download(row.code)
            }
        }
        EmptyNote { anchors.fill: parent; visible: !list.count; iconName: "spellcheck"; title: qsTr("No languages found") }
    }
}
