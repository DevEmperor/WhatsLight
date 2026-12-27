// Chat themes and wallpapers, for all chats and for one
const settings = () => Core.state.settings
// Many dark themes share their ground and only differ in the drawings
const ground = () => { const paper = find(pane, "doodles"); return paper.ground + " " + paper.pattern }

open("Emma Clarke")
const usual = ground()
hand.check("the ground of WhatsApp", usual === "#f5f1eb #eae0d3" || usual === "#161717 #13ffffff")
dialog("chatTheme", {})
picture("look-all")
hand.press("Escape")
Ui.set("chat_theme", "purple")
holds("another ground for all", () => ground() !== usual)
const all = ground()
hand.wait(300)
picture("look-theme")

Ui.showInfo(Ui.chat.id)
hand.wait(500)
drawer("Chat theme", 400)
opened()
click("Theme of Emma Clarke", 100)
Core.send({ do: "set_for", key: "looks", chat: Ui.chat.id, value: { theme: "lemon", wallpaper: "default" } })
holds("one of its own", () => ground() !== all && ground() !== usual)
hand.press("Escape")
hand.wait(300)
open("Noah Bennett")
holds("the others keep theirs", () => ground() === all)

// A picture of one's own
Core.send({ do: "wallpaper_picture", path: painting, chat: Ui.chat.id })
holds("a picture", () => find(pane, "doodles").picture !== "")
hand.wait(700)
picture("look-picture")
Core.send({ do: "set_for", key: "looks", chat: Ui.chat.id })
holds("and none again", () => find(pane, "doodles").picture === "")
Ui.set("chat_theme", "default")
holds("the usual one", () => ground() === usual)

// A tone for one chat
Ui.showInfo(Ui.chat.id)
hand.wait(500)
drawer("Notification tone", 400)
opened()
click("Knock", 300)
picture("look-tone")
click("Save", 400)
holds("its own tone", () => settings().tones[Ui.chat.id] === "tone-knock")
reach("Knock", window.width - 200, 600)

// Nobody reads along while another window is in use
Ui.set("privacy_screen", true)
window.face.inUse = false
hand.move(-5, -5)
hand.wait(400)
holds("blurred", () => window.face.blurred)
picture("look-blurred")
window.face.inUse = true
holds("clear again", () => !window.face.blurred)
