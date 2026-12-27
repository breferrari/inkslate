# Hardware and firmware

inkslate runs on every device supported by CrossPoint Reader. This document records the device matrix, the `DeviceProfile` fields each hardware model needs, the `Device` fields each registered reader needs, and a detailed Xteink X4 Pro reference profile. Why the device model and verification labels are shaped this way is in [`decisions.md`](decisions.md).

Verification labels:

- **`upstream-documented`**: taken from CrossPoint source or docs (`README.md`, `platformio.ini`, the devices page) and not yet confirmed on an inkslate unit. Every starter profile begins here.
- **`hardware-verified`**: set only after real physical-device testing in Step 0 / M0. A simulator or QEMU run does not by itself make a profile `hardware-verified`.
- **Needs confirmation**: a field that still needs a physical measurement (gray levels, sleep-image rotation, power-detect behavior, exact controller on a given unit). A profile can stay `upstream-documented` while individual fields say needs confirmation.

## DeviceProfile fields

Every hardware model is described with:

`id`, `name`, `mcu`, `has_psram`, `width`, `height`, `sleep_screen_size`, `orientations`, `panel_controllers`, `default_panel_variant`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect` (`vbus` / `stat` / `pmic` / `none`), `verification_status` (`hardware-verified` or `upstream-documented`).

## Device fields

Every registered reader is described with:

`device_id`, `profile_id`, `panel_variant`, optional `gray_levels`, `orientation`, `is_primary`, `pull_token`, and its own frame slot.

`panel_variant` is the controller probed on that unit. X4 Pro units may be `ssd1677`, `uc8179`, or `uc8279`. The default reference preset is `ssd1677`. Host dithering uses `Device.gray_levels` when set; otherwise it uses the perceptual table keyed by `profile_id` and `panel_variant`. Those levels are not written into the BMP palette.

Logical portrait sizes below follow CrossPoint’s devices page where that page lists a portrait pair. Native scan order on several 3.97" panels is 800×480 landscape. Sleep-image rotation MUST be confirmed per profile.

## CrossPoint supported device matrix

Source: [crosspoint-reader README](https://github.com/crosspoint-reader/crosspoint-reader/blob/develop/README.md), [`platformio.ini`](https://github.com/crosspoint-reader/crosspoint-reader/blob/develop/platformio.ini), [crosspointreader.com/devices](https://crosspointreader.com/devices).

### ESP32-C3 — no PSRAM, ~380 KB SRAM, 16 MB flash

Phase 0–1 Funnel pull is in scope. Phase 2 `dessen` apps on C3 stay within the 64 KB app budget.

| Profile id | Device | Display | Inputs | Frontlight | RTC | USB / power | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `xteink-x4` | Xteink X4 | 480×800 | Buttons only (4 front + side) | No | Needs confirmation | USB-C; `power_detect` needs confirmation | `upstream-documented`; gray levels need confirmation |
| `xteink-x3` | Xteink X3 | 528×792 | Buttons + tilt page turn | No | Yes (devices page) | USB-C; `power_detect` needs confirmation | `upstream-documented`; gray levels need confirmation |

CrossPoint builds X3 and X4 from the shared `default` / `gh_release` environments (`FREEINK_DEVICE_X4` and `FREEINK_DEVICE_X3`).

### ESP32-S3 — 16 MB flash, 8 MB octal PSRAM

Phase 0–1 Funnel pull is in scope. A Phase 2 `dessen` app that declares `requires` `psram` may ask for up to 4 MB on these boards, in place of the 64 KB an app for every board gets.

| Profile id | Device | Display | Controller | Inputs | Frontlight | RTC | Power / extras | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `xteink-x4-pro` | Xteink X4 Pro | 4.3" 480×800 | SSD1677 / UC8179 / UC8279 | GT911 touch + front Home pad + side buttons | Warm/cool | BM8563 | CW2017 gauge; magnetic pogo USB-C; GPIO21 STAT | `upstream-documented` reference profile; see detail below |
| `xteink-x4c` | Xteink X4 Classic (X4C) | 480×800 | SSD1677 / UC8179 / UC8279 | Buttons only (2 side + 4 bottom); no touch | No | Yes (devices page) | USB-MSC; `power_detect` needs confirmation | `upstream-documented`; panel family from `platformio.ini` |
| `seeed-sticky` | Seeed reTerminal Sticky | 3.97" 800×480 native | SSD1677 / SSD2677 on newer units | GT911 touch, tilt page turn | No | Yes (devices page) | BQ27220 gauge | `upstream-documented`; env `sticky` |
| `m5-papermono` | M5Stack Paper Mono | 800×480 | SSD1683 | FT6336 touch | Yes | Yes | M5PM1 PMIC (`power_detect`: `pmic`) | `upstream-documented`; env `papermono` |
| `metalio-eink4` | Metalio E-Ink 4 | 3.97" 480×800 | Needs confirmation | Touch | No | Yes (devices page) | USB-MSC; ESP32-S3 N16R8 | `upstream-documented`; env `metalio_eink4`; panel controller needs confirmation |
| `eego-a4` | EEGO Reader A4 | 768×552 native / 552×768 portrait | UC8279C | GSLX680 touch | Optional I2C | PCF8563 | Display calibration; SPI SD | `upstream-documented`; different aspect ratio; env `eego_a4` |
| `boox-picco` | Onyx Picco / BOOX Tiles | 3.97" 800×480 | SSD1677 / SSD2677 | Capacitive touch | Warm/cool I2C | Yes (devices page) | SGM41562 charger; slide switch | `upstream-documented`; env `picco` |
| `waveshare-397` | Waveshare ESP32-S3-ePaper-3.97 | 3.97" 800×480 | SSD1677 | Buttons only (UP/OK/DOWN + BOOT) | No | Yes (devices page) | AXP2101 PMIC (`power_detect`: `pmic`) | `upstream-documented`; env `ws397` |

EEGO A4 Lite (552×768, touch, RTC, no frontlight) appears on the CrossPoint devices page. Treat it as an A4 variant profile once CrossPoint’s build flag is confirmed on the unit.

### ESP32-C61 — 16 MB flash, 2 MB PSRAM

| Profile id | Device | Display | Controller | Inputs | Frontlight | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `onepage` | OnePage Reader | 800×480 | SSD1677 | 4-key ADC ladder + 3 side keys | Needs confirmation | `upstream-documented`; open-hardware DIY; env `onepage` |

### Boards CrossPoint does not fully support yet

M5Paper v1.1 and LilyGo T5 E-Paper S3 Pro Lite appear on the devices page as not fully supported. Metalio E-Ink 4 Plus is listed there as well. inkslate adds a profile when CrossPoint ships the board.

## Gray levels

Host dithering uses `Device.gray_levels` when that override is set. Otherwise it uses this palette table, keyed by `profile_id` and `panel_variant`. The values below are reference entries from Free-Ink SDK notes. They are not inkslate hardware measurements until Step 0 records them on a unit.

| Profile | Controller | Gray levels (black → white) | Notes |
| --- | --- | --- | --- |
| `xteink-x4-pro` | SSD1677 | 0 / 89 / 204 / 255 | SDK measured table. Other SSD1677 boards are not measured |
| `xteink-x4-pro`, `xteink-x4c` | UC8279 | 0 / 43 / 125 / 255 | SDK measured table; inverse ghosting reported in CrossPoint [#4154](https://github.com/crosspoint-reader/crosspoint-reader/issues/4154) |
| `xteink-x4-pro`, `xteink-x4c` | UC8179 | 0 / 60 / 179 / 255 | SDK measured table |
| `eego-a4` | UC8279C | 0 / 87 / 168 / 255 | SDK measured table |
| `boox-picco` | SSD2677 | 0 / 92 / 199 / 255 | SDK measured table, panel SE0400NQW47. The Sticky’s glass on the same driver is not measured |
| Any other pair | Any | 0 / 85 / 170 / 255 | Default until that panel is measured |

The SDK drivers return measured levels per board, not per controller alone. `Ssd1677Driver` returns `0/89/204/255` only on the X4 Pro. `Ssd2677Driver` returns `0/92/199/255` on the Picco and even spacing on the Sticky. The host table therefore keys on `profile_id` and `panel_variant`. These defaults are the Free-Ink SDK driver’s hardcoded `display.imageGrayLevels()` values, listed in `docs/measuring-gray-levels.md`. A per-unit `Device.gray_levels` override comes from photographing the four-band gray chart and running `tools/gray-levels/gray_levels.py`. SSD1683 (Paper Mono) and other unmeasured panels stay on even spacing until that measurement. Those values are the host-side perceptual model. The served BMP still uses the native palette `0/85/170/255`.

One X4 Pro that probes as UC8279 did not match its table entry. A phone photo of a four-band chart on 2026-12-21 put its grays near `0/100/220/255`, closer to the SSD1677 entry than to `0/43/125/255`. An image dithered with the table came out washed out on that unit; dithered with the measured levels it matched the source. Fine checkerboards of two neighbouring levels photographed close to the midpoint of the pair. The reading is rough, about ±15, from one unit under warm light, and was not taken with the SDK's `gray_levels.py`, so the table is unchanged. Set a unit's own levels with `inkslate device set-gray-levels`.

## Xteink X4 Pro — reference profile

The X4 Pro is the first detailed bring-up target. It is not the only supported device.

### SoC and memory

| Item | Value | Status |
| --- | --- | --- |
| SoC | ESP32-S3 (`esp32-s3-devkitc1-n16r8`, env `x4pro`) | `upstream-documented` |
| CPU | Dual-core, 240 MHz | `upstream-documented` |
| Radio | 2.4 GHz Wi-Fi, BLE | `upstream-documented` |
| Flash | 16 MB | `upstream-documented` |
| PSRAM | 8 MB | `upstream-documented` |
| Board flag | `-DFREEINK_DEVICE_X4PRO=1` | `upstream-documented` |

USB data leaves the device through magnetic pogo pins and the USB-C adapter in the box. The reader has no USB-C receptacle on the body.

### Display

| Item | Value | Status |
| --- | --- | --- |
| Panel | 4.3" e-ink | `upstream-documented` |
| Logical portrait | 480×800 (3:5, 219 PPI) | `upstream-documented` |
| Native scan | 800×480 landscape | `upstream-documented` |
| Grayscale | 4-level (2-bit) | `upstream-documented` |
| 1-bit framebuffer | 48 KB | `upstream-documented` |

CrossPoint’s `GfxRenderer` drives the panel as 480×800 portrait by default. Landscape dock layouts are composed at 800×480 on the host. Step 0 confirmed on one unit that a 480×800 portrait sleep BMP displays upright. Landscape rotation is not tested yet.

`Free-Ink/freeink-sdk` probes SSD1677, UC8279, or UC8179 at boot. Record the probed controller as that unit’s `Device.panel_variant`. The default X4 Pro reference preset is SSD1677. UC8279 units need a more aggressive full-refresh cadence. The unit used for Step 0 probed as UC8279.

The served frame must be a native-palette BMP at the exact sleep-screen size, with **Sleep Screen Cover Filter** set to **None**. The upstream rules behind that are in [decisions](decisions.md#gray-levels-and-cover-filter). Dithering levels come from the [gray-level table](#gray-levels).

Docked readers often stay on USB power. CrossPoint 2.1.0 `SleepActivity.cpp` calls `display.refreshVcom()` when USB is connected. `PanelDriver::refreshVcom()` adds about 9 seconds only on UC8179, UC8279, and UC8279C. It is a no-op on SSD1677, SSD2677, and SSD1683. Setup notes mention the delay only for those UC panels.

### Controls and I/O

| Control | Detail |
| --- | --- |
| Touch | GT911 capacitive digitizer |
| Home | Front capacitive Home pad. Prefer long-press in dock UX |
| Page L / R | Side buttons, GPIO0 / GPIO7 |
| Power | Side button, GPIO3. Double-click toggles the frontlight |
| Reset | Top pinhole |

Phase 2 dock mapping on this profile: side buttons previous/next frame; long-press Home returns to the reader; double-click Power toggles the frontlight. Other profiles substitute the keys listed in their `inputs`.

### Frontlight

Dual warm/cool PWM: GPIO8 cool, GPIO9 warm.

### Power and dock

| Item | Value |
| --- | --- |
| Battery | 1100 mAh |
| Fuel gauge | CW2017 |
| RTC | BM8563, I2C `0x51` |
| Storage | microSD, SDMMC (1-bit) |
| Dock / charge | Magnetic pogo-pin USB-C adapter |
| `power_detect` | `stat` on GPIO21 |

There is no confirmed VBUS-detect pin. GPIO21 STAT is active-high while charging. Charge termination at 100% may read as unplugged ([#4454](https://github.com/crosspoint-reader/crosspoint-reader/pull/4454)). Confirm on the unit before Phase 2 wake logic depends on it.

Sleep-plugin fetches require battery ≥ 20% on current CrossPoint firmware.

## CrossPoint Reader (latest stable release forward)

| Item | Value |
| --- | --- |
| Firmware | [crosspoint-reader/crosspoint-reader](https://github.com/crosspoint-reader/crosspoint-reader) |
| SDK | [Free-Ink/freeink-sdk](https://github.com/Free-Ink/freeink-sdk) |
| License | GPL-3.0 |
| Language | Arduino / PlatformIO C++ (`-std=gnu++2a`) |
| Renderer | `GfxRenderer` |
| Activity stack | `ActivityManager`, including `preventAutoSleep()` |
| Firmware baseline | Latest stable CrossPoint release, and later stable releases |
| Build environments | Per-board (`default` for X3/X4, `x4pro`, `x4c`, `sticky`, `papermono`, `metalio_eink4`, `eego_a4`, `picco`, `ws397`, `onepage`) |
| Nightly / newer builds | Used only when a specific upcoming feature requires them (`dessen` runtime in PR #4559, or a device target not yet in stable) |
| Simulators | [`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) and [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verify C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. Simulator success does not mark a profile `hardware-verified` |

C3 firmware notes ~380 KB usable RAM. That is why inkslate keeps rendering on the host.

### On-device HTTP server

Available in File Transfer or Calibre Wireless mode (`crosspoint.local` when mDNS works):

| Surface | Detail |
| --- | --- |
| HTTP | Port 80, including `/api/status`, `/upload`, file manager, settings |
| WebSocket upload | Port 81 |
| WebDAV | Port 80, `PUT` supported |
| UDP discovery | Port 8134, payload `hello` |

`GET /api/status` reports firmware version, IP, STA/AP mode, RSSI, free heap, and uptime. The dock pull path does not require this server to be reachable from the host; the device initiates the Funnel GET.

### SD-card plugin system

Documented upstream in `docs/sd-plugins.md` and `docs/plugin-events.md`.

Plugin roots, first match wins: `/.crosspoint/plugins`, `/plugins`, `/.plugins`.

Discovery requires **Settings → Connectivity → Plugins** enabled. Fresh installs default that setting to Disabled.

Phase 0 uses an events-only `device.json`:

- `sleep.enter` fires when the device begins deep sleep.
- A handler may `download` a URL straight to an absolute SD path.
- Download cap: 1 MB, streamed, never fully buffered in RAM.
- Destination `/sleep.bmp` is the CUSTOM sleep image path.
- Battery must be at least 20%.
- Wi-Fi join deadline: 10 seconds.
- Sleep drain budget: 15 seconds cooperative window, four HTTP operations shared across plugins.
- Plugin downloads go through `src/util/PluginHttp.cpp`, which calls `setInsecure()` because no CA bundle ships. The pull is unverified HTTPS plus a bearer token. The limits and mitigations are in [the TLS trade-off](decisions.md#tls-trade-off).
- Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, so the fetched `/sleep.bmp` appears on that same sleep. Step 0 confirmed that on an X4 Pro (2026-12-21).
- An X4 Pro on the 2026-12-20 nightly drew a 1-bit BMP at the sleep-screen size directly, as it does a 2-bit one.
- Sleep images take the fast path only as a native-palette BMP at the exact sleep-screen size. Setup uses **Sleep Screen Cover Filter: None** and **Quick Resume on Auto-Sleep: off**.
- CrossPoint reloads plugin subscriptions at boot, when the Plugins setting is switched, when the Plugins screen is opened, after a Plugin Hub install, and when a web-transfer session ends. Leaving USB drive mode restarts the reader. So a plugin copied to the card is picked up without a manual restart; if the first sleep does not pull, open the Plugins screen once. This list is read from CrossPoint source (`develop` at `1ecda606`); only the USB path has been seen on hardware.
- Step 0 ran on the CrossPoint nightly of 2026-12-20. Nothing in the plugin, sleep, bitmap, or HTTP code differs between that build and 2.1.0, so 2.1.0 is the minimum firmware for everything Step 0 used.
- A pull that fails is replayed on the next sleep, ahead of the new one. The host can see two requests from one sleep after an outage.
- A failed delivery stays queued in the plugin outbox and is replayed on later sleeps and Wi-Fi connects, inside the same four-operation budget.
- Inactivity auto-sleep runs the same sleep drain as a manual sleep. Deep sleep wakes only on the power button; stock CrossPoint has no timer wake.
- On UC8179, UC8279, and UC8279C, USB power adds about 9 seconds on sleep for panel calibration. SSD1677, SSD2677, and SSD1683 skip that delay.

The same plugin contract applies to every CrossPoint board that ships the SD plugin surfaces in the latest stable release. Confirm plugin availability on each new profile during verification. A board that appears only in a newer CrossPoint build gets a profile after that target is usable.

### Upstream scope

CrossPoint [`SCOPE.md`](https://github.com/crosspoint-reader/crosspoint-reader/blob/develop/SCOPE.md) keeps the firmware focused on reading. Active connectivity, dashboards, and new core network protocols are out of scope. Closed examples include #408, #1083, #1555, #3588, and #4725.

[`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is a sandboxed RISC-V app runtime for CrossPoint Reader. The name is the Free-Ink project name. CrossPoint merged the integration into its `develop` branch on 2026-12-25 ([#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559)). No stable release includes it yet: 2.1.0 does not. Phase 2 ships the live dock as a `dessen` `.bin` in `/plugins/`. inkslate does not fork CrossPoint firmware for that phase.

### Lyra theme (aesthetic reference)

Dock layouts should feel at home next to CrossPoint’s Lyra theme. Scale the metrics to the active profile instead of treating 480×800 as universal:

- Header band proportional to panel height (84 px on the X4 Pro reference)
- 3 px underline
- Row heights that remain tappable or glanceable at the profile’s PPI
- 6 px corner radius
- Noto Sans and Ubuntu fonts

These are composition guides for host-rendered frames. Phase 0–1 do not load Lyra assets onto the device.

## Implications for inkslate

1. Ship Phase 0–1 on stock CrossPoint Reader (latest stable release forward) + SD plugin + host BMP for every CrossPoint board.
2. Drive raster size from `DeviceProfile`. Dither with `Device.gray_levels` or the perceptual table keyed by `profile_id` and `panel_variant`, then encode a native-palette 2-bit BMP.
3. Use the SDK palette table for the probed controller. Store a per-unit override only after a gray-chart measurement: `inkslate set-chart` renders the four bands, and `gray_levels.py` or a photo gives the levels for `inkslate device set-gray-levels`. Rotate 90° only when `Device.orientation` differs from `sleep_screen_size`.
4. Keep the pull endpoint read-only, scoped to one device’s latest frame, and revocable per device. Keep secrets off the frame. See [the TLS trade-off](decisions.md#tls-trade-off).
5. Prefer a `dessen` `/plugins/` app for the Phase 2 live dock. Confirm timer-wake, stay-awake or periodic wake while docked, and 4-level grayscale drawing before depending on them.
6. Do not maintain a CrossPoint firmware fork for Phases 0–1. A Phase 2 fork fallback requires an ADR.
