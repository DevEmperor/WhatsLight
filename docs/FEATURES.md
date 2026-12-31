# Feature list

Everything WhatsLight should be able to do. The goal is WhatsApp Web as a native Linux app: same look, same
wording, same behaviour, but fast, light and properly integrated into the desktop.

Sources, all read on 2026-12-24:

- ZapFast 0.22.2 (`a9992c0`), complete source and handbook
- whatsapp-rust 0.9.0 (`f09ab9d`), complete public interface
- WhatsApp Web, client revision 1060685110, public files (labels, components, sizes)
- Issue trackers of both projects

The list comes from reading source code, so "exists" means "the code is there", not "proven to work". What of it is
built stands in [Version 0.5](#version-05).

## Version 0.5

All stages are built, except for what the table below names. Every feature was clicked through with made-up chats, in the
light and the dark theme and in three window sizes. The versions since 0.3 bring changes from daily use: an accent colour,
communities and settings closer to WhatsApp Web, faster and softer scrolling, pictures for videos, a window that comes back
where it was, and a tray icon in one colour. Version 0.4 was about looks: sharp text and lines at every scale of the desktop,
round corners everywhere, new signs of waiting, and a transcription that shows how far it is. Version 0.5 transcribes on the
graphics card, with the library and the model of Handy, and has one key that starts WhatsLight, shows and hides it.

What does not work, or only in part:

| Feature | Now | Reason |
|---|---|---|
| Accounts that require a passkey | WhatsLight explains it. They can only be linked while the passkey is removed on the phone | The confirmation belongs to web.whatsapp.com, a program on the computer cannot give it |
| Group calls with more than four people | They can end by themselves | Known fault in the library, relay error 456 |
| See who speaks in a group call | Missing | The library does not tell |
| Move a call to another device | Missing | Not in the library |
| Call several people without a group | Start with one, then add the others | WhatsApp gives linked devices no other way |
| Sound of a shared screen | Only the picture is sent | The library sends one sound, the microphone |
| Background blur and effects | Missing | Would need a model that runs during the call |
| Questions for new group members | Missing | Not in the library, and WhatsApp Web has them switched off by default |
| Disappear after reading | Missing | Not in the library, and WhatsApp Web has it switched off by default |
| Restricted chats | Missing | They keep linked devices out on purpose, their messages can only be read on the phone |
| Shared songs | Shown as an unknown message | No type of message for them in the library |
| Strict account settings, two-step verification, list of linked devices | Explained | WhatsApp offers them on the phone only |
| Encrypted media | The archive and the keys are encrypted, downloaded files are not | Other programs could not open them |

Later or only on request: own colour themes from files, more languages.

## Version 0.7

New since the tables below were written, and not in WhatsApp Web:

| Feature | Description |
|---|---|
| Read without a receipt | Look at a chat that stays unread, or send receipts only with an answer or never, for all chats or single ones. Those of others still arrive |
| Who has read it | Pictures of the readers beside an own message in a group, while the pointer is on it |
| Go to a date | A calendar for the open chat, with Ctrl+G, from its menu or with a click on a day |
| What others notice | Receipts for messages, voice messages and status, typing and being online, each with a switch for this computer |
| Deleted messages | What others delete for everyone can be shown again at its place, with its file, if it had arrived before |
| Edit history | Every version of a message that arrived here, with what is new in it |
| Reminders | A message comes back at a time, as a notification that can be ticked off or put off |
| Tags | Own names and colours on messages, with a list for each |
| Unanswered | A filter for people who wrote last and groups that asked for us |
| Undo sending | A message waits for 3 to 30 seconds, off by default |
| Links without tracking | Known marks are taken out of pasted and opened links, off by default |
| Chats in their own windows | As many as wanted, each with its own drawer and field to write |
| Search from the desktop | The start menu of KDE Plasma finds chats |
| Tray menu | Recent chats, new chat, calls, status, mark all as read |
| Compact chat list | Lower rows, off by default |
| Animations | For chats, menus and dialogs, can be switched off |

## Version 0.8

| Feature | Description |
|---|---|
| Earlier profile photos | The photo somebody or a group had before stays in the info, encrypted, with the time until when it was theirs |
| Less memory | About a quarter less after the same steps (276 instead of 358 MB in all, 119 instead of 158 MB written): one graphics driver instead of two, memory goes back to the system, chats nobody has looked at for long are forgotten |
| Links in status updates | Open with a click |
| Reminders for chats | A chat as a whole comes back at a time. Opening it then ticks the reminder off |

## How to read the tables

**Base** says where a feature comes from:

| Mark | Meaning |
|---|---|
| Z | ZapFast has it. The engine part can be reused, the interface is new |
| Z+ | ZapFast has part of it. The gap is named in the description |
| L | whatsapp-rust can do it, ZapFast does not use it |
| N | New, neither project has it |
| Q | Comes with Qt or KDE, little work |

**Stage** says in which step it was planned:

| Stage | Result |
|---|---|
| 1 | Link the phone, read and write in every chat, notifications, tray, installable package |
| 2 | Complete chat window, voice messages with transcription, search, settings |
| 3 | Calls: one to one with voice and video, group voice calls, call links |
| 4 | Managing groups, communities, status, channels |
| 5 | Group video, screen sharing, remaining details |
| – | Later or only on request |

## 1. Linking and connection

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Link with QR code | Code renews itself, steps next to it, as on WhatsApp Web | Z | 1 |
| Link with phone number | Enter the number, type the 8 characters on the phone, copy button | Z | 1 |
| Link accounts that require a passkey | WhatsApp demands it for some accounts. WhatsLight explains why it cannot link them, and what helps | L + N | 5 |
| First sync | Progress in per cent, chats usable while it runs | Z | 1 |
| Full history when linking | Ask the phone for more than the usual period | L | 2 |
| Older messages | Scroll up: local archive first, then the phone | Z | 1 |
| Repair gaps | Fetch missing messages around a position from the phone again | Z | 2 |
| Fill the archive in the background | Slowly fetch older messages of open, pinned and recent chats, off by default | Z | 2 |
| Backup | Save the archive and move it to another computer, still encrypted | N | 5 |
| Reconnect | After standby, network change and silent connections; growing pauses between attempts | Z | 1 |
| Connection banner | Connecting, offline, retry, phone unlinked | Z | 1 |
| Several accounts | All stay connected, own archive each, fast switching, shared unread view | Z | 2 |
| Mute one account | No notifications and no counter for it | Z | 2 |
| Log out | Removes session, archive and media of the account after a question | Z | 1 |
| Proxy | HTTP and SOCKS5, also from the system settings | Z+ | 5 |
| Device name | Neutral app name without the computer's name, set before linking | Z+ | 1 |
| Warning before the version expires | WhatsApp announces when a client version stops working | L | 2 |
| Restriction notices | Reason and remaining time of a temporary ban, limit for new chats, block on contacting new people. No automatic reconnect during a ban | L | 1 |

## 2. Window and navigation

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Layout of WhatsApp Web | Navigation bar, list, chat, right drawer; sizes in [DESIGN.md](DESIGN.md) | N | 1 |
| Navigation bar | Chats, Calls, Status, Channels, Communities, Archived, Locked chats, Media, Settings, profile picture | Z+ | 1 |
| Counters in the bar | Unread chats, missed calls, new status and channel updates | N | 1 |
| Light, dark, system | Follows the desktop live | Z | 1 |
| Chat themes and wallpaper | Colours and wallpaper for all chats or one chat, with and without pattern, own picture | L + Z+ | 2 |
| Narrow window | One column with a back button | Z | 1 |
| Adjustable list width | Drag the border, remembered | Z | 1 |
| Hide the chat list | Leaves only pictures with counters | Z | 5 |
| Accent colour | One of 13 or a mixed one for everything that is green, always light or dark enough to be read. The buttons that accept a call stay green | N | 5 |
| Own colour themes | ZapFast reads them from files and has a second bubble style | Z | – |
| Remember the window | Size, and on KDE the position too | N | 1 |
| Zoom | Ctrl + plus, minus, 0 | Z | 1 |
| Window frame | System frame, own title bar as an option | Z | 2 |
| Chat in its own window | Several chats side by side | N | – |
| Command palette | Alt+K: jump to chats, settings and actions | N | 5 |
| Toasts with undo | For archive, delete and similar actions, as on WhatsApp Web | Z+ | 2 |

## 3. Chat list

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Row | Picture, name, time, preview with sender, ticks, media symbol, draft, typing and recording | Z | 1 |
| Badges | Unread number, marked as unread, mention, muted, pinned, disappearing messages | Z | 1 |
| Longer preview on hover | Shows more of the last message without opening the chat | Z | 5 |
| Filters | All, Unread, Favorites, Groups, own lists | Z+ | 1 |
| WhatsApp lists | Create, rename, reorder, delete, assign chats; synced with the phone. ZapFast only has local labels | L | 2 |
| Search | Chats, contacts and messages in one list, with filters for photos, videos, links, GIFs, audio, documents and polls | Z+ | 1, filters 2 |
| Fast full-text search | Indexed, ignores case and accents, finds parts of words. ZapFast reads the whole archive for every search | N | 1 |
| Pin | 3 chats, more where the account allows it | Z | 1 |
| Mute | 8 hours, 1 week, always | Z | 1 |
| Archive | Own area, "Keep chats archived" also written back to the phone | Z+ | 1 |
| Mark as read or unread | Menu and shortcut | Z | 1 |
| Favorites | Synced in both directions, sortable | Z | 2 |
| Locked chats | Hidden folder with secret code, no notification content | Z | 2 |
| Clear and delete chat | With the choice to keep starred messages | Z+ | 2 |
| Select several chats | Archive, mute, mark as read, add to list, delete | N | 2 |
| Block and report | From the menu, report optionally with the last messages | Z + L | 2 |
| Drag files onto a chat | Opens the chat with the files ready to send | N | 2 |
| New chat | Contacts, own number, new group, new community, new contact, phone number without a contact | Z | 1 |
| Find people by username | Including the username key where one is required | L | 4 |
| Save and edit contacts | First and last name, optional sync to the phone, delete | Z+ | 2 |
| Drafts | Saved per chat and across restarts | Z | 1 |

## 4. Messages

### 4.1 List

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Smooth scrolling | Starts and ends softly with wheel and touchpad, adjustable speed, any chat length, position stays put when pictures load or older messages arrive | Z (rebuilt) | 1 |
| Bubbles | Shape, tail, grouping, spacing, time and ticks as on WhatsApp Web | N | 1 |
| Date chips | In the list and floating while scrolling | Z | 1 |
| Unread divider | Chat opens there, or at the first mention | Z | 1 |
| Jump down button | With number of new messages, second button for mentions and reactions | Z+ | 1 |
| Ticks | Pending, sent, delivered, read, played, failed | Z | 1 |
| Failed messages | Clear mark and "Try again". ZapFast cannot resend | N | 1 |
| Outbox | Messages written offline are sent once after reconnecting | N | 2 |
| System lines | Joined, left, removed, renamed, admin changes, timer, encryption notice, changed security code. ZapFast shows almost none | N | 1 |
| Read more | Long messages are folded | N | 1 |
| Mark and copy text | Across several messages, with time and name as on WhatsApp Web | Z (rebuilt) | 2 |
| Search in the chat | Drawer on the right with all hits, up and down, jump to a date with a calendar | Z | 1 |
| Search by kind and sender | Photos, links, documents, polls; messages of one person | N | 2 |
| Jump to quoted message | Loads what is missing and highlights the target | Z | 1 |
| Typing and recording | In list and header, for groups with names | Z | 1 |
| Message still missing | "Waiting for this message", replaced when it arrives | Z | 1 |

### 4.2 Content types

| Type | Behaviour | Base | Stage |
|---|---|---|---|
| Text | Bold, italic, strikethrough, inline code, code block, quote, bulleted and numbered lists | Z+ | 1 |
| Emoji | Large when alone, up to three | Z | 1 |
| Links | Preview card with picture, title, address. An address that only looks like another one is marked, has no card and asks before it opens | Z+ | 1 |
| Phone numbers, mail addresses, dates | Clickable, with a menu | Z+ | 2 |
| Mentions | Coloured, click opens the person; `@all` | Z+ | 1 |
| Photo | Correct size before loading, HD version when available | Z+ | 1, HD 2 |
| Album | Grid of four with "+N" tile, opens as gallery | Z+ | 1 |
| Video | Plays in the bubble and in the viewer, loads only when needed | Z | 1 |
| GIF | Plays by itself while visible. ZapFast plays it only on hover | Z+ | 1 |
| Round video message | Watch; record and send | Z+ | 2, sending 5 |
| Motion photo | Play the moving part | Z | 5 |
| Voice message | See section 6 | Z | 1 |
| Audio file | Player with position and speed | Z | 1 |
| Document | Icon, name, pages, size, first page preview; open, save | Z+ | 1, preview 2 |
| PDF viewer | Read PDFs inside the app | N | 5 |
| Sticker | Still, animated, Lottie, with sound | Z | 1 |
| Sticker pack | Look at it and add it | Z | 2 |
| Location | Map picture, name, address, open in map app | Z | 1 |
| Live location | Last known position. The library cannot follow it further | Z+ | 5 |
| Contact cards | All contacts of a card, message, save. ZapFast shows only the first | Z+ | 1 |
| Poll and quiz | Vote, bars, voters beside the chat, right answer in a quiz, end date | Z+ | 2 |
| Event | Card with date, place, answers, add to calendar | L | 4 |
| Events page | All own events and invitations in one place | L + N | 5 |
| Shared song | Card with title and artist, listen where possible | N | 5 |
| Group invite | Card with picture and join button | L | 2 |
| View once | WhatsApp does not hand the content to linked devices, so it stays a notice | Z | 1 |
| Business messages | Buttons, lists, carousels, templates, copy code | Z | 2 |
| Products and orders | Show the card; ordering stays on the phone | L | 5 |
| Channel post, status reply | Show with its origin | Z+ | 4 |
| Call entry | Direction, length, call back | Z | 1 |
| Scheduled call | Card with join button | N | 5 |
| Deleted message | Notice in the bubble | Z | 1 |
| Shared message history | Notice when group history was shared with new members, open it | L | 5 |
| Unknown types | Readable notice instead of an empty bubble, nothing is dropped silently | Z+ | 1 |

### 4.3 Actions

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Message menu | Arrow in the bubble on hover, right click, keyboard; order and wording of WhatsApp Web | Z (rebuilt) | 1 |
| Reply | Quote with thumbnail, by menu, shortcut or double click | Z | 1 |
| Reply privately | From a group into the one-to-one chat | Z | 2 |
| React | Six quick reactions, full picker with skin tones, change, remove, list of people | Z+ | 1 |
| Edit | Text and captions within 15 minutes. ZapFast cannot edit captions | Z+ | 1 |
| Delete for me, delete for everyone | With the periods WhatsApp allows | Z | 1 |
| Delete as group admin | Remove messages of others for everyone | L | 2 |
| Forward | To several chats, with search, optional message, "Forwarded" and "Forwarded many times" labels | Z+ | 1 |
| Star | Synced, list of all starred messages, per chat too | Z | 2 |
| Pin | 24 hours, 7 days, 30 days; bar at the top. ZapFast only knows 7 days | Z+ | 2 |
| Keep in chat | In chats with disappearing messages | L | 4 |
| Copy | Text, link, picture, selection | Z | 1 |
| Save as, open, show in folder | Portal dialog, remembers the folder | Z | 1 |
| Message info | Read, delivered and played per person | Z | 2 |
| Select several | Forward, star, copy, download, delete; Shift for ranges | Z+ | 2 |
| Several messages as one picture | Copy or send, as they look in the chat, with the date and without your own stars, tags and reminders | N | – |
| Report message | Goes to WhatsApp, nobody in the chat is told | L | 4 |
| Earlier versions of an edited message | Only what arrived on this computer | N | – |

## 5. Writing

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Input field | Grows with the text, Enter sends, Shift+Enter new line, adjustable | Z | 1 |
| Formatting | Shortcuts and a bar above the selection, formatted while typing | Z+ | 2 |
| Spell check | Several languages at once, apart from the language of the app, suggestions and own words in the context menu, dictionaries to download. Missing in ZapFast and often asked for | N | 2 |
| Emoji picker | Categories, recent, search, skin tones, `:name` suggestions. ZapFast has no skin tones | Z+ | 1 |
| Text to emoji | `:-)` becomes an emoji, can be switched off | N | 2 |
| GIF picker | Trends, search, favorites from KLIPY. Needs a free access key | Z+ | 2 |
| Sticker picker | Recent, favorites, packs, search; favorites synced | Z | 2 |
| Create stickers | From a picture: crop, transparent background, text, drawing | Z+ | 5 |
| Own sticker packs | Create, sort, share as a pack | Z | 5 |
| Import sticker packs | `.wastickers` files and Signal links | Z | 5 |
| Mentions | List while typing, `@all` | Z | 1 |
| Link preview | Appears while typing, can be removed, can be switched off for privacy | Z | 2 |
| Paste and drop | Pictures, files, text; plain text with Ctrl+Shift+V | Z | 1 |
| Undo and redo | Per chat | Q | 1 |
| Typing and recording notice | Sent to the other side, can be switched off. ZapFast never sends "recording" | Z+ | 1 |
| Disabled states | Blocked, only admins may write, left the group, group suspended | Z | 1 |
| Scheduled messages | Text, photo and video up to 14 days ahead. WhatsApp enables it per account | L | 5 |

### Attachments

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Attach menu | Document, Photos & videos, Camera, Audio, Contact, Poll, Quiz, Event, New sticker, Location | Z+ | 1, all entries by 4 |
| Preview before sending | Thumbnails, order, one caption per file. ZapFast has only one caption for all | Z+ | 1 |
| Send as album | Several pictures arrive as one album | N | 2 |
| Quality | Standard or HD, default in the settings | N | 2 |
| Remove metadata | Location and camera data are stripped from photos. ZapFast sends JPEG files unchanged, including GPS | N | 1 |
| Picture editor | Crop, rotate, draw, text, shapes, stickers, blur, undo | Z+ | 2 |
| Video | Trim, mute, send as GIF. What phones cannot play is converted, whatever the ending of the file says | N | 5 |
| Camera | Photo and video, choice of camera | Z+ | 2, video 5 |
| Send as document | Original file, unchanged | Z | 1 |
| View once | Photo, video and voice message. ZapFast sends only one photo | Z+ | 2 |
| Contacts | Send one or several contacts. Missing in ZapFast | L | 2 |
| Location | Search on a map or paste a link | Z+ | 5 |
| Poll, quiz | 2 to 12 options, several answers, end date, hide voters | Z + L | 2 |
| Event | Name, time, place, call link, reminder, plus one | L | 4 |
| Large files | Up to 2 GB, read in pieces instead of filling the memory; progress, cancel, resume | Z+ | 2 |

## 6. Voice messages and transcription

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Play | Waveform, drag to any position, 1×, 1.5×, 2× with unchanged pitch, picture of the sender | Z+ | 1 |
| Speed | Remembered for all chats or per chat | Z | 2 |
| Keep playing | Next voice message follows, playback continues when changing chats, with a bar to pause and jump back | Z | 2 |
| Played mark | Microphone in the accent colour, sent only when really played | Z | 1 |
| Record | Waveform, pause, listen before sending, discard. ZapFast has no pause and no preview | Z+ | 1, pause 2 |
| **Transcribe** | Click the button in the bubble or turn on automatic transcription for new incoming voice messages. Runs on this computer, shows how far it is and can be stopped | N | 2 |
| **Optional download** | The app comes without a speech model. The first click on Transcribe or the settings offer the download, with size, progress and a way to delete it | N | 2 |
| **Text in the bubble** | Under the waveform, a long one scrolls in a small area, can be copied; click a word to jump there | N | 2 |
| **Search** | Transcripts are found by the normal search | N | 2 |
| **Languages** | 25 European languages, recognised automatically | N | 2 |
| **Graphics card** | Runs on it if there is one, otherwise on the processor. The settings can choose | N | 5 |
| **Shared with Handy** | The dictation program Handy uses the same model. If it is there, nothing is downloaded | N | 5 |
| **Stored safely** | Transcripts live in the encrypted archive, deleted together with the message | N | 2 |
| **Memory** | Models run in a separate process that starts on demand and quits when idle, after a time that can be set | N | 2 |
| Transcribe audio files and videos | Same function for other sound | N | 5 |

Transcribing never marks a message as played.

## 7. Media

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Viewer | Zoom, move, rotate, film strip, arrow keys, reply, react, forward, star, save | Z+ | 1 |
| Video player | Full screen, volume, speed, picture in picture | Z+ | 2 |
| Media, links and docs | Per chat, by month, multi-select | Z+ | 2 |
| Media from all chats | Own page as on WhatsApp Web, sorted, filtered by sender | N | 5 |
| Automatic download | Separately for photos, audio, videos, documents | Z+ | 2 |
| Animated pictures | Autoplay for GIFs, stickers and emoji can be switched off | N | 2 |
| Download folder | Own folder per account and chat, no file is overwritten | Z | 2 |
| Expired media | Asked from the phone again, and a reason if it cannot send them | Z+ | 1 |
| Hardware decoding | Video through the graphics card where possible | N | 3 |
| Storage | Use per chat and type, delete large files, upper limit | Z+ | 4 |

## 8. Chat info, groups, communities

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Contact info | Picture, name, number, about, common groups, media, starred, mute, block, report | Z+ | 1 |
| More contact fields | Birthday, address, mail, as on WhatsApp Web | N | 5 |
| Unknown sender or group | Card with block, report, leave and add, shows common groups and who added me | N | 2 |
| Disappearing messages | Off, 24 hours, 7 days, 90 days, default for new chats | Z+ | 2 |
| Disappear after reading | Waits for the library and for WhatsApp to switch it on | N | – |
| Advanced chat privacy | Shown, set where the library allows it | L | 4 |
| Security code | Compare with the contact, notice after a change | L | 4 |
| Export chat | Text or ZIP with media | Z | 4 |
| Create group | Members, name, picture, timer, permissions | Z+ | 2 |
| Edit group | Name, description, picture, also made from an emoji or sticker | Z+ | 2 |
| Members | List with search, add, remove, make admin, member tags | Z+ | 2, tags 4 |
| Permissions | Who may send, edit, add, invite; approve new members | Z+ | 2 |
| Join requests | See, approve, reject. ZapFast sends you to the phone | L | 4 |
| Questions for new members | Read and answer where a group asks them | N | 5 |
| Invite link | Copy, share, QR code, reset | Z+ | 2 |
| Share history with new members | Choice when adding someone | L | 4 |
| Leave and delete group | Also with past members in the list | Z+ | 2 |
| Communities | See, join groups, announcements | Z | 4 |
| Manage communities | Create, link groups, roles, deactivate | L | 4 |
| Comments in announcements | Read and write | L | 5 |

## 9. Status and channels

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Watch status | Ring, moves on by itself, pause, keys, seen notice | Z+ | 4 |
| Reply and react to status | Lands in the chat | L + N | 4 |
| Mute status of a person | Synced | L | 4 |
| Post status | Text with colour and font, photo, video, voice | Z+ | 4 |
| Own status | See viewers, delete | L | 4 |
| Audience | Contacts, except, only; shown before posting | Z+ | 4 |
| Follow channels | Read, older posts, react, vote, mute, leave | Z+ | 4 |
| Find channels | Search and categories, open channel links | L + N | 5 |
| Run a channel | Create, post, edit, statistics, admins | L | 5 |
| Broadcast messages | Receive only. The library refuses to send to lists | Z | 1 |

## 10. Calls

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Voice call | Call, accept, decline, mute, call length, ring tone | Z | 3 |
| Video call | Camera on and off, switch from voice, change camera, rotation | Z | 3 |
| Incoming call | Notification with Accept and Decline, own small window, rings also when the main window is closed. ZapFast has no buttons there | N | 3 |
| Call window | Separate, always on top if wanted, chat stays usable | N | 3 |
| Devices | Change microphone, speaker and camera during the call, follows Bluetooth headsets, input level, test | Z+ | 3 |
| Echo and noise | Echo cancellation, noise suppression with a switch, automatic level | Z+ | 3 |
| Stay awake | No standby during a call, music pauses | N | 3 |
| Group voice call | Start, join a running one, see who speaks | Z | 3 |
| More than four people | Known fault in the library (relay error 456) that ends the call. Has to be fixed there | N | 3 |
| Add people | During the call, ring them again | L | 3 |
| Raise hand, reactions | Send and see | L | 3 |
| Call links | Create, share, preview, join | Z + L | 3 |
| Waiting room | Wait, let people in, turn them away | L | 3 |
| Calls page | History, missed calls, favorites, search, clear, call a number | Z+ | 3 |
| Silence unknown callers | Setting of the account | Z | 3 |
| Second call | Shown while talking, decline or switch | Z+ | 5 |
| Group video | Tiles, pin one, up to 32 people. Experimental in every project: own picture freezes for others | Z+ | 5 |
| Screen sharing | Send through the desktop portal, choose screen or window, with sound; see others | L + N | 5 |
| Background blur, effects | On this computer | N | 5 |
| Schedule a call | Event with call link | L | 5 |
| Move a call to another device | Not in the library | N | – |

WhatsApp enables calls per account. This has to be checked with our account before stage 3.

## 11. Desktop integration

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Tray icon | In green or in the one colour of the panel. Its dot comes with a message while nobody looks at WhatsLight and goes with the next look, or stays for everything unread. A moon in it says that "Do not disturb" is on. Left click shows and hides, menu with accounts, do not disturb, lock, quit | Z+ | 1 |
| Close to tray | Only if a tray exists, otherwise quits | Z | 1 |
| Low memory in the background | The interface is unloaded when the window closes, connection stays | N | 1 |
| Notifications | Picture, name, text; one for every message, removed when read on any device | Z+ | 1 |
| Reply in the notification | Also "Mark as read". Missing in ZapFast | N | 1 |
| Click opens the message | Window really comes to the front under Wayland | Z+ | 1 |
| What is notified | Messages, groups, mentions, reactions, status, calls each with a switch, tone per chat | Z+ | 2 |
| Quieter group chats | One notification per chat, then a pause; mentions always | Z | 2 |
| Sounds in the app | Sending and receiving in the open chat, can be switched off | N | 2 |
| Do not disturb | Respects the desktop setting, for own sounds too | N | 1 |
| Badge on the task bar | Number of unread chats | Z | 1 |
| Start at login | Hidden in the tray, or with the window | Z | 1 |
| One instance | Second start brings the window forward | Z | 1 |
| Links | `whatsapp://`, `wa.me`, group, call and channel links; a prepared text becomes a draft and is never sent by itself | Z+ | 2 |
| Command line | Open a chat or link, start hidden, quit | Z | 2 |
| Date and time | In the format of the system | Q | 1 |
| Share to WhatsLight | From the file manager: "Send with WhatsLight" | N | 5 |
| Media keys | Control voice messages, other players pause meanwhile | Z+ | 2 |
| Global shortcuts | One key starts WhatsLight, or shows and hides its window; others accept, end or mute a call | N | 5 |
| Standby | Saves before, reconnects after | Z | 1 |
| File dialogs, open, show in folder | Of the desktop | Z | 1 |
| Search from the desktop | Find chats in KRunner | N | – |
| Package | One AppImage for nearly every Linux, which installs itself into the menu. A package for Arch Linux can be built | N | 1, AppImage since 0.6 |
| New versions | Found once a day, with what is new, and installed with one click. Signed with a key | Z+ | 0.6 |
| Log for finding faults | Contains no names, numbers or messages | Z | 1 |
| Accessibility | Screen reader, complete use by keyboard, large text, less motion | Z+ | 1 onwards |

## 12. Privacy and security

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Encrypted archive | Key in the desktop's keyring | Z | 1 |
| Encrypted session | ZapFast stores the session keys in the clear. Whoever copies the file has the linked device | N | 1 |
| Encrypted media | Downloaded files in the cache | N | 4 |
| App lock | Password, after 1, 15, 60 minutes or 8 hours, together with the screen lock | Z+ | 2 |
| Privacy screen | Blurs names, messages, pictures until the mouse is over them | N | 2 |
| Account privacy | Last seen, online, picture, about, status, groups, calls, read receipts, "My contacts except" | Z+ | 2 |
| Block list | See, add, remove | Z | 2 |
| Messages from unknown accounts, strict settings | Same switches as WhatsApp Web | L | 4 |
| Link previews off | Synced with the phone | L | 2 |
| Online only when visible | Otherwise the phone would stop notifying | Z | 1 |
| Safe links | Only web and mail links open, hidden characters are refused | Z | 1 |
| Damaged media | A faulty picture or video must never take the app down | N | 2 |
| No tracking | No telemetry, connections only to WhatsApp and to services the user switches on | N | 1 |

## 13. Settings and profile

| Feature | Behaviour | Base | Stage |
|---|---|---|---|
| Settings as on WhatsApp Web | Search, Account, Privacy, Chats, Notifications, Keyboard shortcuts, Help | Z+ | 1, complete 2 |
| Profile | Name, picture, about with emoji and expiry. ZapFast uses an old way that current phones ignore | Z+ | 2 |
| Username | Set, change and delete it, with the key strangers need beside it | N | 4 |
| Own QR code | To add me as a contact | N | 4 |
| Voice and video | Devices, levels, test, noise suppression | Z+ | 3 |
| Transcription | Download or delete the model, what it runs on, how long it stays in memory, delete results | N | 2 |
| Keyboard shortcuts | Those of the WhatsApp desktop app, overview in the app | Z+ | 1 onwards |
| Languages | English and German, every text goes through the translation layer | Q | 1, others – |
| Reports from WhatsApp | Request, cancel, download and delete the report on the account or on channels | N | 4 |
| Two-step code, linked devices | Only on the phone, the settings say so | – | 2 |

## 14. Quality goals

| Goal | Measure |
|---|---|
| Fast | Chat opens without visible delay, scrolling at the refresh rate of the screen with 50,000 messages |
| Light | Less memory than ZapFast, which names about 200 MB when idle; no processor use when nothing happens |
| Reliable | No message lost, doubled or out of order, also after standby, network change and crash |
| Consistent | A person is one chat, whether known by number, username or internal id |
| True to the original | Side-by-side comparison with WhatsApp Web for every screen |
| Tested | The engine tests of ZapFast keep running, own tests for state, list and bridge |

The numbers are targets. They are measured for the first time at the end of stage 1.

## 15. Not planned

| What | Why |
|---|---|
| Business tools: ads, catalogue, customer manager, organisation admin, AI agents for shops | Large part of WhatsApp Web, of no use for a private account |
| Payments | Only in a few countries, not in the library |
| Meta AI pages, image generation, assistants | Not in the library beyond plain chat. Writing with Meta AI as a normal chat works |
| Opening view-once media | The phone never shares the content with linked devices, they only get a marker. WhatsApp Web shows the same notice: "you can only open it on your phone" |
| Summaries of voice messages or chats | Left out on purpose, transcription is enough |
| Bulk or automatic messages | A risk for the account |
| Sending to broadcast lists | Refused by the library, one of the known reasons for bans |

## Risks

- **The account.** WhatsLight is an unofficial client. WhatsApp can restrict or ban accounts. No report of a ban
  was found in the trackers of ZapFast and whatsapp-rust, which proves nothing. There is no second number for
  tests, so the interface is developed with made-up chats and a real account is linked as late as possible.
- **Changes at WhatsApp.** Formats change without notice. whatsapp-rust has to be updated every few weeks.
- **Group calls** depend on faults that have to be solved in the library.
- **Rights.** WhatsLight will be published. WhatsApp's name, logo, icons, wallpaper and sounds belong to WhatsApp, so
  WhatsLight gets its own app icon, icon set, wallpaper pattern and sounds. They follow the same style, size and
  weight, but every line is drawn for WhatsLight or comes from a free set.
