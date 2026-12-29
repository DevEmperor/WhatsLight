#!/usr/bin/env python3
"""Collects every text of the app for translators, in i18n/whatslight.pot, and brings the languages beside it up to date.

tools/translations.py                    after texts were added or changed
tools/translations.py --check            whether that was done, and whether every language is complete and fits
tools/translations.py --new ja 日本語     another language, with what ZapFast's translators have done for it already
tools/translations.py --missing ja       numbered lines of what is not translated yet
tools/translations.py --fill ja FILE     takes them over: the number, a tab and the translation, forms for numbers
                                         with " | " between them, a new line as \\n
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDER = ROOT / "i18n"
TEMPLATE = FOLDER / "whatslight.pot"
TEXT = r'"((?:[^"\\]|\\.)*)"'
TEXTS = rf'((?:{TEXT}\s*)+)'
# The same as in core/src/language.rs
FORMS = {
    "nplurals=1; plural=0;": "id jv su zh-Hans zh-Hant ja ko vi th ms lo",
    "nplurals=2; plural=(n > 1);": "fr pt-BR hi fil fa bn gu am",
    "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<12 || n%100>14) ? 1 : 2);": "ru uk sr hr bs",
    "nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<12 || n%100>14) ? 1 : 2);": "pl",
    "nplurals=3; plural=(n==1 ? 0 : n>=2 && n<=4 ? 1 : 2);": "cs sk",
    "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && (n%100<10 || n%100>=20) ? 1 : 2);": "lt",
    "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n!=0 ? 1 : 2);": "lv",
    "nplurals=3; plural=(n==1 ? 0 : n==0 || (n%100>0 && n%100<20) ? 1 : 2);": "ro",
    "nplurals=4; plural=(n%100==1 ? 0 : n%100==2 ? 1 : n%100==3 || n%100==4 ? 2 : 3);": "sl",
    "nplurals=3; plural=(n==1 ? 0 : n==2 ? 1 : 2);": "he",
    "nplurals=6; plural=(n==0 ? 0 : n==1 ? 1 : n==2 ? 2 : n%100>=3 && n%100<=10 ? 3 : n%100>=11 ? 4 : 5);": "ar",
}
HEADER = """msgid ""
msgstr ""
"Project-Id-Version: WhatsLight\\n"
"Report-Msgid-Bugs-To: https://github.com/DevEmperor/WhatsLight/issues\\n"
"Language: {code}\\n"
"X-Language-Name: {name}\\n"
"MIME-Version: 1.0\\n"
"Content-Type: text/plain; charset=UTF-8\\n"
"Content-Transfer-Encoding: 8bit\\n"
"Plural-Forms: {forms}\\n"
"""


def forms_of(code):
    return next((rule for rule, codes in FORMS.items() if code in codes.split()), "nplurals=2; plural=(n != 1);")


def plain(literals):
    """What a literal in the code says, or several behind each other."""
    text = "".join(re.findall(TEXT, literals))
    text = re.sub(r"\\\n\s*", "", text)
    text = re.sub(r"\\u\{?([0-9a-fA-F]{4})\}?", lambda found: chr(int(found[1], 16)), text)
    return re.sub(r"\\(.)", lambda found: {"n": "\n", "t": "\t"}.get(found[1], found[1]), text)


def quoted(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t") + '"'


def without_tests(code):
    return re.split(r"#\[cfg\(test\)\]\s*(?:pub )?mod \w+ \{", code)[0]


def collect():
    """{(context, text, many): [files]}, in the order of the files."""
    found = {}

    def add(file, text, context="", many=""):
        if text:
            files = found.setdefault((context, text, many), [])
            if str(file) not in files:
                files.append(str(file))

    def each(pattern, *kinds):
        for path in sorted(ROOT.glob(pattern)):
            if path.name == "language.rs":
                continue
            code = path.read_text()
            if path.suffix == ".rs":
                code = without_tests(code)
            for kind, run in kinds:
                for match in re.finditer(kind, code):
                    run(path.relative_to(ROOT), *[plain(group) if group and group[0] == '"' else group for group in match.groups()[::1]])

    def window(file, text, _one, more=None, _two=None, counted=None):
        # With a number the second text is the one for exactly one
        add(file, more, "", text) if counted else add(file, text, more or "")

    call = rf'\(\s*{TEXTS}(?:,\s*{TEXTS}(,)?)?'
    each("qml/*.qml", (r"\bqsTr" + call, window))
    each("app/**/*.cpp", (r"\btr" + call, window))
    each("core/src/*.rs",
         (rf'\b(?:tr|say!)\(\s*{TEXTS}', lambda file, text, _: add(file, text)),
         (rf'\btr_in\(\s*{TEXTS},\s*{TEXTS}', lambda file, context, _, text, __: add(file, text, context)),
         (rf'\bcounted\([^"]*?,\s*{TEXTS},\s*{TEXTS}', lambda file, one, _, many, __: add(file, one, "", many)))
    each("engine/src/**/*.rs",
         (rf'(?<![pn])gettext\(\s*[^",]+,\s*{TEXTS}', lambda file, text, _: add(file, text)),
         (rf'\bpgettext\(\s*[^",]+,\s*{TEXTS},\s*{TEXTS}', lambda file, context, _, text, __: add(file, text, context)),
         (rf'\bngettext\(\s*[^",]+,\s*{TEXTS},\s*{TEXTS}', lambda file, one, _, many, __: add(file, one, "", many)))

    # Written without a language and translated on the way to the window, see `told` in engine/src/i18n.rs
    def told(file, text, *_):
        if re.match(r"[A-Z][a-z']+ [a-z]", text) and "{" not in text:
            add(file, text)

    each("engine/src/backend/worker/more*.rs", (r'(?<!gettext\()"((?:[^"\\\n]|\\.)*)"', told))
    each("engine/src/backend/worker/more/*.rs",
         (rf'\b(?:sorry|in_background|done|Err|Failed|told|ok_or)\(\s*(?:\w+(?:\.\w+)?,\s*)?{TEXTS}', told),
         (rf'\bsorry\(\s*{TEXTS},\s*{TEXTS}', lambda file, _, __, text, ___: told(file, text)),
         (rf'\bdone\(if \w+ \{{ {TEXTS}', told),
         (rf'\bdone\(if \w+ \{{ {TEXTS} \}} else \{{ {TEXTS}', lambda file, _, __, text, ___: told(file, text)),
         (rf'=> \({TEXTS}, "\w+"\)', told))
    each("engine/src/archive/backup.rs", (rf'\b(?:context|bail!)\({TEXTS}', told), (rf'\bensure!\([^;]*?,\s*{TEXTS}\);', told))
    each("engine/src/backend/worker.rs", (rf'{TEXTS}\s*\.to_owned\(\)', told))
    each("engine/src/backend/worker/reupload.rs", (rf'const \w+: &str = {TEXTS}', told))
    return found


def read(path):
    """The header and {(context, text, many): [forms]} of a file for translators, without the unsure ones."""
    header, said = {}, {}
    for block in path.read_text().split("\n\n"):
        fields, name = {}, ""
        for line in block.split("\n"):
            if line.startswith("#"):
                continue
            if not line.startswith('"'):
                name, _, line = line.partition(" ")
            fields[name] = fields.get(name, "") + line.strip()
        fields = {name: plain(value) for name, value in fields.items() if name}
        forms = [value for name, value in fields.items() if name.startswith("msgstr")]
        if fields.get("msgid") == "":
            header = dict(line.split(": ", 1) for line in forms[0].split("\n") if ": " in line)
        elif fields and "#~" not in block:
            unsure = re.search(r"^#,.*fuzzy", block, re.M)
            said[fields.get("msgctxt", ""), fields["msgid"], fields.get("msgid_plural", "")] = [] if unsure else forms
    return header, said


def write(path, texts, header, said):
    count = int(re.search(r"nplurals=(\d)", header["Plural-Forms"])[1])
    blocks = [HEADER.format(code=header["Language"], name=header["X-Language-Name"], forms=header["Plural-Forms"]).rstrip("\n")]
    for key, files in texts.items():
        context, text, many = key
        lines = ["#: " + file for file in files]
        if context:
            lines.append("msgctxt " + quoted(context))
        lines.append("msgid " + quoted(text))
        forms = said.get(key, [])
        if many:
            lines.append("msgid_plural " + quoted(many))
            forms = forms if len(forms) == count else [""] * count
            lines += [f"msgstr[{at}] {quoted(form)}" for at, form in enumerate(forms)]
        else:
            lines.append("msgstr " + quoted(forms[0] if forms else ""))
        blocks.append("\n".join(lines))
    path.write_text("\n\n".join(blocks) + "\n")


def places(text):
    return sorted(re.findall(r"%\d|%n|\{\w*\}", text))


def wrong(key, forms):
    """What does not fit between a text and its translation."""
    context, text, many = key
    if not forms or not all(forms):
        return "is missing"
    for at, form in enumerate(forms):
        there, wanted = places(form), places(many or text)
        # One and two may be a word
        if there != wanted and not (many and [place for place in wanted if place not in ("%n", "{n}")] == there):
            return f"has {there} instead of {wanted}"
        if (form != form.strip()) != ((many or text) != (many or text).strip()):
            return "has spaces at an end"
        # "12 Tsd." is an abbreviation
        if re.search(r"[A-Za-zÀ-ɏ]\.$", form) and not (many or text).endswith(".") and not context.startswith("a "):
            return "ends with a period"
    return ""


def languages():
    return sorted(path for path in FOLDER.glob("*.po"))


def main():
    task, rest = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    texts = collect()
    template = {"Language": "", "X-Language-Name": "", "Plural-Forms": "nplurals=2; plural=(n != 1);"}

    if task == "--check":
        problems = []
        if not TEMPLATE.exists() or list(read(TEMPLATE)[1]) != list(texts):
            problems.append("i18n/whatslight.pot is not up to date, run tools/translations.py")
        for path in languages():
            header, said = read(path)
            for key in texts:
                problem = wrong(key, said.get(key, []))
                if problem:
                    problems.append(f"{path.stem}: {key[2] or key[1]!r} {problem}")
        print("\n".join(problems) or f"{len(texts)} texts in {len(languages()) + 1} languages")
        sys.exit(bool(problems))

    if task == "--new":
        code, name = rest
        said = {}
        engine = ROOT / f"engine/assets/i18n/{code}.po"
        if engine.exists():
            known = read(engine)[1]
            said = {key: known[key] for key, files in texts.items() if known.get(key) and any("engine/" in file for file in files)}
            said = {key: forms for key, forms in said.items() if not wrong(key, forms)}
        write(FOLDER / f"{code}.po", texts, {"Language": code, "X-Language-Name": name, "Plural-Forms": forms_of(code)}, said)
        print(f"{len(said)} of {len(texts)} texts are there already")
        return

    if task in ("--missing", "--fill"):
        path = FOLDER / f"{rest[0]}.po"
        header, said = read(path)
        if task == "--missing":
            for number, (key, files) in enumerate(texts.items(), 1):
                if wrong(key, said.get(key, [])):
                    context, text, many = key
                    line = f"{text} | {many}" if many else text
                    place = Path(files[0]).stem + (f": {context}" if context else "")
                    print(f"{number}\t{line}\t[{place}]".replace("\n", "\\n"))
            return
        keys = list(texts)
        for line in Path(rest[1]).read_text().splitlines():
            if not line.strip():
                continue
            number, _, words = line.partition("\t")
            key = keys[int(number) - 1]
            forms = [form.replace("\\n", "\n") for form in (words.split(" | ") if key[2] else [words])]
            problem = wrong(key, forms)
            if problem:
                print(f"{number}: {key[2] or key[1]!r} {problem}")
            said[key] = forms
        write(path, texts, header, said)
        return

    FOLDER.mkdir(exist_ok=True)
    write(TEMPLATE, texts, template, {})
    for path in languages():
        header, said = read(path)
        write(path, texts, header, said)
        missing = [key for key in texts if wrong(key, said.get(key, []))]
        print(f"{path.stem}: {len(missing)} of {len(texts)} are missing")
    print(f"{len(texts)} texts")


main()
