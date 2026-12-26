// Dialogs take the first letters, even those typed while they still open
const typed = where => {
    hand.type("Music")
    const text = () => window.activeFocusItem ? window.activeFocusItem.text : undefined
    hand.check(where + " takes the first letters", text() === "Music")
    hand.wait(300)
    hand.check(where + " keeps them", text() === "Music")
}

const dialogs = {
    list: {},
    input: { title: "Name", text: "", run: () => {} },
    proxy: {},
    poll: {},
    location: {},
    textStatus: {},
    newEvent: {},
    backup: {},
    code: { key: "app_lock" }
}
for (const name of Object.keys(dialogs)) {
    Ui.dialog(name, dialogs[name])
    typed(name)
    hand.press("Escape")
    holds(name + " closes", () => Ui.covers === 0)
}
hand.press("Alt+K")
typed("palette")
hand.press("Escape")
