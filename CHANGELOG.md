# Changelog

What changes for the people who use WhatsLight.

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
