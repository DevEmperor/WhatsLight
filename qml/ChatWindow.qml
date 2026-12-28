import QtQuick
import WhatsLight

// A single chat in a window of its own. Ui, Core and Theme are its own as well, see app/desktop/chatwindows.cpp. What
// belongs to the desktop or needs the list of chats goes to the window from Main.qml.
Window {
    id: window

    property alias themeName: look.themeName
    required property string account
    required property string chatId
    // What the chat was called when the window opened, and its account if there are several
    property string name
    property string label

    // What Interface.qml wants to know. The chat only opens once an account is linked, and closes before it goes
    readonly property bool linked: true
    readonly property bool starting: false
    readonly property bool locked: !!Ui.more.locked
    readonly property bool ready: !locked

    readonly property var settings: Core.state.settings || null
    readonly property var chat: Core.state.chat || null

    width: 720
    height: 760
    minimumWidth: 400
    minimumHeight: 440
    title: locked ? "WhatsLight" : [chat ? chat.title : name, label].filter(part => part).join(" · ")
    color: Theme.surface
    contentItem { x: Theme.nudge; y: Theme.nudge }
    readonly property bool ownFrame: !!settings && settings.own_frame
    flags: ownFrame ? Qt.Window | Qt.FramelessWindowHint : Qt.Window
    TitleBar { id: titleBar; frame: window; width: parent.width; visible: window.ownFrame && window.visibility !== Window.FullScreen }
    ResizeEdges { anchors.fill: parent; z: 1; frame: window; visible: window.ownFrame && window.visibility === Window.Windowed }
    WindowLook { id: look }

    onActiveChanged: Core.send({ do: "focus", on: active })
    onClosing: Core.send({ do: "close_pane" })
    Component.onCompleted: { Ui.window = window; Ui.ownAccount = account }

    // It keeps the keys while nothing inside wants them
    FocusScope {
        anchors { fill: parent; topMargin: titleBar.visible ? titleBar.height : 0 }
        focus: true
        Keys.onPressed: event => inside.typed(event)
        Interface {
            id: inside
            anchors.fill: parent
            frame: window
            onBusyChanged: Desktop.setBusy(Core.pane, busy)
        }
    }

    Connections {
        target: Desktop
        function onHandedOver(account, chat, what, data) {
            if (chat !== window.chatId || account !== window.account)
                return
            Desktop.raiseChat(account, chat)
            Ui.take(chat, what, data)
        }
    }
    Connections {
        target: Core
        function onHappened(name, data) {
            switch (name) {
            case "clipboard": Desktop.copy(data.text); break
            case "browse": Desktop.openUrl(data.url); break
            case "sent":
                if (window.settings && window.settings.outgoing_sound)
                    Desktop.play("sent")
                break
            }
        }
    }
}
