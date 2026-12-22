"""Writes the reader app's deck fixtures by the contract, with no host.

Usage: deck.py <fixtures directory>

The pages are the ones in specs/005-frame-deck/contracts/deck.md: signed with
the test secret, and dated by hand, so a second run writes the same bytes.
"""
import hashlib, hmac, os, sys

out = sys.argv[1]
SECRET = "0123456789abcdef" * 4
SIZE = 1024
TAG_LINE = 69

def signed(text):
    page = text + f"tag {hmac.new(SECRET.encode(), text.encode(), hashlib.sha256).hexdigest()}\n"
    assert len(page) <= SIZE, len(page)
    return page

def feed(band, now, senders):
    """An agent feed whose last text fills the page to its last byte."""
    first, *others = senders
    def item(sender, time, words, gap):
        return (f"{gap}h 8\n{gap} text bold {sender}\n{gap} spacer\n{gap} text small {time}\n"
                f"{gap}text body {words}\n")
    head = f"inkslate 3\nband {band}\n"
    tail = f"now {now}\n"
    def body(words):
        text = head + "card LATEST\n" + item(*first, "word " * 58 + "word", " ")
        for sender in others[:-1]:
            text += "v 4\n" + item(*sender, "word " * 20 + "word", " ")
        return text + "v 4\n" + item(*others[-1], words, " ") + tail
    room = SIZE - TAG_LINE - len(body(""))
    page = signed(body(("word " * 200)[:room - 1] + "s"))
    assert len(page) == SIZE, len(page)
    return page

def write(path, content):
    path = os.path.join(out, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", newline="\n") as file:
        file.write(content)

def reader(name, device=None, **cards):
    """A card with the settings of `device`, and what the app keeps on it."""
    device = device or name
    write(f"storage/{name}/app/dock", f"https://dock.test/d/{device}\ntest-token\n{SECRET}\n")
    for file, content in cards.items():
        write(f"storage/{name}/app/cache-{file}", content)

def host(device, screen, deck=None):
    write(f"net/dock.test/d/{device}/screen", screen)
    if deck is not None:
        write(f"net/dock.test/d/{device}/screen%3Fdeck", deck)

def served(device):
    """A page another script's host served."""
    with open(os.path.join(out, f"net/dock.test/d/{device}/screen")) as file:
        return file.read()

def untagged(page):
    return page[:-TAG_LINE]

LONG = [("release-watch", "14:10"), ("ci-runner", "13:52"), ("inbox", "13:05")]

host("full", feed("AGENT FEED", "19:11", LONG))
reader("full")

# An approval left on the card from the last run is not to be answered.
reader("left", "nowhere", screen=untagged(served("approval")).rsplit("now ", 1)[0])
