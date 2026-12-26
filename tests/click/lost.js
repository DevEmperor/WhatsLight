// Old files that WhatsApp's servers have forgotten: the phone is asked, and if it has none either the chat says so
open("Emma Clarke")
const kinds = { voice: 11 } // see app/timeline/message.h
const shown = kind => {
    for (let i = pane.view.source.count - 1; i >= 0; --i) {
        const item = pane.view.itemAtRow(i)
        const one = item && find(item, "canTranscribe")
        if (one && one.message && one.message.kind === kind)
            return one
    }
    return null
}
for (let i = 0; i < 40 && !shown(kinds.voice); ++i) {
    pane.view.scrollBy(-60)
    hand.painted()
}
const voice = shown(kinds.voice)
const id = voice.message.messageId
holds("a voice message with its file", () => voice.message.media !== "")
pane.view.showRow(Core.timeline.rowOf(id))
hand.wait(500)

Core.send({ do: "load_storage" })
holds("the files are counted", () => !!Core.state.files)
Core.send({ do: "lose" })
Core.send({ do: "delete_files_of", messages: [id] })
holds("the phone is asked", () => voice.message.mediaState === "asking")
sees("and the message says so", "Asking your phone…")
picture("lost-asking")
holds("it has no file either", () => voice.message.mediaState === "failed")
gone("nothing turns any more", "Asking your phone…")
picture("lost-failed")
hand.wait(700)
hand.check("nobody asks again by itself", voice.message.mediaState === "failed")

// A click asks once more, and now there is one
const button = find(voice, "state_")
const middle = button.mapToItem(null, button.width / 2, button.height / 2)
hand.move(middle.x, middle.y)
sees("the reason", "No longer available on WhatsApp's servers or on your phone")
picture("lost-reason")
hand.click(middle.x, middle.y)
holds("the file is back", () => voice.message.media !== "" && voice.message.mediaState !== "failed")

// The same with a photo, in the chat and in the large view
Ui.filesRequested([painting], false)
hand.wait(700)
click("Send", 1200)
holds("a photo", () => last().media.length > 0)
const photo = last().messageId
const viewer = find(window.contentItem, "canAnswer")
Core.send({ do: "load_storage" })
hand.wait(400)
Core.send({ do: "lose" })
Core.send({ do: "delete_files_of", messages: [photo] })
holds("the phone is asked for it", () => last().mediaState === "asking")
picture("lost-photo-asking")
holds("in vain", () => last().mediaState === "failed")
picture("lost-photo")
Core.send({ do: "lose" })
Ui.viewerRequested(photo)
sees("the large view asks again", "Asking your phone…")
picture("lost-viewer-asking")
sees("and says why it stays empty", "No longer available on WhatsApp's servers or on your phone")
picture("lost-viewer")
const again = find(viewer, "onPicture")
const centre = again.mapToItem(null, again.width / 2, again.height / 2)
hand.click(centre.x, centre.y)
holds("a click brings it", () => viewer.path !== "")
gone("nothing is said any more", "No longer available on WhatsApp's servers or on your phone")
hand.press("Escape")
