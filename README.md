<p align="center">
  <img src="icons/app/whatslight.svg" width="104" alt="">
</p>

<h1 align="center">WhatsLight</h1>

<p align="center">
  A native WhatsApp client for Linux in the look of WhatsApp Web.<br>
  Starts fast, needs little memory, and belongs to your desktop.
</p>

<p align="center">
  <a href="https://github.com/DevEmperor/WhatsLight/releases/latest"><img src="docs/pictures/badge-version.svg" alt="Newest version"></a>
  <a href="LICENSE"><img src="docs/pictures/badge-license.svg" alt="License: MIT"></a>
  <a href="#install"><img src="docs/pictures/badge-system.svg" alt="One AppImage for Linux"></a>
  <a href="https://www.qt.io"><img src="docs/pictures/badge-qt.svg" alt="Made with Qt 6"></a>
</p>

<p align="center">
  <a href="#install">Install</a> &nbsp;
  <a href="https://github.com/DevEmperor/WhatsLight/wiki"><b>Guide in the wiki</b></a> &nbsp;
  <a href="https://github.com/DevEmperor/WhatsLight/wiki/Troubleshooting">Troubleshooting</a> &nbsp;
  <a href="CHANGELOG.md">Changelog</a> &nbsp;
  <a href="PRIVACY_POLICY.md">Privacy</a> &nbsp;
  <a href=".github/CONTRIBUTING.md">Contribute</a>
</p>

> [!IMPORTANT]
> WhatsLight is an independent project. It is not made, approved or supported by WhatsApp or Meta. Unofficial clients are against the
> [terms of WhatsApp](https://www.whatsapp.com/legal/terms-of-service), and accounts that use them can be restricted or banned. Use it only if
> you can live with that.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/chat-dark.webp">
  <img src="docs/pictures/chat.webp" alt="The chat list and a group with made-up people">
</picture>

## What it does

**What you know from WhatsApp Web.** Chats, groups, communities, status, channels, polls, events, stickers, disappearing messages, search,
starred messages, voice and video calls, group calls and sharing the screen. The phone does not have to be online.

**What Linux needs.** Notifications with a field to answer, a tray icon, one key that shows and hides the window, media keys, and *Send with
WhatsLight* in the file manager. It takes about 200 MB of memory, 150 MB with the window closed, and no processor time while nothing happens.

**Voice messages as text.** On your computer, in 25 European languages. Click to transcribe a message or turn on automatic transcription for
new voice messages under **Settings → Transcription**.

**What WhatsApp Web does not have.** Reminders for messages, tags of your own, a filter for chats that wait for an answer, chats in windows of
their own, sending that can be undone, and the earlier words of messages that were edited or deleted.

**More privacy.** Chats can be read without a receipt. Messages and keys are encrypted on the disk. Photos lose their place and camera data
before they are sent. The app can ask for a code and blur the chats while you use another window.

**Your own taste.** One accent colour replaces the green everywhere, chats can have their own background, and there is a light and a dark
theme. Several accounts run at once, and a command palette finds everything. The app speaks English and German, and it checks the spelling in
several languages at once.

| ![A voice message with its text](docs/pictures/voice-dark.webp) | ![Settings in another accent colour](docs/pictures/accent.webp) |
|:---:|:---:|
| A voice message as text | Another accent colour |
| ![The info of a group](docs/pictures/group.webp) | ![The command palette](docs/pictures/palette-dark.webp) |
| The info of a group | The command palette |

All people and chats in the pictures are made up.

## Install

WhatsLight is one file that runs on nearly every Linux for PCs. Download the AppImage from the
[newest release](https://github.com/DevEmperor/WhatsLight/releases/latest), allow it to run, and open it:

```bash
chmod +x ~/Downloads/WhatsLight-*.AppImage
~/Downloads/WhatsLight-*.AppImage
```

It offers to install itself, which copies it to `~/.local/bin` and adds it to the menu. From then on it says when there is a new version,
shows what is new, and installs it with one click.

Then scan the QR code under **Linked devices** in WhatsApp on your phone. To look around without an account, start it with `--demo`, which shows
made-up chats and never connects.

**The [wiki](https://github.com/DevEmperor/WhatsLight/wiki) explains everything**, from the first start to every setting, with pictures.

| System | State |
|---|---|
| Manjaro with KDE Plasma 6 and Wayland | Developed and used here |
| Ubuntu 22.04 and Fedora 45 | The start and the main functions are tested in a container |
| Other desktops | Dialogs, notifications and tray are those of the desktop. [What differs](https://github.com/DevEmperor/WhatsLight/wiki/Other-desktops) |

## What does not work

Accounts with a passkey have to remove it for the moment of linking. Group calls with more than four people can end by themselves. View
once messages and restricted chats can only be read on the phone, WhatsApp keeps linked devices out.
[docs/FEATURES.md](docs/FEATURES.md#version-05) has the whole list.

Left out on purpose are bulk and automatic messages.

## Transcription

The library and the speech model are those of [Handy](https://handy.computer), a free program for dictating. The model has about 700 MB, and
WhatsLight offers to download it with the first click on **Transcribe**. If you use Handy with the model Parakeet Ultra, there is nothing to
download, both share the file. The sound never leaves your computer.

## Build it yourself

```bash
git clone https://github.com/DevEmperor/WhatsLight
cd WhatsLight
packaging/appimage/build.sh
```

This makes the AppImage in `packaging/out`, on any distribution. It loads a compiler, Qt and the libraries into
`~/.cache/whatslight-build`, which needs about 14 GB. On Arch Linux, `packaging/build.sh` makes a package with the libraries of the system
instead. For working on it, `tools/build.sh` builds into `~/.cache/whatslight-dev`, and `tools/test.sh` runs all tests on an invisible
screen.

| Document | Content |
|---|---|
| [Wiki](https://github.com/DevEmperor/WhatsLight/wiki) | How to use it, with pictures, shortcuts and help |
| [docs/FEATURES.md](docs/FEATURES.md) | Everything it can do, and what is missing |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How it is built, and why |
| [docs/DESIGN.md](docs/DESIGN.md) | Colours, sizes and labels, measured on WhatsApp Web |
| [docs/MAINTENANCE.md](docs/MAINTENANCE.md) | The monthly check, updates of the protocol, new versions |

WhatsApp changes its service without notice. Once a month, a check builds WhatsLight on the newest Arch Linux, connects to WhatsApp without an
account, looks whether all requests still exist, and writes the result into an issue.

## Built on

- [ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino for the connection, the archive, media and calls
- [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) for the protocol
- [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) by the makers of Handy for the transcription
- [Qt 6](https://www.qt.io) and [KDE Frameworks](https://develop.kde.org/products/frameworks/) for the interface and the desktop

[THIRD-PARTY.md](THIRD-PARTY.md) names everything else and the licenses.

## License

[MIT](LICENSE). WhatsApp is a trademark of WhatsApp LLC. Icon, sounds and background pattern of WhatsLight are its own, and nothing of WhatsApp's
pictures, sounds or program code is included.
