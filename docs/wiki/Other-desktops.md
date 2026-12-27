# Other desktops

WhatsLight is developed on KDE Plasma 6 with Wayland. It uses what all desktops share, so most of it works elsewhere as well.

| What | KDE Plasma | GNOME | Others |
|---|---|---|---|
| Dialogs for files | Those of KDE | Those of GNOME | Those of the installed portal |
| Notifications with an answer | Yes | With buttons, but without a field | Depends on the program that shows them |
| Tray icon | Yes | With the extension [AppIndicator](https://extensions.gnome.org/extension/615/appindicator-support/) | Xfce, Cinnamon, MATE, LXQt and most bars |
| One key for the window | In its settings | A shortcut of your own with `whatslight --toggle` | The same |
| "Send with WhatsLight" in the file manager | Yes | No | No |
| Sharing the screen | Yes | Yes | Needs a portal, for example `xdg-desktop-portal-wlr` |
| Password store | KWallet | GNOME Keyring | One of the two, or KeePassXC |

Emoji need a font with colors, such as Noto Color Emoji. Nearly every distribution has it installed.

If something behaves differently on your desktop, please [tell me](https://github.com/DevEmperor/WhatsLight/issues/new/choose).
