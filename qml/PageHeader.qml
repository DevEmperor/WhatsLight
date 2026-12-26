import QtQuick
import WhatsLight

// Title of a page in the left column, with a way back where there is one
Item {
    id: header

    property string title
    property bool back: false
    property alias actions: row.data
    signal backClicked()

    width: parent ? parent.width : 0
    height: Theme.headerHeight

    IconButton {
        id: arrow
        x: 14
        anchors.verticalCenter: parent.verticalCenter
        visible: header.back
        iconName: "arrow-back"
        hint: qsTr("Back")
        onClicked: header.backClicked()
    }
    Label {
        x: header.back ? 66 : 20
        width: row.x - x - 8
        anchors.verticalCenter: parent.verticalCenter
        Accessible.role: Accessible.Heading
        Accessible.name: text
        text: header.title
        size: header.back ? 16 : 22
        font.weight: header.back ? Font.Medium : Font.DemiBold
    }
    Row {
        id: row
        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        spacing: 6
    }
}
