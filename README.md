# Homilia

A native WhatsApp client for Linux. It should look and work like WhatsApp Web, but start fast, stay light and fit
into the desktop. The name is Greek (ὁμιλία) and means conversation and company.

**Status: first version to try.** Everything listed under [Version 0.1](docs/FEATURES.md#version-01) works with made-up
chats. It has not been used with a real account yet.

![Homilia](docs/homilia.png)

## Install on Arch Linux and Manjaro

```bash
packaging/build.sh
sudo pacman -U packaging/homilia-*.pkg.tar.zst
```

Building needs cargo, cmake, ninja and clang. On first start, Homilia shows a QR code to link it in WhatsApp under
**Linked devices**. `homilia --demo` shows the app with made-up chats and never connects.

## Transcription

Homilia can turn voice messages into text, on this computer and only when asked to. It needs a speech model of about
500 MB, which it offers to download with the first click on **Transcribe**.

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

Homilia is not made or approved by WhatsApp. WhatsApp can restrict accounts that use unofficial clients.

## License

[MIT](LICENSE)
