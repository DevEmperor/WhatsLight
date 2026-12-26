import QtQuick
import WhatsLight

Bubble {
    id: row

    readonly property var file: message.extra
    readonly property bool hasCaption: message.text.length > 0
    readonly property bool here: message.media.length > 0
    readonly property string details: {
        const parts = []
        if (file.pages)
            parts.push(file.pages === 1 ? qsTr("1 page") : qsTr("%1 pages").arg(file.pages))
        if (file.ending)
            parts.push(file.ending)
        if (file.size)
            parts.push(file.size)
        return parts.join(" • ")
    }

    paddingTop: 3
    paddingRight: 3
    paddingBottom: hasCaption ? 8 : 22
    paddingLeft: 3
    pictureCorner: cardTop > 0
    boxCorner: cardTop === 0
    contentWidth: Math.min(maximumContentWidth, 330)
    contentHeight: cardTop + 62 + (hasCaption ? 6 + caption.implicitHeight : 0)

    // The upper part of the first page
    readonly property int cardTop: message.thumbnail ? 118 : 0
    Lazy {
        width: parent.width
        height: 124
        wanted: row.cardTop > 0
        sourceComponent: Image {
            source: Pictures.page(row.message.thumbnail, Math.round(6 * Screen.devicePixelRatio))
            sourceSize: Qt.size(Math.round(width * Screen.devicePixelRatio), Math.round(height * Screen.devicePixelRatio))
            asynchronous: true
        }
    }
    Rectangle {
        y: row.cardTop
        width: parent.width
        height: 62
        radius: 6
        Accessible.role: Accessible.Button
        Accessible.name: row.here ? qsTr("Open %1").arg(row.file.name || qsTr("Document")) : qsTr("Download %1").arg(row.file.name || qsTr("Document"))
        Accessible.onPressAction: Core.send({ do: row.here ? "open" : "download", message: row.message.messageId })
        color: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming

        Rectangle { anchors.fill: parent; radius: parent.radius; color: Theme.bubbleOverlay }
        Rectangle {
            x: 12
            y: 14
            width: 28
            height: 34
            radius: 4
            color: {
                switch (row.file.ending) {
                case "PDF": return "#e5484d"
                case "DOC": case "DOCX": case "ODT": case "RTF": return "#2f6fde"
                case "XLS": case "XLSX": case "ODS": case "CSV": return "#1d9a5b"
                case "PPT": case "PPTX": case "ODP": return "#e2703a"
                case "ZIP": case "RAR": case "7Z": case "GZ": return "#b8893b"
                }
                return Theme.dark ? "#6b7175" : "#8b949a"
            }
            Label { anchors.centerIn: parent; text: row.file.ending || ""; size: 9; strong: true; color: "white" }
        }
        Column {
            x: 52
            width: parent.width - x - 56
            anchors.verticalCenter: parent.verticalCenter
            spacing: 1
            Label { width: parent.width; text: row.file.name || qsTr("Document"); size: 14.2; elide: Text.ElideMiddle }
            Label { width: parent.width; text: row.message.mediaState === "asking" ? qsTr("Asking your phone…") : row.message.mediaError || row.details; size: 12; color: row.message.mediaError ? Theme.negative : Theme.contentDim }
        }
        TransferButton {
            anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
            here: row.here
            onPicture: false
            state_: row.message.mediaState
            error: row.message.mediaError
            percent: row.message.percent
            onDownload: Core.send({ do: "download", message: row.message.messageId })
        }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler {
            onTapped: Core.send({ do: row.here ? "open" : "download", message: row.message.messageId })
        }
    }
    BodyText {
        id: caption
        x: 6
        y: row.cardTop + 68
        width: parent.width - 10
        height: implicitHeight
        visible: row.hasCaption
        message: row.message
        maximumWidth: row.contentWidth - 10
        metaWidth: row.metaWidth
    }
}
