# Maintenance

WhatsApp changes its service without notice, and WhatsLight has to follow. This says how a change is noticed, what to do then, and
how a new version is made.

## The monthly check

On the first of every month, GitHub runs [watch.yml](../.github/workflows/watch.yml) and opens an issue named "Monthly check". The issue
of the month before is closed. It can be started at any time under **Actions → Monthly check → Run workflow**.

No account takes part. What needs one is a list in the issue, to be ticked by hand.

| Check | How it works | If it is not fine |
|---|---|---|
| WhatsLight on today's Arch Linux | Builds with the current Qt, KDE Frameworks and Rust, and runs the tests | Open the run, it names the step. `pacman -Syu` and `tools/test.sh` show the same at home |
| Connection | Connects with a made-up device up to the QR code (`engine/examples/reach.rs`) | WhatsApp no longer accepts this version. [Update whatsapp-rust](#a-new-version-of-whatsapp-rust) at once |
| Requests of our own | Looks in the public files of WhatsApp Web for the number of every GraphQL request and for the words of the requests that are written by hand | The named function will stop working, often weeks later. See [Requests](#requests) |
| Newer versions | Asks GitHub for whatsapp-rust and ZapFast, and crates.io for transcribe-cpp | Update every four to six weeks, or when a correction is worth it |
| Newest whatsapp-rust | Builds and tests a copy of WhatsLight with it | The issue lists the places that have to change |
| Known security holes | `cargo audit` | `cargo update -p <library>`, or wait for whoever uses it |

The same checks run at home, for example:

```bash
tools/watch.py /tmp/found versions
tools/wa-reference/fetch.sh && tools/watch.py /tmp/found requests reference/wa-web
```

GitHub switches off the schedule of a public repository after 60 days without a commit and writes a mail before. **Actions → Monthly check
→ Enable workflow** switches it on again.

## If WhatsLight stops working for everybody

1. Look into the issues of [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust/issues), [ZapFast](https://github.com/crmne/zapfast/issues),
   [Baileys](https://github.com/WhiskeySockets/Baileys/issues) and [whatsmeow](https://github.com/tulir/whatsmeow/issues). A change at
   WhatsApp usually meets all of them within hours.
2. Start the monthly check. It tells a refused connection from a changed request.
3. Update whatsapp-rust, or take over the single correction.
4. If there is none yet, pin an issue that says what is known, so that nobody links their account again and again. Repeated linking is
   one of the things that look suspicious to WhatsApp.

## A new version of whatsapp-rust

1. Write its commit into `rev` in `engine/Cargo.toml` and run `cargo update -p whatsapp-rust`.
2. `tools/unit.sh` names what no longer fits. Every 0.x version changes its interface, usually in a few places.
3. Read its changelog for new kinds of messages and events, and for functions that `engine/src/backend/worker/more/` has written by hand so
   far.
4. Look at the versions of ring, rustls and rusqlite in `Cargo.lock`. Two of the same kind at once usually mean that one of ours has to follow.
5. Run `tools/test.sh`, then try sending, receiving and a call with a real account. `LIVE=1 tools/real.sh` does that with a development build and
   writes to nobody but you.

## Known, and waiting for others

zbus before 6.9 has a known hole (RUSTSEC-2026-0724). WhatsLight itself uses 6.9 or newer. Two libraries of ZapFast, `fastframe-audio` and
`fastframe-desktop`, still bring 5.19 for a few short connections to the desktop. The monthly check reports it until they follow. Then
`cargo update` removes the old one.

## A new version of ZapFast

```bash
tools/update-engine.sh <checkout of ZapFast>
git merge vendor/zapfast
```

The branch `vendor/zapfast` holds the original files, so git merges them into the changed ones, see
[Engine](ARCHITECTURE.md#engine). Push the branch as well, the next update needs it. Then change `version` in `engine/Cargo.toml`.

## Newer dictionaries

`tools/dictionaries.py` writes the list of the dictionaries that can be downloaded anew, from the newest state of LibreOffice's collection.
Once a year is enough. Downloaded ones stay as they are until somebody deletes and loads them again.

## Requests

GraphQL requests have a number that changes when WhatsApp changes the request. The numbers come from whatsapp-rust
(`wacore/src/iq/mex_operations.rs`), so a new version of it brings new ones.

Two requests are written by hand after the program code of WhatsApp Web, because the library does not know them: the reports about the
account (`reports.rs`) and the exceptions of the privacy settings (`privacy.rs`). If one of their words is gone, load the public files with
`tools/wa-reference/fetch.sh`, search in them for how WhatsApp Web asks now, and change `BY_HAND` in `tools/watch.py` too.

These files belong to WhatsApp. They stay in `reference/`, which git ignores, and must never be committed.

## A new version of WhatsLight

1. Change `VERSION` and run `tools/badges.py` for the sign in the README.
2. Write what is new for the users into `CHANGELOG.md`, under a heading such as `## 0.6.0 (15 January 2027)`. WhatsLight shows the first
   list of the section before somebody updates: at most 8 lines of 95 characters. The rest goes into a second list below another
   sentence. Add the version to `packaging/net.devemperor.whatslight.metainfo.xml`.
3. Change `docs/FEATURES.md` if a function came or went. `tools/translations.py --check` says whether a text has no translation yet, see
   [Languages](ARCHITECTURE.md#languages).
4. Bring the [wiki](https://github.com/DevEmperor/WhatsLight/wiki) up to date. Its pages are in `docs/wiki`, and every larger change that people
   notice belongs there. Take new pictures with `tools/pictures.sh` if one can see it. `tools/publish-wiki.sh --check` looks for broken
   links.
5. Run the tests of what has changed, for example `tools/test.sh groups polls window`. The Rust parts are always among them. Before a
   version with large changes run `tools/test.sh` without a name, that is everything.
6. Build the AppImage with `tools/release.py`, and try it, because it has a Qt and parts of KDE of its own: with
   `APP=~/.cache/whatslight-build/AppDir-test/AppRun` in front, `tests/window.sh` and the click tests of what has changed, for a large
   version `tests/dialogs.sh` too. From here on it only takes minutes.
7. Commit, tag and publish:

```bash
git commit
git tag "v$(cat VERSION)"
tools/release.py --publish
tools/publish-wiki.sh
```

`tools/release.py --publish` takes the AppImage of step 6 if the commit has exactly the files it was built from, and builds it again
otherwise. It signs `release.json` with the release key, pushes the tag and makes the release. Every installed WhatsLight finds it
within a day. GitHub then runs all tests. If one fails there, correct it in a new version, or in the test. The key is the one of the Android apps of the
developer, and only the setting `whatslight.keystore` of git says where it is. **If it is ever lost, no installed WhatsLight can update
itself again**, so it needs a backup.

At the end it calls `tools/tidy.sh all`, which removes what the builds left in `~/.cache/whatslight-dev` and `~/.cache/whatslight-build`,
also the AppImage itself. It is at GitHub then.
Between two versions, `tools/tidy.sh` alone makes both folders smaller and keeps what the next build uses.
