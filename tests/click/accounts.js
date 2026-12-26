// Several accounts: adding one, the way back, switching, unread messages in the background, muting, a call of the other
// account, logging out of one
const all = () => Core.state.accounts
const account = number => all().list[number] || {}
const shown = name => holds(name + " is shown", () => window.face !== null && Core.state.me && Core.state.me.name === name && hand.still())

open("Emma Clarke")
Ui.go("profile")
hand.wait(500)
reach("Add account", 300, 500)
hand.check("one account has no list", !hand.sees("Shown"))
picture("accounts-one")

// Adding one, and back again without linking it
click("Add account", 600)
sees("the new account shows its code", "Scan to log in")
hand.check("it is in the list", all().list.length === 2)
hand.wait(600)
picture("accounts-link")
click("Back to Robin Hale", 300)
shown("Robin Hale")
hand.check("nothing stays of it", all().list.length === 1)
holds("the chat is still open", () => Core.state.chat && Core.state.chat.title === "Emma Clarke")
sees("its messages", "Emma Clarke")

// Linking one
Ui.go("profile")
hand.wait(400)
reach("Add account", 300, 500)
click("Add account", 600)
click("Log in with phone number", 400)
hand.type("+49 170 0000002")
click("Next", 500)
sees("the code for the phone", "Enter code on phone")
shown("Robin at work")
sees("its chats", "Priya Nair")
hand.check("no chats of the other one", !hand.sees("Weekend hike 🥾") && Core.chats.count === 3)
hand.check("nothing of the page before stays", Ui.page === "chats" && !Ui.drawer && Ui.covers === 0 && !Core.state.chat)
hand.wait(500)
picture("accounts-second")

// A message in the background
open("Priya Nair")
hand.type("Are you there?")
hand.press("Return")
hand.wait(300)
hand.press("Ctrl+Alt+N")
shown("Robin Hale")
sees("the first list again", "Weekend hike 🥾")
const before = account(1).messages
holds("the answer counts", () => account(1).messages > before)
hand.check("both accounts are added up", all().messages === account(0).messages + account(1).messages)
hand.check("the title counts all", window.title.startsWith("(" + all().messages + ")"))
hand.wait(300)
picture("accounts-unread")
Ui.go("profile")
hand.wait(500)
reach("Add account", 300, 500)
hand.check("both accounts are listed", hand.sees("Robin at work") && hand.sees("Shown"))
picture("accounts-list")

// Muting
choose("Robin at work", "Mute account")
holds("a muted account does not count", () => account(1).muted && all().messages === account(0).messages)
picture("accounts-muted")
choose("Robin at work", "Unmute account")
holds("it counts again", () => !account(1).muted && all().messages > account(0).messages)

// Somebody calls the account in the background
Core.send({ do: "ring", account: account(1).id })
holds("the call of the other account", () => Core.state.call && Core.state.call.title === "Priya Nair" && Core.state.call.accountName === "Robin at work")
hand.wait(500)
Core.send({ do: "answer_call" })
holds("it can be answered", () => Core.state.call.active)
Core.send({ do: "hang_up" })
holds("and ends", () => !Core.state.call)
sees("its window closes", "Add account")

// Switching with a click on the picture in the bar, which lies above "Media"
hand.click(32, window.height - 10 - 3 * 48 - 13 - 24)
shown("Robin at work")
sees("its chats again", "Priya Nair")

// Logging out of one
dialog("unlink")
sees("the question names the account", "Log out of Robin at work?")
picture("accounts-log-out")
click("Log out", 400)
shown("Robin Hale")
hand.check("only the first account is left", all().list.length === 1)
sees("its chats are there", "Weekend hike 🥾")
