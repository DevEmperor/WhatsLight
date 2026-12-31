# Architecture

How WhatsLight is put together and why. Based on reading the source code of ZapFast 0.22.2, whatsapp-rust 0.9.0,
oxidezap and whatevr-kde on 2026-12-24. The engine is that of ZapFast 0.23.0 since 2026-12-28. Only numbers marked with a date were measured.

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
│  ai/       speech to text (transcribe.cpp), quits when idle                            │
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

Closing the window hides it, while connection and tray stay. After two minutes the whole interface is taken down
(`qml/Main.qml` keeps only the frame and loads `qml/Interface.qml` into it) and is built again when the window comes back.
With the made-up chats the AppImage has 170 to 210 MB for itself with an open window, 150 MB with the interface taken down and
125 MB after a hidden start. Of that it has written 80 to 120, 60 and 40 MB, the rest are its own files, which the system can drop and read
again (28 December 2026, integrated graphics; the driver of an NVIDIA card takes about 25 MB more). A real account with many chats: 320 MB
with everything, 154 MB written. Opening the window again takes 55 ms.

On Wayland a program can neither read nor set the position of its window. WhatsLight therefore gives the window the name the
compositor handed out for it last time (xdg-session-management, tried with KWin 6.8 and Qt 6.12), and KWin puts it back. This part uses
private headers of Qt and is switched off by itself after an update of Qt, until WhatsLight is built again. Size and maximized
state do not depend on it, they are in `~/.local/state/whatslight/window.json` (`app/desktop/windowplace.cpp`).

### Several accounts

Every account has its own folder, archive, session and connection. `core/src/accounts.rs` runs one `App` per account on
the same thread and passes only what the shown one says on to the window. The others report their unread number, their
notifications and their calls. `accounts.json` lists them. The first account keeps the folder it had when there was only
one, so nothing moves. Settings, tones and speech models belong to all accounts together.

### Chats in windows of their own

A chat window is a `QQmlApplicationEngine` of its own with its own `Core`, `Ui` and `Theme`, in the same process
(`app/desktop/chatwindows.cpp`, `qml/ChatWindow.qml`). So the same parts draw a chat in both kinds of windows without knowing
in which one they are. The core has a `View` for every window: the open chat and all around it, such as its search or info
(`core/src/panes.rs`). It puts the one it works with into the fields of `App`, and changes go out as
`{"pane":n,"changes":[…]}`. Pictures are shared.

- A chat is open in one window only. Asking for it a second time brings that window to the front
- What belongs to the desktop or needs the list of chats goes to the main window: notifications, calls, settings
- Each window takes about 40 MB. Half a second after it closed, the memory goes back to the system
- A locked chat gets no window, because the lock could not cover it

### Languages

One catalog per language has all texts, those of the window, of the core and of the engine: `i18n/<code>.po`, with
`i18n/whatslight.pot` as the template. `core/build.rs` puts them into the program, and `core/src/language.rs` chooses one
when it starts. Every other part asks there: Qt through `app/desktop/words.cpp`, the engine through `engine::i18n::MORE`.

```bash
tools/translations.py                 # after a text has changed: collects all of them and updates the catalogs
tools/translations.py --missing de    # what is still to translate, one numbered line for each text
tools/translations.py --fill de FILE  # takes such lines with the translations
tools/translations.py --new fr Français
tools/translations.py --check         # whether something is missing or does not fit, also part of the automatic tests
```

- A text in QML is `qsTr("…")`, with a number `qsTr("%n votes", "1 vote", n)`. A second argument without a number tells
  apart what is the same only in English: `qsTr("None", "files")`
- In Rust it is `tr("…")`, `tr_in("context", "…")`, `counted(n, "1 vote", "{n} votes")` or `say!("{name} left", name)`
- The made-up chats are always in English, except with `--demo --language de`

Spelling is apart from that. `app/desktop/spelling.cpp` reads the dictionaries with Hunspell once somebody writes the
first word, in a thread of its own, and all windows share them. A word is wrong if all chosen dictionaries for its letters
say so. `tools/dictionaries.py` writes `app/desktop/dictionaries.tsv`, the list of what can be downloaded, with the size
and the checksum of every file in one fixed state of LibreOffice's collection.

### Little memory

`tools/memory.sh` runs the same steps every time and says how much memory the program takes after each. What it showed:

- Freed memory stayed with the threads that had used it. glibc makes up to eight areas for every core, `Savings::begin()` allows two and gives
  larger pieces back at once
- The system rounded that memory up to pages of two megabytes. They are off for WhatsLight, and on again for the programs it starts, because the
  helper for speech is faster with them (`engine/src/tools.rs`)
- On a laptop with two graphics cards the drivers of both were loaded. WhatsLight notes the one that drew the window in
  `~/.cache/whatslight/graphics` and loads only that one from the second start on. After a change of cards it looks again
- Of the chats that were open, the core keeps the last 12 with their messages (`READY` in `core/src/timeline.rs`). The archive has the others
- The window gives back what it needs for drawing while it is hidden

### Speech recognition in its own process

Models take a lot of memory. A helper that quits gives all of it back, and a crash there cannot hurt the
connection. That matters more with a graphics card, because its driver runs inside the helper. If the helper dies on a card,
the message is transcribed again on the processor.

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
- `a11y`, `app`, `bounded_image`, `notify`, `ui` and `updates` are our own small modules. `updates` never downloads anything,
  ZapFast would install its own releases there.
- `keep_awake` is not taken over. It needs an older D-Bus library, and `app/desktop/callsession.cpp` does the same.
- Drawing code was cut from `markup`, `animation`, `wallpaper`, `opener`, `settings` and `util`.
- Folders are `~/.config/whatslight`, `~/.local/state/whatslight` and `~/.cache/whatslight`, keys are in the keyring under
  `net.devemperor.WhatsLight`. Data of an installed ZapFast is never read or moved.
- `tools/engine-files.txt` lists what is taken over.

Tests must not reach the network, the keyring or the home folder of the person running them:

```bash
cargo test --no-run -p whatslight-engine                # prints the path of the test program
cd engine && ../tools/isolated.sh <test program>
```

On 28 December 2026, 1,771 tests passed and none failed. 19 are skipped, they need a file, a device or the network.
ZapFast has many more, the others belong to its interface. One of the skipped ones turns on the camera
(`hardware_pipeline_starts_pauses_and_stops_the_camera`), so never run all of them with `--ignored`.

`tools/sample.sh` runs the real app with a made-up linked account: encrypted archive, password store and home folder
of its own, no network, invisible screen. It shows what the demo cannot, for example loading from the archive.

`tools/real.sh` runs the development build with a copy of your own account, without a network, to see how everything looks with real chats. With
`LIVE=1` it takes the account itself. `core/src/guard.rs` then lets nothing out that others could notice, and messages only into the chat with
yourself. Pictures of that never belong into the project.

Changed compared with ZapFast 0.23.0:

| Change | Reason |
|---|---|
| whatsapp-rust a few commits newer | Small repairs |
| `session.db` is encrypted, its key is in the keyring | It holds the keys of the linked device |
| Photos lose place, camera and other notes and are sent upright | ZapFast sends JPEG files unchanged, with GPS position |
| Transcripts of voice messages in the archive | Found by the search, deleted with their message |
| Index for the search in the archive | ZapFast reads every message for every search, see [Search](#search) |
| Backup and restore of the archive | Moving to another computer without the phone |
| Clearing a chat can also delete starred messages | ZapFast always keeps them, the dialog of WhatsApp Web asks |
| Files over 48 MB are sent without loading them as a whole | The index of such videos is moved in `app/desktop/outbox.cpp`, that of smaller ones by ZapFast |
| Sharing the screen in a call | `engine/src/screen.rs` |
| Everything in `engine/src/more.rs` | See below |

Possible later:

| Change | Reason |
|---|---|
| Pass video frames of a call as YUV | ZapFast converts every frame on the processor |
| Decode video of a call with FFmpeg | The OpenH264 decoder has a known fault that shows as blocks |

### Beyond ZapFast

What ZapFast never had stands apart from its files, so its fixes still merge. `engine/src/more.rs` names the questions
(`Ask`) and answers (`Tell`), `engine/src/backend/worker/more/` holds one file per subject. They travel as one single
command and one single event through ZapFast's own types. An `Ask` can be sent from QML as it is, for example
`Core.send({ do: "account_report", kind: "account", action: "request" })`.

Most of it uses functions of whatsapp-rust. Where the library has none, the request is written by hand after the
JavaScript of WhatsApp Web: as GraphQL (directory and numbers of channels, username) or as a plain query (exception lists
of the privacy settings, account reports). These places break first when WhatsApp changes something.

### Old files

WhatsApp's servers keep a file for some weeks. `engine/src/backend/worker/reupload.rs` then asks the phone to send its copy
again, at most three at once, and waits 25 seconds, or 45 if somebody clicked. A phone that did not answer is left alone for
three minutes unless somebody clicks. Every attempt ends with the file or with a reason that the window shows. Some phones
encrypt their copy with a key they never tell. Such a file opens nowhere else, not even on WhatsApp Web.

### Search

`engine/src/archive/index.rs` keeps an FTS5 table in the encrypted archive that knows for every three letters in a row
which messages contain them, with case and accents folded away. It only narrows a search down, the messages it names are
compared with the words as before. So parts of words are found, in any order, and an answer is never wrong because of the index.
Fewer than three letters read everything. Triggers keep it right for messages and transcripts, whoever writes.

With 100,000 messages of eight words each, a rare word takes 1 ms instead of 250 ms, in a build without optimisation
(26 December 2026).

### Backup

A backup is one SQLCipher file with a password of its own. It is made from a second connection while messages keep coming
in. Session keys are never part of it: a restored archive still has to be linked. Restoring adds what is missing and never
overwrites or deletes, and only works for the same account.

### Calls

ZapFast's call engine does the work, on threads of its own. `app/desktop/callsession.cpp` keeps the computer awake and
pauses other players. Echo cancellation, noise suppression and automatic level run in `engine/src/call_audio/`, the noise
suppression can be switched while talking. A second call is announced beside the first one. Taking it ends the first.

Sharing the screen asks the desktop portal for a window or a screen and gets a PipeWire stream, so WhatsLight only ever sees
what was chosen. The picture takes the place of the camera. The library sends one sound, so the sound of the screen stays
at home. `tools/screen.sh` checks this part with a made-up stream and a PipeWire server of its own.

## Data flow

1. The engine works on its own threads and reports events.
2. `core` has one thread. It takes everything that waits, updates the state and works out which rows of which list
   changed. After that it pauses for 25 ms, so a first sync does not flood the window.
3. The changes reach the interface thread as one JSON text. `Core` in C++ puts them into generic list models and the
   values in `Core.state`, QML is bound to both.
4. Actions in QML become requests, `core` turns them into commands for the engine.

A message can arrive before the key that opens it. `core/src/closed.rs` holds its notification back until the words are there,
for 15 seconds at most. Then it says "New message", and the words follow once they can be read.

There are no locks between interface and state, and a list is never rebuilt because of a single change.

`core/src/demo.rs` answers the commands instead of the engine for `whatslight --demo`. It has made-up chats, never opens a
connection and never reads the folders of the user. Development, click tests and pictures of the app use it.

## What only we know

Some things never leave this computer. They are in the encrypted archive (`engine/src/archive/marks.rs`), move along with a
backup, and go with their message.

| What | How |
|---|---|
| Reminders | `core/src/keep.rs` waits for the next one. It comes late if WhatsLight was not running, and waits for the end of "Do not disturb". One without a message is about the chat as a whole and ends when that is opened |
| Tags | Any number on a message. The page of the starred messages shows them too |
| Earlier versions | Kept from every edit that arrives. WhatsApp only sends the new words, so nothing is known from before |
| Deleted messages | `engine/src/archive/deleted.rs` copies a message before somebody else's deletion empties it, with what its file is downloaded with. The file stays in use as long as the copy. In the chat, the core puts the copy in the place of the message while it is shown (`Conversation::shown`), so everything that works on messages works on it, except for what needs the others |
| Still to answer | A person who wrote last, or a group in which somebody named us, since our last message and for at most 14 days. A reaction is an answer. "No answer needed" remembers up to when |
| Read without a receipt | The messages are noted. The receipts go out later, with an answer or from the menu of the chat |
| Read receipts turned off | WhatsApp still passes on those of others. `App::ticks` in `core/src/chats.rs` hides them in chats with one person, as WhatsApp does, and shows them again once they are turned on. The engine remembers the setting for the next start |

Two things happen before a message goes to the engine at all: `core/src/held.rs` keeps it for some seconds, so that it can be
taken back, and `core/src/links.rs` takes the known marks for tracking out of links. The list of marks is short on purpose,
because an address that loses something it needs is worse than one that keeps too much.

## Message list

QML's `ListView` only guesses the height of rows it has not shown, which makes the scroll bar and jumps inexact.
WhatsLight therefore has its own list element in `app/timeline/`:

- `RowHeights` keeps one height per row, an estimate until the row was shown once. Sums come from a Fenwick tree,
  so finding a position takes a few steps in a chat of any length.
- `TimelineView` remembers which row is at the top, or that the end is shown, instead of a position in pixels. What
  the user reads stays in place when pictures arrive, older messages are loaded or the window gets narrower.
- Items exist only for visible rows and a margin around them, and are reused for other rows of the same kind.
- `MessageText` draws the text and leaves room for the time behind the last word.
- At the end of a chat, new messages and a growing text field push the others up smoothly (`lively`). While the window
  changes its size they follow at once.
- `Excerpt` holds copies of some messages without what is private about them, such as stars and tags.
  `qml/MessagesPicture.qml` draws them beside the window with the rows of the chat (`qml/MessageList.qml`) and makes one
  picture of them.

`whatslight-benchmark` measures and checks this with a made-up chat. On a Ryzen AI 7 350 with 50,000 messages
(25 December 2026), computing time per frame in milliseconds, median and worst:

| Case | Main thread | Render thread |
|---|---|---|
| Slow scrolling | 0.2, 4.1 | 1.2, 5.7 |
| Fast scrolling, 120 px per frame | 0.8, 6.6 | 1.6, 6.1 |
| Jump to any message | 3.7, 8.5 | 2.5, 6.5 |
| Changing the window width | 3.3, 5.2 | 3.2, 8.1 |

The process used 128 MB at the start and 187 MB at the end, with all messages in memory. The finished app takes no
processor time while nothing happens. On an invisible screen
the time between frames says nothing, since Qt waits up to 100 ms for the compositor there.

```bash
tools/build.sh whatslight-benchmark
tools/headless.sh 1400x900 ~/.cache/whatslight-dev/app/whatslight-benchmark
```

## Interface and desktop

| Part | Where |
|---|---|
| Everything with a shortcut, the list of shortcuts and the command palette | `qml/Commands.qml` |
| Dialogs | Short ones in `qml/Dialogs.qml`, longer ones in `<Name>Dialog.qml`, both opened with `Ui.dialog("name", data)` |
| Colours, chat themes, sounds | `qml/Theme.qml`, `qml/Looks.qml`, `qml/Tones.qml` |
| Pictures | `app/pictures/pictureprovider.cpp` decodes them on four threads of its own and only as large as they are shown. Animated ones are decoded frame by frame in `animatedpicture.cpp` |
| PDFs | `app/pictures/paper.cpp` asks Poppler's command line tools for one page after the other. A damaged file can only end that program |
| Picture editor | `app/desktop/pictureeditor.cpp` applies every step to a copy, undo starts again from the original file |
| Videos to send | `app/desktop/outbox.cpp` trims them with FFmpeg before they are handed over, and converts everything but H.264 with AAC, which is all that every phone can play |
| Text while typing | `app/desktop/composerformat.cpp`: formatting, mentions, and which words are checked |
| Spelling | `app/desktop/spelling.cpp`, see [Languages](#languages) |
| Place search | `app/desktop/placesearch.cpp` asks OpenStreetMap, only when somebody types into it |
| Keys for the whole desktop | `app/desktop/globalkeys.cpp` through KDE's service, none is set from the start. An installed WhatsLight leaves them to `packaging/net.devemperor.whatslight.window.desktop`, whose actions call `whatslight --toggle` and `--call`. So the settings of the desktop have one entry, and the keys work without a running WhatsLight |
| Media keys | `app/desktop/mediakeys.cpp`, only while there is a voice message to hear |
| Lock after a while and with the screen | `app/desktop/guard.cpp` |
| Start menu | `app/desktop/chatsearch.cpp` answers the search of KDE (`org.kde.krunner1`), as long as WhatsLight runs and is not locked. `packaging/net.devemperor.whatslight.search.desktop` tells KDE about it |
| Menu of the tray icon | `app/desktop/traymenu.cpp`. The desktop draws it, so the icons are pictures in the colour of its text |
| No bouncing icon | A program that starts makes the icon of KDE bounce, and a key or a button of a notification starts one for a moment. `Installation::announceStart` writes into our desktop files whether to do so (`X-KDE-StartupNotify`), on while WhatsLight does not run and off while it does. `StartupNotify` itself stays on, or KDE gives no permission to come to the front |
| To the front | On Wayland a window behind another one needs a token of the desktop for that. Keys and a second start hand it over in the environment, notifications and the tray through `Desktop::allow`, and `Desktop::bring` lets Qt use it |
| Animations | `Theme.time(ms)` is the length of all of them, 0 if the settings say so. `Entrance.qml` lets something come in, `Curtain.qml` fades out what covered the window |
| Suspicious links | `engine/src/odd_links.rs`: mixed alphabets, names made of letters that look Latin, copies of well-known names |

**Screen readers.** Everything that can be pressed has a role and a name, and text that stands for itself is a `Paragraph`.
While a screen reader runs (`Desktop.readAloud`), new messages of the open chat are announced in the words of `Ui.spoken`. A
click test with `ALOUD=1` fails when something that can be reached has no name.

## Transcription

| Part | How |
|---|---|
| Speech to text | [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp), the library of the dictation program [Handy](https://handy.computer), with the model Parakeet Ultra (740 MB, 25 European languages, which it recognizes by itself) |
| Device | Graphics cards through Vulkan, the processor without one. Every kind of processor has a library of its own in `lib/whatslight`, and the fitting one is loaded. In a laptop with two cards it takes the one in the processor, because the other sleeps and its driver needs up to ten seconds for the first message. The settings can name the card or the processor |
| Model | Not part of the app. Downloaded only when the user asks for it, continues after an interruption, checked by its hash, can be deleted again |
| Model of Handy | The same file in the store of Hugging Face, `~/.cache/huggingface/hub`, is used as it is. WhatsLight only reads it and never deletes it. `HF_HUB_CACHE` and `HF_HOME` name another place |
| Automatic transcription | Off by default. Only `Event::Incoming` queues new voice messages, independently of notifications. It needs a local model and respects the audio download settings. Turning it off cancels only automatic work |
| Helper | `core/src/speech.rs` starts `whatslight-ai` when a message needs transcription and ends it after some idle minutes, three unless the settings say otherwise. Sound goes in as numbers, text comes back as JSON lines |
| Long messages | Cut at pauses, at most a minute, so there is progress to show |
| Progress | The helper says which part it begins. How far it is within that part is worked out from the time the parts before took |
| Results | In the encrypted archive, part of the search |

The makers of the file measured 4.6 % word errors in German and 4.3 % in English with the FLEURS test set.

## Development

```bash
tools/build.sh                                        # into ~/.cache/whatslight-dev/app
tools/headless.sh 1400x900 ~/.cache/whatslight-dev/app/whatslight --demo
```

A build with `WHATSLIGHT_DEVELOPMENT` can run a script inside the demo that moves the mouse, types, checks what is visible and
saves pictures: `whatslight --demo --script test.js`, see `app/demo/hand.h`.

| Test | What it checks |
|---|---|
| `tools/test.sh [test …]` | Builds, then runs the Rust parts and the named tests of `tests/click` and `tests`, without a name everything |
| `tools/unit.sh [core\|engine]` | Engine, core and the made-up chats, with `cargo test` in `tools/isolated.sh` |
| `tools/click.sh [test …]` | The interface: 62 scripts in `tests/click`, each a tour through one subject. `THEME=dark`, `SIZE=840x600` and `ALOUD=1` change the surroundings, `SHOTS=folder` keeps the pictures |
| `whatslight-desktop-test` | The C++ parts without a window of their own |
| `tests/command-line.sh` | What a second start with a link, a page, files or a key for a call does |
| `tests/restart.sh` | Starting itself again after a restored backup, with a made-up linked account |
| `tests/notifications.sh` | One notification for every message, gone once the chat is read, and what its buttons do |
| `tests/start-menu.sh` | What the search of KDE finds, and that it finds nothing locked |
| `tests/tray.sh` | The tray icon in green and in one colour, installed and not, when it has a dot, its moon for do not disturb, and its menu |
| `tests/window.sh` | Size and position of the window over a restart, the keys of the desktop, and coming to the front. `APP=…/AppRun` tests an AppImage |
| `tests/updates.sh` | WhatsLight as one file: installing, a new version, a wrong one, a foreign signature, handing over, removing |
| `tests/dialogs.sh` | WhatsLight as one file asks the desktop for its dialog and takes the files that were chosen there |
| `tests/shortcut.sh` | The key for the window right after an update, while KDE goes on running, and that no icon bounces. `tools/press-key.py` presses it |
| `tests/transcribe.py` | The helper alone with a computer voice, on every graphics card and the processor, and how long it takes |
| `tests/speech.sh` | From the click on Transcribe to the text, also when the helper crashes |
| `tools/screen.sh` | A shared screen, from the question of the desktop (`tools/test-portal.py` answers it) over PipeWire to the picture |

`transcribe.py` and `speech.sh` need the speech model on the computer and do nothing without it.

All of them run on an invisible screen with their own settings and D-Bus: `tools/headless.sh` starts a KWin of its own. It
gives that KWin a temporary `XDG_CONFIG_HOME`. Without it, KWin writes its made-up screen into the display settings of the
person at the computer. It also runs without the real-time priority KWin may take, its D-Bus starts no services, and all
programs and files of a test are gone when it ends. `SCREEN=none` leaves KWin out and lets the processor draw, for computers
without a graphics card such as those of GitHub. The tests of the tray and of the desktop's keys need KWin and only run at home.

[build.yml](../.github/workflows/build.yml) builds and tests every change on GitHub, on the newest Arch Linux.

Builds and tests stay out of the way of whoever works on the computer: they call themselves through `tools/gently.sh`, which
gives them only what nobody else needs, at most six cores. `CORES`, `JOBS` and `GENTLE=1` change that, and `SHARE` says how much
of a busy computer they still get, from 1 to 100.

WhatsLight writes `~/.local/state/whatslight/whatslight.log`, a new one with every start and at most 2 MB. It contains no names,
numbers or messages. `WHATSLIGHT_VERBOSE=1` adds more technical lines.

## AppImage

WhatsLight is one file that runs on nearly every Linux with a C library from 2018 or newer. `packaging/appimage/build.sh`
makes it, on any system, with a compiler, Qt and libraries from conda-forge in a folder of their own.

| Part | How |
|---|---|
| Libraries | `collect.py` puts in what WhatsLight needs: Qt, the parts of KDE Frameworks for tray, notifications and keys, Hunspell, FFmpeg, and Poppler for PDFs. The C library, the graphics driver, Vulkan, X11 and D-Bus come from the system, others would not fit to its drivers |
| Old and new systems | `launcher.c` starts the program. For a few libraries, such as libstdc++, it takes the newer one of the system and the AppImage. Those for sound and PipeWire always come from the system if it has them |
| Programs it calls | `ffmpeg`, `pdfinfo`, `pdftoppm` and the transcription helper are in the file too. `usr/tools` has links to the launcher for them, so they find their libraries. `engine/src/tools.rs` and `Installation::tool` know the place |
| Programs of the system | Browser, file manager and others get the environment back that was there before the start, see `Installation::begin` |
| File dialogs | Those of the desktop. A Qt in an AppImage can't load the parts of KDE or GNOME itself, so it asks the portal (`QT_QPA_PLATFORMTHEME=xdgdesktopportal`) |

`app/desktop/installation.cpp` copies the file to `~/.local/bin/whatslight` when somebody agrees, and writes the entries for the
menu, the keys of KDE, the notifications and the file manager into `~/.local/share`. A downloaded file that is opened again hands
over to the installed one unless that is older. Before the end of a session, systemd is asked to leave the process that holds the
file open until WhatsLight has said goodbye.

The speech model is a separate download inside the app, only if wanted. `packaging/build.sh` still builds a package for Arch Linux
from the same source, which uses the libraries of the system. It only says when there is a new version.

## Updates

`app/desktop/updater.cpp` reads `release.json` from the newest release at GitHub once a day, unless the settings say no:

```json
{"signed": "{\"version\": \"0.6.1\", \"notes\": [...], \"files\": {\"linux-x86_64\": {\"name\": ..., \"size\": ..., \"sha256\": ...}}}",
 "signature": "base64"}
```

The signature is RSA with SHA-256 (PKCS #1 v1.5) over the line `WhatsLight release` and the text in `signed`. The public key is in
`packaging/release-key.der` and in every WhatsLight, the private one only with the developer. So nobody who gets hold of the
releases at GitHub can give people another program.

If there is a newer version, a notification and a card above the chat list say so. After a click, the file is loaded beside the
installed one, compared with size and hash, asked for its version to see that it starts here, and put in the place of the old one in
one step. WhatsLight then starts again as soon as no call, dialog or recording would be interrupted.

`tools/release.py` builds the AppImage, signs and publishes, see [MAINTENANCE.md](MAINTENANCE.md#a-new-version-of-whatslight).

## Licenses

WhatsLight is MIT, like the engine. [THIRD-PARTY.md](../THIRD-PARTY.md) names everything else. Nothing of WhatsApp's own
icons, pictures or sounds is included.

## Staying up to date

whatsapp-rust had 214 commits in 15 days, and every 0.x version changes its interface. Update every four to six
weeks, immediately when WhatsApp announces that a version expires. Only `engine/` may use the library directly.

`tools/watch.py` looks once a month for what has changed. [MAINTENANCE.md](MAINTENANCE.md) describes that check, the updates and how a
new version is made.
