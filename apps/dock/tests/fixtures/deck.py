"""Writes the reader app's deck and macropad fixtures by the contracts, with no host.

Usage: deck.py <fixtures directory>

The pages are the ones in specs/005-frame-deck/contracts/deck.md and
specs/006-macropad/contracts/macropad.md: signed with the test secret, and
dated by hand, so a second run writes the same bytes.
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

def deck(*pages):
    """The deck as the host serves it: each page filled to its size."""
    return "".join(page.ljust(SIZE, "\n") for page in pages)

def served(device):
    """A page another script's host served."""
    with open(os.path.join(out, f"net/dock.test/d/{device}/screen")) as file:
        return file.read()

def untagged(page):
    return page[:-TAG_LINE]

LONG = [("release-watch", "14:10"), ("ci-runner", "13:52"), ("inbox", "13:05")]
FOCUS = """inkslate 3
band FOCUS{place}
text small SESSION 3 OF 4
text bold Live dock on dessen
squares 3 4
text small ENDS AT
digits 14 35
card NEXT
 text body Record the demo
now {now}
"""
COMMAND = """inkslate 3
band COMMAND 3/4
card NEXT
 text bold Release review
 text body 22:00, 25 min
v 4
 h 8
  text bold ci-runner
  spacer
  pill fill SYNC
 text small Job 1842 packing
now Dec 20, 09:05
"""
PLAYING = """inkslate 3
band PLAYING {place}
text small Apple Music
text bold Night Ferry
text body Harbor Line
text small Low Tide
now Dec 19, 20:48
"""

first = signed(FOCUS.format(place=" 1/4", now="Dec 22, 13:42"))
full = feed("AGENT FEED 2/4", "Dec 28, 20:48", LONG)
command = signed(COMMAND)
pages = deck(full, command, signed(PLAYING.format(place="4/4")))
before = deck(signed("inkslate 3\nband OLD 2/2\ntext bold The deck from before\nnow Nov 30, 08:15\n"))
question = served("approval")

host("deck", first, pages)
reader("deck")
# No host: what the card holds from the last run.
reader("deck-away", "nowhere", screen=untagged(first), deck=pages)
# An approval left on the card from the last run is not to be answered.
reader("left", "nowhere", screen=untagged(question).rsplit("now ", 1)[0], deck=pages)

# The deck cannot be fetched, though the screen was.
host("deck-failed", first, "")
write("net/dock.test/d/deck-failed/screen%3Fdeck.status", "500\n")
reader("deck-failed", deck=before)
# The deck was cleared.
host("deck-cleared", signed(FOCUS.format(place="", now="13:42")), "none\n")
reader("deck-cleared", deck=before)
# A question waits, and the host has a newer deck than the card.
host("deck-question", question, pages)
with open(os.path.join(out, "net/dock.test/d/approval/action")) as file:
    write("net/dock.test/d/deck-question/action", file.read())
reader("deck-question", deck=before)
# The first page is a picture.
reader("deck-picture", "picture", deck=pages)

# An empty page, one of a later version, one with an unknown component, and a good one last.
host("deck-damaged", first, deck("", signed("inkslate 9\nband LATER 3/5\nnow Dec 20, 09:05\n"),
    signed("inkslate 3\nband ODD 4/5\nmap Berlin\nnow Dec 20, 09:05\n"),
    signed(PLAYING.format(place="5/5"))))
reader("deck-damaged")
# A page changed on the way, and an approval that was put in the deck.
host("deck-forged", first, deck(command.replace("22:00", "23:00"), question))
reader("deck-forged")

host("full", feed("AGENT FEED", "19:11", LONG), deck(full))
reader("full")

def macropad(keys, across=2, count=41, place="", now="13:42", page="9f2c41d07a3be518"):
    """A macropad of `keys`, each its action, taps, state, and label, `across` in a row."""
    text = f"inkslate 4\nband MACROPAD{place}\npage {page}\ncount {count}\n"
    for at in range(0, len(keys), across):
        row = keys[at:at + across]
        text += "h 12\n"
        for action, taps, state, label in row:
            text += f" key {'fill' if state == 'ON' else 'line'} {action} {taps} {state} {label}\n"
        text += " spacer\n" * (across - len(row))
    return signed(text + f"now {now}\n")

def answer(device, content, status=200):
    write(f"net/dock.test/d/{device}/action", content)
    if status != 200:
        write(f"net/dock.test/d/{device}/action.status", f"{status}\n")

def keys(lamp):
    return [("focus", 2, "-", "Focus 25m"), ("deploy", 2, "-", "Deploy Staging"),
            ("ci", 2, "PASS", "CI Status"), ("lamp", 1, lamp, "Desk Lamp"),
            ("dnd", 1, "OFF", "In Call, DND"), ("next", 1, "-", "Next Track")]

NONE = "none\n"
six = macropad(keys("OFF"))
host("macropad", six, NONE)
answer("macropad", macropad(keys("ON"), count=42))
reader("macropad")
# No answer to a press, and one that found its command still running.
host("macropad-lost", six, NONE)
answer("macropad-lost", "", 500)
reader("macropad-lost")
host("macropad-running", six, NONE)
answer("macropad-running", macropad(keys("RUNNING"), count=42), 409)
reader("macropad-running")
# A question waits by the time a press is answered.
host("macropad-question", six, NONE)
answer("macropad-question", question)
reader("macropad-question")
# Every other state, and one key.
host("macropad-states", macropad([("a", 1, "RUNNING", "Backup"), ("b", 2, "FAILED", "Deploy"),
    ("c", 1, "UNKNOWN", "Tests"), ("d", 1, "ON", "Desk Lamp"), ("e", 1, "42", "Open Issues"),
    ("f", 1, "-", "Next Track")]), NONE)
reader("macropad-states")
host("macropad-one", macropad([("lamp", 1, "ON", "Desk Lamp")]), NONE)
reader("macropad-one")
# On a landscape reader: three in a row.
host("macropad-wide", macropad(keys("ON"), across=3), NONE)
reader("macropad-wide")
host("macropad-wide-one", macropad([("lamp", 1, "ON", "Desk Lamp")], across=3), NONE)
reader("macropad-wide-one")
# The longest names, labels, and states, with a deck: the largest macropad.
longest = [(f"{'w' * 23}{at}", 1 + at % 2, state, label) for at, (state, label) in enumerate([
    ("WWWWWWWW", "W" * 16), ("WWWWWWWW", "WWWWWWW WWWWWWWW"), ("ON", "W" * 16),
    ("RUNNING", "Restart Services"), ("UNKNOWN", "Play Dinner Mix"), ("-", "W" * 16)])]
for name, across in [("macropad-longest", 2), ("macropad-wide-longest", 3)]:
    host(name, macropad(longest, across, 4294967295, " 1/4", "Dec 22, 13:42"), pages)
    reader(name)
# A page changed on the way, and a reader without a secret.
host("macropad-forged", macropad(keys("ON")).replace("lamp 1", "lamp 2"), NONE)
reader("macropad-forged")
write("storage/macropad-no-secret/app/dock", "https://dock.test/d/macropad\ntest-token\n")
# A macropad left on the card from the last run.
reader("macropad-left", "nowhere", screen=untagged(macropad(keys("ON"))).rsplit("now ", 1)[0])
# With a deck, which is newer than the one on the card.
host("macropad-deck", macropad(keys("OFF"), place=" 1/4", now="Dec 22, 13:42"), pages)
answer("macropad-deck", macropad(keys("ON"), count=42, place=" 1/4", now="Dec 22, 13:42"))
reader("macropad-deck", deck=before)
# A macropad that was put in the deck.
host("macropad-in-deck", first, deck(macropad(keys("ON"), place=" 2/2", now="Dec 20, 09:05")))
reader("macropad-in-deck")
# A key on a page of version 3, and a button on one of version 4.
host("macropad-old", signed(untagged(six).replace("inkslate 4", "inkslate 3")), NONE)
reader("macropad-old")
host("macropad-button", signed(untagged(six).replace(" key line focus 2 -", " button line focus")), NONE)
reader("macropad-button")

# The page a press was for is no longer good: the host refuses it with the page as
# it is. Each file here answers every press, so the press sent again is refused too.
def expired(device, keys, count=41):
    host(device, six, NONE)
    answer(device, macropad(keys, count=count, page="03d8b7e6f5a4c192"), 409)
    reader(device)

focus, deploy, ci, lamp, dnd, track = keys("OFF")
expired("macropad-expired", keys("OFF"))
expired("macropad-expired-moved", [focus, lamp, ci, dnd, deploy, track])
# Not the same press any more: it was taken, or the key's label or taps changed, or it is gone.
expired("macropad-expired-taken", [focus, lamp, ci, dnd, deploy, track], count=42)
expired("macropad-expired-label", [focus, ("lamp", 1, "OFF", "Desk Lamps"), ci, dnd, deploy, track])
expired("macropad-expired-taps", [focus, lamp, ci, dnd, ("deploy", 1, "-", "Deploy Staging"), track])
expired("macropad-expired-gone", [focus])
expired("macropad-expired-forged", keys("OFF"))
answer("macropad-expired-forged",
    macropad(keys("OFF"), page="03d8b7e6f5a4c192").replace("lamp 1 OFF", "lamp 1 ON"), 409)
