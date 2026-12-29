import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// A month to choose a day from. A click on its name offers the other months and years. The arrow keys go from day to
// day, page up and down from month to month, with Shift from year to year.
Popup {
    id: picker

    property date chosen: new Date()
    property var earliest: null
    property var latest: null
    property int month: chosen.getMonth()
    property int year: chosen.getFullYear()
    property bool months: false     // the months of a year instead of the days of a month
    property date at: chosen        // where the keys are
    property bool keyed: false      // since a key was pressed
    signal picked(date day)

    function start(day) { return new Date(day.getFullYear(), day.getMonth(), day.getDate()) }
    function turn(step) {
        const first = new Date(year, month + step, 1)
        month = first.getMonth()
        year = first.getFullYear()
        keyed = false
    }
    function same(a, b) { return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate() }
    function allowed(day) { return (!earliest || day >= start(earliest)) && (!latest || day <= latest) }
    // Whether a month has a day that can be chosen
    function reaches(month) {
        return (!earliest || new Date(year, month + 1, 0) >= start(earliest)) && (!latest || new Date(year, month, 1) <= latest)
    }
    function choose(day) {
        chosen = day
        picked(day)
        close()
    }
    // In a shorter month the last day stands for a later one
    function walk(days, step) {
        // After a click on another month the keys go on from there
        const from = at.getMonth() === month && at.getFullYear() === year ? at : new Date(year, month, 1)
        const last = new Date(from.getFullYear(), from.getMonth() + step + 1, 0).getDate()
        let next = new Date(from.getFullYear(), from.getMonth() + step, Math.min(from.getDate(), last) + days)
        if (earliest && next < start(earliest))
            next = start(earliest)
        if (latest && next > latest)
            next = start(latest)
        at = next
        month = next.getMonth()
        year = next.getFullYear()
        keyed = true
    }

    onAboutToShow: {
        month = chosen.getMonth()
        year = chosen.getFullYear()
        at = chosen
        keyed = months = false
    }
    onOpened: page.forceActiveFocus()
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    focus: true
    padding: 14
    width: 316
    background: Card {}

    // One field of the grid
    component Cell: Item {
        id: cell
        property string label
        property string name: label
        property bool current: false    // chosen
        property bool under: false      // where the keys are
        property bool now: false        // today, this month
        signal clicked()
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: name
        Accessible.selected: current
        Accessible.onPressAction: clicked()
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle {
            anchors.centerIn: parent
            width: Math.max(34, words.implicitWidth + 24)
            height: 34
            radius: 17
            color: cell.current ? Theme.accent : cell.enabled && (cellHover.hovered || cell.activeFocus || cell.under) ? Theme.surfaceHighlight : "transparent"
            border { width: cell.under || cell.activeFocus ? 2 : 0; color: Theme.link }
        }
        Label {
            id: words
            anchors.centerIn: parent
            text: cell.label
            size: 14
            strong: cell.now
            color: cell.current ? Theme.contentOnAccent : !cell.enabled ? Theme.contentDisabled : cell.now ? Theme.link : Theme.content
        }
        HoverHandler { id: cellHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: cell.clicked() }
    }

    contentItem: Column {
        id: page
        spacing: 6
        Accessible.role: Accessible.Grouping
        Accessible.name: qsTr("Choose a day")
        Keys.onPressed: event => {
            const step = event.modifiers & Qt.ShiftModifier ? 12 : 1
            const ways = picker.months ? { [Qt.Key_Left]: [0, -1], [Qt.Key_Right]: [0, 1], [Qt.Key_Up]: [0, -3], [Qt.Key_Down]: [0, 3], [Qt.Key_PageUp]: [0, -12], [Qt.Key_PageDown]: [0, 12] }
                                       : { [Qt.Key_Left]: [-1, 0], [Qt.Key_Right]: [1, 0], [Qt.Key_Up]: [-7, 0], [Qt.Key_Down]: [7, 0], [Qt.Key_PageUp]: [0, -step], [Qt.Key_PageDown]: [0, step] }
            const way = ways[event.key]
            const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
            event.accepted = !!way || enter
            if (way) {
                picker.walk(way[0], way[1])
                page.forceActiveFocus()
                if (Desktop.readAloud)
                    page.Accessible.announce(picker.at.toLocaleDateString(Ui.locale, picker.months ? qsTr("MMMM yyyy", "date format") : qsTr("dddd, d MMMM yyyy", "date format")))
            } else if (enter && picker.months) {
                picker.months = false
            } else if (enter && picker.allowed(picker.at)) {
                picker.choose(picker.at)
            }
        }

        Item {
            width: parent.width
            height: 36
            IconButton {
                width: 36
                height: 36
                iconName: "chevron-left"
                hint: picker.months ? qsTr("Previous year") : qsTr("Previous month")
                onClicked: picker.turn(picker.months ? -12 : -1)
            }
            Rectangle {
                anchors.centerIn: parent
                width: title.width + 28
                height: 32
                radius: 16
                color: titleHover.hovered || activeFocus ? Theme.surfaceHighlight : "transparent"
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: title.text
                Accessible.description: picker.months ? qsTr("Back to the days") : qsTr("Choose month and year")
                Accessible.onPressAction: turnOver()
                Keys.onReturnPressed: turnOver()
                Keys.onSpacePressed: turnOver()
                function turnOver() { picker.months = !picker.months; picker.keyed = false }
                Label { id: title; anchors.centerIn: parent; text: picker.months ? picker.year : Ui.locale.standaloneMonthName(picker.month) + " " + picker.year; size: 15; strong: true }
                HoverHandler { id: titleHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: parent.turnOver() }
            }
            IconButton {
                anchors.right: parent.right
                width: 36
                height: 36
                iconName: "chevron-right"
                hint: picker.months ? qsTr("Next year") : qsTr("Next month")
                onClicked: picker.turn(picker.months ? 12 : 1)
            }
        }
        DayOfWeekRow {
            width: parent.width
            visible: !picker.months
            locale: Ui.locale
            delegate: Label { required property string shortName; text: shortName; size: 12; dim: true; horizontalAlignment: Text.AlignHCenter }
        }
        MonthGrid {
            id: grid
            width: parent.width
            height: 228
            visible: !picker.months
            month: picker.month
            year: picker.year
            locale: Ui.locale
            delegate: Cell {
                required property var model
                // The grid counts days in UTC
                readonly property date day: new Date(model.year, model.month, model.day)
                // Out of sight, but in its place, or the others would move to the wrong day of the week
                readonly property bool inside: model.month === grid.month
                opacity: inside ? 1 : 0
                Accessible.ignored: !inside
                enabled: inside && picker.allowed(day)
                label: model.day
                name: day.toLocaleDateString(Ui.locale, qsTr("dddd, d MMMM yyyy", "date format"))
                now: model.today
                current: inside && picker.same(day, picker.chosen)
                under: inside && picker.keyed && picker.same(day, picker.at)
                onClicked: picker.choose(day)
            }
        }
        Grid {
            width: parent.width
            // As high as the days, so nothing moves
            height: grid.height + 26
            visible: picker.months
            columns: 3
            Repeater {
                model: 12
                Cell {
                    required property int index
                    readonly property date today: new Date()
                    width: parent.width / 3
                    height: parent.height / 4
                    enabled: picker.reaches(index)
                    label: Ui.locale.standaloneMonthName(index, Locale.ShortFormat)
                    name: Ui.locale.standaloneMonthName(index) + " " + picker.year
                    now: today.getMonth() === index && today.getFullYear() === picker.year
                    current: picker.chosen.getMonth() === index && picker.chosen.getFullYear() === picker.year
                    under: picker.keyed && picker.at.getMonth() === index && picker.at.getFullYear() === picker.year
                    onClicked: { picker.month = index; picker.keyed = picker.months = false; page.forceActiveFocus() }
                }
            }
        }
    }
}
