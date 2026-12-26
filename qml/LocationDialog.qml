import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Sends a place: found by its name, or given as numbers or as a link from a map
Dialog {
    id: dialog

    property var given: ({})
    // "48.137, 11.575" or a link with these numbers
    readonly property var numbers: field.text.match(/(-?\d{1,2}\.\d+)\s*[,/ ]\s*(-?\d{1,3}\.\d+)/)

    function send(place) {
        Core.send({ do: "send_place", chat: Ui.chat.id, latitude: place.latitude, longitude: place.longitude, name: place.name || "", address: place.address || "" })
        close()
    }
    function accept() {
        if (numbers)
            send({ latitude: Number(numbers[1]), longitude: Number(numbers[2]) })
        else if (ready)
            search.find(field.text.trim())
    }

    title: qsTr("Send location")
    text: qsTr("Search for a place, or paste coordinates or a link from a map. A search is sent to OpenStreetMap.")
    confirm: numbers ? qsTr("Send") : qsTr("Search")
    ready: numbers !== null || field.text.trim().length > 2
    onAboutToShow: field.forceActiveFocus()

    PlaceSearch { id: search }
    LineField { id: field; width: parent.width; placeholderText: qsTr("Place, address or coordinates") }
    Label {
        visible: text
        topPadding: 8
        text: search.state === "searching" ? qsTr("Searching") : search.state === "failed" ? qsTr("Couldn't search. Check your connection.")
              : search.state === "done" && !search.places.length ? qsTr("No places found") : ""
        size: 14
        dim: true
    }
    ListView {
        width: parent.width
        height: Math.min(300, contentHeight)
        visible: count > 0
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: search.places
        Controls.ScrollBar.vertical: ThinScrollBar {}
        delegate: SettingRow {
            required property var modelData
            width: ListView.view.width
            margin: -8
            iconName: "location"
            title: modelData.name
            text: modelData.address
            onClicked: dialog.send(modelData)
        }
    }
}
