# Contributing

Thank you for wanting to help. There are several ways, and most of them need no code.

## Report what goes wrong

WhatsApp behaves a little differently for every account, and I only have one. A
[report](https://github.com/DevEmperor/WhatsLight/issues/new/choose) is worth a lot. The version is in **Settings → About WhatsLight**, and
the log `~/.local/state/whatslight/whatslight.log` contains no names, numbers or messages.

Anything that concerns security goes [another way](SECURITY.md).

**Please never show real chats.** Names, numbers, faces and messages of others do not belong in an issue. Often the same thing can be shown
with `whatslight --demo`.

## Suggest something

Open an issue and describe what you want to do, not only the button you are missing. [docs/FEATURES.md](../docs/FEATURES.md) lists what
exists, what is missing and what is left out on purpose. Among these are bulk and automatic messages, reading without the other side
knowing, and showing deleted messages.

## Change the code

Please open an issue before you begin with something larger, so that your work is not in vain.

1. Build WhatsLight as the [README](../README.md#build-it-yourself) describes. [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) says how
   it is put together.
2. Change what you want to change, and only that.
3. Run the tests of what you touched, and all of them with `tools/test.sh` before the end.
4. Open a pull request that says what is different for the user, with a picture if one can see it.

A few things that keep the project in shape:

- **No real account in tests.** Everything is tried with made-up chats: `whatslight --demo` shows the interface, `tools/sample.sh` runs the
  whole program with a made-up linked account and without a network.
- **The tests describe how it should work.** A new feature gets a click test in `tests/click`, and a repaired bug a check that failed before.
  A click test really clicks, it does not call the function behind the button.
- **The look is that of WhatsApp Web.** Sizes and colours are in [docs/DESIGN.md](../docs/DESIGN.md). Nothing of WhatsApp's own icons,
  pictures, sounds or program code may get into the project.
- **`engine/` stays close to ZapFast**, so that its corrections can be merged. What ZapFast does not have goes into `engine/src/more.rs` and
  `engine/src/backend/worker/more/`.
- **Nothing new without a reason.** Please ask before you add a library.
- **The texts** are short and in plain English. A button says what happens, and a hint of one sentence has no period at the end.

## The license

What you contribute is published under the [MIT license](../LICENSE), like the rest. You keep your copyright.
