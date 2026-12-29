import QtQuick
import WhatsLight

// given: {start} when a date in a message was clicked, {name}, {call} is "video" or "voice" for a call at that time
Dialog {
    id: dialog

    property var given: ({})
    property string call: given.call || ""

    title: qsTr("Create event")
    confirm: qsTr("Send")
    ready: name.text.trim() !== "" && start.valid && (!end.visible || end.seconds > start.seconds)
    onAboutToShow: {
        // The next full hour, or noon of the day that was clicked
        const hour = Math.ceil(Date.now() / 3600000 + 1) * 3600
        const from = given.start && given.start * 1000 > Date.now() ? given.start : hour
        start.set(from)
        end.set(from + 3600)
        name.forceActiveFocus()
    }
    onConfirmed: Core.send({
        do: "send_event", chat: Ui.chat.id, name: name.text.trim(), text: about.text.trim(), start: start.seconds,
        end: end.visible ? end.seconds : null, place: place.text.trim(), call: call, guests: guests.on
    })

    LineField { id: name; width: parent.width; maximumLength: 100; placeholderText: qsTr("Event name"); text: dialog.given.name || "" }
    Item { width: 1; height: 2 }
    TextBox { id: about; width: parent.width; least: 2; most: 6; placeholderText: qsTr("Description (optional)") }
    Item { width: 1; height: 4 }
    MomentField { id: start; title: qsTr("Starts"); onSecondsChanged: if (end.seconds <= seconds && seconds) end.set(seconds + 3600) }
    MomentField { id: end; visible: ends.on; title: qsTr("Ends") }
    SettingRow { id: ends; margin: -16; title: qsTr("Add end time"); toggles: true; onClicked: on = !on }
    LineField { id: place; width: parent.width; placeholderText: qsTr("Location (optional)") }
    SettingRow {
        margin: -16
        title: qsTr("WhatsApp call link")
        value: dialog.call === "video" ? qsTr("Video") : dialog.call === "voice" ? qsTr("Voice") : qsTr("None", "link")
        arrow: true
        onClicked: Ui.menu([
            { icon: "close", text: qsTr("None", "link"), run: () => dialog.call = "" },
            { icon: "video", text: qsTr("Video"), run: () => dialog.call = "video" },
            { icon: "call", text: qsTr("Voice"), run: () => dialog.call = "voice" }
        ], this, width - 200, 40)
    }
    SettingRow { id: guests; margin: -16; title: qsTr("Allow guests"); text: qsTr("Members can bring one guest"); toggles: true; onClicked: on = !on }
}
