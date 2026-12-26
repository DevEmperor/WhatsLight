import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// A month to choose a day from
Popup {
    id: picker

    property date chosen: new Date()
    property var earliest: null
    property var latest: null
    property int month: chosen.getMonth()
    property int year: chosen.getFullYear()
    signal picked(date day)

    function turn(step) {
        const first = new Date(year, month + step, 1)
        month = first.getMonth()
        year = first.getFullYear()
    }
    function same(a, b) { return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate() }
    function allowed(day) {
        const start = date => new Date(date.getFullYear(), date.getMonth(), date.getDate())
        return (!earliest || day >= start(earliest)) && (!latest || day <= latest)
    }

    onAboutToShow: { month = chosen.getMonth(); year = chosen.getFullYear() }
    onVisibleChanged: Ui.covers += visible ? 1 : -1
    padding: 14
    width: 316
    background: Card {}
    contentItem: Column {
        spacing: 6
        Item {
            width: parent.width
            height: 36
            IconButton { width: 36; height: 36; iconName: "chevron-left"; hint: qsTr("Previous month"); onClicked: picker.turn(-1) }
            Label { anchors.centerIn: parent; text: Ui.locale.standaloneMonthName(picker.month) + " " + picker.year; size: 15; strong: true }
            IconButton { anchors.right: parent.right; width: 36; height: 36; iconName: "chevron-right"; hint: qsTr("Next month"); onClicked: picker.turn(1) }
        }
        DayOfWeekRow {
            width: parent.width
            locale: Ui.locale
            delegate: Label { required property string shortName; text: shortName; size: 12; dim: true; horizontalAlignment: Text.AlignHCenter }
        }
        MonthGrid {
            id: grid
            width: parent.width
            height: 228
            month: picker.month
            year: picker.year
            locale: Ui.locale
            delegate: Item {
                id: cell
                required property var model
                // The grid counts days in UTC
                readonly property date day: new Date(model.year, model.month, model.day)
                readonly property bool current: model.month === grid.month
                readonly property bool chosen: current && picker.same(day, picker.chosen)
                enabled: current && picker.allowed(day)
                visible: current
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: day.toLocaleDateString(Ui.locale, "dddd, d MMMM yyyy")
                Accessible.selected: chosen
                Accessible.onPressAction: choose()
                Keys.onReturnPressed: choose()
                Keys.onSpacePressed: choose()
                function choose() { picker.chosen = day; picker.picked(day); picker.close() }
                Rectangle {
                    anchors.centerIn: parent
                    width: 34
                    height: 34
                    radius: 17
                    color: cell.chosen ? Theme.accent : cellHover.hovered || cell.activeFocus ? Theme.surfaceHighlight : "transparent"
                }
                Label {
                    anchors.centerIn: parent
                    visible: cell.current
                    text: cell.model.day
                    size: 14
                    strong: cell.model.today
                    color: cell.chosen ? Theme.contentOnAccent : !cell.enabled ? Theme.contentDisabled : cell.model.today ? Theme.link : Theme.content
                }
                HoverHandler { id: cellHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: cell.choose() }
            }
        }
    }
}
