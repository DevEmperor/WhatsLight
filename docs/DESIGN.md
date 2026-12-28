# Design reference

WhatsLight should look and behave like WhatsApp Web. The values below were read from the public files of
WhatsApp Web (client revision 1060685110, fetched on 2026-12-24) without a login. They come from the code and
style sheets, not from a running chat. What still has to be compared with one is listed at the end.

How to repeat or extend a measurement:

```bash
tools/wa-reference/fetch.sh
python3 -I tools/wa-reference/sizes.py 'WAWeb(ChatCell|DrawerHeader)\.react'
```

The downloaded files stay in `reference/` and are never committed. Icons, wallpaper, sounds and the logo
belong to WhatsApp, so WhatsLight needs its own drawings with the same size, weight and position.

## Colours

WhatsApp Web ships ten named colour sets, for example for iPhone, Android and business accounts. On a private
account it uses `WDSLightTheme` and `WDSDarkTheme`, and with "System" one of the two. All 207 values per set are
in `reference/wa-web/wds-themes.json`. The most important ones:

| Token | Light | Dark |
|---|---|---|
| surface-default | `#FFFFFF` | `#161717` |
| surface-emphasized | `#F7F5F3` | `#1D1F1F` |
| surface-elevated-default | `#FFFFFF` | `#1D1F1F` |
| surface-elevated-emphasized | `#F7F5F3` | `#242626` |
| surface-highlight (selected row) | `rgba(194,189,184,.15)` | `rgba(255,255,255,.1)` |
| surface-pressed | `rgba(0,0,0,.2)` | `rgba(255,255,255,.2)` |
| surface-inverse | `#242626` | `#EEEEEE` |
| components-surface-nav-bar | `#F7F5F3` | `#1D1F1F` |
| components-filter-surface-selected | `#D9FDD3` | `#103529` |
| content-default | `#0A0A0A` | `#FAFAFA` |
| content-deemphasized | `rgba(0,0,0,.6)` | `rgba(255,255,255,.6)` |
| content-disabled | `#BDBDBD` | `#424445` |
| content-action-emphasized | `#1B8755` | `#21C063` |
| content-external-link | `#1B8755` | `#21C063` |
| content-read (ticks) | `#007BFC` | `#53BDEB` |
| content-on-accent | `#FFFFFF` | `#0A0A0A` |
| accent | `#1DAA61` | `#21C063` |
| accent-deemphasized | `#D9FDD3` | `#103529` |
| accent-emphasized | `#15603E` | `#D9FDD3` |
| secondary-negative | `#EA0038` | `#FB5061` |
| lines-divider | `rgba(0,0,0,.1)` | `rgba(255,255,255,.1)` |
| bubble incoming | `#FFFFFF` | `#242626` |
| bubble outgoing | `#D9FDD3` | `#144D37` |
| bubble system | `rgba(255,255,255,.9)` | `#1D1F1F` |
| bubble encryption notice, text | `#FFF0D4`, `rgba(0,0,0,.6)` | `#1D1F1F`, `#FFD279` |
| bubble overlay (quote, file) | `rgba(194,189,184,.15)` | `rgba(0,0,0,.2)` |
| bubble content-deemphasized (time) | `rgba(0,0,0,.6)` | `rgba(255,255,255,.6)` |
| chat wallpaper background | `#F5F1EB` | `#161717` |
| chat wallpaper pattern | `#EAE0D3` | `rgba(255,255,255,.1)` |
| composer | `#FFFFFF` | `#242626` |

The 20 chat themes (blue, pink, purple and others) replace the outgoing bubble, wallpaper, its pattern and the colour of
links, for all chats or for one. They and the plain wallpapers are in `qml/Looks.qml`, everything else is in `qml/Theme.qml`.

With an accent colour of one's own, `Looks.shades` works out what takes the place of the greens: accent, its two companions,
links and the outgoing bubble. Lightness moves until the contrast is 3:1 for the accent and 4.5:1 for links on white, and
5:1 for both on dark. `tests/click/accent.js` checks this for every colour on offer and for white, black, yellow and pure
green. Nothing in the interface may use a green of its own, `Theme.accent` and its companions are there for that. Only the
buttons that accept a call keep theirs, as the red ones beside them do.

## Settings

A line has an icon at the left, a title with a second line, and at the right what is set, a button, a switch or an arrow
(`qml/SettingRow.qml`). An arrow says that something opens. Buttons belong into the line of the thing they are for, never
below it. Titles of sections are dim with a line above (`qml/SettingTitle.qml`), and so are all other headings in lists.
A page with nothing on it shows `qml/EmptyNote.qml`: an icon, what is missing, and how to change that.

## Numbers in circles

`qml/Badge.qml` for everything unread, `qml/CentredLabel.qml` for other numbers in a round shape. Both go by the drawn digits,
not by the line of text: `anchors.centerIn` puts digits more than a pixel too high.

## Sharp at every scale

Desktops scale by 125 or 150 %, and the zoom in the settings multiplies that. Then hardly anything lies on whole pixels by
itself. These parts take care of it, new pages should use them:

| Part | What it does |
|---|---|
| `Theme.nudge` | Every window lies 0.004 px off the grid. At a scale such as 137.5 % text would otherwise lie exactly between two pixels, and letters lose a row or have a step in them |
| `Divider.qml` | Lines between rows, one pixel of the screen everywhere |
| `Emoji.qml` | Emoji that grow under the pointer, drawn once in the largest size |
| `Icon.qml` | Upright icons are not smoothed a second time |
| `Stripe.qml` | The coloured edge of a quote, as round as its box |
| `EdgeFade.qml` | A row that scrolls sideways fades out instead of being cut through |
| `Rounded.qml` | Round corners for videos and cameras. `clip` only cuts straight |
| `Pictures.file`, `.preview` | Round corners for pictures, all four or the ones at the top or the right |

To look at a page as on a laptop: `SCALE=1.25 QT_SCALE_FACTOR=1.1 tools/headless.sh …`.

## Waiting

`Ring.qml` for a file or a page on its way: an arc that runs around, or a ring that fills once it is known how far it is.
`ProgressLine.qml` where a text beside it says what happens. A file that cannot be had shows an arrow to try again and says
why, in the hint and in the large view. Nothing turns without an end.

## Voice messages

The knob, the played part and the microphone have the accent colour. WhatsApp's blue does not go with an accent of one's own.
Bars start and end on whole pixels, so all are equally wide.

The microphone tells who listened (`ptt-status` in WhatsApp Web):

| Where | Not heard yet | Heard |
|---|---|---|
| Message of somebody else | accent | grey, blue in WhatsApp Web |
| Own message | grey | accent, blue in WhatsApp Web |
| Chat list, whoever sent it | accent | grey |

## Menu of a message

The arrow appears with the pointer and never covers anything: on a picture it is white on a dark disc, in a bubble of one line
it stands above the time, and beside longer text the text fades out below it.

## What opens at a message

The search for a reaction and the list of who reacted stand at the message (`Flyout.qml`), not in the middle of the window. They
open towards the side with more room. A deleted message that is shown again has a line above its text, as a forwarded one has,
with the way to hide it.

## Animations

Between 90 and 200 ms, and mostly only opacity, size and position, which the graphics card does alone. `Theme.time()` gives every
duration, and is 0 as soon as animations are switched off.

| What | How |
|---|---|
| Another chat | The messages fade in and rise by 14 px in 140 ms (`Entrance.qml`) |
| Pages at the left, the drawer | Fade and slide, the way back from the other side |
| Dialogs | Grow from 94 %, and shrink a little when they close |
| Menus | Grow out of the place that was clicked and close at once, so that the next click is never late |
| Photos, files, status | Fade in over the chat, and their ground fades out (`Curtain.qml`) |
| New messages | Rise from below, only at the end of the chat |

What is not on the screen is not built. `Lazy.qml` makes a part when it is needed for the first time, which brought the contact
info from 200 to 30 ms.

## Compact chat list

| | Usual | Compact |
|---|---|---|
| Row | 74 px | 52 px |
| Avatar | 49 px | 38 px |
| Title, text | 16 and 14 px | 15 and 13.5 px |

## Spacing, radius, type

| Name | Value |
|---|---|
| Spacing scale | 2, 4, 8, 12, 16, 20, 28, 32, 40 px |
| Radius | bubble 7.5 px, small 4 px, control 8 px, list row 12 px, app window 12 px |
| Font stack | Segoe UI, Helvetica, Arial, sans-serif; on Linux the system sans-serif |
| Message text line height | 20 px |
| Time in a bubble | 11 px (0.6875 rem), line height 15 px |
| System message | 14.2 px (0.8875 rem) |
| Quoted text | 13.2 px (0.825 rem), at most 3 lines |
| Reaction | 16 px, line height 20 px |

## Layout

| Part | Size |
|---|---|
| Window minimum | 640 × 512 px. Below 824 px the chat list shrinks to 90 px, below 724 px a page takes all the room beside the navigation bar |
| Navigation bar | 64 px wide |
| Chat list | 30 % wide, at most 566 px; Windows app 34.3 %, 265 to 380 px |
| Right drawer (contact info, search) | `min(30 %, 566 px)`, slides in 200 ms |
| Header | 64 px high, padding 10 px, title 15 px / 24 px, weight 500 |
| Search field | 35 px high, radius 8 px |
| Chat row | at least 72 px high; margin 10 px left and right, radius 12 px |
| Avatar in a chat row | 48 px column, padding 10 px left and 14 px right |
| Composer | at least 52 px high, conversation content at most 1600 px wide |
| Side padding of system messages | 9 % |
| Text bubble | padding 6 px top, 7 px right, 8 px bottom, 9 px left |
| Portrait media bubble | at most 246 px wide |
| Landscape media bubble | at most 336 px wide |
| Voice message bubble | 336 px wide, padding 6 px, play button 34 px |
| Quote in a bubble | colour bar 4 px, 42 to 82 px high, thumbnail 58 px |
| Date and system bubble | padding 4 px and 12 px |

## Labels and shortcuts

The app starts in English and uses the same wording as WhatsApp Web. All English labels are in
`reference/wa-web/strings_en.json`, grouped by component. Every label goes through the translation layer
from the start, so other languages can be added later.

Shortcuts follow the WhatsApp desktop app, since browser restrictions do not apply:

| Action | Keys |
|---|---|
| Search chats / search in chat | Ctrl+F or Ctrl+K / Ctrl+Shift+F |
| New chat / new group | Ctrl+N / Ctrl+Shift+N |
| Next / previous chat | Ctrl+Tab / Ctrl+Shift+Tab, also Ctrl+] and Ctrl+[, Alt+Down and Alt+Up |
| Open chat 1 to 9 | Ctrl+1 to Ctrl+9 |
| Hide or show the chat list | Alt+H |
| Back to the chat list from any other page | Esc |
| Close chat | Esc, Ctrl+W, Ctrl+F4 |
| Archive / mute / mark as unread | Ctrl+Shift+A / Ctrl+Shift+M / Ctrl+Shift+U |
| Pin chat | Ctrl+Alt+Shift+P |
| Add to lists | Ctrl+Alt+Shift+L |
| Chat info / block | Alt+I / Ctrl+Shift+B |
| Profile / settings | Ctrl+P / Alt+S or Ctrl+, |
| Lock app | Alt+L |
| Command palette | Alt+K |
| Next account | Ctrl+Alt+N |
| Quit | Ctrl+Q |
| Reply / reply privately / forward / star | Alt+R / Ctrl+Alt+R / Ctrl+Alt+D / Alt+8 |
| Edit last message | Ctrl+Up |
| Attach | Alt+A |
| Emoji / GIF / sticker panel | Ctrl+Shift+E or Ctrl+E / Ctrl+Shift+G / Ctrl+Shift+S |
| Paste without formatting and without files | Ctrl+Shift+V |
| Record / pause / send voice message | Ctrl+Alt+Shift+R / Alt+P / Ctrl+Enter |
| Voice message faster / slower | Shift+. / Shift+, |
| Bold, italic, strikethrough | Ctrl+B, Ctrl+I, Ctrl+Shift+X |
| Inline code, code block, quote | Ctrl+Shift+I, Ctrl+Shift+K, Ctrl+Shift+. |
| Numbered / bulleted list | Ctrl+Shift+7 / Ctrl+Shift+8 |
| Zoom in, out, reset | Ctrl++, Ctrl+-, Ctrl+0 |
| In a call: mute, camera, react, raise hand, share screen, end | M, V, R, H, S, W with Ctrl+Alt |

The list lives in `qml/Commands.qml`. The page "Keyboard shortcuts" and the command palette are made from it. Keys that work
in every window, for showing WhatsLight and for muting a call, have no default. The desktop's settings give them one.

## Open points

- Exact baseline and wrap of the time next to the text, the bubble tail (probably only on the first of several
  bubbles from one author) and the hover menu. They need a side-by-side comparison with a logged-in
  WhatsApp Web.
- `Open chat 1 to 9` and the modifiers of shortcuts that name none are read from the code and still have to
  be checked in the running app.
