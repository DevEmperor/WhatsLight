# Guide

What WhatsLight does differently from WhatsApp Web, and where things are. Everything else works as you know it from there. If something does
not work, look into [Troubleshooting](TROUBLESHOOTING.md).

- [Link your phone](#link-your-phone)
- [Window, tray and one key for all](#window-tray-and-one-key-for-all)
- [Voice messages as text](#voice-messages-as-text)
- [Calls](#calls)
- [Notifications](#notifications)
- [Looks](#looks)
- [Privacy](#privacy)
- [Files and backup](#files-and-backup)
- [Several accounts](#several-accounts)
- [GIFs and stickers](#gifs-and-stickers)
- [Shortcuts](#shortcuts)
- [Command line](#command-line)

## Link your phone

Start WhatsLight and scan the QR code: open WhatsApp on your phone, then **Linked devices → Link device**. If you cannot scan, choose **Log in
with phone number** and type the code on the phone.

**Load my whole chat history** asks your phone for everything it has, which takes longer. Without it you get the last months, as in WhatsApp
Web.

WhatsLight counts as one of your four linked devices and appears there with its name. Your phone does not have to stay online, but WhatsApp
logs out linked devices if the phone was not used for about 14 days.

To look around first, `whatslight --demo` shows made-up chats and never connects.

## Window, tray and one key for all

WhatsLight keeps running in the tray when you close the window, and comes back where it was. **Settings → General** has the switches:

- **Tray icon in one color** makes it fit the other icons of your panel
- **Dot only for new messages** shows the dot when a message comes while you are not looking, and removes it as soon as you open WhatsLight.
  Switched off, the dot stays as long as there is an unread chat
- **Start with the desktop**, and **Start without a window**
- **Global shortcuts** opens the settings of your desktop. One key starts WhatsLight, shows its window and hides it again, for example
  Meta+W

You can send files from the file manager with **Send with WhatsLight**, and drop them on a chat or on the window.

## Voice messages as text

![A voice message with its text below](pictures/voice-dark.webp)

Move the pointer over a voice message and click the button beside it. The text appears below the message, and a click on a word plays
from there. Videos work too. Everything happens on your computer.

The first time, WhatsLight offers the speech model. It has about 700 MB and understands 25 European languages, which it recognises by
itself. If you use [Handy](https://handy.computer) with the model Parakeet Ultra, there is nothing to download, both share the file.

**Settings → Transcription** says which graphics card is used, after how much time the model leaves the memory, and deletes the model or
all transcripts.

## Calls

![A group call](pictures/call.webp)

Voice and video calls, groups, call links and sharing the screen work like in WhatsApp. A call has its own window that can stay in front or
shrink into a corner. The arrow beside the microphone changes the devices during a call.

**Settings → Calls** has a test for microphone, speaker and camera, noise suppression, and the switch that pauses your music meanwhile.

Group calls with more than four people can end by themselves. That is a known fault in the library that WhatsLight uses.

## Notifications

You can answer in the notification or mark the chat as read. **Settings → Notifications** has:

- **Quieter groups**: after a notification, a group stays quiet for ten minutes unless somebody mentions you
- **Do not disturb** for an hour, until tomorrow, or until you turn it off
- Tones for messages and groups. A single chat can have its own, under **Notification tone** in its info

## Looks

![Settings with another accent colour](pictures/accent.webp)

**Settings → Chats → Accent color** replaces the green everywhere: buttons, badges, links and your own messages. Chats can also have a colour
and a background of their own, under **Default chat theme** for all, or under **Chat theme** in the info of one.

**Settings → General** has the zoom, the scroll speed and the title bar.

## Privacy

- **App lock** asks for a code when WhatsLight starts, after a while without use, and together with the screen
- **Privacy screen** blurs the chats while you use another window
- **Hide locked chats** takes them out of the chat list. Typing your secret code into the search opens them
- **Link previews** can be switched off, because loading a preview shows your IP address to the page
- **Account information** requests the report about your account from WhatsApp

Photos lose the place where they were taken and the notes of the camera before they are sent. If you want to keep them, send the photo as a
document.

The messages and keys on your disk are encrypted, and the key is in the password store of your desktop. Files that you downloaded are not
encrypted, so that other programs can open them. The [privacy policy](../PRIVACY_POLICY.md) lists everything that is stored or sent.

## Files and backup

**Settings → Storage** says what is downloaded automatically, where saved files go, and how much space they may take. Reaching the limit
removes the oldest files, the messages stay.

**Back up chats** writes all messages of the account into one file. It is encrypted with a password that nobody can recover. Photos and other
files are not in it. **Restore backup** adds what is missing and deletes nothing.

**Export chat** at the end of the chat info writes a readable copy, as text or as a ZIP file with the pictures.

## Several accounts

Click your picture at the bottom left, then **Add account**. All accounts stay connected and notify you, also those that are not shown. Each
can be muted. Ctrl+Alt+N goes to the next one.

## GIFs and stickers

The search for GIFs uses [KLIPY](https://klipy.com) and needs a free key from there. Put it into **Settings → General → KLIPY key**.

Stickers can be made from your own pictures, and a link to a sticker pack of Signal adds the whole pack.

## Shortcuts

Alt+K opens the command palette, which finds chats and commands by their name.

![The command palette](pictures/palette-dark.webp)

| Action | Keys |
|---|---|
| Search chats / search in the chat | Ctrl+F or Ctrl+K / Ctrl+Shift+F |
| New chat / new group | Ctrl+N / Ctrl+Shift+N |
| Next / previous chat | Ctrl+Tab / Ctrl+Shift+Tab |
| Chat 1 to 9 | Ctrl+1 to Ctrl+9 |
| Back to the chat list, close the chat | Esc |
| Hide or show the chat list | Alt+H |
| Archive / mute / mark as unread | Ctrl+Shift+A / Ctrl+Shift+M / Ctrl+Shift+U |
| Reply / forward / star | Alt+R / Ctrl+Alt+D / Alt+8 |
| Edit the last message | Ctrl+Up |
| Attach / emoji / GIF / sticker | Alt+A / Ctrl+E / Ctrl+Shift+G / Ctrl+Shift+S |
| Record / pause / send a voice message | Ctrl+Alt+Shift+R / Alt+P / Ctrl+Enter |
| Settings / lock / quit | Ctrl+, / Alt+L / Ctrl+Q |
| In a call: mute, camera, hand, screen, end | Ctrl+Alt with M, V, H, S, W |

**Settings → Keyboard shortcuts** shows all of them.

## Command line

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

A second start talks to the WhatsLight that is already running. Links of the kind `https://wa.me/…` and `whatsapp://…` work as an argument
too.
