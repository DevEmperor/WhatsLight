<p align="center">
  <img src="icons/app/whatslight.svg" width="104" alt="">
</p>

<h1 align="center">WhatsLight</h1>

<p align="center">
  A native WhatsApp client for Linux in the look of WhatsApp Web.<br>
  Starts fast, needs little memory, and belongs to your desktop.
</p>

<p align="center">
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.5.1-1faa61" alt="Version 0.5.1"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1faa61" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Arch_Linux-x86__64-1faa61" alt="Arch Linux on x86_64">
  <img src="https://img.shields.io/badge/Qt-6-1faa61" alt="Qt 6">
</p>

<p align="center">
  <a href="#install">Install</a> &nbsp;
  <a href="docs/GUIDE.md">Guide</a> &nbsp;
  <a href="docs/TROUBLESHOOTING.md">Troubleshooting</a> &nbsp;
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
WhatsLight* in the file manager. It takes about 110 MB of memory, 80 MB with the window closed, and no processor time while nothing happens.

**Voice messages as text.** On your computer, only when you click on it, in 25 European languages and on the graphics card if there is one.

**More privacy.** Messages and keys are encrypted on the disk. Photos lose their place and camera data before they are sent. The app can ask
for a code and blur the chats while you use another window.

**Your own taste.** One accent colour replaces the green everywhere, chats can have their own background, and there is a light and a dark
theme. Several accounts run at once, and a command palette finds everything.

| ![A voice message with its text](docs/pictures/voice-dark.webp) | ![Settings in another accent colour](docs/pictures/accent.webp) |
|:---:|:---:|
| A voice message as text | Another accent colour |
| ![The info of a group](docs/pictures/group.webp) | ![The command palette](docs/pictures/palette-dark.webp) |
| The info of a group | The command palette |

All people and chats in the pictures are made up.

## Install

WhatsLight is built for Arch Linux and distributions based on it, such as Manjaro and EndeavourOS. Download the package from the
[newest release](https://github.com/DevEmperor/WhatsLight/releases/latest) and install it:

```bash
sudo pacman -U ~/Downloads/whatslight-*.pkg.tar.zst
```

Start it and scan the QR code under **Linked devices** in WhatsApp on your phone. To look around without an account, run
`whatslight --demo`, which shows made-up chats and never connects.

The [guide](docs/GUIDE.md) describes the rest.

| System | State |
|---|---|
| Manjaro with KDE Plasma 6 and Wayland | Developed and tested here |
| Other desktops | Should work, the tray and the shortcuts depend on the desktop |
| Other distributions | No package yet. Building needs Qt 6 and KDE Frameworks 6 |

## What does not work

Accounts with a passkey have to remove it for the moment of linking. Group calls with more than four people can end by themselves. View
once messages and restricted chats can only be read on the phone, WhatsApp keeps linked devices out.
[docs/FEATURES.md](docs/FEATURES.md#version-05) has the whole list.

Left out on purpose are bulk and automatic messages, reading without the other side knowing, and showing deleted messages.

## Transcription

The library and the speech model are those of [Handy](https://handy.computer), a free program for dictating. The model has about 700 MB, and
WhatsLight offers to download it with the first click on **Transcribe**. If you use Handy with the model Parakeet Ultra, there is nothing to
download, both share the file. The sound never leaves your computer.

## Build it yourself

```bash
git clone https://github.com/DevEmperor/WhatsLight
cd WhatsLight
packaging/build.sh
sudo pacman -U packaging/whatslight-*.pkg.tar.zst
```

`makepkg` names what is missing. For working on it, `tools/build.sh` builds into `~/.cache/whatslight-dev` and `tools/test.sh` runs all tests
on an invisible screen.

| Document | Content |
|---|---|
| [docs/GUIDE.md](docs/GUIDE.md) | How to use it, shortcuts, command line |
| [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | What to do if something does not work |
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
