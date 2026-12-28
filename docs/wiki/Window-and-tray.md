# Window and tray

WhatsLight keeps running in the tray when you close the window, and comes back where it was. Closed, it needs less memory and still notifies
you.

![The general settings](pictures/settings.webp)

**Settings → General** has the switches:

| Switch | What it does |
|---|---|
| Start with the desktop | After you log in, with or without its window |
| Keep running in the tray | Without it, closing the window ends WhatsLight |
| Tray icon in one color | Fits the other icons of your panel |
| Dot only for new messages | The dot comes with a message while you are not looking, and goes as soon as you open WhatsLight. Switched off, it stays as long as there is an unread chat |
| Own title bar | In the colors of WhatsLight instead of the one of your desktop |
| Scroll speed | For the wheel and the touchpad |

A click on the tray icon shows and hides the window. Its menu, with the right mouse button, starts a new chat, opens one of the last chats, the
calls or the status, marks everything as read, and has your accounts, **Do not disturb**, the lock and the settings. While somebody calls, you can
accept and decline there too.

The icon tells you two things:

![The tray icon in green and in one color, each without and with do not disturb and the dot](pictures/tray.webp)

- **A dot** at the top right: something came since you last looked
- **A moon** in place of the receiver: do not disturb is on, so there are no notifications and no sounds

## One key for the window

On KDE Plasma, **Settings → General → Global shortcuts** opens the settings of the desktop. Give **Start, show or hide WhatsLight** a key, for
example Meta+W. It starts WhatsLight if it is not running, shows its window, and hides it again. Three more keys accept, end and mute a call.

On other desktops, make a shortcut of your own with the command `~/.local/bin/whatslight --toggle`.

## Chats in the start menu

On KDE Plasma, type the name of a chat into the start menu or KRunner, and Enter opens it. That works while WhatsLight is running and not locked.
Locked chats never appear there. **Settings → General → Find chats in the start menu** switches it off.

## Files from elsewhere

Drop files on a chat in the list or on the open chat. In the file manager of KDE, the right mouse button has **Send with WhatsLight**.

Links of the kind `https://wa.me/…`, invites to groups and links to calls open in WhatsLight if you paste them into its search or start it with
them. Links that begin with `whatsapp://` do it from any program.
