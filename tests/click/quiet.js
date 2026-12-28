// Reading without a word to the others: only looking, receipts with the answer, and the chats that wait for one
const sent = []
Core.happened.connect((name, data) => { if (name === "sent") sent.push(data) })
const chat = title => chats().find(row => row.title === title)
const unread = chats().find(row => row.unread > 0 && !row.channel && !row.muted)
hand.check("a chat with something new", !!unread)
const title = unread.title, count = unread.unread

choose(title, "Read without receipt", 600)
holds("the chat is open and still unread", () => Ui.chat && Ui.chat.title === title && Ui.chat.peeking && chat(title).unread === count)
sees("You are only looking")
gone("nothing to write in", "Type a message")
picture("quiet-looking")
hand.press("a")
hand.wait(300)
hand.check("a key does not write", find(pane.composer, "placeholderText").text === "")
click("Mark as read", 600)
holds("now it is read", () => !Ui.chat.peeking && chat(title).unread === 0)
sees("the field is back", "Type a message")

// The answer takes the receipt along
const other = chats().find(row => row.unread > 0 && !row.channel)
Core.send({ do: "peek", chat: other.id })
holds("looking at another one", () => Ui.chat.title === other.title && Ui.chat.peeking)
click("Reply", 500)
sees("Type a message")
holds("still unread for the others", () => chat(other.title).unread === other.unread)
hand.type("On my way")
hand.press("Return")
holds("read with the answer", () => sent.length === 1 && !Ui.chat.peeking && chat(other.title).unread === 0)

// Never a receipt: it counts as read, and nothing is left to be told, not even with an answer
const fresh = () => chats().find(row => row.unread > 0 && !row.channel)
const secret = fresh()
hand.check("a third one with something new", !!secret)
Core.send({ do: "set_for", key: "receipts_for", chat: secret.id, value: "never" })
open(secret.title)
holds("read here", () => chat(secret.title).unread === 0)
hand.wait(300)
hand.check("nobody hears of it later either", !chat(secret.title).untold)

// Receipts only with an answer
Ui.set("receipts", "answered")
const later = fresh()
if (later) {
    open(later.title)
    holds("read, but its writer does not know yet", () => chat(later.title).unread === 0 && chat(later.title).untold)
    Ui.write()
    Core.send({ do: "send_text", chat: later.id, text: "Yes!" })
    holds("now they do", () => !chat(later.title).untold)
}
Core.send({ do: "mark_unread", chat: other.id })

// Who waits
Ui.set("filter", "unanswered")
hand.wait(500)
holds("only chats that wait", () => Core.chats.count > 0 && chats().every(row => row.waits))
holds("the chip counts them", () => Core.state.counts.unanswered === Core.chats.count)
picture("quiet-unanswered")
const waiting = chats()[0].title
const before = Core.chats.count
choose(waiting, "No answer needed", 600)
holds("one less", () => Core.chats.count === before - 1 && !chat(waiting))
Core.send({ do: "no_answer", on: true })
holds("none left", () => Core.chats.count === 0)
sees("Everything answered")
picture("quiet-empty")
Ui.set("filter", "all")

Ui.go("settings")
hand.wait(400)
click("Privacy", 500)
reach("Appear online", 250, 500)
picture("quiet-settings")
click("Send read receipts", 400)
click("Never", 500)
holds("never at all", () => Ui.settings.receipts === "never")
sees("the settings say what that means", "Never, but you still see when others have read your messages")
picture("quiet-never")
