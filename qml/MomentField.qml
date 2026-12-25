import QtQuick
import WhatsLight

// Day and time
Item {
    id: field

    property string title
    property date day: new Date()
    property string clock: "12:00"
    property bool past: false // whether a moment that is over may be chosen
    readonly property var parts: clock.match(/^\s*([01]?\d|2[0-3])[:.]([0-5]\d)\s*$/)
    // Seconds since 1970, 0 without a time
    readonly property int seconds: parts ? Math.floor(new Date(day.getFullYear(), day.getMonth(), day.getDate(), Number(parts[1]), Number(parts[2])).getTime() / 1000) : 0
    readonly property bool valid: seconds > 0 && (past || seconds > Date.now() / 1000)

    function set(seconds) {
        const moment = new Date(seconds * 1000)
        day = moment
        clock = String(moment.getHours()).padStart(2, "0") + ":" + String(moment.getMinutes()).padStart(2, "0")
        time.text = clock
    }

    width: parent ? parent.width : 0
    height: title ? 64 : 42

    Label { visible: text; text: field.title; size: 13; dim: true }
    Item {
        anchors { left: parent.left; right: time.left; rightMargin: 20; bottom: parent.bottom }
        height: 40
        Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "calendar"; size: 20; color: Theme.contentDim }
        Label { x: 32; anchors.verticalCenter: parent.verticalCenter; text: field.day.toLocaleDateString(Ui.locale, "ddd, d MMMM yyyy"); size: 15.5 }
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: Theme.outline }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: { days.chosen = field.day; days.open() } }
        DayPicker { id: days; y: 44; earliest: field.past ? null : new Date(); onPicked: day => field.day = day }
    }
    LineField {
        id: time
        anchors { right: parent.right; bottom: parent.bottom }
        width: 90
        text: field.clock
        wrong: !field.valid
        horizontalAlignment: TextInput.AlignHCenter
        inputMethodHints: Qt.ImhTime
        onTextEdited: field.clock = text
    }
}
