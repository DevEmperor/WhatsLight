# WhatsLight

A native WhatsApp client for Linux. It should look and work like WhatsApp Web, but start fast, stay light and fit
into the desktop.

**Status: 0.4, in daily use by one person.** Chats, groups, communities, status, channels and calls are built and tested with
made-up chats. What is missing is listed under [Version 0.4](docs/FEATURES.md#version-04).

![WhatsLight](docs/whatslight.png)

## Install on Arch Linux and Manjaro

```bash
packaging/build.sh
sudo pacman -U packaging/whatslight-*.pkg.tar.zst
```

Building needs cargo, cmake, ninja, clang, shaderc and the headers of Vulkan and SPIR-V. On first start, WhatsLight shows a QR
code to link it in WhatsApp under **Linked devices**. `whatslight --demo` shows the app with made-up chats and never connects.

## What is different from WhatsApp Web

- It takes about 110 MB of memory, 80 MB with the window closed, and no processor time while nothing happens
- Notifications with a field to reply, a tray icon, media keys, "Send with WhatsLight" in the file manager
- Messages and keys are encrypted on the disk, the key is in the keyring of the desktop
- Voice messages become text on this computer
- Photos lose their place and camera data before they are sent
- An accent colour of your own instead of the green, light or dark
- Several accounts at once, a command palette, own shortcuts for the whole desktop, a backup with a password

## Transcription

WhatsLight can turn voice messages into text, on this computer and only when asked to. It uses the graphics card if there is
one and understands 25 European languages. The speech model has about 700 MB, WhatsLight offers to download it with the first
click on **Transcribe**. A while after the last message the model leaves the memory again, **Settings → Transcription** says
when.

The library and the model are those of [Handy](https://handy.computer), a free program for dictating. Whoever uses Handy with
the model Parakeet Ultra downloads nothing, WhatsLight shares its file.

## GIFs

The search for GIFs uses [KLIPY](https://klipy.com) and needs a free key, which goes into **Settings → General → KLIPY key**.

| Document | Content |
|---|---|
| [docs/FEATURES.md](docs/FEATURES.md) | Everything it should be able to do, with origin and stage |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How it is built and why |
| [docs/DESIGN.md](docs/DESIGN.md) | Colours, sizes, labels and shortcuts, measured on WhatsApp Web |

## Built on

- [ZapFast](https://github.com/crmne/zapfast) for connection, archive, media and calls (MIT)
- [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) for the protocol (MIT)
- Qt 6 and QML for the interface

Everything else is listed in [THIRD-PARTY.md](THIRD-PARTY.md).

## Please note

WhatsLight is not made or approved by WhatsApp. WhatsApp can restrict accounts that use unofficial clients.

## License

[MIT](LICENSE)
