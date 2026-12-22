#!/bin/sh
# Sends what a Linux player plays to the reader, and first does what its
# argument says: prev, toggle, or next. See README.md beside this file.
set -eu

case "${1:-show}" in
    prev) playerctl previous ;;
    toggle) playerctl play-pause ;;
    next) playerctl next ;;
    show) ;;
    *) echo "usage: $0 [prev|toggle|next]" >&2; exit 2 ;;
esac
# A player names the last track for a moment after it changes.
[ "${1:-show}" = show ] || sleep 1

field() { playerctl metadata "$1" 2>/dev/null || true; }

art=$(mktemp)
trap 'rm -f "$art" "$art.b64"' EXIT
url=$(field mpris:artUrl)
if [ -n "$url" ]; then
    curl -fsS --proto '=file,https' --max-time 2 --max-filesize 10000000 \
        -o "$art" -- "$url" || : > "$art"
fi
base64 < "$art" | tr -d '\n' > "$art.b64"

jq -n --rawfile art "$art.b64" \
    --arg title "$(field xesam:title)" \
    --arg artist "$(field xesam:artist)" \
    --arg album "$(field xesam:album)" \
    --arg source "$(playerctl metadata --format '{{playerName}}')" \
    --arg state "$(playerctl status)" \
    '{title: $title, artist: $artist, album: $album, source: $source,
      is_playing: ($state == "Playing"), keys: ["prev", "toggle", "next"]}
     + if $art == "" then {} else {artwork_base64: $art} end' |
    "${INKSLATE:-inkslate}" set-layout media --payload - >/dev/null
