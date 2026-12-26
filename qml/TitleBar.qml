import QtQuick
import WhatsLight

// A title bar in the colours of WhatsLight, for windows without the frame of the system
Rectangle {
    id: bar

    required property Window frame
    readonly property bool large: frame.visibility === Window.Maximized
    readonly property bool inUse: frame.active

    height: 34
    color: Theme.navBar
    Accessible.role: Accessible.TitleBar
    Accessible.name: frame.title

    component Control: Item {
        id: control
        property alias iconName: symbol.iconName
        property string text
        property bool closes: false
        signal clicked()
        width: 44
        height: bar.height
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: clicked()
        Rectangle { anchors.fill: parent; visible: hover.hovered; color: control.closes ? "#e5484d" : Theme.surfaceHighlight }
        Icon { id: symbol; anchors.centerIn: parent; size: 19; color: control.closes && hover.hovered ? "white" : bar.inUse ? Theme.content : Theme.contentDim }
        HoverHandler { id: hover }
        TapHandler { gesturePolicy: TapHandler.WithinBounds; onTapped: control.clicked() }
    }

    DragHandler { target: null; onActiveChanged: if (active) bar.frame.startSystemMove() }
    TapHandler { onDoubleTapped: bar.toggle() }
    function toggle() { large ? frame.showNormal() : frame.showMaximized() }

    Image { x: 14; anchors.verticalCenter: parent.verticalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(18, 18) }
    Label { x: 42; anchors.verticalCenter: parent.verticalCenter; text: bar.frame.title; size: 13; color: bar.inUse ? Theme.content : Theme.contentDim }
    Row {
        anchors.right: parent.right
        Control { iconName: "window-minimize"; text: qsTr("Minimize"); onClicked: bar.frame.showMinimized() }
        Control { iconName: bar.large ? "window-restore" : "window-maximize"; text: bar.large ? qsTr("Restore") : qsTr("Maximize"); onClicked: bar.toggle() }
        Control { iconName: "close"; closes: true; text: qsTr("Close"); onClicked: bar.frame.close() }
    }
}
