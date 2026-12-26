#!/usr/bin/env python3
"""A password store for tests: the parts of org.freedesktop.secrets the keyring library uses, on the session bus of the
test. The entries are kept in the clear in the file given as argument, so a second start finds the key again.
"""
import hashlib, hmac, itertools, json, os, sys
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from gi.repository import Gio, GLib
STORE = sys.argv[1]
P = int("FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7EDEE386BFB5A899FA5AE9F24117C4B1FE649286651ECE65381FFFFFFFFFFFFFFFF", 16)
XML = """<node><interface name="org.freedesktop.Secret.Service">
<method name="OpenSession"><arg type="s" direction="in"/><arg type="v" direction="in"/><arg type="v" direction="out"/><arg type="o" direction="out"/></method>
<method name="SearchItems"><arg type="a{ss}" direction="in"/><arg type="ao" direction="out"/><arg type="ao" direction="out"/></method>
<method name="Unlock"><arg type="ao" direction="in"/><arg type="ao" direction="out"/><arg type="o" direction="out"/></method>
<method name="ReadAlias"><arg type="s" direction="in"/><arg type="o" direction="out"/></method>
<property name="Collections" type="ao" access="read"/></interface>
<interface name="org.freedesktop.Secret.Collection">
<method name="SearchItems"><arg type="a{ss}" direction="in"/><arg type="ao" direction="out"/></method>
<method name="CreateItem"><arg type="a{sv}" direction="in"/><arg type="(oayays)" direction="in"/><arg type="b" direction="in"/><arg type="o" direction="out"/><arg type="o" direction="out"/></method>
<property name="Items" type="ao" access="read"/><property name="Label" type="s" access="readwrite"/><property name="Locked" type="b" access="read"/><property name="Created" type="t" access="read"/><property name="Modified" type="t" access="read"/></interface>
<interface name="org.freedesktop.Secret.Item">
<method name="GetSecret"><arg type="o" direction="in"/><arg type="(oayays)" direction="out"/></method>
<method name="SetSecret"><arg type="(oayays)" direction="in"/></method><method name="Delete"><arg type="o" direction="out"/></method>
<property name="Attributes" type="a{ss}" access="readwrite"/><property name="Label" type="s" access="readwrite"/><property name="Locked" type="b" access="read"/><property name="Created" type="t" access="read"/><property name="Modified" type="t" access="read"/></interface></node>"""
node = Gio.DBusNodeInfo.new_for_xml(XML)
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
ROOT, COLL = "/org/freedesktop/secrets", "/org/freedesktop/secrets/collection/login"
sessions, items, numbers = {}, {}, itertools.count(1)
def say(*w): print("KEYS", *w, flush=True)
def save():
    json.dump([[i["attributes"], i["label"], i["type"], i["secret"].hex()] for i in items.values()], open(STORE, "w"))
def add(attributes, label, kind, secret):
    path = f"{COLL}/{next(numbers)}"
    items[path] = dict(attributes=attributes, label=label, type=kind, secret=secret)
    bus.register_object(path, node.interfaces[2], called, asked, None)
    return path
def pack(session, i):
    iv = os.urandom(16); n = 16 - len(i["secret"]) % 16
    e = Cipher(algorithms.AES(sessions[session]), modes.CBC(iv)).encryptor()
    return (session, iv, e.update(i["secret"] + bytes([n]) * n) + e.finalize(), i["type"])
def unpack(secret):
    session, iv, value, kind = secret
    d = Cipher(algorithms.AES(sessions[session]), modes.CBC(bytes(iv))).decryptor()
    text = d.update(bytes(value)) + d.finalize()
    return text[:-text[-1]], kind
def matching(wanted): return [p for p, i in items.items() if all(i["attributes"].get(k) == v for k, v in wanted.items())]
def called(connection, sender, path, interface, method, given, invocation):
    given = given.unpack(); back = lambda kind, *v: invocation.return_value(GLib.Variant(kind, v))
    if method == "OpenSession":
        x = int.from_bytes(os.urandom(64)); shared = pow(int.from_bytes(bytes(given[1])), x, P).to_bytes(128)
        prk = hmac.new(bytes(32), shared, hashlib.sha256).digest()
        s = f"{ROOT}/session/{len(sessions) + 1}"; sessions[s] = hmac.new(prk, b"\x01", hashlib.sha256).digest()[:16]
        back("(vo)", GLib.Variant("ay", pow(2, x, P).to_bytes(128)), s)
    elif method == "ReadAlias": back("(o)", COLL)
    elif method == "Unlock": back("(aoo)", given[0], "/")
    elif method == "SearchItems": back("(aoao)", matching(given[0]), []) if path == ROOT else back("(ao)", matching(given[0]))
    elif method == "CreateItem":
        properties, secret, replace = given; value, kind = unpack(secret)
        attributes = properties.get("org.freedesktop.Secret.Item.Attributes", {}); old = matching(attributes) if replace else []
        if old: items[old[0]]["secret"] = value; path = old[0]
        else: path = add(attributes, properties.get("org.freedesktop.Secret.Item.Label", ""), kind, value)
        say("created", attributes, len(value), "bytes"); save(); back("(oo)", path, "/")
    elif method == "GetSecret": back("((oayays))", pack(given[0], items[path]))
    elif method == "SetSecret": items[path]["secret"], items[path]["type"] = unpack(given[0]); say("changed", items[path]["attributes"]); save(); invocation.return_value(None)
    elif method == "Delete": say("deleted", items.pop(path)["attributes"]); save(); back("(o)", "/")
def asked(connection, sender, path, interface, name):
    if name == "Collections": return GLib.Variant("ao", [COLL])
    if name == "Items": return GLib.Variant("ao", list(items))
    if name == "Attributes": return GLib.Variant("a{ss}", items[path]["attributes"])
    if name == "Label": return GLib.Variant("s", items[path]["label"] if path in items else "Login")
    if name == "Locked": return GLib.Variant("b", False)
    return GLib.Variant("t", 0)
bus.register_object(ROOT, node.interfaces[0], called, asked, None)
for place in (COLL, "/org/freedesktop/secrets/aliases/default"): bus.register_object(place, node.interfaces[1], called, asked, None)
if os.path.exists(STORE):
    for a, l, t, s in json.load(open(STORE)): add(a, l, t, bytes.fromhex(s))
Gio.bus_own_name_on_connection(bus, "org.freedesktop.secrets", 0, None, None)
GLib.MainLoop().run()
