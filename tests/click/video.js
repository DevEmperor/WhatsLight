// Cuts a video and sends it, first as a video and then as a GIF
open("Emma Clarke")
const panel = find(window.contentItem, "documents")
Ui.filesRequested([clip], false)
hand.wait(1200)
holds("a video", () => (panel.files.length === 1 && panel.files[0].video))
picture("video-panel")
const trim = find(panel, "last")
holds("four seconds long", () => (Math.round(trim.length) === 4))
const handle = name => { const search = item => { if (item.objectName === name) return item; for (const child of item.children || []) { const found = search(child); if (found) return found } return null }; return search(trim) }
const grip = name => { const item = handle(name); return item.mapToItem(null, item.width / 2, item.height / 2) }
const start = grip("start"), end = grip("end")
hand.drag(start.x, start.y, start.x + (end.x - start.x) / 4, start.y)
hand.drag(end.x, end.y, end.x - (end.x - start.x) / 4, end.y)
hand.wait(300)
holds("cut at both ends", () => (Math.abs(panel.files[0].from - 1) < 0.2 && Math.abs(panel.files[0].to - 3) < 0.2))
click("Without sound")
picture("video-cut")
hand.type("Cut")
click("Send", 300)
hand.wait(2500)
holds("the video was sent", () => last().text === "Cut" && last().media.endsWith(".mp4"))
picture("video-sent")
const film = last().kind

Ui.filesRequested([clip], false)
hand.wait(900)
click("Send as GIF")
click("Send", 300)
hand.wait(2000)
holds("sent as a GIF", () => last().kind !== film && last().media.endsWith(".mp4"))

Desktop.sendFiles({ do: "send_files", chat: Ui.chat.id, files: [{ path: clip, note: true }] })
hand.wait(2500)
picture("video-note")
holds("a round video message", () => (last().kind !== 0 && last().media.endsWith(".mp4")))
hand.clickOn("play")
hand.wait(700)
picture("video-note-plays")

open("Weekend hike 🥾")
for (let i = 0; i < 8 && !hand.sees("Live"); ++i) { hand.wheel(900, 400, 3); hand.wait(150) }
const playing = () => find(pane, "finished")
holds("the photo stands still", () => (!playing()))
click("Live", 900)
holds("the photo moves", () => (!!playing() && playing().path.endsWith(".mp4")))
picture("video-live")

open("City choir")
for (let i = 0; i < 12 && !hand.sees("Play sound"); ++i) { hand.wheel(900, 400, 3); hand.wait(150) }
click("Play sound", 600)
holds("the sticker is heard", () => !!playing() && playing().sound)
picture("video-sticker")

Ui.dialog("camera")
hand.wait(500)
sees("no camera in the tests", "No camera found")
picture("video-camera")
