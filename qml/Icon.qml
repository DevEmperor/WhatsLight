import QtQuick
import QtQuick.Controls.impl

// Single-colour icon from icons/<name>.svg
IconImage {
    required property string iconName
    property int size: 24

    source: iconName ? Qt.resolvedUrl("../icons/" + iconName + ".svg") : ""
    sourceSize: Qt.size(size, size)
    color: Theme.contentDim
}
