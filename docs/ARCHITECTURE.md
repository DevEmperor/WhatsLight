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
│  speech to text (sherpa-onnx) and summary (llama.cpp), quits when idle                 │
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

### Speech and summary in their own process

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

The biggest risk of the interface. QML's `ListView` only guesses the height of rows it has not shown, which makes
the scroll bar and jumps inexact. It is therefore built first, with 50,000 made-up messages of all kinds. If
`ListView` is not good enough, an own list element with known heights replaces it.

## Transcription and summary

| Part | Proposal |
|---|---|
| Speech to text | sherpa-onnx with Cohere Transcribe 2 Nano (517 MB, 4.2 % word errors in German) or Fluid Speech Pro (729 MB, 4.7 %, 25 languages) |
| Long messages | Cut at pauses, at most 30 or 120 seconds depending on the model |
| Summary | llama.cpp with a small language model of about 3 GB, on the graphics card if there is one |
| Rules for the summary | Offered from 280 characters, 2 to 5 points of at most 20 words, language of the message, only what was said |
| Start and end | Starts with the first job, quits after a few idle minutes |
| Results | In the encrypted archive, part of the search |

The word error rates were measured for the Dictate keyboard with the FLEURS test set. Which language model writes
good German summaries still has to be tried with real messages.

## Package

- CMake leads the build, corrosion adds the Rust part
- One package for `pacman -U`: program, helper, desktop entry, icon
- Qt, FFmpeg and PipeWire come from the system
- Models are not part of the package. They are loaded on first use and checked

## Licences

ZapFast, whatsapp-rust, oxidezap: MIT, notice has to be included. Qt: LGPL, linked dynamically. symphonia: MPL-2.0,
unchanged. FFmpeg from the system. Nothing of WhatsApp's own icons, pictures or sounds is included.

## Staying up to date

whatsapp-rust had 214 commits in 15 days, and every 0.x version changes its interface. Update every four to six
weeks, immediately when WhatsApp announces that a version expires. Only `engine/` may use the library directly.
