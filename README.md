# Homilia

A native WhatsApp client for Linux. It should look and work like WhatsApp Web, but start fast, stay light and fit
into the desktop. The name is Greek (ὁμιλία) and means conversation and company.

**Status: early development.** The message list works with a made-up chat, and the engine for connection, archive,
media and calls builds and passes its tests. The two are not connected yet.

```bash
cmake -B build -G Ninja && cmake --build build
build/homilia
```

| Document | Content |
|---|---|
| [docs/FEATURES.md](docs/FEATURES.md) | Everything it should be able to do, with origin and stage |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How it is built and why |
| [docs/DESIGN.md](docs/DESIGN.md) | Colours, sizes, labels and shortcuts, measured on WhatsApp Web |

## Built on

- [ZapFast](https://github.com/crmne/zapfast) for connection, archive, media and calls (MIT)
- [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) for the protocol (MIT)
- Qt 6 and QML for the interface

## Please note

Homilia is not made or approved by WhatsApp. WhatsApp can restrict accounts that use unofficial clients.
