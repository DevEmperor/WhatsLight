# Command line

An installed WhatsLight is `~/.local/bin/whatslight`. On most systems this folder is searched for programs, so `whatslight` is enough.

| Command | What it does |
|---|---|
| `whatslight --toggle` | Shows the window, or hides it if it is in front |
| `whatslight --hidden` | Starts in the tray |
| `whatslight --open settings` | Opens a page: chats, calls, status, channels, settings or new-chat |
| `whatslight --send photo.jpg` | Sends files, the window asks to whom |
| `whatslight --call mute` | In a call: accept, end or mute |
| `whatslight --lock` | Locks it, if it has a code |
| `whatslight --quit` | Quits it, also in the tray |
| `whatslight --demo` | Shows made-up chats without an account |
| `whatslight --version` | Says which version it is |

A second start talks to the WhatsLight that is already running. Links of the kind `https://wa.me/…` and `whatsapp://…` work as an argument too:

```bash
whatslight "https://wa.me/15550100?text=Hello"
```

opens the chat with this number and puts the text into the field. It is never sent by itself.
