"""Writes the reader app's Now Playing fixtures by the contract, with no host.

Usage: playing.py <fixtures directory>

The pages and covers are the ones in specs/007-now-playing/contracts/now-playing.md,
signed with the test secret and dated by hand, so a second run writes the same bytes.
"""
import hashlib, hmac, os, struct, sys

out = sys.argv[1]
SECRET = "0123456789abcdef" * 4
KEYS = [("prev", "Prev"), ("toggle", "Play / Pause"), ("next", "Next")]
NONE = ""

def write(path, content):
    path = os.path.join(out, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as file:
        file.write(content if isinstance(content, bytes) else content.encode())

def signed(text):
    page = text + f"tag {hmac.new(SECRET.encode(), text.encode(), hashlib.sha256).hexdigest()}\n"
    assert len(page) <= 1024, len(page)
    return page

def cover(side, identity, inverted=False):
    """A 1-bit BMP of a dithered ring, with its identity in the header."""
    matrix = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
    stride = (side + 31) // 32 * 4
    rows = bytearray()
    for y in reversed(range(side)):
        row = bytearray(stride)
        for x in range(side):
            far = ((x - side / 2) ** 2 + (y - side / 2) ** 2) ** 0.5 / side
            gray = abs(far - 0.3) * 40
            paper = gray > matrix[y % 4][x % 4]
            if paper != inverted:
                row[x // 8] |= 0x80 >> x % 8
        rows += row
    head = b"BM" + struct.pack("<I", 62 + len(rows)) + identity.encode() + struct.pack("<I", 62)
    info = struct.pack("<IiiHHIIiiII", 40, side, side, 1, 1, 0, len(rows), 2835, 2835, 2, 2)
    return head + info + b"\0\0\0\0\xff\xff\xff\0" + bytes(rows)

def page(title="Night Ferry", side=256, identity="q3Zk", keys=KEYS, count=41, wide=False,
         state="PLAYING", words=("Apple Music", "Harbor Line", "Low Tide"), band="NOW PLAYING",
         now="13:42", key="line {} 1 - {}"):
    source, artist, album = words
    texts = ["v 6", f" text small {source}", f" text bold {title}", f" text body {artist}",
             f" text small {album}"]
    pill = f"pill line {state}"
    if wide:
        lines = ["h 16", f" picture {side} {identity}", " v 16"]
        lines += [f"  {line}" for line in texts + [pill]]
    else:
        lines = ["h 0", " spacer", f" picture {side} {identity}", " spacer", *texts, pill]
    head = ["inkslate 5", f"band {band}"]
    if keys:
        head += ["page 9f2c41d07a3be518", f"count {count}"]
        lines += ["spacer", "h 12", *(" key " + key.format(name, label) for name, label in keys)]
    return signed("\n".join(head + lines + [f"now {now}", ""]))

def host(name, screen, picture=None, answer=None):
    at = f"net/dock.test/d/{name}"
    write(f"{at}/screen", screen)
    write(f"{at}/screen%3Fdeck", NONE)
    if picture:
        write(f"{at}/frame.bmp%3Fcover", picture)
    if answer:
        write(f"{at}/action", answer)

def reader(name, device=None, **cards):
    write(f"storage/{name}/app/dock", f"https://dock.test/d/{device or name}\ntest-token\n{SECRET}\n")
    for file, content in cards.items():
        write(f"storage/{name}/app/cache-{file.replace('_', '.')}", content)

ferry, weather = cover(256, "q3Zk"), cover(256, "b7-_", inverted=True)
paused = page(state="PAUSED", count=42)
host("playing", page(), ferry, paused)
reader("playing")
# The host has no cover to give: the card's is drawn if it is this page's, and else none is.
host("playing-refused", page(), None, paused)
reader("playing-kept", "playing-refused", cover_bmp=ferry)
reader("playing-other", "playing-refused", cover_bmp=weather)
reader("playing-refused")
# The next track, whose cover does not arrive: the host still gives the last one's.
host("playing-late", page(), ferry, page("Glass Weather", identity="b7-_", count=42))
reader("playing-late")
# No keys, and a landscape reader.
host("playing-plain", page(side=448, keys=[]), cover(448, "q3Zk"))
reader("playing-plain")
host("playing-wide", page(side=200, wide=True), cover(200, "q3Zk"))
reader("playing-wide")
# A page changed on the way: its cover is not asked for.
host("playing-forged", page().replace("Night Ferry", "Night Fairy"), ferry)
reader("playing-forged")
# The longest texts, names, and states.
long = page("A title of two lines that ends in dots because it is far too...", 264,
            words=("A source that is as long as the host lets it...",
                   "An artist that is as long as the host lets it...",
                   "An album that is as long as the host lets it be..."),
            keys=[("a" * 24, "WWWWWWWWWWWWWWWW")] * 3, key="fill {} 1 QUEUED12 {}",
            count=4294967295, band="PLAYING 1/2", now="Dec 22, 13:42")
host("playing-longest", long, cover(264, "q3Zk"))
reader("playing-longest")
