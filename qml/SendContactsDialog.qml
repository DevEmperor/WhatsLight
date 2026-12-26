import QtQuick
import WhatsLight

Dialog {
    property var given: ({})

    title: qsTr("Send contacts")
    confirm: qsTr("Send")
    ready: people.chosenIds.length > 0
    onConfirmed: {
        const cards = []
        for (let i = 0; i < Core.contacts.count; ++i) {
            const row = Core.contacts.at(i)
            if (people.chosen[row.id])
                cards.push({ name: row.title, phone: row.phone || row.text || "" })
        }
        Core.send({ do: "send_cards", chat: Ui.chat.id, people: cards })
    }
    PeopleList { id: people; x: -20; width: parent.width + 40; height: fitting(420); choosing: true }
}
