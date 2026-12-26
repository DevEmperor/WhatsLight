#!/usr/bin/env python3
"""The part of the desktop that shows notifications, for tests on a session bus of their own. Prints what it is asked."""
import itertools
from gi.repository import Gio, GLib

NODE = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.Notifications">
<method name="Notify"><arg type="s" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/>
<arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="as" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="i" direction="in"/><arg type="u" direction="out"/></method>
<method name="CloseNotification"><arg type="u" direction="in"/></method>
<method name="GetCapabilities"><arg type="as" direction="out"/></method>
<method name="GetServerInformation"><arg type="s" direction="out"/><arg type="s" direction="out"/><arg type="s" direction="out"/><arg type="s" direction="out"/></method>
<signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
<property name="Inhibited" type="b" access="read"/></interface></node>""")
PATH, NAME = "/org/freedesktop/Notifications", "org.freedesktop.Notifications"
numbers = itertools.count(1)


def called(bus, sender, path, interface, method, given, call):
    if method == "Notify":
        app, replaces, icon, title, text, actions, hints, timeout = given.unpack()
        number = replaces or next(numbers)
        print("NOTIFY", number, "changed" if replaces else "new", title, "|", text, flush=True)
        call.return_value(GLib.Variant("(u)", (number,)))
    elif method == "CloseNotification":
        number, = given.unpack()
        print("CLOSE", number, flush=True)
        call.return_value(None)
        bus.emit_signal(None, PATH, NAME, "NotificationClosed", GLib.Variant("(uu)", (number, 3)))
    elif method == "GetCapabilities":
        call.return_value(GLib.Variant("(as)", (["actions", "body", "body-markup", "persistence", "inline-reply"],)))
    else:
        call.return_value(GLib.Variant("(ssss)", ("Test", "WhatsLight", "1", "1.2")))


bus = Gio.bus_get_sync(Gio.BusType.SESSION)
bus.register_object(PATH, NODE.interfaces[0], called, lambda *_: GLib.Variant("b", False), None)
Gio.bus_own_name_on_connection(bus, NAME, Gio.BusNameOwnerFlags.NONE, None, None)
GLib.MainLoop().run()
