import QtQuick
import WhatsLight

// How a channel of ours is doing: people reached, followers won and lost day by day, and where they live
Column {
    id: insights

    property var known: null // {reached, net, days: [{day, follows, unfollows}], countries: [{code, share}]}
    readonly property var days: known ? known.days : []
    readonly property int most: Math.max(1, ...days.map(day => day.follows))
    readonly property int least: Math.max(0, ...days.map(day => day.unfollows))

    visible: known !== null
    bottomPadding: 10

    component Total: Rectangle {
        property alias number: total.text
        property alias words: meaning.text
        width: (insights.width - 52 - 10) / 2
        height: 74
        radius: 12
        color: Theme.surfaceEmphasized
        Accessible.role: Accessible.StaticText
        Accessible.name: words + " " + number
        Label { id: total; x: 14; y: 11; width: parent.width - 28; size: 22; strong: true }
        Label { id: meaning; x: 14; y: 44; width: parent.width - 28; size: 13; dim: true }
    }

    SettingTitle { text: qsTr("Insights for the last 30 days") }
    Row {
        x: 26
        spacing: 10
        Total { number: insights.known ? insights.known.reached : ""; words: qsTr("Accounts reached") }
        Total { number: insights.known ? insights.known.net : ""; words: qsTr("Net follows") }
    }

    Label { x: 26; topPadding: 18; bottomPadding: 8; visible: chart.visible; text: qsTr("Growth"); size: 13; dim: true }
    Item {
        id: chart
        readonly property real unit: height / (insights.most + insights.least)
        x: 26
        width: parent.width - 52
        height: 84
        visible: insights.days.length > 1
        Rectangle { y: Math.round(insights.most * chart.unit); width: parent.width; height: 1; color: Theme.divider }
        Row {
            anchors.fill: parent
            Repeater {
                model: insights.days
                Item {
                    id: day
                    required property var modelData
                    width: chart.width / insights.days.length
                    height: chart.height
                    Accessible.role: Accessible.StaticText
                    Accessible.name: note.text
                    Rectangle {
                        x: 1
                        width: parent.width - 2
                        height: Math.round(day.modelData.follows * chart.unit)
                        y: Math.round(insights.most * chart.unit) - height
                        radius: 2
                        color: Theme.accent
                        opacity: over.hovered ? 1 : 0.8
                    }
                    Rectangle {
                        x: 1
                        width: parent.width - 2
                        height: Math.round(day.modelData.unfollows * chart.unit)
                        y: Math.round(insights.most * chart.unit) + 1
                        radius: 2
                        color: Theme.negative
                        opacity: over.hovered ? 1 : 0.8
                    }
                    HoverHandler { id: over }
                    Hint { id: note; shown: over.hovered; text: qsTr("%1: %2 follows, %3 unfollows").arg(day.modelData.day).arg(day.modelData.follows).arg(day.modelData.unfollows) }
                }
            }
        }
    }

    Label { x: 26; topPadding: 18; bottomPadding: 4; visible: places.count > 0; text: qsTr("Accounts reached by country"); size: 13; dim: true }
    Repeater {
        id: places
        model: insights.known ? insights.known.countries : []
        Item {
            id: place
            required property var modelData
            readonly property string percent: qsTr("%1 %").arg(Math.max(1, Math.round(modelData.share * 100)))
            x: 26
            width: insights.width - 52
            height: 38
            Accessible.role: Accessible.StaticText
            Accessible.name: country.text + " " + percent
            Label { id: country; y: 4; width: parent.width - 60; text: Desktop.country(place.modelData.code); size: 14.5 }
            Label { y: 4; anchors.right: parent.right; text: place.percent; size: 14.5; dim: true }
            Rectangle { y: 28; width: parent.width; height: 4; radius: 2; color: Theme.surfaceEmphasized }
            Rectangle { y: 28; width: Math.max(4, parent.width * Math.min(1, place.modelData.share)); height: 4; radius: 2; color: Theme.accent }
        }
    }
}
