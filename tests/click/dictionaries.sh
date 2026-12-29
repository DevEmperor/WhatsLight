#!/usr/bin/env bash
# Makes tiny dictionaries for spelling.js: some that the "system" has, and some to download with a list of
# them, one of which is not what the list says.
# Usage: tests/click/dictionaries.sh folder
set -euo pipefail
cd "$1"
mkdir -p system files

make() { # file, encoding, letters to try for suggestions, words …
    local file=$1 encoding=$2 letters=$3
    shift 3
    printf 'SET %s\nTRY %s\n' "$encoding" "$letters" | iconv -t "${encoding/microsoft-cp/CP}" >"$file.aff"
    { echo $#; printf '%s\n' "$@"; } | iconv -t "${encoding/microsoft-cp/CP}" >"$file.dic"
}
make system/en_US UTF-8 "esianrtolcdugmphbyfvkwz'" hello house green greetings "don't" we meet at the
make system/de_DE ISO8859-1 "esianrtolcdugmphbyfvkwzäöüß" Grüße Haus grün wir treffen uns hallo
# The same under another name, as on many systems, and a file without its rules
ln -s de_DE.aff system/de_BE.aff
ln -s de_DE.dic system/de_BE.dic
echo 0 >system/fr_FR.dic
make files/ru_RU KOI8-R "оеаинтсрвл" привет дом
make files/uk_UA microsoft-cp1251 "оеаинтсрвл" привіт їжак
make files/fr_FR UTF-8 "esianrtolcdugmphbyfvkwzé" bonjour maison
make files/es_ES UTF-8 "esianrtolcdugmphbyfvkwzñ" hola casa

entry() { # code
    local kind
    printf '%s\tfiles/%s' "$1" "$1"
    for kind in aff dic; do
        printf '\t%s\t%s' "$(stat -c %s "files/$1.$kind")" "$(git hash-object --no-filters "files/$1.$kind")"
    done
    echo
}
{ echo made-up; for code in de_AT es_ES fr_FR ru_RU uk_UA; do
    [[ -e files/$code.dic ]] || make "files/$code" UTF-8 e Haus
    entry "$code"
done; } >dictionaries.tsv
# As long as before, but something else
sed -i s/maison/raison/ files/fr_FR.dic
rm files/es_ES.dic
