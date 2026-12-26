import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Everything about an event, and who comes
Dialog {
    id: dialog

    property var given: ({})
    readonly property var groups: [
        { title: qsTr("Going"), answer: "going" }, { title: qsTr("Maybe"), answer: "maybe" }, { title: qsTr("Can't go"), answer: "not_going" }
    ].map(group => Object.assign({ people: (given.answers || []).filter(one => one.answer === group.answer) }, group)).filter(group => group.people.length)

    title: given.name || ""
    cancel: qsTr("Close")

    component Line: Row {
        property string iconName
        property string text
        property bool link: false
        signal clicked()
        width: parent.width
        spacing: 14
        visible: text !== ""
        activeFocusOnTab: link
        Accessible.role: link ? Accessible.Link : Accessible.StaticText
        Accessible.name: text
        Accessible.onPressAction: if (link) clicked()
        Keys.onReturnPressed: clicked()
        Icon { iconName: parent.iconName; size: 20; color: Theme.contentDim }
        Label { width: parent.width - 34; text: parent.text; size: 14.5; wrapMode: Text.Wrap; elide: Text.ElideNone; color: parent.link ? Theme.link : Theme.content }
        TapHandler { enabled: parent.link; onTapped: parent.clicked() }
    }

    Controls.ScrollView {
        width: parent.width
        height: Math.min(440, column.implicitHeight)
        contentWidth: availableWidth
        Column {
            id: column
            width: parent.width
            spacing: 12
            Line { iconName: "calendar"; text: dialog.given.canceled ? qsTr("This event was canceled") : dialog.given.when || "" }
            Line { iconName: "location"; text: dialog.given.place || "" }
            Line { iconName: "link"; text: dialog.given.link || ""; link: true; onClicked: { dialog.close(); Core.send({ do: "open_link", link: dialog.given.link }) } }
            Line { iconName: "text"; text: dialog.given.text || "" }
            Line { iconName: "person"; text: qsTr("Created by %1").arg((dialog.given.creator || "").replace(/^~/, "")) }
            Repeater {
                model: dialog.groups
                Column {
                    id: part
                    required property var modelData
                    width: column.width
                    Label { text: part.modelData.title + " · " + part.modelData.people.length; size: 14; strong: true; color: Theme.link; topPadding: 6; bottomPadding: 4 }
                    Repeater {
                        model: part.modelData.people
                        PersonRow {
                            required property var modelData
                            width: part.width
                            margin: 0
                            person: modelData.id
                            title: modelData.name
                            text: modelData.guests ? qsTr("and %1 guest").arg(modelData.guests) : ""
                        }
                    }
                }
            }
        }
    }
}
