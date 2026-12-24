import QtQuick

// Part of a message that few messages have. It is created on first use and then stays, because rows are reused.
Loader {
    property bool wanted: false

    active: false
    visible: wanted
    onWantedChanged: if (wanted) active = true
    Component.onCompleted: if (wanted) active = true
}
