#!/usr/bin/env python3
"""Presses keys on the invisible screen of tools/headless.sh, the way a keyboard does: KWin gets them first, so also its
shortcuts for the whole desktop. Usage: tools/press-key.py Meta+W"""
import ctypes
import os
import sys
import time

from gi.repository import Gio, GLib

# As in linux/input-event-codes.h
CODES = {"Meta": 125, "Ctrl": 29, "Shift": 42, "Alt": 56, "W": 17, "M": 50, "Escape": 1}
KEYBOARD = 1 << 2
CONNECT, SEAT_ADDED, DEVICE_RESUMED = 1, 3, 8

if "whatslight" not in os.environ.get("WAYLAND_DISPLAY", ""):
    sys.exit("Only for the invisible screen of tools/headless.sh")

ei = ctypes.CDLL("libei.so.1")
for name in ("ei_new_sender", "ei_get_event", "ei_event_get_seat", "ei_event_get_device", "ei_device_ref"):
    getattr(ei, name).restype = ctypes.c_void_p
ei.ei_now.restype = ctypes.c_uint64


def pointer(value):
    return ctypes.c_void_p(value)


bus = Gio.bus_get_sync(Gio.BusType.SESSION)
answer, files = bus.call_with_unix_fd_list_sync(
    "org.kde.KWin", "/org/kde/KWin/EIS/RemoteDesktop", "org.kde.KWin.EIS.RemoteDesktop", "connectToEIS",
    GLib.Variant("(i)", (1,)), None, Gio.DBusCallFlags.NONE, 5000, None, None)
context = pointer(ei.ei_new_sender(None))
ei.ei_configure_name(context, b"whatslight-test")
if ei.ei_setup_backend_fd(context, files.get(answer.unpack()[0])) != 0:
    sys.exit("KWin takes no keys")

device = None
until = time.monotonic() + 5
while not device and time.monotonic() < until:
    ei.ei_dispatch(context)
    while event := ei.ei_get_event(context):
        kind = ei.ei_event_get_type(pointer(event))
        if kind == SEAT_ADDED:
            seat = pointer(ei.ei_event_get_seat(pointer(event)))
            ei.ei_seat_bind_capabilities(seat, ctypes.c_int(KEYBOARD), None)
        elif kind == DEVICE_RESUMED:
            device = pointer(ei.ei_device_ref(pointer(ei.ei_event_get_device(pointer(event)))))
        ei.ei_event_unref(pointer(event))
    time.sleep(0.02)
if not device:
    sys.exit("KWin offers no keyboard")


def key(code, down):
    ei.ei_device_keyboard_key(device, ctypes.c_uint32(code), ctypes.c_bool(down))
    ei.ei_device_frame(device, ctypes.c_uint64(ei.ei_now(context)))
    ei.ei_dispatch(context)
    time.sleep(0.03)


ei.ei_device_start_emulating(device, ctypes.c_uint32(1))
codes = [CODES[name] for name in sys.argv[1].split("+")]
for code in codes:
    key(code, True)
for code in reversed(codes):
    key(code, False)
ei.ei_device_stop_emulating(device)
ei.ei_dispatch(context)
time.sleep(0.1)
