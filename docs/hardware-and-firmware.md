# Hardware and firmware

Verified working notes for the XTEINK X4 Pro and Crosspoint Nightly. Items marked for on-device verification stay open until measured on the target unit (see `specs/001-smart-dock-mvp/spec.md`).

## XTEINK X4 Pro

### SoC and memory

| Item | Value |
| --- | --- |
| SoC | ESP32-S3 (`esp32-s3-devkitc1-n16r8` in Crosspoint `platformio.ini` env `x4pro`) |
| CPU | Dual-core, 240 MHz |
| Radio | 2.4 GHz Wi-Fi, BLE |
| Flash | 16 MB |
| PSRAM | 8 MB |
| Crosspoint board flag | `-DFREEINK_DEVICE_X4PRO=1` |

USB data leaves the device through magnetic pogo pins and the USB-C adapter in the box. The reader has no USB-C receptacle on the body.

### Display

| Item | Value |
| --- | --- |
| Panel | 4.3" e-ink |
| Logical portrait | 480×800 (3:5, 219 PPI) |
| Native scan | 800×480 landscape |
| Grayscale | 4-level (2-bit) |
| 1-bit framebuffer | 48 KB |

Crosspoint’s `GfxRenderer` drives the panel as 480×800 portrait by default. Landscape dock layouts are composed at 800×480 on the host and rotated or presented according to the sleep-image / renderer path confirmed during hardware verification.

### Panel controller variants

`Free-Ink/freeink-sdk` probes the controller at boot. Gray levels below are the measured `imageGrayLevels()` values used for sleep-image output:

| Controller | Measured gray levels (black → white) | Notes |
| --- | --- | --- |
| SSD1677 | 0 / 89 / 204 / 255 | Stock board identifier on some units |
| UC8279 | 0 / 43 / 125 / 255 | Inverse ghosting in menus reported in Crosspoint [#4154](https://github.com/crosspoint-reader/crosspoint-reader/issues/4154) |
| UC8179 | 0 / 60 / 179 / 255 | Seen on early X4 Pro benches |
| Default (unprobed / fallback) | 0 / 85 / 170 / 255 | Even spacing |

The host dither pipeline MUST select the palette that matches the unit under test. A wrong palette crushes midtones even when the BMP dimensions are correct.

UC8279 units need a more aggressive full-refresh cadence. Manual full refresh clears menu ghosting temporarily; dock frames should assume the same physics.

### Controls and I/O

| Control | Detail |
| --- | --- |
| Touch | GT911 capacitive digitizer over the panel |
| Home | Front capacitive Home pad. Prefer long-press in dock UX to avoid accidental triggers |
| Page L / R | Side buttons, GPIO0 / GPIO7 |
| Power | Side button, GPIO3. Double-click toggles the frontlight |
| Reset | Top pinhole |

Dock mapping (host-rendered frames; button behavior is fully available once an always-on activity exists):

- Side buttons: previous / next frame
- Long-press Home: return to reader
- Double-click Power: frontlight

### Frontlight

Dual warm/cool PWM:

- GPIO8: cool
- GPIO9: warm

### Power and dock

| Item | Value |
| --- | --- |
| Battery | 1100 mAh |
| Fuel gauge | CW2017 |
| RTC | BM8563, I2C address `0x51` |
| Storage | microSD, SDMMC (1-bit on X4 Pro) |
| Dock / charge | Magnetic pogo-pin USB-C adapter |

There is no confirmed VBUS-detect pin. The usable USB-presence signal is the charger STAT line on GPIO21, active-high while charging. Charge termination at 100% may read as unplugged. Plug-in wake at 100% has been observed as unreliable on at least one unit ([#4454](https://github.com/crosspoint-reader/crosspoint-reader/pull/4454)). GPIO21 behavior MUST be verified on the inkslate target device before dock-wake logic depends on it.

Sleep-plugin fetches also require battery ≥ 20%. A dock that lives on the charger still needs a known-good charge-state reading if firmware later uses GPIO21 to stay awake.

## Crosspoint Nightly

| Item | Value |
| --- | --- |
| Firmware | [crosspoint-reader/crosspoint-reader](https://github.com/crosspoint-reader/crosspoint-reader) |
| SDK | [Free-Ink/freeink-sdk](https://github.com/Free-Ink/freeink-sdk) |
| License | GPL-3.0 |
| Language | Arduino / PlatformIO C++ (`-std=gnu++2a`) |
| Renderer | `GfxRenderer` |
| Activity stack | `ActivityManager`, including `preventAutoSleep()` |
| Nightly target | `x4pro` / insider or nightly channel |

### On-device HTTP server

Available in File Transfer or Calibre Wireless mode (`crosspoint.local` when mDNS works):

| Surface | Detail |
| --- | --- |
| HTTP | Port 80, including `/api/status`, `/upload`, file manager, settings |
| WebSocket upload | Port 81 |
| WebDAV | Port 80, `PUT` supported |
| UDP discovery | Port 8134, payload `hello` |

`GET /api/status` reports firmware version, IP, STA/AP mode, RSSI, free heap, and uptime. Useful during hardware verification. The dock pull path in Phase 0 does not require this server to be reachable from the host; the device initiates the Funnel GET.

### SD-card plugin system

Documented upstream in `docs/sd-plugins.md` and `docs/plugin-events.md`.

Plugin roots, first match wins: `/.crosspoint/plugins`, `/plugins`, `/.plugins`.

A plugin folder may contain `manifest.json`, `plugin.js`, `device.json`, `README.md`, and assets. Discovery requires **Settings → Connectivity → Plugins** enabled. Fresh installs default that setting to Disabled.

Phase 0 uses an events-only `device.json`:

- `sleep.enter` fires when the device begins deep sleep.
- A handler may `download` a URL straight to an absolute SD path.
- Download cap: 1 MB, streamed, never fully buffered in RAM.
- Destination `/sleep.bmp` is the CUSTOM sleep image path. The sleep-entry drain runs before the sleep screen renders, so a successful fetch can appear on that same sleep.
- Battery must be at least 20%.
- Wi-Fi join deadline: 10 seconds.
- Sleep drain budget: 15 seconds cooperative window, four HTTP operations shared across plugins.
- Outbound TLS is encrypted; the peer certificate is not verified (no CA bundle).

`sleep.enter` is the Phase 0 refresh trigger. The reader updates the dock frame when it goes to sleep, which matches glanceable e-ink use and needs no firmware change.

### Upstream scope

Crosspoint [`SCOPE.md`](https://github.com/crosspoint-reader/crosspoint-reader/blob/develop/SCOPE.md) keeps the firmware focused on reading. Active connectivity, dashboards, and new core network protocols are out of scope. Closed examples include:

- [#408](https://github.com/crosspoint-reader/crosspoint-reader/pull/408) — automated online sleep screen updates
- [#1083](https://github.com/crosspoint-reader/crosspoint-reader/pull/1083) — sleep as TRMNL
- [#1555](https://github.com/crosspoint-reader/crosspoint-reader/pull/1555) — weather panel
- [#3588](https://github.com/crosspoint-reader/crosspoint-reader/pull/3588) — personal dashboard mode
- [#4725](https://github.com/crosspoint-reader/crosspoint-reader/pull/4725) — private sync and OPDS over Tailscale (TailTiny)

A new plugin runtime with a home-launcher and network surface is in progress in [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). inkslate evaluates that work in Phase 2 before considering a firmware fork.

### Lyra theme (aesthetic reference)

Dock layouts should feel at home next to Crosspoint’s Lyra theme:

- 84 px header
- 3 px underline
- 40 / 60 px rows
- 6 px corner radius
- Noto Sans and Ubuntu fonts

These are composition guides for host-rendered frames. Phase 0–1 do not load Lyra assets onto the device.

## Implications for inkslate

1. Ship Phase 0 on stock Nightly + SD plugin + host BMP.
2. Calibrate dithering to the probed controller on the actual unit.
3. Treat Funnel TLS as encrypted-but-unauthenticated at the device; rely on the bearer token.
4. Keep always-on behavior, GPIO21 wake, timer wake, and native Tailnet in Phase 2, behind a plugin-vs-fork decision.
5. Any firmware fork stays GPL-3.0 and isolated from the host renderer repository layout.
