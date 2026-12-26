import QtQuick
import QtQuick.Controls.impl

// Single-colour icon from icons/<name>.svg
IconImage {
    required property string iconName
    property int size: 24

    source: iconName ? Qt.resolvedUrl("../icons/" + iconName + ".svg") : ""
    sourceSize: Qt.size(size, size)
    color: Theme.contentDim
    // Drawn for exactly its pixels, so it stays sharp between two of them. Only a turning one needs to be smoothed.
    smooth: rotation % 180 !== 0
}
