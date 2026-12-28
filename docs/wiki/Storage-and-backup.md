# Storage and backup

![The settings for storage](pictures/storage.webp)

**Settings → Storage** says:

- What is downloaded without a click
- Where saved files go. A chat can have a folder of its own, under **Folder for saved files** in its info
- How much space the files take, which chats have the most, and which files are the largest
- An **upper limit**. Reaching it removes the oldest files, the messages stay

## Backup

**Back up chats** writes all messages of the account into one file. It is encrypted with a password of yours that nobody can recover. Photos and
other files are not in it.

**Restore backup** adds what is missing and deletes nothing. That helps on a new computer, or if the password store has lost the key.

## Export a chat

**Export chat** at the end of the chat info writes a copy that everybody can read, as text or as a ZIP file with the pictures.

## Where everything is

| Folder | What is in it |
|---|---|
| `~/.local/state/whatslight` | Messages and keys, encrypted. Also the speech model, the log and the place of the window |
| `~/.config/whatslight` | Settings |
| `~/.cache/whatslight` | Downloaded photos, videos and other files, as long as you did not choose another folder, and profile photos |

## Who could read it

Messages, transcripts, earlier profile photos and the keys of the linked device are encrypted with a key that is in the password store of your
desktop, for example KWallet or GNOME Keyring. Somebody who only copies the files can do nothing with them.

Downloaded files are not encrypted, because other programs have to open them. Other users of the computer cannot read them, the folders are open
for you alone. Somebody who takes out the disk could, unless the disk is encrypted as a whole. Most distributions offer that during the
installation, and it protects everything else on the computer too.

Programs that run under your name can read what you can read. No chat program can prevent that, so be careful what you install. **App lock** in
**Settings → Privacy** helps against people who sit down at your unlocked computer.
