# Contract: Now Playing with a cover and keys

The host in `crates/` and the app in `apps/dock/` both build this. It adds one component, one description version, and one answer of the frame route to [the macropad's contract](../../006-macropad/contracts/macropad.md). It adds no route.

## The payload

`media` takes an optional `keys`: one to three different names of actions. A name the operator has not added, a name given twice, a fourth name, or a reader whose actions are off refuses the whole payload, and what was set before stays. A page of a deck drops its keys as it drops its artwork.

## The page

| The payload has | First line | An app from before this contract |
|---|---|---|
| Neither artwork nor keys | `inkslate 3` | Shows it |
| Keys | `inkslate 4` | Shows and presses them |
| Artwork, with or without keys | `inkslate 5` | Shows its update screen |

Version 5 is version 4 with one more component, and it may have no key.

| Line | Meaning |
|---|---|
| `picture SIDE ID` | The page's cover, a square of `SIDE` pixels. `ID` is 4 characters of `A` to `Z`, `a` to `z`, digits, `-`, and `_`. At most one in a page |

```text
inkslate 5
band NOW PLAYING
page 9f2c41d07a3be518
count 41
h 0
 spacer
 picture 256 q3Zk
 spacer
v 6
 text small Apple Music
 text bold Night Ferry
 text body Harbor Line
 text small Low Tide
pill line PLAYING
spacer
h 12
 key line prev 1 - Prev
 key line toggle 1 - Play / Pause
 key line next 1 - Next
now 13:42
tag 5b0e...
```

On a landscape reader the cover is left of the text, in one `h`.

- The keys, their states, `page`, `count`, and presses follow the macropad's contract. `page` is derived from the page's content and keys, and the current 5 minutes, so the same track set twice is the same page.
- On a page with a cover or keys, the host cuts the title to 64 bytes and the other texts to 48. A longer one would push the keys off the panel.
- An action that was removed loses its key, here too.

## The cover

`GET /d/{device_id}/frame.bmp?cover`, with the pull token. The answer is a 1-bit BMP of `SIDE` by `SIDE` pixels, or `404` when the page has none. It is not recorded as a pull of the sleep frame.

**The file carries its own `ID`**, in the 4 reserved bytes at offset 6 of the BMP header. The host derives it from the pixels, so it changes when the picture does.

The app:

- draws the cover only when the file on its card carries the page's `ID`, and else leaves the square empty;
- asks for the cover after a page whose `ID` is not the one on the card, and not otherwise. A download that failed is thus tried again at the next ask;
- never asks for it for a page that failed its check.

So a reader never shows one track with the cover of another, whatever was lost on the way.
