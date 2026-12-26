import QtQuick
import WhatsLight

// What a business says about itself: description, category, opening hours, address, mail and websites
Column {
    id: info

    property var business: null
    property bool open: false // the hours of the whole week
    readonly property var hours: business ? business.hours || [] : []
    readonly property int today: (new Date().getDay() + 6) % 7

    visible: !!business

    component Line: Item {
        id: line
        property string iconName
        property string text
        property bool link: false
        signal clicked()
        width: parent ? parent.width : 0
        height: words.implicitHeight + 24
        visible: text !== ""
        activeFocusOnTab: link
        Accessible.role: link ? Accessible.Link : Accessible.StaticText
        Accessible.name: text
        Accessible.onPressAction: if (link) clicked()
        Keys.onReturnPressed: clicked()
        Icon { x: 26; y: 12; iconName: line.iconName; size: 22 }
        Label { id: words; x: 70; y: 12; width: parent.width - x - 26; text: line.text; size: 15; color: line.link ? Theme.link : Theme.content; wrapMode: Text.Wrap; elide: Text.ElideNone }
        HoverHandler { enabled: line.link; cursorShape: Qt.PointingHandCursor }
        TapHandler { enabled: line.link; onTapped: line.clicked() }
    }

    Rectangle { width: parent.width; height: 10; color: Theme.dark ? "#101111" : Theme.surfaceEmphasized }
    Label { x: 26; topPadding: 14; bottomPadding: 4; text: qsTr("Business account"); size: 14; strong: true; color: Theme.link }
    Line { iconName: "storefront"; text: info.business ? info.business.text || "" : "" }
    Line { iconName: "tag"; text: info.business ? (info.business.categories || []).join(", ") : "" }
    Line {
        iconName: "location"
        text: info.business ? info.business.address || "" : ""
        link: true
        onClicked: Core.send({ do: "open_link", link: "https://www.openstreetmap.org/search?query=" + encodeURIComponent(text) })
    }

    Item {
        width: parent.width
        height: 46
        visible: info.hours.length > 0
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: info.hours.length ? qsTr("Today: %1").arg(info.hours[info.today].text) : ""
        Accessible.onPressAction: info.open = !info.open
        Keys.onReturnPressed: info.open = !info.open
        Icon { x: 26; anchors.verticalCenter: parent.verticalCenter; iconName: "schedule"; size: 22 }
        Label { x: 70; width: parent.width - x - 60; anchors.verticalCenter: parent.verticalCenter; text: info.hours.length ? qsTr("Today: %1").arg(info.hours[info.today].text) : ""; size: 15 }
        Icon { anchors { right: parent.right; rightMargin: 22; verticalCenter: parent.verticalCenter } iconName: "chevron-down"; size: 22; rotation: info.open ? 180 : 0 }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: info.open = !info.open }
    }
    Repeater {
        model: info.open ? info.hours : []
        Item {
            id: day
            required property var modelData
            required property int index
            width: info.width
            height: 28
            Label { x: 70; anchors.verticalCenter: parent.verticalCenter; text: day.modelData.day; size: 14; strong: day.index === info.today }
            Label { x: 180; width: parent.width - x - 26; anchors.verticalCenter: parent.verticalCenter; text: day.modelData.text; size: 14; dim: true }
        }
    }

    Line { iconName: "mail"; text: info.business ? info.business.email || "" : ""; link: true; onClicked: Core.send({ do: "open_link", link: "mailto:" + text }) }
    Repeater {
        model: info.business ? info.business.websites || [] : []
        Line { required property string modelData; iconName: "globe"; text: modelData; link: true; onClicked: Core.send({ do: "open_link", link: modelData }) }
    }
}
