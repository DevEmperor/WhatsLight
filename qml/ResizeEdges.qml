import QtQuick
import WhatsLight

// The edges a window without the frame of the system is resized with
Item {
    id: edges

    required property Window frame

    component Edge: MouseArea {
        property int side
        acceptedButtons: Qt.LeftButton
        cursorShape: side === Qt.LeftEdge || side === Qt.RightEdge ? Qt.SizeHorCursor
                     : side === Qt.TopEdge || side === Qt.BottomEdge ? Qt.SizeVerCursor
                     : side === (Qt.TopEdge | Qt.LeftEdge) || side === (Qt.BottomEdge | Qt.RightEdge) ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
        onPressed: edges.frame.startSystemResize(side)
    }
    Edge { side: Qt.LeftEdge; width: 5; height: parent.height }
    Edge { side: Qt.RightEdge; width: 5; height: parent.height; anchors.right: parent.right }
    Edge { side: Qt.TopEdge; height: 5; width: parent.width }
    Edge { side: Qt.BottomEdge; height: 5; width: parent.width; anchors.bottom: parent.bottom }
    Edge { side: Qt.TopEdge | Qt.LeftEdge; width: 12; height: 8 }
    Edge { side: Qt.TopEdge | Qt.RightEdge; width: 12; height: 8; anchors.right: parent.right }
    Edge { side: Qt.BottomEdge | Qt.LeftEdge; width: 12; height: 12; anchors.bottom: parent.bottom }
    Edge { side: Qt.BottomEdge | Qt.RightEdge; width: 12; height: 12; anchors { right: parent.right; bottom: parent.bottom } }
}
