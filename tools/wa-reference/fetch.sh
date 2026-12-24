#!/usr/bin/env bash
# Downloads the public files of WhatsApp Web's start page (no login) to reference/wa-web.
# They are only read to measure colours, sizes, labels and shortcuts. Never commit or ship them.
#
# Usage: tools/wa-reference/fetch.sh [folder]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="${1:-$root/reference/wa-web}"
agent="Mozilla/5.0 (X11; Linux x86_64; rv:146.0) Gecko/20100101 Firefox/146.0"
mkdir -p "$out/js" "$out/css"

curl -fsS -m 30 -A "$agent" -H 'Accept-Language: en-US,en' \
  -H 'Sec-Fetch-Mode: navigate' -H 'Sec-Fetch-Dest: document' -H 'Sec-Fetch-Site: none' \
  https://web.whatsapp.com/ -o "$out/index.html"

list() { sed 's#\\/#/#g' "$out/index.html" | grep -oE "https://static\.whatsapp\.net/rsrc\.php/[^\"\\\\ <>]+\.$1" | sort -u; }

for kind in css js; do
  list "$kind" > "$out/$kind.txt"
  awk -v d="$out/$kind" -v k="$kind" '{print $0, d "/" NR "." k}' "$out/$kind.txt" |
    xargs -P 12 -L 1 sh -c 'curl -fsS --compressed -m 40 -A "'"$agent"'" "$0" -o "$1"'
  echo "$kind: $(wc -l < "$out/$kind.txt") files"
done

find "$out/css" -name '*.css' -print0 | sort -z | xargs -0 cat > "$out/all.css"

python3 -I "$root/tools/wa-reference/extract.py" "$out"
