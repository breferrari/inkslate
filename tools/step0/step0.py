"""Step 0 hardware spike server.

Serves a 2-bit test chart at /d/<device_id>/frame.bmp and checks the bearer
token, so the three Step 0 checks can run before the Rust host exists.
Standard library only.

    python tools/step0/step0.py --server http://192.168.1.10:8788

Every successful pull draws a new number on the chart. If the sleep screen
shows the number logged for that pull, the frame was displayed on the same
sleep that fetched it.
"""

import argparse
import hmac
import json
import pathlib
import secrets
import struct
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

LEVELS = (0, 85, 170, 255)  # palette index 0..3, the native CrossPoint order

DIGITS = {
    "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
    "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
    "2": ["01110", "10001", "00001", "00010", "00100", "01000", "11111"],
    "3": ["11110", "00001", "00001", "01110", "00001", "00001", "11110"],
    "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
    "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
    "6": ["00110", "01000", "10000", "11110", "10001", "10001", "01110"],
    "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
    "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
    "9": ["01110", "10001", "10001", "01111", "00001", "00010", "01100"],
}


def chart(width, height, number):
    """Return rows of palette indexes, top row first."""
    px = [[3] * width for _ in range(height)]

    def rect(x0, y0, x1, y1, idx):
        for y in range(max(0, y0), min(height, y1)):
            row = px[y]
            for x in range(max(0, x0), min(width, x1)):
                row[x] = idx

    # One-pixel border: any crop, scale or offset shows as a missing edge.
    rect(0, 0, width, 1, 0)
    rect(0, height - 1, width, height, 0)
    rect(0, 0, 1, height, 0)
    rect(width - 1, 0, width, height, 0)

    # Solid triangle in the top-left corner marks orientation.
    mark = width // 6
    for y in range(mark):
        rect(4, 4 + y, 4 + mark - y, 5 + y, 0)

    # Four flat bands, darkest on the left. Dither or rescale shows as texture.
    band_top = height // 4
    band_bottom = height // 2
    band_w = (width - 40) // 4
    for i in range(4):
        rect(20 + i * band_w, band_top, 20 + (i + 1) * band_w, band_bottom, i)
    rect(20, band_top - 2, 20 + 4 * band_w, band_top, 0)
    rect(20, band_bottom, 20 + 4 * band_w, band_bottom + 2, 0)

    # One-pixel checkerboard: turns to flat gray if the firmware resamples.
    for y in range(band_bottom + 20, band_bottom + 60):
        for x in range(20, width - 20):
            px[y][x] = 0 if (x + y) % 2 else 3

    # Pull number, large.
    text = str(number)
    scale = max(4, min((width - 40) // (6 * len(text)), (height // 4) // 7))
    x0 = (width - (6 * len(text) - 1) * scale) // 2
    y0 = height - 7 * scale - height // 10
    for n, ch in enumerate(text):
        for gy, bits in enumerate(DIGITS[ch]):
            for gx, bit in enumerate(bits):
                if bit == "1":
                    cx = x0 + (n * 6 + gx) * scale
                    rect(cx, y0 + gy * scale, cx + scale, y0 + (gy + 1) * scale, 0)
    return px


def bmp_2bit(px):
    height = len(px)
    width = len(px[0])
    stride = ((width * 2 + 31) // 32) * 4
    body = bytearray()
    for row in reversed(px):  # BMP stores the bottom row first
        line = bytearray(stride)
        for x, idx in enumerate(row):
            line[x >> 2] |= idx << (6 - 2 * (x & 3))
        body += line
    palette = b"".join(bytes((v, v, v, 0)) for v in LEVELS)
    offset = 14 + 40 + len(palette)
    info = struct.pack("<IiiHHIIiiII", 40, width, height, 1, 2, 0, len(body), 2835, 2835, 4, 4)
    head = b"BM" + struct.pack("<IHHI", offset + len(body), 0, 0, offset)
    return head + info + palette + bytes(body)


class Handler(BaseHTTPRequestHandler):
    server_version = "inkslate-step0"

    def log_message(self, *args):
        pass  # replaced by note(); never log headers

    def note(self, status, detail):
        print(f"{time.strftime('%H:%M:%S')}  {self.command} {self.path}  {status}  {detail}", flush=True)

    def reply(self, status, body=b"", ctype="text/plain"):
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def handle_frame(self):
        cfg = self.server.cfg
        if self.path != f"/d/{cfg['device_id']}/frame.bmp":
            self.note(404, "unknown path")
            return self.reply(404)
        sent = self.headers.get("Authorization", "")
        if not sent:
            self.note(401, "no Authorization header arrived")
            return self.reply(401)
        if not hmac.compare_digest(sent.encode(), f"Bearer {cfg['token']}".encode()):
            self.note(401, "Authorization header arrived with the wrong token")
            return self.reply(401)
        if self.command == "GET":
            cfg["pulls"] += 1
        body = bmp_2bit(chart(cfg["width"], cfg["height"], cfg["pulls"]))
        self.note(200, f"bearer ok, chart number {cfg['pulls']}, {len(body)} bytes")
        self.reply(200, body, "image/bmp")

    do_GET = handle_frame
    do_HEAD = handle_frame

    def do_POST(self):
        self.note(405, "write rejected")
        self.reply(405)

    do_PUT = do_DELETE = do_PATCH = do_POST


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--server", required=True, help="base URL the reader will call, e.g. http://192.168.1.10:8788")
    ap.add_argument("--device-id", default="desk")
    ap.add_argument("--size", default="480x800", help="sleep-screen size, WIDTHxHEIGHT")
    ap.add_argument("--bind", default="0.0.0.0")
    ap.add_argument("--port", type=int, default=8788)
    ap.add_argument("--out", default="step0-out", help="folder for config.json and the sample chart (keep it out of git)")
    args = ap.parse_args()

    width, height = (int(v) for v in args.size.lower().split("x"))
    out = pathlib.Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    config_path = out / "config.json"
    if config_path.exists():
        token = json.loads(config_path.read_text())["token"]
    else:
        token = secrets.token_urlsafe(32)
    config_path.write_text(json.dumps({"server": args.server.rstrip("/"), "device_id": args.device_id, "token": token}, indent=2) + "\n")
    (out / "chart-sample.bmp").write_bytes(bmp_2bit(chart(width, height, 0)))

    httpd = ThreadingHTTPServer((args.bind, args.port), Handler)
    httpd.cfg = {"device_id": args.device_id, "token": token, "width": width, "height": height, "pulls": 0}
    print(f"Serving {width}x{height} 2-bit chart on {args.bind}:{args.port}")
    print(f"Reader config written to {config_path} (copy it to /plugins/inkslate/config.json)")
    print("Waiting for pulls. Ctrl+C to stop.", flush=True)
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
