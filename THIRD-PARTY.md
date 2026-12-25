# Work of others in WhatsLight

WhatsLight itself is published under the [MIT license](LICENSE). It contains or uses the following. The texts of all
licenses of the Rust libraries are collected by `tools/licenses.py` and installed next to this file.

| What | Used for | License |
|---|---|---|
| [ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino | The engine in `engine/`: connection, archive, media, calls | MIT, [text](engine/LICENSE) |
| [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) | The protocol | MIT, parts BSD-3-Clause |
| [fastframe](https://github.com/crmne/fastframe) | Small helpers of the engine | MIT |
| [Material Icons](https://github.com/google/material-design-icons) by Google | Most icons in `icons/` | Apache-2.0 |
| [Qt 6](https://www.qt.io) | Interface, linked dynamically | LGPL-3.0 |
| [KDE Frameworks](https://develop.kde.org/products/frameworks/) | Notifications, tray, spelling, windows, linked dynamically | LGPL-2.1 or later |
| [SQLCipher](https://www.zetetic.net/sqlcipher/) | The encrypted archive | BSD-3-Clause |
| [Opus](https://opus-codec.org) and [OpenH264](https://github.com/cisco/openh264) | Voice messages, calls | BSD-3-Clause, BSD-2-Clause |
| [Symphonia](https://github.com/pdeljanov/Symphonia) | Reading audio files | MPL-2.0 |
| [Unicode CLDR](https://cldr.unicode.org) | Names and keywords of the emoji | Unicode-3.0 |
| [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) | Transcription | Apache-2.0 |
| [ONNX Runtime](https://onnxruntime.ai) by Microsoft | Transcription | MIT |

## Speech models

They are not part of WhatsLight. It downloads one when the user asks for it.

| Model | By | License |
|---|---|---|
| Cohere Transcribe 2 Nano | Cohere Labs | Apache-2.0 |
| Fluid Speech Pro | FluidVoice | CC-BY-4.0 |

Wallpaper pattern, app icon and sounds were made for WhatsLight. WhatsApp is a trademark of WhatsApp LLC. WhatsLight has no
connection to WhatsApp or Meta.
