#!/usr/bin/env python3
"""Watches the tray icon on a session bus of its own, for tests. Prints its name or its strongest colour whenever it changes."""
import collections
import time
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SESSION)


def ask(name, path, interface, method, given):
    try:
        return bus.call_sync(name, path, interface, method, given, None, Gio.DBusCallFlags.NO_AUTO_START, 300, None).unpack()
    except GLib.Error:
        return None


def tray():
    names = ask("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames", None) or [[]]
    for name in names[0]:
        if name.startswith(":") and name != bus.get_unique_name():
            found = ask(name, "/StatusNotifierItem", "org.freedesktop.DBus.Properties", "GetAll", GLib.Variant("(s)", ("org.kde.StatusNotifierItem",)))
            if found:
                return found[0]
    return None


def colour(pictures):
    """The most frequent opaque colour of the largest picture"""
    if not pictures:
        return "nothing"
    data = bytes(max(pictures, key=lambda picture: picture[0])[2])
    pixels = collections.Counter(data[at + 1:at + 4] for at in range(0, len(data), 4) if data[at] == 255)
    return "#" + pixels.most_common(1)[0][0].hex() if pixels else "nothing"


last = None
while True:
    item = tray()
    if item:
        now = item.get("IconName") or colour(item.get("IconPixmap"))
        if now != last:
            print("TRAY", now, flush=True)
            last = now
    time.sleep(0.05)
