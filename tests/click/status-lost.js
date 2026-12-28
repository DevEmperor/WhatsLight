// Status updates whose file is gone or cannot be opened: loaded once more, and the clock waits until there is something to see
const viewer = find(window.contentItem, "showsFor")
const mine = () => { const me = (Core.state.statuses || []).find(person => person.me); return me ? me.items : [] }
const post = (file, video) => {
    const before = mine().length
    Core.send(video ? { do: "status_files", caption: "", files: [{ path: file }] } : { do: "send_status", path: file, text: "" })
    holds(file.split("/").pop() + " is posted", () => mine().length === before + 1)
}
Ui.go("status")
hand.wait(300)
post(painting)
post(work + "gone.jpg")
post(work + "gone.jpg")
post(work + "broken.jpg")
post(work + "hopeless.jpg")
post(clip, true)
post(work + "gone.mkv", true)
post(work + "broken.mkv", true)

const lost = "This status update couldn't be loaded"
viewer.showsFor = 60000
Ui.statusRequested((Core.state.statuses || []).find(person => person.me))
holds("a picture that is there runs at once", () => viewer.ready && viewer.timed === mine()[0].id && !viewer.lost)
const next = at => { hand.press("Right"); holds("number " + (at + 1), () => viewer.current === at) }

// The next one is loaded ahead, so it is there when its turn comes. The one after that is not
holds("the next one is loaded while the first one runs", () => !!mine()[1].path)
viewer.step(2)
hand.check("one that is gone is loaded", !viewer.ready && !viewer.item.path)
hand.check("the clock waits for it", viewer.timed === "")
hand.wait(500)
picture("status-loads")
holds("then it is there", () => viewer.ready && !viewer.lost && viewer.timed === viewer.item.id)
picture("status-loaded")

next(3)
holds("one that cannot be opened is loaded again", () => viewer.tries[viewer.item.id] === 1)
holds("and then it can", () => viewer.ready && !viewer.lost && !viewer.broken)

next(4)
sees("one that stays broken says so", lost)
hand.check("and its time runs, so that the next one comes", viewer.ready && viewer.timed === viewer.item.id)
picture("status-lost")

next(5)
holds("a video has a picture before its time runs", () => viewer.ready && viewer.player.begun && viewer.length > 3000 && viewer.length < 5000)
hand.press("Space")
picture("status-plays")
next(6)
holds("a video that is gone is loaded too", () => viewer.ready && !viewer.lost && viewer.player !== null && viewer.player.begun)
next(7)
holds("and a broken one again", () => viewer.tries[viewer.item.id] === 1)
holds("until it plays", () => viewer.ready && !viewer.lost && viewer.player !== null && viewer.player.begun)
gone("nothing is lost here", lost)

// Resizing the window reads the picture anew, but its time goes on
for (let i = 0; i < 7; ++i)
    hand.press("Left")
holds("back at the first", () => viewer.current === 0 && viewer.timed === mine()[0].id)
hand.wait(500)
hand.resize(window.width - 60, window.height)
hand.wait(500)
hand.check("the time goes on", viewer.timed === mine()[0].id)
hand.press("Escape")
holds("closed", () => !viewer.visible && viewer.player === null)
