# Architecture

How WhatsLight is put together and why. Based on reading the source code of ZapFast 0.22.2, whatsapp-rust 0.9.0,
oxidezap and whatevr-kde on 2026-12-24. Only numbers marked with a date were measured.

## Overview

```
┌──────────────────────────────── whatslight (one process) ────────────────────────────────┐
│  qml/      interface, looks like WhatsApp Web                                          │
│  app/      C++: message list, list models, pictures, tray, notifications, links        │
│              │ small C interface, JSON in both directions                              │
│  core/     Rust: state and rules (chat list, timeline, drafts, read marks, calls)      │
│  engine/   Rust, from ZapFast: connection, archive, media, audio, calls                │
│            └── whatsapp-rust: the WhatsApp protocol                                    │
└────────────────────────────────────────────────────────────────────────────────────────┘
                                          │ pipe, started on demand
┌──────────────────────────────── whatslight-ai (own process) ─────────────────────────────┐
│  ai/       speech to text (sherpa-onnx), quits when idle                               │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

## Decisions

### Qt 6 with QML for the interface

It is already installed on a KDE desktop, draws through the graphics card, and brings tray, notifications with
a reply field, text input for all languages and accessibility. It uses far less memory than a browser.

### The engine comes from ZapFast

ZapFast is MIT licensed and has solved the hard parts: first sync, archive, media, audio, echo cancellation and
calls. All of this now builds without its interface, together with its tests, see [Engine](#engine).

What ZapFast does not separate is the state: its backend only sends events, and the app builds chat list, read
marks, drafts, notifications and call state from them. These rules live in `core/`, which knows neither Qt nor
ZapFast's interface.

oxidezap has the cleaner split into processes, but no stable version, no encrypted storage and no group calls.

### One process, narrow bridge

`app/core/whatslight_core.h` is the whole bridge: start, stop, send a request, and one callback for changes. Requests and
changes are JSON, for example `{"do":"open_chat","chat":"…"}` and `{"list":"chats","steps":[…]}`. The engine runs in the
same process, so this costs little, nothing has to be generated, and every message can be read in a test.

A separate daemon would keep the connection alive when the interface crashes. It would also need a second process
and an own, versioned protocol for every command and event. The bridge is so narrow that this step stays open.

Closing the window hides it, while connection and tray stay.

### Speech recognition in its own process

Models take a lot of memory. A helper that quits gives all of it back, and a crash there cannot hurt the
connection.

## Engine

`engine/` is a copy of ZapFast's files without its interface. The branch `vendor/zapfast` holds the original files
and, on top, the same files with our name instead of ZapFast's. `main` merges that branch, so a new version of
ZapFast arrives as a normal git merge:

```bash
tools/update-engine.sh <checkout of ZapFast>
git merge vendor/zapfast
```

- `engine/compat/egui` and `engine/compat/fastframe-shell` are small stand-ins with plain data types under the names
  ZapFast's files expect. Without them, around 70 places would differ from ZapFast.
- `a11y`, `app`, `notify`, `ui` and `updates` are our own small modules. `updates` never downloads anything, ZapFast
  would install its own releases there.
- Drawing code was cut from `markup`, `animation`, `wallpaper`, `opener`, `settings` and `util`.
- Folders are `~/.config/whatslight`, `~/.local/state/whatslight` and `~/.cache/whatslight`, keys are in the keyring under
  `net.devemperor.WhatsLight`. Data of an installed ZapFast is never read or moved.
- `tools/engine-files.txt` lists what is taken over.

Tests must not reach the network, the keyring or the home folder of the person running them:

```bash
cargo test --no-run -p whatslight-engine                # prints the path of the test program
cd engine && ../tools/isolated.sh <test program>
```

On 25 December 2026, 1,419 tests passed and none failed. 15 are skipped, they need a file or the network. ZapFast's
own run had 2,968, the others belong to its interface.

`tools/sample.sh` runs the real app with a made-up linked account: encrypted archive, password store and home folder
of its own, no network, invisible screen. It shows what the demo cannot, for example loading from the archive.

Changed compared with ZapFast 0.22.2:

| Change | Reason |
|---|---|
| whatsapp-rust 0.9 instead of the revision of 9 December | About 30 fixes for calls, new functions |
| `session.db` is encrypted, its key is in the keyring | It holds the keys of the linked device |
| Photos lose place, camera and other notes and are sent upright | ZapFast sends JPEG files unchanged, with GPS position |
| Transcripts of voice messages in the archive | Found by the search, deleted with their message |

Planned changes:

| Change | Reason |
|---|---|
| Full-text index (FTS5) in the encrypted archive | ZapFast searches every message one by one |
| Pass video frames as YUV | ZapFast converts every frame on the processor |
| Decode video with FFmpeg | The OpenH264 decoder has a known fault that shows as blocks |

## Data flow

1. The engine works on its own threads and reports events.
2. `core` has one thread. It takes everything that waits, updates the state and works out which rows of which list
   changed. After that it pauses for 25 ms, so a first sync does not flood the window.
3. The changes reach the interface thread as one JSON text. `Core` in C++ puts them into generic list models and the
   values in `Core.state`, QML is bound to both.
4. Actions in QML become requests, `core` turns them into commands for the engine.

There are no locks between interface and state, and a list is never rebuilt because of a single change.

`core/src/demo.rs` answers the commands instead of the engine for `whatslight --demo`. It has made-up chats, never opens a
connection and never reads the folders of the user. Development, click tests and pictures of the app use it.

## Message list

QML's `ListView` only guesses the height of rows it has not shown, which makes the scroll bar and jumps inexact.
WhatsLight therefore has its own list element in `app/timeline/`:

- `RowHeights` keeps one height per row, an estimate until the row was shown once. Sums come from a Fenwick tree,
  so finding a position takes a few steps in a chat of any length.
- `TimelineView` remembers which row is at the top, or that the end is shown, instead of a position in pixels. What
  the user reads stays in place when pictures arrive, older messages are loaded or the window gets narrower.
- Items exist only for visible rows and a margin around them, and are reused for other rows of the same kind.
- `MessageText` draws the text and leaves room for the time behind the last word.

`whatslight-benchmark` measures and checks this with a made-up chat. On a Ryzen AI 7 350 with 50,000 messages
(25 December 2026), computing time per frame in milliseconds, median and worst:

| Case | Main thread | Render thread |
|---|---|---|
| Slow scrolling | 0.2, 4.1 | 1.2, 5.7 |
| Fast scrolling, 120 px per frame | 0.8, 6.6 | 1.6, 6.1 |
| Jump to any message | 3.7, 8.5 | 2.5, 6.5 |
| Changing the window width | 3.3, 5.2 | 3.2, 8.1 |

The process used 128 MB at the start and 187 MB at the end, with all messages in memory. The finished app takes about
130 MB with the made-up chats and no processor time while nothing happens. On an invisible screen
the time between frames says nothing, since Qt waits up to 100 ms for the compositor there.

```bash
tools/build.sh whatslight-benchmark
tools/headless.sh 1400x900 ~/.cache/whatslight-dev/app/whatslight-benchmark
```

## Transcription

| Part | How |
|---|---|
| Speech to text | sherpa-onnx with Cohere Transcribe 2 Nano (517 MB, 4.2 % word errors in German) or Fluid Speech Pro (729 MB, 4.7 %, 25 languages) |
| Model | Not part of the app. Downloaded only when the user asks for it, continues after an interruption, checked by its hash, can be deleted again |
| Helper | `core/src/speech.rs` starts `whatslight-ai` with a click on Transcribe and ends it after three idle minutes. Sound goes in as numbers, text comes back as JSON lines |
| Long messages | Cut at pauses, at most 28 or 110 seconds depending on the model |
| Results | In the encrypted archive, part of the search |

The word error rates were measured for the Dictate keyboard with the FLEURS test set.

## Development

```bash
tools/build.sh                                        # into ~/.cache/whatslight-dev/app
tools/headless.sh 1400x900 ~/.cache/whatslight-dev/app/whatslight --demo
```

A build with `WHATSLIGHT_DEVELOPMENT` can run a script inside the demo that moves the mouse, types, checks what is visible and
saves pictures: `whatslight --demo --script test.js`, see `app/demo/hand.h`. `tools/headless.sh` does this on an invisible
desktop.

WhatsLight writes `~/.local/state/whatslight/whatslight.log`, a new one with every start and at most 2 MB. It contains no names,
numbers or messages. `WHATSLIGHT_VERBOSE=1` adds more technical lines.

## Package

- CMake leads the build and calls cargo for the Rust part
- `packaging/build.sh` builds one package for `pacman -U`: program, helper, desktop entry, icon, licenses
- Qt, KDE Frameworks and PipeWire come from the system
- The speech model is a separate download inside the app, only if wanted

## Licenses

WhatsLight is MIT, like the engine. [THIRD-PARTY.md](../THIRD-PARTY.md) names everything else. Nothing of WhatsApp's own
icons, pictures or sounds is included.

## Staying up to date

whatsapp-rust had 214 commits in 15 days, and every 0.x version changes its interface. Update every four to six
weeks, immediately when WhatsApp announces that a version expires. Only `engine/` may use the library directly.
