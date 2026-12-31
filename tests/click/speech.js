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
sees("the model is offered", "Download 706.1 MB")
picture("speech-offer")
click("Download 706.1 MB", 500)
sees("progress", "Downloading Parakeet")
gone("the dialog closes by itself", "Downloading Parakeet")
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
// After midnight the day stands between them
const above = by => pane.view.itemAtRow(Core.timeline.rowOf(id) - by)
const other = above(1) && above(1).message ? above(1) : above(2)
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

// A long one shows a few lines and scrolls for itself
const area = find(words, "contentY")
const high = () => words.mapToItem(null, 0, 0).y
const resting = () => { until(() => !pane.view.moving); hand.wait(700) }
hand.check("a small area", words.lengthy && words.height < area.contentHeight * 0.7)
resting()
const middle = words.mapToItem(null, words.width / 2, words.height / 2)
const stays = high()
hand.wheel(middle.x, middle.y, -1)
holds("the wheel turns it", () => area.contentY > 40)
hand.check("by a few lines", area.contentY < words.height)
picture("speech-scrolled")
hand.wheel(middle.x, middle.y, -6)
holds("down to its end", () => Math.abs(area.contentY - area.contentHeight + area.height) < 1)
hand.check("while the chat stays", high() === stays)
picture("speech-end")
hand.click(middle.x, middle.y)
holds("a click on a word plays from there", () => Core.state.voice.playing && Core.state.voice.playing.message === id && Core.state.voice.playing.position >= words.times[Math.floor(words.times.length / 2)] * 100)
hand.check("which does not scroll", Math.abs(area.contentY - area.contentHeight + area.height) < 1)
picture("speech-word")
Core.send({ do: "stop_voice" })
hand.wheel(middle.x, middle.y, 6)
holds("up to its top", () => area.contentY === 0)
hand.wait(700)
hand.wheel(middle.x, middle.y, 1)
holds("and on in the chat", () => high() > stays + 20)
resting()
// The chat has the wheel, although the pointer is in the area now
const inside = words.mapToItem(null, words.width / 2, words.height / 2)
const drawing = high()
hand.wheel(inside.x, 100, 1)
hand.wheel(inside.x, Math.min(high() + 20, window.height - 100), -1)
holds("which keeps the wheel", () => high() !== drawing)
hand.check("while it turns", area.contentY === 0)
resting()

// The speed of this chat alone
Core.send({ do: "set_for", key: "voice_speeds", chat: Ui.chat.id, value: 1.5 })
Ui.showInfo(Ui.chat.id)
holds("its own speed", () => Core.state.info && Core.state.info.voiceSpeed === 1.5)
reach("Speed of voice messages", window.width - 200, 600)
picture("speech-chat")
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
const automatic = "Transcribe automatically"
hand.check("transcription starts out manual", Ui.settings.auto_transcribe === false)
click(automatic)
holds("new voice messages will be transcribed", () => Ui.settings.auto_transcribe === true)
picture("speech-settings")
click(automatic)
holds("back to manual transcription", () => !Ui.settings.auto_transcribe)
reach("Unload the model", 270, 500)
click("Unload the model")
click("10 minutes")
holds("how long the model stays", () => Ui.settings.speech_unload === 10)
click("Runs on")
sees("the graphics cards", "AMD Radeon 780M Graphics")
picture("speech-device")
click("Processor")
holds("what the model runs on", () => Ui.settings.speech_device === "cpu")
gone("nothing about Handy while there is a model", "Do you dictate with Handy?")
act("Parakeet Ultra")
holds("the model is deleted", () => !Core.state.speech.ready)
reach("Do you dictate with Handy?", 270, 500)
sees("a hint that it could be shared", "Do you dictate with Handy?")
picture("speech-deleted")
