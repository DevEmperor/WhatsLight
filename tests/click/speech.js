// Offers the speech model, turns voice messages and videos into text and jumps to words
open("Emma Clarke")
const voice = () => {
    for (let i = pane.view.source.count - 1; i >= 0; --i) {
        const item = pane.view.itemAtRow(i)
        const one = item && find(item, "transcript")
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
sees("the message is worked on", "Transcribing…")
const panel = find(spoken, "measured")
holds("the bar moves", () => panel.done > 0.1)
picture("speech-working")
const farther = panel.done
holds("and goes on", () => panel.done > farther || spoken.transcript !== "")
holds("a transcript", () => spoken.transcript.startsWith("Hi, it's me!"))
hand.wait(300)
picture("speech-text")

// Another one, which is stopped before it is finished
const other = pane.view.itemAtRow(Core.timeline.rowOf(id) - 1)
const mine = other && find(other, "transcript")
holds("another voice message", () => !!mine && mine.message.outgoing && mine.message.kind === 11)
Ui.transcribe(mine.message.messageId)
sees("it is worked on as well", "Transcribing…")
const stop = find(mine, "measured").children.find(child => child.hint === "Stop")
const cross = stop.mapToItem(null, stop.width / 2, stop.height / 2)
hand.click(cross.x, cross.y)
gone("until it is stopped", "Transcribing…")
hand.wait(2300)
hand.check("nothing comes of it", mine.message.extra.transcript === undefined && mine.message.extra.transcribing === undefined)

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
click("Unload the model")
click("10 minutes")
holds("how long the model stays", () => Ui.settings.speech_unload === 10)
reach("Spoken language", 250, 500)
click("Spoken language")
click("German")
holds("the language of all", () => Core.state.speech.language === "de")
for (let i = 0; i < 12; ++i)
    hand.wheel(250, 400, 1)
hand.wait(600)
act("Cohere Transcribe 2 Nano")
holds("the model is deleted", () => !Core.state.speech.ready)
