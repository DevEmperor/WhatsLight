import QtQuick
import WhatsLight

// A single downloaded file gets a place of its own and an entry in the menu, or takes the place of an older one
Dialog {
    id: dialog

    property var given: ({})

    title: Installation.outdated ? qsTr("Replace the installed WhatsLight?") : qsTr("Install WhatsLight on this computer?")
    text: Installation.outdated
          ? (Installation.installed ? qsTr("Version %1 is installed, this file is version %2. Your chats and settings stay.").arg(Installation.installed).arg(Desktop.version)
                                    : qsTr("The installed one does not start, this file is version %1. Your chats and settings stay.").arg(Desktop.version))
          : qsTr("The file is copied to %1, and WhatsLight appears in the menu of your programs. The settings can undo this.").arg(Installation.folder)
    cancel: qsTr("Not now")
    confirm: Installation.outdated ? qsTr("Replace") : qsTr("Install")
    onConfirmed: {
        if (Installation.settle(keep.checked))
            Ui.toast(qsTr("WhatsLight is installed"))
        else
            Ui.toast(Installation.problem, true)
    }

    Choice { id: keep; box: true; checked: true; text: qsTr("Keep the downloaded file"); onClicked: checked = !checked }
}
