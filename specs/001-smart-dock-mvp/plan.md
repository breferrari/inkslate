# Implementation Plan: Smart Dock MVP

**Branch**: `001-smart-dock-mvp` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

## Summary

Build a host renderer that emits BMPs for a registered `Device`, a CrossPoint SD plugin that downloads `/sleep.bmp` at `sleep.enter`, a token-gated Funnel pull URL, and a tailnet CLI plus streamable-HTTP MCP server. Readers stay on CrossPoint Reader (latest stable release forward) for the entire MVP. The X4 Pro is the first reference profile, with SSD1677 as the default panel preset; the pipeline is device-driven.

## Technical context

**Language/Version**: Host TBD at implementation start; candidates below. Firmware side is declarative JSON on the SD card.  
**Primary Dependencies**: Tailscale (`serve`, `funnel`); HTTP server; HTML/SVG rasterizer or equivalent; image dither/BMP encoder; MCP streamable HTTP.  
**Storage**: Host filesystem frame store with one slot per registered `Device`, a `DeviceProfile` registry, and a `Device` registry. Device SD: `/sleep.bmp` and `/plugins/inkslate/`.  
**Testing**: Host unit tests for profile dimensions, dither/BMP, and token gate; contract tests for Funnel GET; on-device sleep pull.  
**Target Platform**: Linux host on a tailnet; any CrossPoint Reader stable device, with X4 Pro as the first bring-up profile.  
**Project Type**: Host service + CLI + SD plugin assets.  
**Performance Goals**: Render a dock frame in time for operator use (seconds, not milliseconds). Device download must finish inside the firmware sleep budget (15 s cooperative window after join).  
**Constraints**: BMP ≤ 1 MB; size from `DeviceProfile`; palette from `Device.gray_levels` or the table keyed by `panel_variant`; calibrated grayscale default; Funnel on HTTPS 443, separate from MCP `serve` on HTTPS 8443; MCP private; no firmware fork; no hardcoded 480×800.  
**Scale/Scope**: One frame slot per registered reader, including two units of the same model; profiles for the CrossPoint matrix; four layouts; orientations declared by each profile.

### Host server stack options

Pick one stack before M1 kickoff and record the choice in this plan. All three can satisfy the contracts.

| Option | Fit | Trade-off |
| --- | --- | --- |
| Python (FastAPI) + Playwright or Cairo/Pillow | Fast to stand up HTML layouts and dither | Extra browser runtime if Playwright is used |
| Node.js (Fastify) + Playwright + sharp | Strong HTML/CSS layout fidelity | Node toolchain on the host |
| Go (`net/http`) + headless Chrome + image libs | Single binary, easy Tailscale sidecar | Heavier layout work unless HTML is pre-rasterized |

**Decision rule:** prefer the stack that can (1) rasterize HTML/SVG to the active profile’s pixel size, (2) apply palette dither, (3) serve two HTTP listeners on two local ports (private MCP, public frame GET), and (4) ship a CLI. Record the selected option here before M1 kickoff.

**Selected stack:** _pending Decision Gate, before Phase 0 renderer work (`T010`), and before M1 kickoff_

## Constitution check

| Principle | MVP compliance |
| --- | --- |
| I. E-ink physics | Still snapshot frames with one `MMM DD · HH:MM` stamp on widget and status layouts; artwork may omit the stamp; dither from `Device.gray_levels` or the `panel_variant` palette, emitting driver levels; 1-bit optional; sleep-cadence updates; profile dimensions |
| II. Thin device, smart host | Full layout composition stays on the host; device downloads BMP; C3 boards included |
| III. Remote-first | Funnel path-token GET on HTTPS 443; tailnet MCP/CLI on serve port 8443; separate local listeners; device and token management are CLI-only; Phase 1 uses unverified HTTPS plus a high-entropy token |
| IV. Upstream hygiene | SD plugin on CrossPoint stable; no inkslate firmware fork in MVP. Phase 2 prefers a `dessen` `/plugins/` app |
| V. Spec-driven | This directory contains spec, plan, tasks. Stack Decision Gate is locked before `T010` and before M1 kickoff |
| VI. Device profiles and devices | Renderer, layouts, CLI, and MCP resolve optional `device_id` to a registered `Device` and its `DeviceProfile`, defaulting to the single `is_primary` device |

**Gate:** Pass. No constitution violations. Re-check after stack selection if a dependency would push rendering onto the device or hardcode one panel size.

## Project structure

Documentation for this feature:

```text
specs/001-smart-dock-mvp/spec.md
specs/001-smart-dock-mvp/plan.md
specs/001-smart-dock-mvp/tasks.md
```

Proposed source layout (created during implementation, not in the docs-only init):

```text
host/cli/                 operator CLI
host/server/              frame GET and MCP
host/profiles/            DeviceProfile registry
host/devices/             registered Device records
host/render/              layouts, raster, dither, BMP
host/store/               per-device frame and playlist state
host/testdata/            palettes and golden BMPs
plugins/inkslate/         SD plugin copied to the reader
plugins/inkslate/manifest.json
plugins/inkslate/device.json
plugins/inkslate/config.example.json
plugins/inkslate/README.md
```

**Structure decision:** keep host code, profiles, and the SD plugin in this repository. Do not vendor CrossPoint firmware for the MVP.

## DeviceProfile and Device schemas

```json
{
  "id": "xteink-x4-pro",
  "name": "Xteink X4 Pro",
  "mcu": "esp32-s3",
  "has_psram": true,
  "width": 480,
  "height": 800,
  "orientations": {
    "portrait": { "width": 480, "height": 800 },
    "landscape": { "width": 800, "height": 480 }
  },
  "panel_controllers": ["ssd1677", "uc8179", "uc8279"],
  "default_panel_variant": "ssd1677",
  "inputs": {
    "touch": true,
    "tilt": false,
    "keys": ["page_left", "page_right", "home", "power"]
  },
  "has_frontlight": true,
  "has_rtc": true,
  "power_detect": "stat",
  "verification_status": "upstream-documented"
}
```

`verification_status` is `upstream-documented` when fields come from CrossPoint source or docs. It becomes `hardware-verified` only after physical-device testing in Step 0 / M0. Simulator or QEMU success does not change that label.

```json
{
  "device_id": "desk-x4-pro",
  "profile_id": "xteink-x4-pro",
  "panel_variant": "ssd1677",
  "orientation": "portrait",
  "is_primary": true,
  "pull_token": "replace-me"
}
```

Optional `gray_levels` on `Device` overrides the palette table for that unit. Omit it to use the table keyed by `panel_variant`.

`width` and `height` are the default orientation. Render calls may override orientation; the engine then uses `orientations`. Unknown `device_id` values fail closed. A missing `device_id` uses the primary registered device.

Seed all 11 starter profiles from `docs/hardware-and-firmware.md`, each marked `upstream-documented`. X4 Pro supports `ssd1677`, `uc8179`, and `uc8279`; the default reference preset is `ssd1677`. Store the probed controller on `Device.panel_variant`. Palette-table values stay unconfirmed until Step 0 records the panel driver’s exact four gray levels. The host emits those driver levels so firmware re-dithering is a no-op.

### Step 0 checks

Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, so the fetched `/sleep.bmp` appears on that same sleep. Step 0 confirms that on hardware.

- Confirm the same-sleep display on a unit.
- Confirm the driver’s four gray levels and set **Sleep Screen Cover Filter** to **None**.
- Confirm the plugin pull over Tailscale Funnel HTTPS 443. Upstream `src/util/PluginEvents.cpp` downloads through `src/util/PluginHttp.cpp`, which calls `setInsecure()` because no CA bundle ships.

## HTTP / BMP contract

Inspired by TRMNL BYOS (device wakes, requests a display image, draws a BMP), adapted to CrossPoint’s plugin download.

### Public Funnel (device pull)

```http
GET /d/{device_id}/{token}/frame.bmp HTTP/1.1
Host: <funnel-host>
```

The path token is the device pull credential. Do not put the token in a query string.

The pull token maps to one registered `Device`. The host serves that device’s frame slot. Two readers of the same model use different tokens and different frames.

**Success**

- Status `200`
- `Content-Type: image/bmp`
- Body: uncompressed BMP at the registered device’s profile size, ≤ 1 MB
- `ETag` or `X-Inkslate-Hash`: content hash
- `X-Inkslate-Rendered-At`: RFC 3339 timestamp
- `X-Inkslate-Device`: device id
- `X-Inkslate-Profile`: profile id

**Failure**

- Missing/invalid token: `401`, empty body
- No frame rendered yet: `503`
- Methods other than `GET`/`HEAD`: `405`

Optional status document (still token-gated, still read-only):

```http
GET /d/{device_id}/{token}/status.json
```

```json
{
  "device_id": "desk-x4-pro",
  "profile_id": "xteink-x4-pro",
  "layout": "focus",
  "orientation": "portrait",
  "width": 480,
  "height": 800,
  "mode": "gray4",
  "panel_variant": "ssd1677",
  "hash": "…",
  "rendered_at": "2026-12-20T21:00:00Z"
}
```

Width and height in status come from the profile and orientation, not from constants. The Phase 0 plugin only needs the BMP URL. Status JSON is for operators and later firmware.

### Private host bind

- Frame origin server listens on localhost (example `127.0.0.1:8788`) and is published with `tailscale funnel --bg --https=443`.
- MCP listens on a separate localhost port (example `127.0.0.1:8787`) and is published with `tailscale serve --bg --https=8443` only.
- Serve and Funnel use separate HTTPS ports and separate local listeners. The BMP listener MUST NOT expose MCP routes. Funnel on 443 lets guest and corporate Wi-Fi networks that allow only outbound 443 reach the reader pull.

```bash
tailscale funnel --bg --https=443 http://127.0.0.1:8788
tailscale serve --bg --https=8443 http://127.0.0.1:8787
```

## SD plugin structure

Install path: `/plugins/inkslate/` (also valid: `/.crosspoint/plugins/inkslate/`, `/.plugins/inkslate/`).

The same plugin files install on every CrossPoint stable board that ships SD plugins.

### `manifest.json`

```json
{
  "title": "inkslate",
  "description": "Download the current dock frame to /sleep.bmp at sleep",
  "version": "0.1.0"
}
```

### `device.json`

Events-only manifest (no `browse.url`):

```json
{
  "title": "inkslate",
  "description": "Download the current dock frame to /sleep.bmp at sleep",
  "config": { "file": "config.json" },
  "events": {
    "sleep.enter": {
      "download": {
        "url": "{cfg.server}/d/{cfg.device_id}/{cfg.token}/frame.bmp",
        "dest": "/sleep.bmp"
      }
    }
  }
}
```

### `config.json` (on device, never committed with a real token)

```json
{
  "server": "https://inkslate.example.ts.net",
  "device_id": "desk-x4-pro",
  "token": "replace-me"
}
```

`config.example.json` in the repo uses the same keys with placeholders.

### Device setup checklist

1. Confirm CrossPoint Reader latest stable, or a later stable release.
2. Enable **Settings → Connectivity → Plugins**.
3. Copy `plugins/inkslate/` to `/plugins/inkslate/`.
4. Write `config.json` with the Funnel URL on HTTPS 443, that device’s `device_id`, and that device’s pull token.
5. Set sleep screen mode to CUSTOM so `/sleep.bmp` is shown.
6. Set **Sleep Screen Cover Filter** to **None** so sleep images dither to the panel driver’s four gray levels.
7. Sleep once on the target Wi-Fi and confirm the frame appears on that same sleep.

Plugin folder name `inkslate` is within the 23-byte event subscription limit.

## MCP tool schemas

Transport: streamable HTTP on the tailnet, published with `tailscale serve` on HTTPS 8443. Every tool accepts optional `device_id` and defaults to the primary registered device. Full schemas and per-layout payloads are in [`spec.md`](./spec.md#mcp-tool-schemas).

MCP tools: `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_list_devices`. `dock_set_layout` is the only structured layout write. `dock_set_image` takes a host path the caller already prepared. The daemon does not fetch URLs or generate images.

Device and token management is CLI-only: `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, `inkslate device rotate-token`. Exactly one device has `is_primary: true`. `dock_list_devices` is read-only and returns no pull tokens.

### Shared render result

```json
{
  "ok": true,
  "device_id": "desk-x4-pro",
  "profile_id": "xteink-x4-pro",
  "layout": "command",
  "orientation": "portrait",
  "mode": "gray4",
  "panel_variant": "ssd1677",
  "hash": "…",
  "width": 480,
  "height": 800,
  "rendered_at": "2026-12-20T14:32:00Z",
  "show_stamp": true
}
```

### Layout payloads

- `command`: `{ "up_next": { "title", "detail" }, "feeds": [{ "name", "detail", "badge" }] }` with at most three feeds. The renderer draws the stamp once.
- `focus`: `{ "session", "target", "progress" }`.
- `agent_feed`: `{ "items": [{ "sender", "timestamp", "summary" }] }`.
- `ai_art`: `{ "presentation": "gallery" | "caption", "caption": string | null }`. The image is pushed separately with `dock_set_image`.

### `dock_set_layout`

Input: `{ "device_id"?, "layout", "orientation"?, "mode"?, "payload" }`. `payload` matches the layout schema. Output: the shared render result.

### `dock_set_image`

Input: `{ "device_id"?, "path", "orientation"?, "mode"?, "fit"?, "show_stamp"? }`. `show_stamp` defaults to false. Output: the shared render result with `layout` `image`.

### `dock_playlist`

Input: `{ "device_id"?, "action": "get" | "set" | "advance", "interval_seconds"?, "entries"? }`. A host-side scheduler tick on the daemon renders the next entry into the device frame slot when the interval elapses. `advance` does that immediately. The reader `GET /d/{device_id}/{token}/frame.bmp` stays read-only and idempotent.

Output: `{ "device_id", "index", "interval_seconds", "entries", "frame" }`.

### `dock_status`

Input: `{ "device_id"? }`. Output: device id, profile id, layout, orientation, mode, panel variant, hash, `rendered_at`, `show_stamp`, playlist index, and last Funnel GET time and outcome. No pull token.

### `dock_list_devices`

Input: `{}`. Output: an array of `{ "device_id", "profile_id", "panel_variant", "orientation", "is_primary" }`. Read-only. No pull tokens.

The device picks up a new frame on the next `sleep.enter`. Host writes update the frame store; they do not push to the reader.

## Security model

- Generate a high-entropy Funnel token per registered device. Store it in host config and that device’s `config.json`.
- Compare tokens in constant time.
- Redact tokens in access logs (`/d/<device_id>/<redacted>/frame.bmp`).
- Funnel listener serves only frame GET/HEAD and optional status GET.
- MCP bind address is localhost; `tailscale serve --https=8443` publishes it to the tailnet. Publish the BMP listener with `tailscale funnel --https=443`. Do not funnel the MCP port.
- Plugin downloads use `src/util/PluginHttp.cpp`, which calls `setInsecure()` because no CA bundle ships. Phase 1 relies on unverified HTTPS plus a high-entropy path token. Keep the endpoint read-only, scoped to one device’s latest frame, and revocable per device. Frames stay free of secrets. Phase 2 may add HMAC-SHA256 verification of the frame payload with a shared secret. Verified TLS is not assumed.
- Reject BMP responses that exceed 1 MB at publish time.
- Example configs and docs use placeholders only.

## Dither pipeline

1. Load the registered `Device`, its `DeviceProfile`, and orientation; set raster size from the profile.
2. Rasterize or decode source to RGB at that size.
3. Convert to grayscale.
4. If `mono1`: threshold to 1-bit, encode BMP, done.
5. If `gray4`: map through `Device.gray_levels` when set, otherwise the palette table keyed by `Device.panel_variant`, then apply ordered dither (UI/text) or Floyd–Steinberg (art/photos).
6. Encode uncompressed BMP. Confirm size and dimensions against the profile and the 1 MB cap.
7. Atomically replace the frame store file (write temp, rename).

Palette table keyed by controller name. These values are reference entries pending Step 0 on an inkslate unit. Other controllers stay on the default spacing until a unit is checked:

| Controller / Panel variant | Levels |
| --- | --- |
| `ssd1677` | 0, 89, 204, 255 |
| `uc8279` | 0, 43, 125, 255 |
| `uc8179` | 0, 60, 179, 255 |
| `default` | 0, 85, 170, 255 |

Step 0 records the reference unit’s driver levels. The host emits those exact levels. The default X4 Pro reference preset is `ssd1677`. A unit whose panel differs from the table stores the override on `Device.gray_levels`.

[`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) and [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verify C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. Simulator success does not mark a profile `hardware-verified`.

## Complexity tracking

No constitution violations. Phase 2 `dessen` app work is absent from this MVP plan.
