# Work of others in WhatsLight

WhatsLight itself is published under the [MIT license](LICENSE). It contains or uses the following. The texts of all
licenses of the Rust libraries are collected by `tools/licenses.py` and installed next to this file.

| What | Used for | License |
|---|---|---|
| [ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino | The engine in `engine/`: connection, archive, media, calls | MIT, [text](engine/LICENSE) |
| [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) | The protocol | MIT, parts BSD-3-Clause |
| [fastframe](https://github.com/crmne/fastframe) | Small helpers of the engine | MIT |
| [Material Icons](https://github.com/google/material-design-icons) by Google | Most icons in `icons/`, some of them changed | Apache-2.0, [text](icons/LICENSE-MATERIAL-ICONS) |
| [Qt 6](https://www.qt.io) | Interface, linked dynamically | LGPL-3.0 |
| [KDE Frameworks](https://develop.kde.org/products/frameworks/) | Notifications, tray, keys, windows, linked dynamically | LGPL-2.1 or later |
| [Hunspell](https://hunspell.github.io) | Spelling, linked dynamically | MPL-1.1, GPL-2.0 or LGPL-2.1 |
| [Dictionaries of LibreOffice](https://github.com/LibreOffice/dictionaries) | Not part of WhatsLight. The settings download one when somebody clicks on it | Each its own, most of them GPL, LGPL or MPL |
| [ICU](https://icu.unicode.org) | Names of languages and countries | Unicode-3.0 |
| [SQLCipher](https://www.zetetic.net/sqlcipher/) | The encrypted archive | BSD-3-Clause |
| [Opus](https://opus-codec.org) and [OpenH264](https://github.com/cisco/openh264) | Voice messages, calls | BSD-3-Clause, BSD-2-Clause |
| [Symphonia](https://github.com/pdeljanov/Symphonia) | Reading audio files | MPL-2.0 |
| [Unicode CLDR](https://cldr.unicode.org) | Names and keywords of the emoji | Unicode-3.0 |
| [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) by the makers of Handy | Transcription | MIT |
| [ggml](https://github.com/ggml-org/ggml), part of transcribe.cpp | Transcription | MIT |

## Programs it starts

They are in the AppImage, or come with the system, and stay programs of their own.

| Program | Used for | License |
|---|---|---|
| [Poppler](https://poppler.freedesktop.org), `pdfinfo` and `pdftoppm` | Pages of PDFs | GPL-2.0 or later |
| [FFmpeg](https://ffmpeg.org), `ffmpeg` and `ffprobe` | Trimming and converting videos | LGPL-2.1 or later, GPL with some options |

## The AppImage

It brings along most of what WhatsLight needs, so that it runs on nearly every Linux:

- FFmpeg with [x264](https://www.videolan.org/developers/x264.html), under the GPL 3 or later. Its libraries also play videos in WhatsLight, so
  the AppImage as a whole comes under that license. The source code of WhatsLight stays under the MIT license
- Eight parts of KDE Frameworks, unchanged
- Qt, Poppler and all other libraries as they are built by [conda-forge](https://conda-forge.org)
- The [runtime of AppImage](https://github.com/AppImage/type2-runtime), MIT

The folder `usr/share/licenses` in it lists every library with its version and has the texts of the licenses.
`WhatsLight-….AppImage --appimage-extract` unpacks it. `packaging/appimage/build.sh` builds the same from the sources and names where each
part comes from.

## Services

Searching for a place asks [Nominatim](https://nominatim.org), with data of the
[OpenStreetMap](https://www.openstreetmap.org/copyright) contributors under the ODbL. This happens only when somebody
types into that search.

## Speech models

They are not part of WhatsLight. It downloads one when the user asks for it.

| Model | By | License |
|---|---|---|
| [Parakeet Ultra](https://huggingface.co/moondream/parakeet-ultra), as [GGUF by Handy](https://huggingface.co/handy-computer/parakeet-ultra-gguf) | Moondream, based on Parakeet TDT 0.6B v3 by NVIDIA | CC-BY-4.0 |

Wallpaper pattern, app icon and sounds were made for WhatsLight. WhatsApp is a trademark of WhatsApp LLC. WhatsLight has no
connection to WhatsApp or Meta.
