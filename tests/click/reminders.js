// Reminders: from the menu of a message, at a time of one's own, the page that lists them, and one whose time has come
const said = text => { for (let at = 0; at < Core.timeline.count; ++at) { const one = pane.view.itemAtRow(at); if (one && one.message && one.message.text && one.message.text.startsWith(text)) return one.message } return null }
const kept = () => Core.state.keep || {}
open("Weekend hike 🥾")
const text = "Perfect. I booked"
// The bar with the pinned messages shows its beginning too
const plan = "8:12 train"
seek(plan)
choose(plan, "Remind me", 400)
// After midnight the next morning is still the one of this day
const morning = new Date().getHours() < 5 ? "This morning" : "Tomorrow morning"
sees("the moments to choose from", morning)
picture("reminder-menu")
click(morning, 500)
holds("the message has a clock", () => !!said(text).extra.reminder && !said(text).extra.reminder.due)
holds("two reminders", () => kept().reminders === 2)
picture("reminder-bubble")

seek(plan)
choose(plan, "Reminder", 400)
sees("when it comes", "Remove reminder")
picture("reminder-change")
click("Pick a time", 500)
opened()
picture("reminder-dialog")
click("Cancel", 400)
holds("still there", () => kept().reminders === 2)

// The chat list says it too
Ui.showKept("reminders")
hand.wait(600)
sees("the page with reminders", "Reminders")
holds("both are listed", () => Core.starred.count === 2)
picture("reminder-page")

// Its time comes
const id = said(text).messageId
Core.send({ do: "remind", message: id, chat: Ui.chat.id, at: Math.floor(Date.now() / 1000) + 1 })
holds("it is due", () => kept().due === 1)
holds("the bubble says so", () => said(text).extra.reminder.due)
sees("Done")
sees("In an hour")
picture("reminder-due")
click("In an hour", 600)
holds("it comes again later", () => kept().due === 0 && kept().reminders === 2)
Core.send({ do: "remind", message: id, chat: Ui.chat.id, at: Math.floor(Date.now() / 1000) + 1 })
holds("due once more", () => kept().due === 1)
click("Done", 600)
holds("ticked off", () => kept().reminders === 1 && kept().due === 0 && !said(text).extra.reminder)

// A whole chat, from its menu in the list
Ui.go("chats")
hand.wait(400)
// The names above it stand in the open chat too, and those below it are out of sight in a low window
const whole = chats().find(row => row.title === "City choir")
const listed = () => chats().find(row => row.id === whole.id) || {}
choose(whole.title, "Remind me", 400)
sees("the same moments", morning)
picture("reminder-chat-menu")
click(morning, 500)
holds("the chat has a clock", () => !!listed().come_back && !listed().come_back.due)
choose(whole.title, "Reminder", 400)
sees("it can be taken away", "Remove reminder")
hand.press("Escape")
Ui.showKept("reminders")
hand.wait(600)
sees("the page lists the chat", "The whole chat")
picture("reminder-chat-page")
Core.send({ do: "remind", chat: whole.id, at: Math.floor(Date.now() / 1000) + 1 })
holds("its time comes", () => kept().due === 1)
Ui.go("chats")
hand.wait(400)
picture("reminder-chat-due")
Ui.openChat(whole.id)
holds("opening it is enough", () => kept().reminders === 1 && !listed().reminder)
