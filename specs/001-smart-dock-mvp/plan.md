# Implementation Plan: Smart Dock MVP

**Branch**: `001-smart-dock-mvp` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

## Summary

Build a host renderer that emits BMPs for a registered `Device`, a CrossPoint SD plugin that downloads `/sleep.bmp` at `sleep.enter`, a token-gated Funnel pull URL, and a tailnet CLI plus streamable-HTTP MCP server. Readers stay on CrossPoint Reader (latest stable release forward) for the entire MVP. The X4 Pro is the first reference profile, with SSD1677 as the default panel preset; the pipeline is device-driven.

## Technical context

**Language/Version**: Rust, one self-contained binary for macOS, Linux, Raspberry Pi, and Windows. Firmware side is declarative JSON on the SD card.  
**Primary Dependencies**: Tailscale (`serve`, `funnel`); `clap` CLI; `axum` / `tokio` dual-listener HTTP; MCP streamable HTTP; `image` and `fontdue` with bundled Noto Sans; dedicated 2-bit BMP encoder.  
**Storage**: Host filesystem frame store with one slot per registered `Device`, a `DeviceProfile` registry, and a `Device` registry. Device SD: `/sleep.bmp` and `/plugins/inkslate/`.  
**Testing**: `cargo-nextest`. Host unit tests for profile dimensions, dither/BMP, and token gate; contract tests for Funnel GET; on-device sleep pull.  
**Target Platform**: macOS, Linux, Raspberry Pi, or Windows host on a tailnet; any CrossPoint Reader stable device, with X4 Pro as the first bring-up profile.  
**Project Type**: Host service + CLI + SD plugin assets.  
**Performance Goals**: Render a dock frame in time for operator use (seconds, not milliseconds). Device download must finish inside the firmware sleep budget (15 s cooperative window after join).  
**Constraints**: BMP ≤ 1 MB; size from `DeviceProfile`; dither with `Device.gray_levels` or the perceptual table keyed by `profile_id` and `panel_variant`; serve a 2-bit native-palette BMP; calibrated grayscale default; Funnel on HTTPS 443, separate from MCP `serve` on HTTPS 8443; MCP private; no firmware fork for the MVP; no hardcoded 480×800.  
**Scale/Scope**: One frame slot per registered reader, including two units of the same model; profiles for the CrossPoint matrix; five layouts; orientations declared by each profile.

### Host stack

**Selected stack:** Rust. One self-contained binary for macOS, Linux, Raspberry Pi, and Windows. The choice aligns with `Free-Ink/dessen-apps` and `dessen-cli`.

| Surface | Crate |
| --- | --- |
| CLI | `clap` |
| Dual-listener HTTP server and MCP | `axum` / `tokio` |
| Raster | An 8-bit gray canvas in `inkslate-render`. Layouts need only flat fills and text, so no vector library is used |
| Fonts | `fontdue`, with Noto Sans (Medium, SemiBold, Bold) bundled so every host draws the same frame |
| Image decode | `image` |
| Frame encoding | Dedicated 2-bit BMP encoder with native palette `0/85/170/255` |

`T010` scaffolds the Cargo workspace before the device CLI (`T032`) and M2 (`T025`).

## Constitution check

| Principle | MVP compliance |
| --- | --- |
| I. E-ink physics | Still snapshot frames with one payload-age stamp on widget and status layouts; artwork may omit the stamp; dither with perceptual `gray_levels`; serve a 2-bit native-palette BMP at `sleep_screen_size`; rotate only when orientation differs from that size; 1-bit optional |
| II. Thin device, smart host | Full layout composition stays on the host; device downloads BMP; C3 boards included |
| III. Remote-first | Funnel bearer-token GET on HTTPS 443; tailnet MCP/CLI on serve port 8443; separate local listeners; device and token management are CLI-only; Phase 1 uses unverified HTTPS plus a high-entropy token |
| IV. Upstream hygiene | SD plugin on CrossPoint stable; no firmware fork in the MVP. Phase 2 prefers a `dessen` `/plugins/` app, with a documented fork fallback only through an ADR |
| V. Spec-driven | This directory contains spec, plan, tasks. The host stack is locked to Rust before `T010` and before M1 kickoff |
| VI. Device profiles and devices | Renderer, layouts, CLI, and MCP resolve optional `device_id` to a registered `Device` and its `DeviceProfile`, defaulting to the single `is_primary` device |

**Gate:** Pass. No constitution violations. The Rust stack keeps rendering on the host and does not hardcode one panel size.

## Project structure

Documentation for this feature:

```text
specs/001-smart-dock-mvp/spec.md
specs/001-smart-dock-mvp/plan.md
specs/001-smart-dock-mvp/tasks.md
```

Source layout:

```text
Cargo.toml                Rust workspace
crates/inkslate-core/     profiles, devices, pull tokens, data directory
crates/inkslate-cli/      operator CLI (`clap`)
crates/inkslate-server/   frame GET, MCP, axum/tokio listeners
crates/inkslate-render/   layouts, raster, dither, 2-bit BMP
profiles/                 DeviceProfile registry (no secrets)
testdata/                 palettes and golden BMPs
plugins/inkslate/         SD plugin copied to the reader
plugins/inkslate/manifest.json
plugins/inkslate/device.json
plugins/inkslate/config.example.json
plugins/inkslate/README.md
```

Runtime state lives outside the repository, in one host data directory (`INKSLATE_DATA_DIR`, defaulting to the platform’s per-user data location). That directory holds the registered `Device` records with their pull tokens, the per-device frame and playlist store, and the media directory. None of it is committed. The repository `.gitignore` also excludes `plugins/inkslate/config.json`.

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
  "sleep_screen_size": { "width": 480, "height": 800 },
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

`Device.orientation` is one of `portrait`, `landscape-cw`, or `landscape-ccw`. `portrait` uses the profile’s `orientations.portrait` size. Both landscape values use `orientations.landscape`; they differ only in rotation direction.

Optional `gray_levels` on `Device` overrides the palette table for that unit. Omit it to use the table keyed by `profile_id` and `panel_variant`.

`width` and `height` are the default orientation. Render calls may override orientation; the engine then uses `orientations`. Unknown `device_id` values fail closed. A missing `device_id` uses the primary registered device.

Seed all 11 starter profiles from `docs/hardware-and-firmware.md`, each marked `upstream-documented`. X4 Pro supports `ssd1677`, `uc8179`, and `uc8279`; the default reference preset is `ssd1677`. Store the probed controller on `Device.panel_variant`. Default palette-table values are the SDK driver’s hardcoded `display.imageGrayLevels()` levels for that controller. A per-unit override comes from the gray-chart measurement in `freeink-sdk` `docs/measuring-gray-levels.md`. Those values are the host dithering model. The served BMP uses native palette `0/85/170/255`.

### Step 0 checks

Step 0 confirms same-sleep display, the 2-bit fast path, and the Funnel pull on hardware. The steps are `T000a`–`T000c` in [`tasks.md`](./tasks.md#step-0--hardware-spike).

Compose at the logical orientation size. Rotate 90° into `sleep_screen_size` only when `Device.orientation` differs from that size. `landscape-cw` and `landscape-ccw` set the rotation direction.

## HTTP / BMP contract

Inspired by TRMNL BYOS (device wakes, requests a display image, draws a BMP), adapted to CrossPoint’s plugin download.

### Public Funnel (device pull)

```http
GET /d/{device_id}/frame.bmp HTTP/1.1
Authorization: Bearer {pull_token}
Host: <funnel-host>
```

The bearer token in the `Authorization` header is the device pull credential. Do not put the token in the path or in a query string, so it never appears in URL-shaped logs. CrossPoint 2.1.0 `download` handlers accept `headers` and substitute `{cfg.KEY}` in them (`src/util/PluginEvents.cpp`).

The pull token maps to one registered `Device`. The host serves that device’s frame slot. Two readers of the same model use different tokens and different frames.

**Success**

- Status `200`
- `Content-Type: image/bmp`
- Body: uncompressed 2-bit BMP, or indexed BMP with palette `0/85/170/255`, at the sleep-screen size after any landscape-to-portrait rotation, ≤ 1 MB
- `ETag` or `X-Inkslate-Hash`: content hash
- `X-Inkslate-Rendered-At`: RFC 3339 timestamp
- `X-Inkslate-Device`: device id
- `X-Inkslate-Profile`: profile id

**Failure**

- Missing or invalid token, or an unknown `device_id`: `401`, empty body. The two cases are indistinguishable, so the listener does not reveal which device ids exist
- More than the configured number of requests per minute from one address: `429`, empty body
- No frame rendered yet: `200` with a placeholder frame at the device’s sleep-screen size. A non-2xx answer would leave `sleep.enter` queued in the plugin outbox and replay it on later drains
- Methods other than `GET`/`HEAD`: `405`

The public listener serves the frame and nothing else. Device status is available only on the tailnet, through `dock_status` and the CLI.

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
        "url": "{cfg.server}/d/{cfg.device_id}/frame.bmp",
        "headers": { "Authorization": "Bearer {cfg.token}" },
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
5. Leave USB drive mode, which restarts the reader and loads the plugin. If the card was written another way and the first sleep does not pull, open the Plugins screen once.
6. Set sleep screen mode to CUSTOM so `/sleep.bmp` is shown.
7. Set **Sleep Screen Cover Filter** to **None**.
8. Turn **Quick Resume on Auto-Sleep** off. With it on, an inactivity sleep keeps the last screen and skips `/sleep.bmp`.
9. Sleep once on the target Wi-Fi and confirm the frame appears on that same sleep.
10. If the probed panel is UC8179, UC8279, or UC8279C and the reader stays on USB power, expect about 9 extra seconds on sleep while CrossPoint calibrates the panel. SSD1677, SSD2677, and SSD1683 skip that delay.

Plugin folder name `inkslate` is within the 23-byte event subscription limit.

## MCP tool schemas

Transport: streamable HTTP on the tailnet, published with `tailscale serve` on HTTPS 8443. Every tool accepts optional `device_id` and defaults to the primary registered device. Full schemas and per-layout payloads are in [`spec.md`](./spec.md#mcp-tool-schemas).

MCP tools: `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_list_devices`. [Spec 004](../004-agent-approvals/plan.md) adds `dock_ask`, `dock_answer`, and `dock_withdraw`, and [spec 005](../005-frame-deck/plan.md) adds `dock_deck`. `dock_set_layout` sets `command`, `focus`, `agent_feed`, and `media`. `dock_set_image` is one atomic image call: exactly one of `file_path` or `image_base64`, expressed with JSON Schema `oneOf`, plus presentation, caption, title, and `show_stamp`. `file_path` and `artwork_path` must resolve inside one configured host media directory after canonicalization. Paths with `..` or symlinks that escape that root are rejected. Inline images and `artwork_base64` are capped at 10 MB. `dock_playlist` layout entries use the same layout enum. Playlist image entries accept `image_base64`, `presentation`, `caption`, and `title` the same way `dock_set_image` does. The daemon does not fetch URLs or generate images.

Device and token management is CLI-only: `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, `inkslate device rotate-token`. `dock_list_devices` is read-only and returns no pull tokens.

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
  "rendered_at": "2026-12-20T14:40:00Z",
  "data_updated_at": "2026-12-20T14:32:00Z",
  "show_stamp": true
}
```

### Layout payloads

- `command`: `{ "up_next": { "title", "detail" }, "feeds": [{ "name", "detail", "badge" }] }` with at most three feeds. The renderer draws the stamp once.
- `focus`: `{ "session", "target", "progress" }`, with optional `sessions`, `next`, `starts`, and `ends`. The two times are `HH:MM` on a 24-hour clock, added by [spec 003](../003-one-design/spec.md).
- `agent_feed`: `{ "items": [{ "sender", "timestamp", "summary" }] }`.
- `media`: `{ "title", "artist", "album", "source", "artwork_base64"?, "artwork_path"?, "progress_sec", "duration_sec", "is_playing" }`. A host script pushes this on track change. The Phase 1 snapshot shows `LAST PLAYED` without a progress bar. The reader displays that frame on its next `sleep.enter`.

### `dock_set_layout`

Input: `{ "device_id"?, "layout", "orientation"?, "mode"?, "payload" }`. `payload` matches the layout schema. Output: the shared render result.

### `dock_set_image`

Input: exactly one of `file_path` or `image_base64`. Inline bytes require `media_type` and are rejected above 10 MB. Also `presentation` (`gallery`, `framed`, or `captioned`), optional `title` and `caption`, and `show_stamp` defaulting to false. Output: the shared render result with `layout` `image`.

### `dock_playlist`

Input: `{ "device_id"?, "action": "get" | "set" | "advance", "interval_seconds"?, "entries"? }`. A host-side scheduler tick on the daemon renders the next entry into the device frame slot when the interval elapses. `advance` does that immediately. The reader `GET /d/{device_id}/frame.bmp` stays read-only and idempotent.

Output: `{ "device_id", "index", "interval_seconds", "entries", "frame" }`.

### `dock_status`

Input: `{ "device_id"? }`. Output: device id, profile id, layout, orientation, mode, panel variant, hash, `rendered_at`, `show_stamp`, playlist index, and last Funnel GET time and outcome. No pull token.

### `dock_list_devices`

Input: `{}`. Output: an array of `{ "device_id", "profile_id", "panel_variant", "orientation", "is_primary" }`. Read-only. No pull tokens.

The device picks up a new frame on the next `sleep.enter`. Host writes update the frame store; they do not push to the reader.

## Security model

- Generate a high-entropy Funnel token per registered device. Store it in host config and that device’s `config.json`.
- Compare tokens in constant time.
- Never log the `Authorization` header. Request paths carry no secret.
- Funnel listener serves only frame GET/HEAD. It reads no files chosen by the request and answers every other path with `404`.
- Rate-limit the Funnel listener per client address. Public hostnames are probed by scanners within seconds of going live.
- Bind the frame listener to localhost only, so Funnel is the sole way in.
- MCP bind address is localhost; `tailscale serve --https=8443` publishes it to the tailnet. Publish the BMP listener with `tailscale funnel --https=443`. Do not funnel the MCP port.
- The pull is unverified HTTPS plus a bearer token. The limits and mitigations are in [the TLS trade-off](../../docs/decisions.md#tls-trade-off). Keep the endpoint read-only, scoped to one device’s latest frame, and revocable per device.
- Reject BMP responses that exceed 1 MB at publish time.
- Example configs and docs use placeholders only.

## Dither pipeline

1. Load the registered `Device`, its `DeviceProfile`, and orientation; set raster size from the profile.
2. Rasterize or decode source to RGB at that size.
3. Convert to grayscale.
4. If `mono1`: threshold to 1-bit, encode BMP, done.
5. If `gray4`: map text, rules, and fills straight to the four native levels with no dithering. Dither image regions toward `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`, with ordered dither or Floyd–Steinberg.
6. Encode a 2-bit BMP with native levels `0/85/170/255`. If the logical orientation size differs from `sleep_screen_size`, rotate 90° in the direction given by `landscape-cw` or `landscape-ccw`. Confirm the 1 MB cap.
7. Atomically replace the frame store file (write temp, rename).

The palette table is keyed by `profile_id` and `panel_variant`. Its one copy lives in [`docs/hardware-and-firmware.md`](../../docs/hardware-and-firmware.md#gray-levels), and the renderer’s built-in table must match it. The BMP palette stays `0/85/170/255`. A unit that needs its own levels stores a gray-chart measurement on `Device.gray_levels`.

[`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) and [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verify C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. Simulator success does not mark a profile `hardware-verified`.

## Complexity tracking

No constitution violations. Phase 2 `dessen` app work is absent from this MVP plan.
