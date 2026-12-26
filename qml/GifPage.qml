import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// GIFs from KLIPY and the ones that were kept
Item {
    id: page

    signal chosen(string id)
    property bool onlyKept: false
    readonly property var gifs: Core.state.gifs || ({ found: [] })
    readonly property var kept: Ui.settings ? Ui.settings.gifs || [] : []
    function isKept(id) { return kept.some(gif => gif.id === id) }

    SearchField {
        id: search
        anchors { left: parent.left; right: star.left; top: parent.top; margins: 10; rightMargin: 6 }
        // KLIPY wants its name here
        placeholderText: qsTr("Search KLIPY")
        onTextChanged: { page.onlyKept = false; timer.restart() }
        Timer { id: timer; interval: 350; onTriggered: Core.send({ do: "search_gifs", query: search.text }) }
    }
    IconButton {
        id: star
        anchors { right: parent.right; rightMargin: 8; verticalCenter: search.verticalCenter }
        iconName: page.onlyKept ? "star-filled" : "star"
        hint: page.onlyKept ? qsTr("All GIFs") : qsTr("Favorite GIFs")
        onClicked: page.onlyKept = !page.onlyKept
    }
    GridView {
        id: grid
        anchors { top: search.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 10 }
        clip: true
        cellWidth: Math.floor(width / Math.max(2, Math.floor(width / 190)))
        cellHeight: 130
        model: page.onlyKept ? page.kept : page.gifs.found || []
        boundsBehavior: Flickable.StopAtBounds
        Controls.ScrollBar.vertical: ThinScrollBar {}
        SmoothScroll { target: grid }
        delegate: Item {
            id: gif
            required property var modelData
            readonly property bool favorite: page.isKept(modelData.id)
            function keep() { Core.send({ do: "keep_gif", id: gif.modelData.id, on: !gif.favorite }) }
            width: grid.cellWidth
            height: 130
            Accessible.role: Accessible.Button
            Accessible.name: modelData.title || qsTr("GIF")
            Accessible.onPressAction: page.chosen(modelData.id)
            Rectangle { anchors { fill: parent; rightMargin: 6; bottomMargin: 6 } radius: 8; color: Theme.bubbleOverlay }
            Image {
                anchors { fill: parent; rightMargin: 6; bottomMargin: 6 }
                source: Pictures.file(gif.modelData.still || "", Math.round(8 * Screen.devicePixelRatio))
                sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
                asynchronous: true
            }
            Loader {
                anchors { fill: parent; rightMargin: 6; bottomMargin: 6 }
                active: hover.hovered && !!gif.modelData.animated
                sourceComponent: InlineVideo { path: gif.modelData.animated; radius: 8 }
            }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) Core.send({ do: "gif_preview", id: gif.modelData.id }) }
            TapHandler { onTapped: point => { if (point.position.x < gif.width - 42 || point.position.y > 38) page.chosen(gif.modelData.id) } }
            IconButton {
                anchors { right: parent.right; rightMargin: 10; top: parent.top; topMargin: 4 }
                visible: hover.hovered || gif.favorite
                width: 30
                height: 30
                iconSize: 18
                fill: Qt.rgba(0, 0, 0, 0.5)
                tint: "white"
                iconName: gif.favorite ? "star-filled" : "star"
                hint: gif.favorite ? qsTr("Remove from favorites") : qsTr("Add to favorites")
                onClicked: gif.keep()
            }
        }
        onAtYEndChanged: if (atYEnd && count && !page.onlyKept && page.gifs.more) Core.send({ do: "search_gifs", query: search.text, more: true })
    }
    EmptyNote {
        readonly property bool keyless: !page.onlyKept && !page.gifs.waiting && ["key", "wrong key"].includes(page.gifs.error)
        // Title and text
        readonly property var words: page.onlyKept ? [qsTr("No favorite GIFs yet"), qsTr("Star a GIF to find it here")]
            : page.gifs.waiting ? [qsTr("Searching"), ""]
            : page.gifs.error === "key" ? [qsTr("Search for GIFs"), qsTr("GIFs come from KLIPY and need a free key")]
            : page.gifs.error === "wrong key" ? [qsTr("KLIPY does not know this key"), qsTr("Compare it with the one in your KLIPY account")]
            : page.gifs.error ? [qsTr("The search does not work"), page.gifs.error] : [qsTr("No GIFs found"), qsTr("Try another word")]
        anchors.fill: grid
        visible: !grid.count
        iconName: "gif"
        title: words[0]
        text: words[1]
        action: keyless ? qsTr("Enter key") : ""
        onClicked: Ui.askGifKey()
    }
}
