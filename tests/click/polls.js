// Polls: voting, and the votes beside the chat
open("Riverside neighbours")
const dates = "120363000000000011-0"
const poll = () => row(dates).message.extra
until(() => row(dates))
picture("poll-dates")
hand.check("several answers are ours", poll().options.filter(option => option.mine).length === 3)

click("View votes", 500)
holds("the votes stand beside the chat", () => Ui.drawer === "votes" && hand.sees("Poll details"))
sees("how many voted", "20 of 23 members voted")
const votes = find(window.contentItem, "unfolded")
const counts = () => votes.order.map(index => votes.poll.options[index].votes)
hand.check("the one with the most comes first", counts().every((count, at) => !at || counts()[at - 1] >= count))
hand.check("so many names wait for a click", !hand.sees("Hide names"))
named("the votes")
picture("poll-votes")

const first = votes.poll.options[votes.order[0]]
hand.clickOn(first.votes + " votes")
sees("a click shows who it was", "Hide names")
holds("with their names", () => hand.sees(first.people[0].name) && hand.sees(first.people[1].time))
picture("poll-names")
hand.clickOn("Hide names")
gone("and hides them", "Hide names")

// An answer more, while the votes are shown. Nothing jumps
const order = votes.order.join()
const which = poll().options.findIndex(option => !option.mine)
const before = poll().options[which].votes
const box = (() => { const look = item => { if (item.index === which && item.data_ && item.lineTop !== undefined) return item; for (const child of item.children || []) { const found = look(child); if (found) return found } return null }; return look(row(dates)) })()
const at = box.mapToItem(null, 10, 10)
if (Ui.drawerCovers) // in a narrow window they hide the poll
    row(dates).vote(which)
else
    hand.click(at.x, at.y)
holds("we vote for it", () => poll().options[which].mine)
holds("the votes follow", () => votes.poll.options[which].votes === before + 1 && votes.poll.options[which].people[0].name === "You")
hand.check("in the same order", votes.order.join() === order)
picture("poll-voted")
hand.press("Escape")
holds("Escape closes them", () => Ui.drawer === "" && !Core.state.votes)

// Few votes show their names at once
open("Weekend hike 🥾")
seek("Which route?")
click("View votes", 500)
sees("all of them", "6 of 6 members voted")
hand.check("names without a click", hand.sees("Hide names") && hand.sees("Noah Bennett"))
picture("poll-few")
open("Emma Clarke")
holds("another chat closes them", () => Ui.drawer === "")
