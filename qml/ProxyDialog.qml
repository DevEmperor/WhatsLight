import QtQuick
import WhatsLight

// A way to WhatsApp through another computer. It is tried before it is used.
Dialog {
    id: dialog

    property var given: ({})
    property string error
    // The address that is being tried, or was found to work
    property string trying
    property string works
    readonly property string address: field.text.trim()

    function accept() {
        if (!address) {
            Ui.set("proxy", "")
            return close()
        }
        if (works === address || error) {
            Ui.set("proxy", address)
            return close()
        }
        tryIt()
    }
    function tryIt() {
        error = ""
        trying = address
        Core.send({ do: "try_proxy", address: address })
    }

    title: qsTr("Proxy")
    text: qsTr("For networks that block WhatsApp. HTTP and SOCKS5 proxies work, with a name and password if needed.")
    // The proxy may only be out of reach at the moment
    confirm: !address || works === address ? qsTr("Save") : trying ? qsTr("Trying…") : error ? qsTr("Save anyway") : qsTr("Try and save")
    ready: !trying && address !== (Ui.settings.proxy || "")
    onAboutToShow: { field.text = Ui.settings.proxy || ""; field.forceActiveFocus() }

    Connections {
        target: Core
        function onHappened(name, data) {
            if (name !== "proxy_tried" || data.address !== dialog.trying)
                return
            dialog.trying = ""
            dialog.error = data.error || ""
            if (data.error)
                return
            dialog.works = data.address
            if (data.address === dialog.address)
                dialog.accept()
        }
    }

    LineField { id: field; width: parent.width; placeholderText: "socks5://127.0.0.1:9050"; wrong: dialog.error !== ""; onTextEdited: { dialog.error = ""; dialog.trying = "" } onAccepted: dialog.accept() }
    Label { width: parent.width; visible: text; text: dialog.error; size: 13.5; color: Theme.negative; wrapMode: Text.Wrap; elide: Text.ElideNone }
}
