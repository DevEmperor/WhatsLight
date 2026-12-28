#!/usr/bin/env python3
"""Puts everything into the folder of the AppImage that WhatsLight needs and that not every system has.

    collect.py TOOLCHAIN BUILD APPDIR

TOOLCHAIN is the environment with Qt and the compiler, BUILD the folder that build.sh has filled.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tarfile

toolchain, build, appdir = (os.path.realpath(path) for path in sys.argv[1:4])
ROOT = os.path.realpath(os.path.join(os.path.dirname(__file__), "../.."))
OWN = os.path.join(build, "own")
INSTALLED = os.path.join(build, "installed/usr")
LIB = os.path.join(appdir, "usr/lib")

# Comes from the system: the C library, the graphics driver and what it shares with us, and what every desktop has.
# Another one than that of the system would not fit to its drivers or services.
OF_SYSTEM = re.compile(r"^(ld-linux.*|lib(c|m|dl|rt|pthread|resolv|util|anl)|lib(GL|EGL|GLX|GLdispatch|OpenGL|gbm|drm|vulkan)"
                       r"|lib(X11|X11-xcb|xcb|xcb-dri2|xcb-dri3|xcb-present|z|expat|dbus-1))\.so")

# Lie in folders of their own, launcher.c decides which of them are used
SPARE = {
    "stdc++": ["libstdc++.so.6", "libgcc_s.so.1"],
    "wayland": ["libwayland-client.so.0", "libwayland-cursor.so.0", "libwayland-egl.so.1"],
    "va": ["libva.so.2", "libva-drm.so.2"],
    "alsa": ["libasound.so.2"],
    "pulse": ["libpulse.so.0", "libpulse-simple.so.0"],
    "pipewire": ["libpipewire-0.3.so.0"],
}

# Programs WhatsLight calls. "tools" has a link for each to the start of the AppImage, see launcher.c
TOOLS = [os.path.join(OWN, "bin", name) for name in ("ffmpeg", "ffprobe")] + [os.path.join(toolchain, "bin", name) for name in ("pdfinfo", "pdftoppm")]

PLUGINS = [
    "platforms/libqxcb.so", "platforms/libqwayland.so", "platforms/libqoffscreen.so", "platformthemes/libqxdgdesktopportal.so",
    "platforminputcontexts/libcomposeplatforminputcontextplugin.so", "platforminputcontexts/libibusplatforminputcontextplugin.so",
    "imageformats/libqjpeg.so", "imageformats/libqgif.so", "imageformats/libqwebp.so", "imageformats/libqsvg.so",
    "imageformats/libqico.so", "imageformats/libqtiff.so", "iconengines/libqsvgicon.so", "tls/libqopensslbackend.so",
    "multimedia/libffmpegmediaplugin.so", "wayland-shell-integration/libxdg-shell.so",
    # GNOME leaves the title bar to the program
    "wayland-decoration-client/libadwaita.so", "wayland-decoration-client/libbradient.so",
    "wayland-graphics-integration-client/libqt-plugin-wayland-egl.so",
    "xcbglintegrations/libqxcb-egl-integration.so", "xcbglintegrations/libqxcb-glx-integration.so",
]
KDE_PLUGINS = ["kf6/sonnet/sonnet_hunspell.so", "kf6/kwindowsystem/KF6WindowSystemX11Plugin.so"]

# Paths of the toolchain that are built into its libraries, and where the same thing lies on a real system
PLACES = {
    "/share/X11/xkb": "/usr/share/X11/xkb",
    "/share/xkeyboard-config-2": "/usr/share/X11/xkb",
    "/share/X11/locale": "/usr/share/X11/locale",
    "/etc/xkb": "/etc/xkb",
    "/etc/fonts": "/etc/fonts",
    "/share/fonts": "/usr/share/fonts",
    "/fonts": "/usr/share/fonts",
    "/share/xml/fontconfig": "/usr/share/xml/fontconfig",
    "/share/fontconfig": "/usr/share/fontconfig",
    "/share/locale": "/usr/share/locale",
    "/var/cache/fontconfig": "/var/cache/fontconfig",
    "/lib/dri": "/usr/lib64/dri:/usr/lib/dri:/usr/lib/x86_64-linux-gnu/dri",
    "/ssl": "/etc/ssl",
    "/etc/ssl": "/etc/ssl",
    "/share": "/usr/share",
    "/etc": "/etc",
    "/var": "/var",
}

OURS = [toolchain.encode(), OWN.encode(), build.encode()]


def needed(path):
    said = subprocess.run(["readelf", "-d", path], capture_output=True, text=True).stdout
    return re.findall(r"\(NEEDED\).*\[(.+)\]", said)


def find(name):
    for folder in (os.path.join(OWN, "lib"), os.path.join(toolchain, "lib"), os.path.join(toolchain, "lib/pulseaudio")):
        path = os.path.join(folder, name)
        if os.path.exists(path):
            return path
    sys.exit(f"{name} is missing")


def put(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(os.path.realpath(source), target)
    os.chmod(target, 0o755)


def adapt(path):
    """Takes the paths of the toolchain out of a file, without moving anything in it."""
    with open(path, "rb") as file:
        data = file.read()

    def real(found):
        text = found.group(2)
        for start in sorted(PLACES, key=len, reverse=True):
            if text.startswith(start.encode()):
                place = PLACES[start].encode() + text[len(start):]
                break
        else:
            place = b"/usr" + text
        for more in OURS:  # a list of options can have several
            place = place.replace(more, b"/usr")
        if len(place) > len(found.group(0)):
            sys.exit(f"{path}: no room for {place.decode()}")
        return place.ljust(len(found.group(0)), b"\0")

    changed = re.sub(b"(" + b"|".join(map(re.escape, OURS)) + rb")([^\0]*)", real, data)
    if changed != data:
        assert len(changed) == len(data)
        with open(path, "wb") as file:
            file.write(changed)


files = []  # in the AppImage
sources = set()  # where they come from
waiting = []


def add(source, target):
    put(source, target)
    files.append(target)
    sources.add(os.path.realpath(source))
    waiting.append(target)


def write_licences():
    """The licence texts of everything that is in the AppImage, and a list of it."""
    folder = os.path.join(appdir, "usr/share/licenses")
    packages = []
    meta = os.path.join(toolchain, "conda-meta")
    for name in sorted(os.listdir(meta)):
        if not name.endswith(".json"):
            continue
        with open(os.path.join(meta, name)) as file:
            package = json.load(file)
        if sources & {os.path.join(toolchain, path) for path in package["files"]}:
            # build.sh has kept them there
            kept = os.path.join(build, "licences", os.path.basename(package["extracted_package_dir"]))
            texts = {}
            for at, _, names in os.walk(kept):
                for text in names:
                    with open(os.path.join(at, text), "rb") as file:
                        texts[text] = file.read()
            packages.append((package["name"], package["version"], package["license"], texts))
    for name in sorted(os.listdir(os.path.join(build, "src"))):
        title, _, version = name.removesuffix(".tar.xz").rpartition("-")
        # The part with the files for CMake is not in the AppImage
        if not name.endswith(".tar.xz") or title == "extra-cmake-modules":
            continue
        ffmpeg = title == "ffmpeg"
        wanted = re.compile(r"[^/]+/(COPYING\.GPLv3|LICENSE\.md)" if ffmpeg else r"[^/]+/LICENSES/[^/]+")
        with tarfile.open(os.path.join(build, "src", name)) as archive:
            texts = {os.path.basename(entry.name): archive.extractfile(entry).read() for entry in archive if entry.isfile() and wanted.fullmatch(entry.name)}
        packages.append((title, version, "GPL-3.0-or-later, with x264" if ffmpeg else "LGPL-2.1-or-later, a few files under one of the others", texts))
    for name, _, _, texts in packages:
        # The libraries of the compiler come without the text, which is the one of FFmpeg with an exception
        if not texts and name not in ("libgcc", "libstdcxx", "libgomp"):
            sys.exit(f"{name} has no licence")
        for title, text in texts.items():
            os.makedirs(os.path.join(folder, name), exist_ok=True)
            with open(os.path.join(folder, name, title), "wb") as file:
                file.write(text)
    with open(os.path.join(folder, "COMPONENTS.txt"), "w") as file:
        file.write("What this AppImage contains besides WhatsLight. The folders next to this file have the licences, and\n"
                   "rust-libraries.txt those of the libraries in WhatsLight itself.\n\n")
        file.writelines(f"{name} {version.removeprefix('1!')}: {licence}\n" for name, version, licence, _ in packages)
    print(f"{len(packages)} components")


shutil.rmtree(appdir, ignore_errors=True)
add(os.path.join(INSTALLED, "bin/whatslight"), os.path.join(appdir, "usr/bin/whatslight"))
for source in TOOLS:
    add(source, os.path.join(appdir, "usr/bin", os.path.basename(source)))
helper = os.path.join(INSTALLED, "lib/whatslight")
helpers = set(os.listdir(helper))
for name in sorted(helpers):
    add(os.path.join(helper, name), os.path.join(LIB, "whatslight", name))
os.makedirs(os.path.join(appdir, "usr/tools"))
for name in [os.path.basename(source) for source in TOOLS] + ["whatslight-ai"]:
    os.symlink("../../AppRun", os.path.join(appdir, "usr/tools", name))

for name in PLUGINS:
    add(os.path.join(toolchain, "lib/qt6/plugins", name), os.path.join(appdir, "usr/plugins", name))
for name in KDE_PLUGINS:
    add(os.path.join(OWN, "lib/qt6/plugins", name), os.path.join(appdir, "usr/plugins", name))

# The parts of QML that the windows use, without the files that only editors need
scanned = json.loads(subprocess.run([os.path.join(toolchain, "lib/qt6/qmlimportscanner"), "-rootPath", os.path.join(ROOT, "qml"),
                                     "-importPath", os.path.join(toolchain, "lib/qt6/qml")], check=True, capture_output=True, text=True).stdout)
for part in scanned:
    folder = part.get("path")
    if part["type"] != "module" or not folder:
        continue
    relative = part["relativePath"]
    # No other style than Basic is used
    if relative.startswith("QtQuick/Controls/") and not relative.startswith(("QtQuick/Controls/Basic", "QtQuick/Controls/impl")):
        continue
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        target = os.path.join(appdir, "usr/qml", relative, name)
        if name.endswith(".so"):
            add(path, target)
        elif os.path.isfile(path) and not name.endswith((".qmltypes", ".metainfo", ".qmlc")):
            put(path, target)
            os.chmod(target, 0o644)

for folder, names in SPARE.items():
    for name in names:
        real = os.path.basename(os.path.realpath(find(name)))
        add(find(name), os.path.join(LIB, "spare", folder, real))
        if real != name:
            os.symlink(real, os.path.join(LIB, "spare", folder, name))

spare = {name for names in SPARE.values() for name in names}
done = set()
while waiting:
    path = waiting.pop()
    home = os.path.dirname(path) if "/spare/" in path else LIB
    for name in needed(path):
        if OF_SYSTEM.match(name) or name in spare or name in helpers or (home, name) in done:
            continue
        done.add((home, name))
        # What only a spare one needs stays with it
        if home != LIB and (LIB, name) in done:
            continue
        add(find(name), os.path.join(home, name))

strip = os.path.join(toolchain, "bin/x86_64-conda-linux-gnu-strip")
patchelf = os.path.join(toolchain, "bin/patchelf")
for path in files:
    adapt(path)
    subprocess.run([strip, "--strip-unneeded", path], check=True)
    # Some ask for the two halves of libGL, which Ubuntu and Fedora do not install, mostly without using anything of them.
    # Qt needs the whole one in any case.
    halves = {"libOpenGL.so.0", "libGLX.so.0"} & set(needed(path))
    if halves:
        wanted = subprocess.run(["nm", "-D", "--undefined-only", path], check=True, capture_output=True, text=True).stdout
        subprocess.run([patchelf, *(word for half in halves for word in ("--remove-needed", half)), path], check=True)
        if re.search(r" U gl(X)?[A-Z]", wanted) and "libGL.so.1" not in needed(path):
            subprocess.run([patchelf, "--add-needed", "libGL.so.1", path], check=True)
    here = os.path.dirname(path)
    way = "$ORIGIN" + ("" if here == LIB else "/" + os.path.relpath(LIB, here))
    # The helper and the spare ones look beside themselves first
    subprocess.run([patchelf, "--set-rpath", "$ORIGIN:" + way if "/spare/" in path or here == os.path.join(LIB, "whatslight") else way, path], check=True)

with open(os.path.join(appdir, "usr/bin/qt.conf"), "w") as file:
    file.write("[Paths]\nPrefix = ..\nPlugins = plugins\nQmlImports = qml\n")

left = [path for path in files if build.encode() in open(path, "rb").read()]
if left:
    sys.exit(f"paths of the toolchain are left in {left}")
write_licences()
print(f"{len(files)} files, {sum(os.path.getsize(path) for path in files) / 1e6:.0f} MB")
