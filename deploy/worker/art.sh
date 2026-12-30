#!/usr/bin/env bash
# Puts the page's big files (web/assets: pictures, music, font) on Cloudflare Pages, each
# under the hash of what is in it, with a list of them for the Worker (index.js). Run it
# before a release that changes them: until then the new ones come from KV, only slower.
#
#   art.sh PROJECT      packs and uploads (wrangler sends only what is new)
#   art.sh --pack DIR   only packs, into an empty DIR
set -euo pipefail
[ $# -ge 1 ] || { sed -n '2,7p' "$0"; exit 2; }
if [ "$1" = --pack ]; then
  out=$(cd "$2" && pwd)
else
  tmp=$(mktemp -d)
  trap 'rm -rf "${tmp:?}"' EXIT
  mkdir "$tmp/files"
  out=$tmp/files
fi
cd "$(dirname "$0")/../../web"

hash() { if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -c1-64; }
names=()
while IFS= read -r -d '' f; do
  name=$(hash "$f").${f##*.}
  cp "$f" "$out/$name"
  names+=("$name")
done < <(find assets -type f \( -name '*.webp' -o -name '*.mp3' -o -name '*.ttf' \) -print0)
printf '%s\n' "${names[@]}" | sort -u | jq -Rn '[inputs]' > "$out/list.json"

# A name never means other bytes, so browsers need not ask again. Font and music are read
# across addresses, which has to be allowed.
cat > "$out/_headers" <<'END'
/*
  Access-Control-Allow-Origin: *
  X-Robots-Tag: noindex
/*.webp
  Cache-Control: public, max-age=31536000, immutable
/*.mp3
  Cache-Control: public, max-age=31536000, immutable
/*.ttf
  Cache-Control: public, max-age=31536000, immutable
END
echo "${#names[@]} files, $(du -sh "$out" | cut -f1)"
[ "$1" != --pack ] || exit 0
# from a folder of its own, where wrangler finds no other project's settings
cd "$tmp"
npx --yes wrangler@4 pages deploy files --project-name "$1" --branch main --commit-dirty=true
