// Offers the speech model, turns voice messages and videos into text and jumps to words
open("Emma Clarke")
const voice = () => {
    for (let i = pane.view.source.count - 1; i >= 0; --i) {
        const item = pane.view.itemAtRow(i)
        const one = item && find(item, "transcribing")
        // 11 is a voice message, see app/timeline/message.h
        if (one && one.message && !one.message.outgoing && one.message.kind === 11)
            return one
    }
    return null
}
for (let i = 0; i < 40 && !voice(); ++i) {
    pane.view.scrollBy(-60)
    hand.painted()
}
holds("a voice message", () => voice() !== null)
const id = voice().message.messageId
pane.view.showRow(Core.timeline.rowOf(id))
let place = 0
until(() => {
    const before = place
    hand.wait(150)
    place = voice() ? voice().mapToItem(null, 0, 0).y : 0
    return place > 90 && place === before
})
const spoken = voice()
const at = spoken.mapToItem(null, pane.width / 2, 30)
hand.move(at.x, at.y)
hand.wait(400)
click("transcribe", 500)
sees("the model is offered", "Download 492.6 MB")
picture("speech-offer")
click("Download 492.6 MB", 500)
sees("progress", "Downloading Cohere")
gone("the dialog closes by itself", "Downloading Cohere")
holds("a transcript", () => spoken.transcript.startsWith("Hi, it's me!"))
hand.wait(300)
picture("speech-text")

const words = find(spoken, "wordAt")
holds("words are counted", () => (words.wordAt(0) === 0 && words.wordAt(4) === 1 && words.wordAt(5) === 1))
holds("every word has a time", () => (words.times.length === spoken.transcript.split(/\s+/).length))
words.wordClicked(words.times[3] / 10)
holds("a click on a word plays from there", () => Core.state.voice.playing && Core.state.voice.playing.message === id && Core.state.voice.playing.position >= words.times[3] * 100 - 200)
picture("speech-word")
Core.send({ do: "stop_voice" })

// Speed and language of this chat alone
Core.send({ do: "set_for", key: "voice_speeds", chat: Ui.chat.id, value: 1.5 })
Ui.showInfo(Ui.chat.id)
holds("its own speed", () => Core.state.info && Core.state.info.voiceSpeed === 1.5)
reach("Speed of voice messages", window.width - 200, 600)
picture("speech-chat")
drawer("Language of voice messages")
click("German")
holds("its own language", () => Core.state.info.speechLanguage === "de")
Core.send({ do: "set_for", key: "voice_speeds", chat: Ui.chat.id, value: null })
holds("and back", () => !Core.state.info.voiceSpeed)
Ui.closeDrawer()

// A video
Ui.filesRequested([clip], false)
hand.move(700, 300)
hand.wait(1200)
click("Send", 500)
holds("a video", () => last().media.endsWith(".mp4"))
Ui.transcribe(last().messageId)
holds("its words", () => !!last().extra.transcript)
hand.wait(300)
picture("speech-video")

Ui.go("settings")
Ui.push("settings", { name: "speech" })
hand.wait(400)
picture("speech-settings")
click("Spoken language")
click("German")
holds("the language of all", () => Core.state.speech.language === "de")
act("Cohere Transcribe 2 Nano")
holds("the model is deleted", () => !Core.state.speech.ready)
