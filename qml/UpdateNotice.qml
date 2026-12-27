import QtQuick
import WhatsLight

// Above the list when there is a newer WhatsLight, and how far its way to this computer is
Rectangle {
    id: notice

    readonly property string state_: Updater.state
    readonly property bool loading: state_ === "loading"
    readonly property bool ready: state_ === "ready"
    readonly property bool failed: state_ === "failed"
    // A search somebody asked for says in the settings what went wrong
    readonly property bool wanted: Updater.version !== "" && (loading || ready || failed || !Updater.hidden)

    function megabytes(bytes) { return Math.max(1, Math.round(bytes / 1e6)) }

    visible: wanted
    implicitHeight: words.implicitHeight + 24
    radius: 12
    color: Theme.accentDim
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: title.text
    Accessible.description: more.text
    Accessible.onPressAction: Ui.dialog("news")
    Keys.onReturnPressed: Ui.dialog("news")
    Keys.onSpacePressed: Ui.dialog("news")
    border { width: activeFocus ? 2 : 0; color: Theme.accent }

    Icon {
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        iconName: notice.failed ? "error" : notice.ready ? "check" : "download"
        color: Theme.accentEmphasized
    }
    Column {
        id: words
        x: 54
        width: parent.width - x - buttons.width - 12
        anchors.verticalCenter: parent.verticalCenter
        spacing: 1
        Label {
            id: title
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            text: notice.failed ? qsTr("The update failed")
                  : notice.ready ? qsTr("Version %1 is ready").arg(Updater.version)
                  : notice.loading ? qsTr("Loading version %1").arg(Updater.version) : qsTr("New version %1").arg(Updater.version)
            size: 14.5
            strong: true
        }
        Label {
            id: more
            width: parent.width
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            text: notice.failed ? Updater.problem
                  : notice.ready ? qsTr("It starts as soon as you are done here")
                  : notice.loading ? qsTr("%1 of %2 MB").arg(notice.megabytes(Updater.size * Updater.progress)).arg(notice.megabytes(Updater.size))
                  : qsTr("See what is new")
            size: 13
            dim: true
        }
        Item {
            width: parent.width
            height: 12
            visible: notice.loading
            ProgressLine { anchors.verticalCenter: parent.verticalCenter; width: parent.width; progress: Updater.progress }
        }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: Ui.dialog("news") }
    Row {
        id: buttons
        anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
        PushButton {
            visible: !notice.loading
            flat: true
            text: notice.ready ? qsTr("Restart") : notice.failed ? qsTr("Try again") : Updater.able ? qsTr("Update") : qsTr("Download")
            onClicked: notice.ready ? Updater.restart() : Updater.able ? Updater.update() : Updater.openPage()
        }
        IconButton {
            visible: !notice.ready
            anchors.verticalCenter: parent.verticalCenter
            width: 32
            height: 32
            iconName: "close"
            iconSize: 20
            tint: Theme.contentDim
            hint: notice.loading ? qsTr("Stop") : qsTr("Not now")
            onClicked: notice.loading ? Updater.cancel() : Updater.hide()
        }
    }
}
