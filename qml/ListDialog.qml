import QtQuick
import WhatsLight

// Creates a list of chats or changes one
Dialog {
    id: dialog

    property var given: ({}) // {id, name, chats}, all of it optional

    title: given.id ? qsTr("Edit list") : qsTr("New list")
    text: given.id ? "" : qsTr("A list you create becomes a filter at the top of your chats.")
    confirm: given.id ? qsTr("Save") : qsTr("Create list")
    ready: name.text.trim() !== "" && people.chosenIds.length > 0
    onAboutToShow: {
        name.text = given.name || ""
        const chosen = {}
        for (const id of given.chats || [])
            chosen[id] = title_(id)
        people.chosen = chosen
        name.forceActiveFocus()
    }
    onConfirmed: Core.send({ do: "save_list", id: given.id || "", name: name.text.trim(), chats: people.chosenIds })

    function title_(id) {
        for (let i = 0; i < Core.chats.count; ++i)
            if (Core.chats.at(i).id === id)
                return Core.chats.at(i).title
        const found = Core.contacts.find(id)
        return found < 0 ? id.split("@")[0] : Core.contacts.at(found).title
    }

    LineField { id: name; width: parent.width; placeholderText: qsTr("List name, for example Work or Friends"); maximumLength: 100 }
    PeopleList { id: people; x: -20; width: parent.width + 40; height: dialog.fitting(340, name.height + 6); choosing: true; chats: true }
}
