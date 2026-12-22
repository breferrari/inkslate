#!/bin/sh
# Sends what Music plays on this Mac to the reader, and first does what its
# argument says: prev, toggle, or next. See README.md beside this file.
set -eu

music() { osascript -e "tell application \"Music\" to $1"; }

case "${1:-show}" in
    prev) music 'previous track' ;;
    toggle) music 'playpause' ;;
    next) music 'next track' ;;
    show) ;;
    *) echo "usage: $0 [prev|toggle|next]" >&2; exit 2 ;;
esac
# Music names the last track for a moment after it changes.
[ "${1:-show}" = show ] || sleep 1

art=$(mktemp)
trap 'rm -f "$art" "$art.b64"' EXIT
osascript - "$art" >/dev/null 2>&1 <<'SCRIPT' || : > "$art"
on run argv
    tell application "Music" to set cover to raw data of artwork 1 of current track
    set out to open for access POSIX file (item 1 of argv) with write permission
    set eof out to 0
    write cover to out
    close access out
end run
SCRIPT
base64 < "$art" | tr -d '\n' > "$art.b64"

jq -n --rawfile art "$art.b64" \
    --arg title "$(music 'get name of current track')" \
    --arg artist "$(music 'get artist of current track')" \
    --arg album "$(music 'get album of current track')" \
    --arg state "$(music 'get player state as text')" \
    '{title: $title, artist: $artist, album: $album, source: "Apple Music",
      is_playing: ($state == "playing"), keys: ["prev", "toggle", "next"]}
     + if $art == "" then {} else {artwork_base64: $art} end' |
    "${INKSLATE:-inkslate}" set-layout media --payload - >/dev/null
