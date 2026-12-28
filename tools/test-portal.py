#!/usr/bin/env python3
"""The part of the desktop that lets somebody choose a screen to share, for tests on a session bus of their own. Says yes
to everything, gives the picture with the number in WHATSLIGHT_TEST_NODE, and prints what it is asked."""
import os
import socket

from gi.repository import Gio, GLib

NODE = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.portal.ScreenCast">
<method name="CreateSession"><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
<method name="SelectSources"><arg type="o" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
<method name="Start"><arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method>
<method name="OpenPipeWireRemote"><arg type="o" direction="in"/><arg type="a{sv}" direction="in"/><arg type="h" direction="out"/></method>
</interface></node>""")
SESSION = Gio.DBusNodeInfo.new_for_xml("""<node><interface name="org.freedesktop.portal.Session">
<method name="Close"/><signal name="Closed"/></interface></node>""")
PATH = "/org/freedesktop/portal/desktop"
NUMBER = int(os.environ["WHATSLIGHT_TEST_NODE"])
session = None


def called(bus, sender, path, interface, method, given, call):
    global session
    values = given.unpack()
    print("ASKED", method, values, flush=True)
    if method == "Close":
        call.return_value(None)
        return
    options = values[-1]
    if method == "OpenPipeWireRemote":
        pipe = socket.socket(socket.AF_UNIX)
        pipe.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], "pipewire-0"))
        files = Gio.UnixFDList.new()
        call.return_value_with_unix_fd_list(GLib.Variant("(h)", (files.append(pipe.fileno()),)), files)
        return
    name = sender[1:].replace(".", "_")
    request = f"{PATH}/request/{name}/{options['handle_token']}"
    answer = {}
    if method == "CreateSession":
        session = f"{PATH}/session/{name}/{options['session_handle_token']}"
        bus.register_object(session, SESSION.interfaces[0], called, None, None)
        answer = {"session_handle": GLib.Variant("s", session)}
    elif method == "Start":
        about = {"size": GLib.Variant("(ii)", (1600, 900)), "source_type": GLib.Variant("u", 1)}
        answer = {"streams": GLib.Variant("a(ua{sv})", [(NUMBER, about)])}
    call.return_value(GLib.Variant("(o)", (request,)))
    bus.emit_signal(sender, request, "org.freedesktop.portal.Request", "Response", GLib.Variant("(ua{sv})", (0, answer)))


bus = Gio.bus_get_sync(Gio.BusType.SESSION)
bus.register_object(PATH, NODE.interfaces[0], called, None, None)
Gio.bus_own_name_on_connection(bus, "org.freedesktop.portal.Desktop", Gio.BusNameOwnerFlags.NONE, None, None)
GLib.MainLoop().run()
