# Now Playing

Each script sends the track, its cover, and three keys to the reader. The keys run the same script again.

| Script | Player | Needs |
| --- | --- | --- |
| [`apple-music.sh`](apple-music.sh) | Music on macOS | `jq` |
| [`playerctl.sh`](playerctl.sh) | Any player on Linux that [`playerctl`](https://github.com/altdesktop/playerctl) controls | `playerctl`, `jq`, `curl` |

Both have run against stand-ins for the players, and not yet against a real one.

Add the three actions once, with the full path of the script. The reader's actions have to be on.

```bash
inkslate device actions enable desk
inkslate action add prev --label Prev --one-tap -- /path/to/apple-music.sh prev
inkslate action add toggle --label "Play / Pause" --one-tap -- /path/to/apple-music.sh toggle
inkslate action add next --label Next --one-tap -- /path/to/apple-music.sh next
/path/to/apple-music.sh
```

- The spaces in `Play / Pause` let the label break between its words. A key is too narrow for it on one line.
- The page changes when a key is pressed. For a track that changes by itself, run the script without an argument when your player says so, or on a timer. For `playerctl`, that is `playerctl --follow metadata title | while read -r _; do ./playerctl.sh; done`.
- The commands run as the user of `inkslate serve`. macOS asks once whether that program may control Music.
- With more than one reader, add `--device ID` to the last line of the script.
- Set `INKSLATE` to the program's path when it is not on the `PATH` of `inkslate serve`.
