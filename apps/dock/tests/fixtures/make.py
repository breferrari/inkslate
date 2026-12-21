"""Writes the reader app's signed fixtures from what a real host serves.

Usage: make.py <inkslate binary> <new data directory> <fixtures directory>

It registers a reader in the new data directory, gives it the test secret,
serves on a local port, and keeps the pages and the answers to a press. The
pages carry the time they were served, so the reference screens of the walks
that show them change with every run.
"""
import hashlib, hmac, json, os, subprocess, sys, time, urllib.request, urllib.error

exe, data, out = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
SECRET = "0123456789abcdef" * 4
PORT = "18788"
if os.path.exists(data):
    raise SystemExit(f"{data} exists: give a data directory that is not there yet")
os.makedirs(data)
env = dict(os.environ, INKSLATE_DATA_DIR=data)

def run(*args, stdin=None):
    done = subprocess.run([exe, *args], env=env, input=stdin, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"{args}: {done.stderr}")
    return done.stdout

added = run("device", "add", "fx", "--profile", "xteink-x4-pro")
token = next(l.split(": ", 1)[1] for l in added.splitlines() if l.startswith("Pull token: "))
run("device", "actions", "enable", "fx")
path = os.path.join(data, "devices.json")
devices = json.load(open(path))
devices["devices"][0]["action_secret"] = SECRET
json.dump(devices, open(path, "w"))

def call(method, route, body=None):
    request = urllib.request.Request(
        f"http://127.0.0.1:{PORT}/d/fx/{route}", data=body, method=method,
        headers={"Authorization": f"Bearer {token}"})
    try:
        with urllib.request.urlopen(request) as answer:
            return answer.status, answer.read().decode()
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode()

def tag(text):
    return hmac.new(SECRET.encode(), text.encode(), hashlib.sha256).hexdigest()

def checked(page):
    body, last = page[:-69], page[-69:]
    assert last == f"tag {tag(body)}\n", "the host's tag is not the HMAC of the page"
    return page

def layout(name, payload):
    run("set-layout", name, "--payload", "-", stdin=json.dumps(payload))
    status, page = call("GET", "screen")
    assert status == 200, status
    return checked(page)

server = subprocess.Popen([exe, "serve", "--port", PORT], env=env,
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    for _ in range(50):
        try:
            call("GET", "screen")
            break
        except urllib.error.URLError:
            time.sleep(0.1)
    focus = layout("focus", {"session": "SESSION 3 OF 4", "target": "Live dock on dessen",
                             "sessions": {"done": 3, "total": 4}, "ends": "14:35",
                             "next": "Record the demo"})
    words = "word " * 200
    long = layout("agent_feed", {"items": [
        {"sender": "release-watch", "timestamp": "14:10", "summary": words},
        {"sender": "ci-runner", "timestamp": "13:52", "summary": words},
        {"sender": "inbox", "timestamp": "13:05", "summary": words}]})
    run("approval", "ask", "--asker", "deploy-bot", "--question", "Ship build 412 to production?",
        "--context", "All checks passed on main", "--fact", "Branch=main",
        "--fact", "Checks=14 passed", "--fact", "Files=3 changed",
        "--change", "- retries: 3", "--change", "+ retries: 5")
    status, pending = call("GET", "screen")
    assert status == 200
    checked(pending)
    lines = pending.splitlines()
    page, count = lines[2].split(" ")[1], int(lines[3].split(" ")[1])
    signed = f"press 1\npage {page}\naction approve\ncount {count + 1}\n"
    press = (signed + f"mac {tag(signed)}\n").encode()
    status, decided = call("POST", "action", press)
    assert status == 200, status
    checked(decided)
    status, stale = call("POST", "action", press)
    assert status == 409 and stale.startswith("inkslate 3\nband AGENT FEED"), (status, stale[:40])
    print(run("approval", "status").strip())
finally:
    server.terminate()

def forged(page):
    flipped = "0" if page[-2] != "0" else "1"
    return page[:-2] + flipped + "\n"

net = os.path.join(out, "net", "dock.test", "d")
def write(device, name, text):
    folder = os.path.join(net, device)
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, name), "w", newline="\n") as file:
        file.write(text)

write("long", "screen", long)
write("approval", "screen", pending)
write("approval", "action", decided)
write("badtag", "screen", forged(pending))
write("forged", "screen", forged(focus))
write("unsent", "screen", pending)
write("unsent", "action", "")
write("unsent", "action.status", "500\n")
write("stale", "screen", pending)
write("stale", "action", focus)
write("stale", "action.status", "409\n")
write("signed", "screen", focus)

def dock(name, device, secret=True):
    folder = os.path.join(out, "storage", name, "app")
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, "dock"), "w", newline="\n") as file:
        file.write(f"https://dock.test/d/{device}\ntest-token\n" + (SECRET + "\n" if secret else ""))

for name in ["long", "approval", "badtag", "forged", "unsent", "stale", "signed"]:
    dock(name, name)
dock("nosecret", "approval", secret=False)
print(len(long), len(pending), len(decided))
