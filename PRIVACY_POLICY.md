# Privacy Policy of WhatsLight

Last updated: 30 December 2026

WhatsLight (application ID `net.devemperor.whatslight`) is a WhatsApp client for Linux. It is made by DevEmperor. Questions:
contact@devemperor.net

## In short

- Your messages go from your computer to WhatsApp and back, end-to-end encrypted as on your phone. The developer never sees any
  of it.
- There is no account, no server of the developer, no advertising, no analytics and no crash reporting.
- Messages and keys are encrypted on your disk. Downloaded files are not, so that other programs can open them.
- Voice messages are turned into text on your computer when you click Transcribe. You can also turn on automatic transcription for
  new incoming voice messages. It is off by default.

WhatsLight is not made or approved by WhatsApp. What WhatsApp itself learns about you when you use its service is described in the
[privacy policy of WhatsApp](https://www.whatsapp.com/legal/privacy-policy). WhatsApp sees WhatsLight as a linked device with
the name "WhatsLight" and the name of your computer.

## What is stored on your computer

| What | Where | Encrypted |
|---|---|---|
| Messages, contacts, transcripts, earlier profile photos, and the keys of the linked device | `~/.local/state/whatslight` | Yes |
| The key for them | Password store of your desktop, for example KWallet or GNOME Keyring | By the password store |
| Downloaded photos, videos and other files, and current profile photos | `~/.cache/whatslight`, or the folder you chose | No |
| Settings | `~/.config/whatslight` and `~/.local/state/whatslight` | No |
| The speech model, if you downloaded it | `~/.local/state/whatslight` | No |
| A log for finding faults, at most 2 MB, a new one with every start | `~/.local/state/whatslight/whatslight.log` | No |

The log contains no names, numbers or messages. A backup that you make is one file that only your password opens.

"Log out" removes the messages, the keys and the downloaded files of the account. After uninstalling WhatsLight you can delete the
folders above.

## What goes to the internet

- **WhatsApp**: everything you send and receive, as with every other WhatsApp client. Photos lose the place where they were
  taken and the notes of the camera before they are sent, unless you send them as a document.
- **Link previews**: while you write a message with a link, WhatsLight loads the title and the picture of that page. The page sees
  the address of your internet connection. **Settings → Privacy → Link previews** switches this off. Links that you receive are never
  loaded before you open them.
- **OpenStreetMap**: the search for a place asks [Nominatim](https://nominatim.org) for what you type into it. This only happens
  while you send a location and search for one.
- **KLIPY**: the search for GIFs asks [KLIPY](https://klipy.com). It is off until you enter a key of your own in the settings.
- **Hugging Face**: the speech model is downloaded from [Hugging Face](https://huggingface.co) after you agreed to it.
- **Signal**: a sticker pack is loaded from Signal if you add one by its link.

- **GitHub**: once a day, WhatsLight reads a small file from its [releases](https://github.com/DevEmperor/WhatsLight/releases) to see whether there
  is a new version, and loads that version when you click on **Update**. It sends nothing about you or your computer. **Settings → General →
  Check once a day** switches this off.

Each of these services sees the address of your internet connection and handles it as its own privacy policy says.

## What WhatsLight can use on your computer

| What | When |
|---|---|
| Microphone | While you record a voice message, are in a call or test it in the settings |
| Camera | While you take a picture or a video, are in a video call or test it in the settings |
| Screen | Only the window or the screen that you choose in the dialog of your desktop, until you stop sharing it |

## Changes

If this changes, it is said here and in the [changelog](CHANGELOG.md).
