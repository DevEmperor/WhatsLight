# Changelog

What changes for the people who use WhatsLight.

## 0.10.0 (31 December 2026)

- **Several messages as one picture:** select messages, then copy or send them as one picture
- **Videos play on every phone,** also those that apps save in a newer format such as VP9
- HDR videos keep their colors when they are sent
- With read receipts off in your account, you no longer see those of others, except in groups
- The right mouse button has a menu for the open photo or video, and Ctrl+C copies the photo
- The strip below an open photo shows the photo you opened, not the oldest ones
- Long screenshots keep enough detail to be read

A video that arrived as "not available" before has to be sent again.

## 0.9.1 (30 December 2026)

- People who are not in your contacts now have a name too if they only react or vote
- A name that is known already stays when the number of its owner becomes known later

WhatsApp sends these names only with something new, so older reactions keep the number until the person does something again.

## 0.9.0 (29 December 2026)

- **German:** the whole app, chosen in Settings → General, or like the desktop by itself
- **Spelling in several languages at once,** whatever the language of the app is
- Dictionaries for about 80 more languages and countries can be downloaded in the settings
- Words you added to your dictionary can be removed again
- Emoticons such as :p wait for a space, so `:party` finds the party emoji
- A second emoji can be typed with a colon right after the first one
- Escape closes the chat you found, and the next Escape the search

## 0.8.2 (28 December 2026)

- The votes of a poll stand beside the chat, the leading answer first, and a click shows names
- Polls have the round ticks of WhatsApp Web, and all ticks are sharper and centred

## 0.8.1 (28 December 2026)

- **Tell me when online** is gone again, it only worked while you were online yourself

## 0.8.0 (28 December 2026)

- Takes about a quarter less memory, and gives back what it no longer needs
- Earlier profile photos stay in the contact info when somebody changes theirs
- Status videos that were a photo with music play, and links in a status open
- The key brings a window that is behind others to the front, instead of hiding it
- Whole chats can have a reminder, and one notification tells you when somebody is online
- The chat list shows with a green microphone which voice messages nobody has heard yet
- Many small repairs of the look, after a walk through every page with real chats
- The engine of ZapFast 0.23.0 with more than a hundred repairs

Earlier photos begin with the first change that this version sees, because WhatsApp only has the current one. **Settings → Chats → Keep earlier
profile photos** switches it off.

**Tell me when online** is in the contact info. It works while you are online yourself, tells you once, and keeps no record.

Smaller changes and repairs:

- Undo sending is set with a slider, and the button to react opens all emoji
- An open chat closes when you mark it as unread, so that it stays unread
- A photo or voice message that answers a long text is no longer in a bubble wider than itself
- Deleted messages lose what they quoted, their reactions and their ticks
- The menu of a deleted message has no line at its top, and no entries that do nothing
- The channels in **Find channels** have their pictures
- The ring for older messages no longer covers the day
- The icons in the menu of the tray icon all have the same color
- Equal space above and below in quotes, more between a name and the line below it
- Longer descriptions in the settings, and shared documents and links, are easier to read
- Videos whose index is at the end of the file, as many recorders write it, are sent in a way every phone can open
- Copies of files that were sent are removed after a restart in every case
- A notification waits until a message can be read, instead of saying that it is not supported
- Muted and archived groups notify you when somebody mentions or answers you
- The search finds messages that have all the words, in any order
- An edit that could not be sent comes back into the text field
- A sticker appears in the chat at once, and one that failed can be sent again
- A picture with a see-through background keeps it
- A message that was deleted for everyone stays deleted when it arrives once more
- Audio interfaces with more than two inputs record your voice
- What you see in the status on your phone counts as seen here, also if it arrives later

## 0.7.0 (28 December 2026)

- Read chats without sending receipts, and still see who has read your messages
- See messages as they were before somebody edited or deleted them
- Reminders, tags of your own, and a filter for chats that wait for an answer
- Chats open in windows of their own, and Ctrl+G goes to any day of a chat
- Small pictures beside your message show who in the group has read it
- Undo sending, links without tracking, and a click that keeps a sticker
- Animations for chats, menus and dialogs, and a compact chat list
- The start menu of KDE finds your chats, and status goes on from person to person

Some of it waits to be switched on in Settings → Chats: **Undo sending**, **Remove tracking from links** and **Compact chat list**. Receipts
are in Settings → Privacy → **Send read receipts**. The [wiki](https://github.com/DevEmperor/WhatsLight/wiki) explains all of it.

Deleted messages have **Show** beside them if they had arrived on this computer before. That begins with this version.

Smaller changes and repairs:

- You choose what others notice from this computer: receipts, typing, and whether you are online
- Links lose what only says who shared or clicked them, when you paste or open one
- Who reacted, and the search for an emoji to react with, open at the message instead of in a dialog
- Notifications have a button that reacts with 👍, or with another emoji of your choice
- `:heart` suggests every emoji that fits, in a row that scrolls, with the ones you used last at the left
- The menu of the tray icon opens recent chats, starts new ones and calls, and marks everything as read
- What you see in the status counts as seen on your phone too
- In a narrow window the chat list shrinks to pictures by itself, and the window can be made smaller than before
- The search finds chats and contacts whose names are typed without capital letters or accents
- A status waits until its picture or video is there, and one that cannot be opened is loaded once more
- An answer to a voice message says how long it is, and how it begins if it was transcribed
- The description of a group is written in a large field with several lines
- The calendar puts every day below the right day of the week, and offers all months and years
- More room between a name and the picture below it, and no bar across the chat above unread messages. The arrow for the menu of a message
  with a single line stands beside it
- Emoji are larger while you type, and Backspace right after `:-)` became one brings back what you typed
- The icon no longer bounces when a key shows or hides the window, or when you press a button in a notification
- A window behind others comes to the front again with the key, the tray and notifications. In the AppImage it stayed behind
- Reactions work in calls with two people too
- Contact info and settings open faster
- An archived chat is no longer pinned, and what you read stays read after a long time without a connection

## 0.6.0 (27 December 2026)

- WhatsLight is one file now, an AppImage that runs on nearly every Linux
- It says when there is a new version, shows what is new, and installs it with one click
- Dialogs for files are those of your desktop, in KDE, GNOME and others
- The tray icon shows a moon while "Do not disturb" is on
- Emoji for a reaction can be searched, and those in the reaction bar are sharp
- Emoji suggested while typing fit into a small strip, and the text is centered in its field
- An answer in a group names the person instead of the group
- The System Monitor of KDE shows WhatsLight with its name and icon

The package for Arch Linux is no longer part of the releases. If you have it, quit WhatsLight, run `sudo pacman -R whatslight` and open the AppImage.
Your chats, settings and the link to your phone stay. The [wiki](https://github.com/DevEmperor/WhatsLight/wiki) is new too, and explains
everything with pictures.

Repaired as well:

- The menu beside the microphone of a call has no reactions above it anymore
- The ring around the microphone of a call shows how loud you are, it was missing before
- Dialogs for files open in front of the window of WhatsLight
- The red dot of the tray icon has a clean gap around it

## 0.5.1 (27 December 2026)

- The dot of the tray icon comes with a message while nobody looks at WhatsLight and goes with the next look. A setting brings
  back the dot for everything unread
- Long transcripts scroll in a small area of the bubble. The wheel stays with the chat while it rolls past
- A click on a word of a transcript plays from there, which did nothing before
- No error in the privacy settings if there is no account report, and one can be requested
- Errors of the WhatsApp server are said in words instead of codes
- "Start without a window" decides how WhatsLight starts with the desktop, it had no effect before

## 0.5.0 (27 December 2026)

- Transcription runs on the graphics card, with the library and the model of the dictation program
  [Handy](https://handy.computer). If Handy has the model, WhatsLight shares its file
- The settings can name a graphics card or the processor. In laptops with two cards it takes the integrated one
- The model recognizes 25 European languages by itself, so the setting for the language is gone
- If transcribing crashes on a graphics card, the message is transcribed on the processor and WhatsLight goes on
- One key in the shortcuts of KDE starts WhatsLight, shows and hides it, also right after an update
- The tray icon has the colour of the panel without logging in again

## 0.4.0 (26 December 2026)

- Text no longer has steps in it at scales such as 137.5 %, and lines, icons and round corners are sharp everywhere
- Emoji in the reaction bar stay sharp while they grow
- Files that WhatsApp's servers forgot are asked from the phone, and a reason appears if it has none either
- A transcription shows how far it is and can be stopped, and a setting says when the model leaves the memory
- Voice messages in the accent colour, a ring instead of a turning arrow wherever something loads
- One entry in the shortcuts of KDE, with keys to accept, end and mute a call
- Buttons that are switched off can be read, filters fade out at the edge, shorter excerpts in the search

## 0.3.0 (26 December 2026)

- One accent colour for everything that was green, 13 to choose from or one's own
- GIFs come from KLIPY instead of GIPHY
- Lists and chats scroll faster and start and end softly, the speed is a setting
- Settings and communities built again, empty pages say what is missing
- Menus light up under the pointer and close with one click beside them
- Pictures for videos, also for those that are not downloaded
- Starred messages of a chat open on the right, sharp profile pictures
- One notification for every message of a group
- Tray icon in the colour of the panel
- The window opens where it was
- Status posts from before linking are read
- A click at the start and an offset of the microphone no longer count as sound
- Long texts with links no longer crash with a screen reader

## 0.2.0 (26 December 2026)

- Several accounts at once, each with its own encrypted archive
- Backup of the archive with a password
- Status, channels, communities, lists, events, quizzes and scheduled messages
- Picture editor, cutting of videos, own stickers, PDF viewer
- Call window with tiles, a second call, raised hands, screen sharing
- App lock, privacy screen, chat themes, do not disturb, command palette
- Shortcuts for the whole desktop, command line, "Send with WhatsLight" in the file manager
- Names for a screen reader, use with the keyboard alone
- Fast search through all messages, a question before suspicious links

## 0.1.0 (25 December 2026)

- Chats, groups, voice messages, media, calls and settings in the look of WhatsApp Web
- Transcription of voice messages on this computer
- Package for Arch Linux
