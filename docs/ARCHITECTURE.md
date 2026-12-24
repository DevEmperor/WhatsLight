# Architecture

How Homilia is put together and why. Based on reading the source code of ZapFast 0.22.2, whatsapp-rust 0.9.0,
oxidezap and whatevr-kde on 2026-12-24. Nothing has been built yet, so every statement about effort or speed
is a judgement, not a measurement.

## Overview

```
┌──────────────────────────────── homilia (one process) ────────────────────────────────┐
│  qml/      interface, looks like WhatsApp Web                                          │
│  app/      C++: list models, video frames, tray, notifications, links, single instance │
│  bridge/   cxx: a few functions between C++ and Rust                                   │
│  core/     Rust: state and rules (chat list, timeline, drafts, read marks, calls)      │
│  engine/   Rust, from ZapFast: connection, archive, media, audio, calls                │
│            └── whatsapp-rust: the WhatsApp protocol                                    │
└────────────────────────────────────────────────────────────────────────────────────────┘
                                          │ pipe, started on demand
┌──────────────────────────────── homilia-ai (own process) ─────────────────────────────┐
│  speech to text (sherpa-onnx), quits when idle                                         │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

## Decisions

### Qt 6 with QML for the interface

It is already installed on a KDE desktop, draws through the graphics card, and brings tray, notifications with
a reply field, text input for all languages and accessibility. It uses far less memory than a browser.

### The engine comes from ZapFast

ZapFast is MIT licensed and has solved the hard parts: first sync, archive, media, audio, echo cancellation and
calls. About 46,600 lines without the interface can be taken out, with more than 1,100 tests. Its archive and data
model have no tie to its own interface.

What ZapFast does not separate is the state: its backend only sends events, and the app builds chat list, read
marks, drafts, notifications and call state from them. About 7,400 lines of these rules move into `core/`,
which knows neither Qt nor ZapFast's interface.

oxidezap has the cleaner split into processes, but no stable version, no encrypted storage and no group calls.

### One process, narrow bridge

The bridge is generated with `cxx`. C++ is needed anyway for video frames, tray and image loading. cxx-qt would add
a dependency that changes often and has no binding for video.

A separate daemon would keep the connection alive when the interface crashes. It would also need a second process
and an own, versioned protocol for every command and event. Instead, the engine is only reached through its
`Command` and `Event` types. That keeps the step to a daemon open.

Closing the window unloads the interface, while connection and tray stay.

### Speech recognition in its own process

Models take a lot of memory. A helper that quits gives all of it back, and a crash there cannot hurt the
connection.

## Changes to the engine

| Change | Reason |
|---|---|
| whatsapp-rust from the pinned revision of 9 December to 0.9 or newer | About 30 fixes for calls, new functions |
| Encrypt `session.db` | It holds the keys of the linked device. The library has a hook for this, and both sides use the same SQLite layer |
| Full-text index (FTS5) in the encrypted archive | ZapFast searches every message one by one |
| `panic = "unwind"` | A fault in one account must not end the program |
| Pass video frames as YUV | ZapFast converts every frame on the processor |
| Decode video with FFmpeg | The OpenH264 decoder has a known fault that shows as blocks |
| Strip metadata from JPEG files | ZapFast sends them unchanged, with GPS position |
| Own notification sounds | Two of ZapFast's sounds are GPL-2.0 |
| Remove egui types | Around 70 places |

File names and paths inside `engine/` stay as in ZapFast, so that its fixes can be merged later.

## Data flow

1. The engine works on its own threads and reports events.
2. It wakes the interface thread, at most once at a time.
3. `core` takes the waiting events for a few milliseconds, updates the state and works out which rows of which
   list changed.
4. One generic list model in C++ passes these changes to QML. Cells are only read for visible rows.
5. Actions in QML become commands to the engine.

There are no locks between interface and state, and a list is never rebuilt because of a single change.

## Message list

QML's `ListView` only guesses the height of rows it has not shown, which makes the scroll bar and jumps inexact.
Homilia therefore has its own list element in `app/timeline/`:

- `RowHeights` keeps one height per row, an estimate until the row was shown once. Sums come from a Fenwick tree,
  so finding a position takes a few steps in a chat of any length.
- `TimelineView` remembers which row is at the top, or that the end is shown, instead of a position in pixels. What
  the user reads stays in place when pictures arrive, older messages are loaded or the window gets narrower.
- Items exist only for visible rows and a margin around them, and are reused for other rows of the same kind.
- `MessageText` draws the text and leaves room for the time behind the last word.

`homilia --benchmark` measures and checks this with a made-up chat. On a Ryzen AI 7 350 with 50,000 messages
(24 December 2026), computing time per frame in milliseconds, median and worst:

| Case | Main thread | Render thread |
|---|---|---|
| Slow scrolling | 0.2, 5.8 | 1.0, 6.8 |
| Fast scrolling, 120 px per frame | 0.6, 6.0 | 1.2, 6.1 |
| Jump to any message | 3.1, 5.2 | 2.2, 4.2 |
| Changing the window width | 3.6, 5.3 | 2.5, 8.0 |

The process used 83 MB at the start and 141 MB at the end, with all messages in memory. On an invisible screen
the time between frames says nothing, since Qt waits up to 100 ms for the compositor there.

```bash
tools/headless.sh 1400x900 build/homilia --size 1300x850 --benchmark
```

## Transcription

| Part | Proposal |
|---|---|
| Speech to text | sherpa-onnx with Cohere Transcribe 2 Nano (517 MB, 4.2 % word errors in German) or Fluid Speech Pro (729 MB, 4.7 %, 25 languages) |
| Model | Not part of the app. Downloaded only when the user asks for it, checked by its hash, can be deleted again |
| Long messages | Cut at pauses, at most 30 or 120 seconds depending on the model |
| Start and end | Starts with a click on Transcribe, quits after a few idle minutes |
| Results | In the encrypted archive, part of the search |

The word error rates were measured for the Dictate keyboard with the FLEURS test set.

## Package

- CMake leads the build, corrosion adds the Rust part
- One package for `pacman -U`: program, helper, desktop entry, icon
- Qt, FFmpeg and PipeWire come from the system
- The speech model is a separate download inside the app, only if wanted

## Licences

ZapFast, whatsapp-rust, oxidezap: MIT, notice has to be included. Qt: LGPL, linked dynamically. symphonia: MPL-2.0,
unchanged. FFmpeg from the system. Nothing of WhatsApp's own icons, pictures or sounds is included.

## Staying up to date

whatsapp-rust had 214 commits in 15 days, and every 0.x version changes its interface. Update every four to six
weeks, immediately when WhatsApp announces that a version expires. Only `engine/` may use the library directly.
