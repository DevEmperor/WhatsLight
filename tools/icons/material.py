#!/usr/bin/env python3
"""Writes the icons that come from Google's Material Icons (Apache License 2.0) to icons/.

Reads the outlines from the compiled Compose library, which every Android build machine has in its Gradle cache:

    python3 -I tools/icons/material.py path/to/material-icons-extended-release-runtime.jar \
                                       path/to/material-icons-core-release-runtime.jar

All other files in icons/ were drawn for WhatsLight.
"""

import re
import subprocess
import sys
from pathlib import Path

# Our name: variant and name of the original
ICONS = {
    "add": "rounded.Add",
    "archive": "outlined.Archive",
    "unarchive": "outlined.Unarchive",
    "arrow-back": "rounded.ArrowBack",
    "arrow-forward": "rounded.ArrowForward",
    "block": "outlined.Block",
    "bold": "rounded.FormatBold",
    "brush": "outlined.Palette",
    "calendar": "outlined.CalendarToday",
    "call": "outlined.Call",
    "call-filled": "filled.Call",
    "call-add": "outlined.AddIcCall",
    "call-end": "filled.CallEnd",
    "call-link": "rounded.Link",
    "call-made": "rounded.CallMade",
    "call-missed": "rounded.CallMissed",
    "call-received": "rounded.CallReceived",
    "camera": "outlined.PhotoCamera",
    "camera-filled": "filled.PhotoCamera",
    "check": "rounded.Check",
    "check-circle": "filled.CheckCircle",
    "chevron-left": "rounded.ChevronLeft",
    "chevron-right": "rounded.ChevronRight",
    "clear-chat": "outlined.RemoveCircleOutline",
    "close": "rounded.Close",
    "cloud-off": "outlined.CloudOff",
    "code": "rounded.Code",
    "communities": "outlined.Groups",
    "communities-filled": "filled.Groups",
    "copy": "outlined.ContentCopy",
    "delete": "outlined.Delete",
    "deleted": "rounded.Block",
    "document": "outlined.InsertDriveFile",
    "document-filled": "filled.InsertDriveFile",
    "download": "rounded.Download",
    "edit": "outlined.Edit",
    "emoji": "outlined.Mood",
    "emoji-activity": "outlined.SportsSoccer",
    "emoji-flags": "outlined.Flag",
    "emoji-food": "outlined.LocalCafe",
    "emoji-nature": "outlined.Pets",
    "emoji-objects": "outlined.Lightbulb",
    "emoji-symbols": "outlined.EmojiSymbols",
    "emoji-travel": "outlined.DirectionsCar",
    "error": "rounded.ErrorOutline",
    "eye": "outlined.Visibility",
    "eye-off": "outlined.VisibilityOff",
    "folder": "outlined.FolderOpen",
    "fullscreen": "rounded.Fullscreen",
    "gif": "outlined.GifBox",
    "group": "outlined.Group",
    "group-filled": "filled.Group",
    "group-add": "outlined.GroupAdd",
    "headphones": "filled.Headphones",
    "heart": "outlined.FavoriteBorder",
    "heart-filled": "filled.Favorite",
    "help": "outlined.HelpOutline",
    "image": "outlined.Image",
    "images-filled": "filled.PhotoLibrary",
    "info": "outlined.Info",
    "italic": "rounded.FormatItalic",
    "keyboard": "outlined.Keyboard",
    "laptop": "outlined.Laptop",
    "link": "rounded.Link",
    "list": "rounded.FormatListBulleted",
    "location": "outlined.LocationOn",
    "location-filled": "filled.LocationOn",
    "lock": "outlined.Lock",
    "lock-filled": "filled.Lock",
    "logout": "rounded.Logout",
    "mail-unread": "outlined.MarkChatUnread",
    "mail-read": "outlined.MarkChatRead",
    "mic": "outlined.Mic",
    "mic-filled": "filled.Mic",
    "mic-off": "outlined.MicOff",
    "more": "rounded.MoreVert",
    "mute": "outlined.NotificationsOff",
    "notifications": "outlined.Notifications",
    "open-in-new": "rounded.OpenInNew",
    "pause": "rounded.Pause",
    "person": "outlined.Person",
    "person-filled": "filled.Person",
    "person-add": "outlined.PersonAdd",
    "person-remove": "outlined.PersonRemove",
    "phone": "outlined.Smartphone",
    "pin": "outlined.PushPin",
    "pin-filled": "filled.PushPin",
    "poll-filled": "filled.Poll",
    "refresh": "rounded.Refresh",
    "report": "outlined.ThumbDown",
    "save": "rounded.SaveAlt",
    "schedule": "outlined.Schedule",
    "search": "rounded.Search",
    "select": "outlined.CheckBox",
    "send": "filled.Send",
    "settings": "outlined.Settings",
    "settings-filled": "filled.Settings",
    "share": "outlined.Share",
    "shield": "outlined.Shield",
    "speaker": "outlined.VolumeUp",
    "speaker-off": "outlined.VolumeOff",
    "spellcheck": "outlined.Spellcheck",
    "star": "rounded.StarBorder",
    "star-off": "outlined.StarHalf",
    "storage": "outlined.DataUsage",
    "strike": "rounded.StrikethroughS",
    "text": "rounded.TextFields",
    "timer": "outlined.Timer",
    "translate": "outlined.Translate",
    "undo": "rounded.Undo",
    "video": "outlined.Videocam",
    "video-filled": "filled.Videocam",
    "video-off": "outlined.VideocamOff",
    "wallpaper": "outlined.Wallpaper",
    "zoom-in": "rounded.ZoomIn",
    "zoom-out": "rounded.ZoomOut",
    "announcement": "filled.Campaign",
    "badge": "outlined.Badge",
    "verified": "filled.Verified",
    "link-off": "rounded.LinkOff",
    "mail": "outlined.MailOutline",
    "calendar-filled": "filled.Event",
    "crop": "rounded.Crop",
    "cut": "rounded.ContentCut",
    "draw": "outlined.Draw",
    "drag": "rounded.DragIndicator",
    "filter": "rounded.Tune",
    "hand": "outlined.BackHand",
    "hand-filled": "filled.BackHand",
    "keep": "outlined.BookmarkBorder",
    "keep-filled": "filled.Bookmark",
    "key": "outlined.VpnKey",
    "list-numbered": "rounded.FormatListNumbered",
    "picture-in-picture": "outlined.PictureInPictureAlt",
    "qr": "outlined.QrCode2",
    "quiz": "filled.Quiz",
    "quote": "rounded.FormatQuote",
    "redo": "rounded.Redo",
    "restore": "outlined.SettingsBackupRestore",
    "rotate": "rounded.RotateRight",
    "screen": "outlined.ScreenShare",
    "screen-off": "outlined.StopScreenShare",
    "storefront": "outlined.Storefront",
    "tune": "outlined.Tune",
    "arrow-line": "rounded.NorthEast",
    "backup": "outlined.Backup",
    "blur": "rounded.BlurOn",
    "box": "outlined.CropSquare",
    "checklist": "rounded.Checklist",
    "circle": "outlined.Circle",
    "command": "rounded.KeyboardCommandKey",
    "do-not-disturb": "outlined.DoNotDisturbOn",
    "at": "rounded.AlternateEmail",
    "door": "outlined.MeetingRoom",
    "fingerprint": "outlined.Fingerprint",
    "flip": "outlined.Flip",
    "globe": "outlined.Language",
    "hd": "outlined.Hd",
    "history": "rounded.History",
    "line": "rounded.HorizontalRule",
    "marker": "outlined.BorderColor",
    "music": "rounded.MusicNote",
    "noise": "rounded.GraphicEq",
    "palette": "outlined.Palette",
    "paste": "outlined.ContentPaste",
    "switch-account": "outlined.SwitchAccount",
    "tag": "outlined.LocalOffer",
}

COMMANDS = {
    "moveTo": "M", "moveToRelative": "m", "lineTo": "L", "lineToRelative": "l",
    "horizontalLineTo": "H", "horizontalLineToRelative": "h", "verticalLineTo": "V", "verticalLineToRelative": "v",
    "curveTo": "C", "curveToRelative": "c", "reflectiveCurveTo": "S", "reflectiveCurveToRelative": "s",
    "quadTo": "Q", "quadToRelative": "q", "reflectiveQuadTo": "T", "reflectiveQuadToRelative": "t",
    "arcTo": "A", "arcToRelative": "a", "close": "Z",
}


def number(value):
    return f"{value:.3f}".rstrip("0").rstrip(".") or "0"


def outline(code):
    """Collects the numbers pushed before every call of the path builder."""
    path, numbers = [], []
    for line in code.splitlines():
        if match := re.search(r"// float (-?[\d.E-]+)f", line):
            numbers.append(float(match[1]))
        elif match := re.search(r"\bfconst_(\d)", line):
            numbers.append(float(match[1]))
        elif match := re.search(r"\biconst_([01])\s*$", line):
            numbers.append(int(match[1]))
        elif "PathBuilder.\"<init>\"" in line:
            numbers = []
        elif (match := re.search(r"PathBuilder\.(\w+):\((\w*)\)", line)) and match[1] in COMMANDS:
            count = len(match[2])
            values = numbers[len(numbers) - count:] if count else []
            path.append(COMMANDS[match[1]] + " ".join(number(value) for value in values))
            numbers = []
    return "".join(path)


def main():
    jars = ":".join(sys.argv[1:])
    target = Path(__file__).resolve().parents[2] / "icons"
    classes = [f"androidx.compose.material.icons.{icon.replace('.', '.', 1)}Kt" for icon in ICONS.values()]
    text = subprocess.run(["javap", "-c", "-cp", jars, *classes], capture_output=True, text=True)
    code = {}
    for part in text.stdout.split("Compiled from ")[1:]:
        name = re.search(r"class androidx\.compose\.material\.icons\.(\w+\.\w+)Kt", part)
        code[name[1]] = part
    for name, original in ICONS.items():
        path = outline(code[original]) if original in code else ""
        if not path:
            print("missing:", name, original)
            continue
        svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{path}"/></svg>\n'
        (target / f"{name}.svg").write_text(svg)


main()
