# Troubleshooting

- [The AppImage does not start](#the-appimage-does-not-start)
- [It does not link to the phone](#it-does-not-link-to-the-phone)
- [The password store is locked](#the-password-store-is-locked)
- [WhatsApp logged me out](#whatsapp-logged-me-out)
- [Voice messages and calls have no sound](#voice-messages-and-calls-have-no-sound)
- [An old photo or voice message does not load](#an-old-photo-or-voice-message-does-not-load)
- [There is no tray icon](#there-is-no-tray-icon)
- [The key for the window does nothing](#the-key-for-the-window-does-nothing)
- [Transcribing is slow or fails](#transcribing-is-slow-or-fails)
- [No notifications](#no-notifications)
- [Sharing the screen does not start](#sharing-the-screen-does-not-start)
- [Report something else](#report-something-else)

## The AppImage does not start

**Nothing happens after a double click**: the file has to be allowed to run, see [Install](Install). Start it in a terminal to see what it says.

**It asks for FUSE**: an AppImage needs `fusermount3` or `fusermount`, which nearly every distribution has. If yours does not, install the package
`fuse3`. Until then this works too, but it starts more slowly:

```bash
./WhatsLight-*.AppImage --appimage-extract-and-run
```

**There is no window, or it stays empty**: the graphics driver may be the reason. `QT_QUICK_BACKEND=software` in front of the command draws without
the graphics card.

## It does not link to the phone

**"WhatsApp asks for the passkey of your account"**: some accounts are protected with a passkey, and only a web browser can ask the phone for
it. Remove the passkey on the phone under **Settings → Account → Passkeys**, link WhatsLight, and create it again afterwards.

**The code is refused**: WhatsApp allows four linked devices. Remove one under **Linked devices** on the phone.

**"No connection to WhatsApp"**: WhatsLight needs the internet on port 443. If your network blocks WhatsApp, enter a proxy with **Use a
proxy**.

If linking fails several times in a row, wait a few hours. WhatsApp stops accepting attempts for a while.

## The password store is locked

The key for your messages is in the password store of the desktop: KWallet, GNOME Keyring, KeePassXC or another one with the same interface.
Without it, WhatsLight cannot read its own archive.

- **KDE Plasma**: open **KWalletManager** and check that a wallet exists and is open. Give it the password of your login, then it opens by itself
- **GNOME** and others: install `gnome-keyring` and log in again
- **A window manager without a desktop**: start one of the two in your session

**"The key to your messages is missing"** means that the password store works, but the key is gone, for example after setting up the store anew.
If there is no copy of it, choose **Start over** and link the phone again. A [backup](Storage-and-backup#backup) brings the messages back.

## WhatsApp logged me out

That happens if the phone was not used for about 14 days, or if the device was removed on the phone. Link it again, the messages on this
computer stay.

If WhatsApp restricted your account, it says so on the phone. Unofficial clients such as WhatsLight are against its terms, and that is a
risk you take with every one of them.

## Voice messages and calls have no sound

Open **Settings → Calls** and speak. The bar beside **Microphone** has to move.

- If it stays flat, choose another microphone from the list. Headsets often have a second entry
- Check that it is not muted in the sound settings of your desktop, and that its level is above zero
- `pavucontrol` or the sound settings show which program uses which microphone. WhatsLight only appears there while it records

## An old photo or voice message does not load

WhatsApp deletes files from its servers after some weeks. WhatsLight then asks your phone for the file, which has to be online and must
still have it. If it does not, WhatsLight says so.

## There is no tray icon

KDE Plasma, Cinnamon, Xfce and most others show it. GNOME needs the extension
[AppIndicator](https://extensions.gnome.org/extension/615/appindicator-support/).

Without a tray, WhatsLight goes on running unseen after the window was closed. Starting it again shows the window. Switch off **Settings →
General → Keep running in the tray** if closing the window should end it.

## The key for the window does nothing

On KDE Plasma, open **Settings → General → Global shortcuts** and look for **WhatsLight**. Another program may have the same key, KDE says so.

On other desktops, make a shortcut of your own with the command `whatslight --toggle`.

## Transcribing is slow or fails

The end of the [log](#report-something-else) names the card that was used.

- For the graphics card you need its Vulkan driver, for example `vulkan-radeon`, `vulkan-intel` or `nvidia-utils`. Without it, the processor does
  the work, which takes a few seconds for a minute of speech on a current computer
- If a card fails, choose another one or **Processor** under **Settings → Transcription → Runs on**
- The first message takes longer, because the model has to be loaded. **Unload the model** says how long it stays

## No notifications

- **Do not disturb** in WhatsLight and in the desktop both keep them away
- **Quieter groups** leaves ten minutes between two notifications of a group
- Muted and archived chats only notify when somebody in a group mentions or answers you, and a chat you are reading never does

## Sharing the screen does not start

The dialog for choosing a window comes from the portal of your desktop. Install the one that fits it, for example `xdg-desktop-portal-kde`,
`xdg-desktop-portal-gnome` or `xdg-desktop-portal-wlr`, and log in again.

## Report something else

Look whether it is already in the [issues](https://github.com/DevEmperor/WhatsLight/issues), then
[open one](https://github.com/DevEmperor/WhatsLight/issues/new/choose). These help:

- The version from **Settings → About WhatsLight**
- Whether it also happens with `whatslight --demo`
- The end of the log `~/.local/state/whatslight/whatslight.log`. There is a new one with every start, and it contains no names, numbers or
  messages. `WHATSLIGHT_VERBOSE=1 whatslight` writes more into it

Please never show real chats, names or numbers in a picture.
