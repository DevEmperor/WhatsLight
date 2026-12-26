// What stands above the chats when WhatsApp or the connection has something to say, and folders the person chooses
const link = change => { Core.state.link = Object.assign({}, Core.state.link, change); hand.wait(250) }
const limits = change => { Core.state.more = Object.assign({}, Core.state.more, { limits: change }); hand.wait(250) }
const linked = Object.assign({}, Core.state.link)

limits({ expires_time: "14 January 2027" })
sees("WhatsLight needs an update soon")
sees("WhatsApp accepts this version until 14 January 2027")
picture("notice-expires")
limits({ expires_time: "14 January 2027", locked_until_time: "tomorrow at 09:00" })
sees("Your account is restricted")
gone("WhatsLight needs an update soon")
picture("notice-restricted")
link({ syncing: true, percent: 40 })
sees("40 % done, keep your phone online")
link({ syncing: false, state: "connecting" })
sees("This takes a moment")
link({ state: "offline", reason: "" })
sees("Not connected")
sees("Reconnect")
picture("notice-offline")
Core.state.link = linked
limits(null)
gone("Not connected")

// An account that asks for a passkey cannot be linked, and the page says why
link({ linked: false, state: "failed", reason: "WhatsApp asks for the passkey of your account" })
sees("No connection to WhatsApp")
sees("WhatsApp asks for the passkey of your account")
sees("Try again")
picture("notice-passkey")
Core.state.link = linked
holds("the chats are back", () => hand.sees("Emma Clarke"))

// Folders and files that do not exist yet
hand.check("the path of a folder", Desktop.localPath("file:///tmp/My%20folder%20%C3%BC") === "/tmp/My folder ü")
hand.check("nothing for an address", Desktop.localPath("https://example.org/a") === "")
Ui.set("download_folder", "/tmp")
Ui.go("settings")
Ui.push("settings", { name: "storage" })
sees("tmp")
Ui.set("download_folder", null)
holds("back to the usual one", () => !Core.state.settings.download_folder)
