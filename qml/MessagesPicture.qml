import QtQuick
import WhatsLight

// Several messages in one picture, as they look in the chat. They are laid out once more beside the window, where nobody
// sees them, and are gone when the picture is done.
Loader {
    id: maker

    property var ids: []
    // Gets the result of the grab
    property var done: null

    // WhatsApp makes larger pictures smaller, and nobody could read them any more
    readonly property int most: 4096

    function make(messages, run) {
        ids = messages
        done = run
        active = false
        active = true
    }
    function finish(result) {
        const run = done
        done = null
        active = false
        if (result)
            run(result)
    }

    active: false
    sourceComponent: Item {
        id: sheet

        property int tries: 0
        property real before: -1
        property bool sharp: false
        readonly property real ratio: Math.min(2, maker.most / height)
        readonly property real pixels: Desktop.pixels(Window.window)

        function take() { some.take(Core.timeline, maker.ids, Ui.locale, qsTr("d MMMM yyyy", "date format")) }
        // Everything is drawn for the size it has in the picture, not for the one on the screen
        function sharpen(item) {
            if (item.renderType !== undefined)
                item.renderType = Text.CurveRendering
            if (item.sharpness !== undefined)
                item.sharpness = ratio
            // The size of an icon follows that of its source
            if (item.iconName !== undefined && item.sourceSize !== undefined) {
                const more = ratio / pixels
                item.width = item.width
                item.height = item.height
                item.smooth = true
                item.sourceSize = Qt.size(item.sourceSize.width * more, item.sourceSize.height * more)
            }
            for (const child of item.children)
                sharpen(child)
        }
        function loads(item) {
            return item.visible && (item.source !== undefined && item.status === Image.Loading || Array.from(item.children).some(loads))
        }
        function grab() {
            clock.stop()
            if (!some.count || height > maker.most) {
                Ui.toast(some.count ? qsTr("That is too much for one picture. Choose fewer messages.") : qsTr("The picture could not be made"), true)
                return maker.finish(null)
            }
            // The size counts in those of the page as well
            const wanted = Qt.size(Math.round(width * ratio / pixels), Math.round(height * ratio / pixels))
            if (!sheet.grabToImage(result => maker.finish(result), wanted))
                maker.finish(null)
        }

        width: 520
        height: list.height

        Wallpaper {
            anchors.fill: parent
            ground: Theme.wallpaper
            pattern: Theme.wallpaperPattern
            picture: Theme.wallpaperPicture ? Theme.chatWallpaper : ""
            doodles: !!Ui.settings && Ui.settings.doodles
            dark: Theme.dark
        }
        MessageList {
            id: list
            width: parent.width
            height: Math.max(1, contentHeight)
            topMargin: 14
            bottomMargin: 4
            source: Excerpt { id: some }
        }
        Component.onCompleted: {
            take()
            for (const id of some.folded)
                Core.send({ do: "unfold", message: id })
        }
        // The rest of long messages, the heights and the pictures come one after the other
        Timer {
            id: clock
            interval: 60
            repeat: true
            running: true
            onTriggered: {
                if (++sheet.tries > 80)
                    return sheet.grab()
                if (some.folded.length && sheet.tries < 25)
                    return sheet.take()
                if (sheet.before === sheet.height && !sheet.loads(sheet)) {
                    if (sheet.sharp)
                        return sheet.grab()
                    sheet.sharpen(sheet)
                    sheet.sharp = true
                }
                sheet.before = sheet.height
            }
        }
    }
}
