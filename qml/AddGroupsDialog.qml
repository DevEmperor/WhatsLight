import QtQuick
import WhatsLight

// Puts groups that exist already into a community
Dialog {
    id: dialog

    property var given: ({}) // {community, title}

    title: qsTr("Add groups to %1").arg(given.title || "")
    text: qsTr("Members of these groups join the community and get its announcements.")
    confirm: qsTr("Add")
    ready: groups.chosenIds.length > 0
    onConfirmed: Core.send({ do: "link_groups", community: given.community, groups: groups.chosenIds })

    GroupChooser { id: groups; x: -20; width: parent.width + 40; height: fitting(320) }
}
