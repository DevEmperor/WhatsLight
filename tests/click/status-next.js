// Status updates go on by themselves: from one to the next and from one person to the next
const people = () => Core.state.statuses || []
const viewer = find(window.contentItem, "showsFor")
const person = name => people().find(person => person.name === name)
Ui.go("status")
holds("there are updates", () => people().filter(person => !person.me).length > 1)
const emma = person("Emma Clarke"), olivia = person("Olivia Rossi")
hand.check("nobody has seen them", emma.seen === 0 && olivia.seen === 0)

// Everything without a click. What is shown is written down, since a busy computer may look too late
const shown = []
const note = () => { if (viewer.person && !viewer.moving) shown.push(person("Emma Clarke").id === viewer.person ? "Emma " + viewer.current : "Olivia " + viewer.current) }
viewer.movingChanged.connect(note)
viewer.currentChanged.connect(note)
viewer.showsFor = 900
Ui.statusRequested(emma)
holds("starts with the first", () => viewer.visible)
until(() => viewer.person === olivia.id)
picture("status-next")
holds("and closes after the last one", () => !viewer.visible)
hand.check("one after the other, and one person after the other: " + shown.join(", "), shown.join() === "Emma 0,Emma 1,Olivia 0")
viewer.movingChanged.disconnect(note)
viewer.currentChanged.disconnect(note)
holds("all of them are seen", () => person("Emma Clarke").seen === 2 && person("Olivia Rossi").seen === 1)
sees("they moved down", "Viewed")

// Somebody who waits stops it, and the keys lead on and back
viewer.showsFor = 60000
Ui.statusRequested(person("Emma Clarke"))
hand.wait(300)
hand.press("Right")
holds("on with a key", () => viewer.current === 1)
hand.press("Right")
holds("to the next person", () => viewer.person === olivia.id)
hand.press("Left")
holds("and back to the last one of the person before", () => viewer.person === emma.id && viewer.current === 1)
hand.press("Left")
hand.press("Left")
holds("the first one stays", () => viewer.visible && viewer.person === emma.id && viewer.current === 0)
viewer.showsFor = 600
hand.press("Space")
hand.wait(900)
hand.check("it waits while it is stopped", viewer.current === 0)
hand.press("Escape")
holds("closes", () => !viewer.visible)
