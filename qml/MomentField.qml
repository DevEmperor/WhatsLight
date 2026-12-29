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
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: [field.title, field.day.toLocaleDateString(Ui.locale, qsTr("dddd, d MMMM yyyy", "date format"))].filter(part => part).join(", ")
        Accessible.onPressAction: choose()
        Keys.onReturnPressed: choose()
        Keys.onSpacePressed: choose()
        function choose() { days.chosen = field.day; days.open() }
        Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "calendar"; size: 20; color: parent.activeFocus ? Theme.accent : Theme.contentDim }
        Label { x: 32; anchors.verticalCenter: parent.verticalCenter; text: field.day.toLocaleDateString(Ui.locale, qsTr("ddd, d MMMM yyyy", "date format")); size: 15.5 }
        Divider { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } color: Theme.outline }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: parent.choose() }
        DayPicker { id: days; y: 44; earliest: field.past ? null : new Date(); onPicked: day => field.day = day }
    }
    LineField {
        id: time
        anchors { right: parent.right; bottom: parent.bottom }
        width: 90
        text: field.clock
        wrong: !field.valid
        Accessible.name: qsTr("Time")
        horizontalAlignment: TextInput.AlignHCenter
        inputMethodHints: Qt.ImhTime
        onTextEdited: field.clock = text
    }
}
