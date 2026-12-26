import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Creates a poll, or a quiz with one right answer
Dialog {
    id: dialog

    property var given: ({})
    property var options: Array(12).fill("")
    property int correct: -1
    readonly property bool quiz: !!given.quiz
    readonly property var filled: options.map(option => option.trim()).filter(option => option)

    title: quiz ? qsTr("Create quiz") : qsTr("Create poll")
    text: quiz ? qsTr("Mark the right answer. People see it after they answered.") : ""
    confirm: qsTr("Send")
    ready: question.text.trim() !== "" && filled.length > 1 && new Set(filled).size === filled.length
           && (!quiz || correct >= 0 && (options[correct] || "").trim() !== "") && (!until.visible || until.valid)
    onAboutToShow: { until.set(Math.ceil(Date.now() / 3600000 + 24) * 3600); question.forceActiveFocus() }
    onConfirmed: Core.send({
        do: "send_poll_with", chat: Ui.chat.id, question: question.text.trim(), options: filled, several: !quiz && several.on,
        until: until.visible ? until.seconds : null, hide_voters: hidden.on, correct: quiz ? filled.indexOf(options[correct].trim()) : null
    })

    Controls.ScrollView {
        width: parent.width
        height: Math.min(460, form.implicitHeight)
        contentWidth: availableWidth
        Column {
            id: form
            width: parent.width
            spacing: 6
            Label { text: qsTr("Question"); size: 13; dim: true }
            LineField { id: question; width: parent.width; maximumLength: 255; placeholderText: qsTr("Ask question") }
            Item { width: 1; height: 8 }
            Label { text: qsTr("Options"); size: 13; dim: true }
            Repeater {
                model: 12
                Item {
                    id: option
                    required property int index
                    // One empty line follows the filled ones
                    visible: index < 2 || index <= dialog.options.reduce((last, option, at) => option.trim() ? at : last, -1) + 1
                    width: form.width
                    height: 40
                    CheckMark {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: dialog.quiz
                        round: true
                        checked: dialog.correct === option.index
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: qsTr("Option %1 is right").arg(option.index + 1)
                        Accessible.checked: checked
                        Accessible.onPressAction: dialog.correct = option.index
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { margin: 8; onTapped: dialog.correct = option.index }
                    }
                    LineField {
                        anchors { left: parent.left; leftMargin: dialog.quiz ? 34 : 0; right: parent.right }
                        maximumLength: 100
                        placeholderText: qsTr("Add option")
                        onTextEdited: { const next = dialog.options.slice(); next[option.index] = text; dialog.options = next }
                    }
                }
            }
            SettingRow { id: several; visible: !dialog.quiz; margin: -16; title: qsTr("Allow multiple answers"); toggles: true; on: true; onClicked: on = !on }
            SettingRow { id: ends; margin: -16; title: qsTr("Set an end time"); toggles: true; onClicked: on = !on }
            MomentField { id: until; visible: ends.on }
            SettingRow { id: hidden; margin: -16; title: qsTr("Hide who voted"); text: qsTr("Only the number of votes is shown"); toggles: true; onClicked: on = !on }
        }
    }
}
