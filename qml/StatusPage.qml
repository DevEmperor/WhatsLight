import QtQuick
import QtQuick.Dialogs
import WhatsLight

Item {
    id: page

    readonly property var people: Core.state.statuses || []
    readonly property var mine: people.find(person => person.me) || null
    readonly property var fresh: people.filter(person => !person.me && person.seen < person.items.length)
    readonly property var viewed: people.filter(person => !person.me && person.seen >= person.items.length)

    component StatusRow: Item {
        id: row
        property var person: null
        property string title
        property string text
        signal clicked()
        width: page.width
        height: 74
        Rectangle { anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 } radius: 12; color: hover.hovered ? Theme.surfaceHighlight : "transparent" }
        StatusRing { x: 18; anchors.verticalCenter: parent.verticalCenter; parts: row.person ? row.person.items.length : 0; seen: row.person ? row.person.seen : 0 }
        Avatar { x: 22; anchors.verticalCenter: parent.verticalCenter; size: 42; person: row.person ? row.person.id : Core.state.me ? Core.state.me.id || "" : "" }
        Rectangle {
            x: 50
            y: 44
            width: 20
            height: 20
            radius: 10
            visible: !row.person
            color: Theme.accent
            border { width: 2; color: Theme.surface }
            Icon { anchors.centerIn: parent; iconName: "add"; size: 14; color: Theme.contentOnAccent }
        }
        Column {
            x: 84
            width: parent.width - x - 20
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Label { width: parent.width; text: row.title; size: 16 }
            Label { width: parent.width; text: row.text; size: 13.5; dim: true }
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: row.clicked() }
    }

    PageHeader {
        id: header
        title: qsTr("Status")
        actions: IconButton {
            iconName: "add"
            hint: qsTr("Add status")
            onClicked: Ui.menu([
                { icon: "image", text: qsTr("Photo"), run: () => photo.open() },
                { icon: "edit", text: qsTr("Text"), run: () => Ui.dialog("textStatus") }
            ], this, width, height + 4)
        }
    }

    Flickable {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Column {
            id: column
            width: parent.width
            StatusRow {
                person: page.mine
                title: qsTr("My status")
                text: page.mine ? page.mine.time : qsTr("Click to add a status update")
                onClicked: page.mine ? Ui.statusRequested(page.mine) : Ui.dialog("textStatus")
            }
            Label { x: 24; topPadding: 14; bottomPadding: 6; visible: page.fresh.length; text: qsTr("Recent"); size: 15; strong: true; color: Theme.link }
            Repeater {
                model: page.fresh
                StatusRow { required property var modelData; person: modelData; title: modelData.name; text: modelData.time; onClicked: Ui.statusRequested(modelData) }
            }
            Label { x: 24; topPadding: 14; bottomPadding: 6; visible: page.viewed.length; text: qsTr("Viewed"); size: 15; strong: true; color: Theme.link }
            Repeater {
                model: page.viewed
                StatusRow { required property var modelData; person: modelData; title: modelData.name; text: modelData.time; onClicked: Ui.statusRequested(modelData) }
            }
        }
    }
    FileDialog {
        id: photo
        title: qsTr("Photo")
        nameFilters: [qsTr("Photos (%1)").arg("*.jpg *.jpeg *.png *.webp *.bmp")]
        onAccepted: Ui.dialog("photoStatus", { path: Desktop.localFiles([selectedFile])[0] })
    }
}
