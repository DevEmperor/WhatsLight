import QtQuick
import WhatsLight

// Everybody in a group call as tiles of the same size, or one of them big with the others beside or below
Item {
    id: stage

    property var people: []
    property string pinned
    // Whoever shares their screen is what the others want to see
    readonly property var sharing: people.find(person => person.screen && !person.own)
    readonly property string big: people.some(person => person.id === pinned) ? pinned : pinned === "none" || !sharing ? "" : sharing.id
    readonly property int spacing: 8

    onSharingChanged: if (!sharing && pinned === "none") pinned = ""

    // {x, y, width, height} for the one at this place
    function place(index) {
        const count = people.length
        const area = Qt.size(width, height)
        if (big && count > 1) {
            const at = people.findIndex(person => person.id === big)
            const beside = area.width > area.height
            const strip = beside ? Math.max(120, Math.min(200, area.width * 0.22)) : Math.max(90, Math.min(140, area.height * 0.2))
            if (index === at)
                return beside ? Qt.rect(0, 0, area.width - strip - spacing, area.height) : Qt.rect(0, 0, area.width, area.height - strip - spacing)
            const place = index < at ? index : index - 1
            const length = ((beside ? area.height : area.width) - (count - 2) * spacing) / (count - 1)
            const side = Math.min(length, beside ? strip * 0.75 : strip * 1.33)
            return beside ? Qt.rect(area.width - strip, place * (side + spacing), strip, side)
                          : Qt.rect(place * (side + spacing), area.height - strip, side, strip)
        }
        // As many columns as give the biggest tiles
        let best = { columns: 1, size: 0 }
        for (let columns = 1; columns <= count; ++columns) {
            const lines = Math.ceil(count / columns)
            const size = Math.min((area.width - (columns - 1) * spacing) / columns, ((area.height - (lines - 1) * spacing) / lines) * 1.5)
            if (size > best.size)
                best = { columns: columns, size: size }
        }
        const lines = Math.ceil(count / best.columns)
        const wide = (area.width - (best.columns - 1) * spacing) / best.columns
        const high = (area.height - (lines - 1) * spacing) / lines
        const line = Math.floor(index / best.columns)
        // The last line stands in the middle if it is not full
        const missing = line === lines - 1 ? lines * best.columns - count : 0
        return Qt.rect((index % best.columns) * (wide + spacing) + missing * (wide + spacing) / 2, line * (high + spacing), wide, high)
    }

    Repeater {
        model: stage.people.length
        CallTile {
            id: tile
            required property int index
            readonly property rect at: stage.people.length > index && stage.width > 0 ? stage.place(index) : Qt.rect(0, 0, 0, 0)
            x: at.x
            y: at.y
            width: Math.max(0, at.width)
            height: Math.max(0, at.height)
            person: stage.people[index] || ({})
            pinned: stage.big !== "" && stage.big === person.id
            onChosen: stage.pinned = pinned ? "none" : person.id
            Behavior on x { NumberAnimation { duration: Theme.time(160); easing.type: Easing.OutCubic } }
            Behavior on y { NumberAnimation { duration: Theme.time(160); easing.type: Easing.OutCubic } }
        }
    }
}
