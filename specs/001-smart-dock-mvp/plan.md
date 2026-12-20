# Implementation Plan: Smart Dock MVP

**Branch**: `001-smart-dock-mvp` | **Date**: 2026-12-20 | **Spec**: [spec.md](./spec.md)

## Summary

Build a host renderer that emits panel-calibrated BMPs, a Crosspoint SD plugin that downloads `/sleep.bmp` at `sleep.enter`, a token-gated Funnel pull URL, and a tailnet CLI plus streamable-HTTP MCP server. The X4 Pro stays on stock Crosspoint Nightly for the entire MVP.

## Technical context

**Language/Version**: Host TBD at implementation start; candidates below. Firmware side is declarative JSON on the SD card.  
**Primary Dependencies**: Tailscale (`serve`, `funnel`); HTTP server; HTML/SVG rasterizer or equivalent; image dither/BMP encoder; MCP streamable HTTP.  
**Storage**: Host filesystem frame store (current BMP + JSON metadata). Device SD: `/sleep.bmp` and `/plugins/inkslate/`.  
**Testing**: Host unit tests for dither/BMP dimensions and token gate; contract tests for Funnel GET; on-device sleep pull.  
**Target Platform**: Linux host on a tailnet; XTEINK X4 Pro with Crosspoint Nightly.  
**Project Type**: Host service + CLI + SD plugin assets.  
**Performance Goals**: Render a dock frame in time for operator use (seconds, not milliseconds). Device download must finish inside the firmware sleep budget (15 s cooperative window after join).  
**Constraints**: BMP ≤ 1 MB; 480×800 or 800×480; 4-level calibrated default; Funnel read-only; MCP private; no firmware fork.  
**Scale/Scope**: One device, one host, four layouts, two orientations.

### Host server stack options

Pick one stack at M1 kickoff and record the choice in this plan. All three can satisfy the contracts.

| Option | Fit | Trade-off |
| --- | --- | --- |
| Python (FastAPI) + Playwright or Cairo/Pillow | Fast to stand up HTML layouts and dither | Extra browser runtime if Playwright is used |
| Node.js (Fastify) + Playwright + sharp | Strong HTML/CSS layout fidelity | Node toolchain on the host |
| Go (`net/http`) + headless Chrome + image libs | Single binary, easy Tailscale sidecar | Heavier layout work unless HTML is pre-rasterized |

**Decision rule:** prefer the stack that can (1) rasterize HTML/SVG to exact pixel size, (2) apply palette dither, (3) serve two HTTP listeners or path mounts (private MCP, public frame GET), and (4) ship a CLI. Record the selected option here before M1 tasks close.

**Selected stack:** _pending M1 kickoff_

## Constitution check

| Principle | MVP compliance |
| --- | --- |
| I. E-ink physics | Still frames; 4-level calibrated dither default; 1-bit optional; sleep-cadence updates; UC8279 noted |
| II. Thin device, smart host | All render/MCP/CLI on host; device downloads BMP |
| III. Remote-first | Tailnet MCP/CLI; Funnel token GET; any Wi-Fi |
| IV. Upstream hygiene | SD plugin only; no fork in MVP |
| V. Spec-driven | This directory contains spec, plan, tasks |

**Gate:** Pass. No constitution violations. Re-check after stack selection if a dependency would push rendering onto the device.

## Project structure

Documentation for this feature:

```text
specs/001-smart-dock-mvp/
├── spec.md
├── plan.md
└── tasks.md
```

Proposed source layout (created during implementation, not in the docs-only init):

```text
host/
├── cmd/ or cli/          # operator CLI
├── server/               # frame GET + MCP
├── render/               # layouts, raster, dither, BMP
├── store/                # frame + playlist state
└── testdata/             # palettes, golden BMPs
plugins/inkslate/         # SD plugin copied to the reader
├── manifest.json
├── device.json
├── config.example.json
└── README.md
```

**Structure decision:** keep host code and the SD plugin in this repository. Do not vendor Crosspoint firmware for the MVP.

## HTTP / BMP contract

Inspired by TRMNL BYOS (device wakes, requests a display image, draws a BMP), adapted to Crosspoint’s plugin download.

### Public Funnel (device pull)

```http
GET /d/{token}/sleep.bmp HTTP/1.1
Host: <funnel-host>
```

Also accept:

```http
GET /sleep.bmp HTTP/1.1
Authorization: Bearer {token}
```

Query-token form is allowed because `device.json` download headers can carry `Authorization`, and URL templates can carry `{cfg.token}`. Prefer the header when the plugin path in use supports it; keep the path token as a fallback.

**Success**

- Status `200`
- `Content-Type: image/bmp`
- Body: uncompressed BMP, 480×800 or 800×480, ≤ 1 MB
- `ETag` or `X-Inkslate-Hash`: content hash
- `X-Inkslate-Rendered-At`: RFC 3339 timestamp

**Failure**

- Missing/invalid token: `401`, empty body
- No frame rendered yet: `503`
- Methods other than `GET`/`HEAD`: `405`

Optional status document (still token-gated, still read-only):

```http
GET /d/{token}/status.json
```

```json
{
  "layout": "focus",
  "orientation": "portrait",
  "width": 480,
  "height": 800,
  "mode": "gray4",
  "palette": "uc8279",
  "hash": "…",
  "rendered_at": "2026-12-20T21:00:00Z"
}
```

The Phase 0 plugin only needs the BMP URL. Status JSON is for operators and later firmware.

### Private host bind

- Frame origin server listens on localhost (example `127.0.0.1:8788`) and is published with `tailscale funnel`.
- MCP listens on a separate localhost port (example `127.0.0.1:8787`) and is published with `tailscale serve` only.

## SD plugin structure

Install path: `/plugins/inkslate/` (also valid: `/.crosspoint/plugins/inkslate/`, `/.plugins/inkslate/`).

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
        "url": "{cfg.server}/d/{cfg.token}/sleep.bmp",
        "dest": "/sleep.bmp"
      }
    }
  }
}
```

If header auth is confirmed on the Nightly build:

```json
"download": {
  "url": "{cfg.server}/sleep.bmp",
  "headers": { "Authorization": "Bearer {cfg.token}" },
  "dest": "/sleep.bmp"
}
```

### `config.json` (on device, never committed with a real token)

```json
{
  "server": "https://inkslate.example.ts.net",
  "token": "replace-me"
}
```

`config.example.json` in the repo uses the same keys with placeholders.

### Device setup checklist

1. Flash / confirm Crosspoint Nightly.
2. Enable **Settings → Connectivity → Plugins**.
3. Copy `plugins/inkslate/` to `/plugins/inkslate/`.
4. Write `config.json` with Funnel URL and token.
5. Set sleep screen mode to CUSTOM so `/sleep.bmp` is shown.
6. Sleep once on the target Wi-Fi and confirm the frame.

Plugin folder name `inkslate` is within the 23-byte event subscription limit.

## MCP tool schemas

Transport: streamable HTTP on the tailnet. CLI subcommands mirror these names.

### `dock_render`

Render a named layout into the frame store.

```json
{
  "name": "dock_render",
  "description": "Render a dock layout to the current frame",
  "inputSchema": {
    "type": "object",
    "properties": {
      "layout": {
        "type": "string",
        "enum": ["command", "ai_art", "focus", "agent_feed"]
      },
      "orientation": {
        "type": "string",
        "enum": ["portrait", "landscape"],
        "default": "portrait"
      },
      "mode": {
        "type": "string",
        "enum": ["gray4", "mono1"],
        "default": "gray4"
      },
      "params": {
        "type": "object",
        "description": "Layout-specific fields (title, metric, prompt, feed items)"
      }
    },
    "required": ["layout"]
  }
}
```

Returns: `{ "ok": true, "hash": "…", "width": 480, "height": 800, "rendered_at": "…" }`

### `dock_set_image`

```json
{
  "name": "dock_set_image",
  "description": "Dither a source image and set it as the current frame",
  "inputSchema": {
    "type": "object",
    "properties": {
      "path": { "type": "string", "description": "Host filesystem path or file URL" },
      "orientation": { "type": "string", "enum": ["portrait", "landscape"] },
      "mode": { "type": "string", "enum": ["gray4", "mono1"], "default": "gray4" },
      "fit": { "type": "string", "enum": ["contain", "cover"], "default": "cover" }
    },
    "required": ["path"]
  }
}
```

### `dock_playlist`

```json
{
  "name": "dock_playlist",
  "description": "Get or replace the dock playlist",
  "inputSchema": {
    "type": "object",
    "properties": {
      "action": { "type": "string", "enum": ["get", "set", "advance"] },
      "entries": {
        "type": "array",
        "items": {
          "type": "object",
          "properties": {
            "layout": { "type": "string" },
            "image": { "type": "string" },
            "params": { "type": "object" }
          }
        }
      }
    },
    "required": ["action"]
  }
}
```

### `dock_status`

```json
{
  "name": "dock_status",
  "description": "Return frame, playlist, panel profile, and pull metadata",
  "inputSchema": { "type": "object", "properties": {} }
}
```

Returns layout, orientation, mode, palette, hash, rendered_at, playlist index, last Funnel GET time and outcome if the origin server records pulls.

### `dock_refresh`

```json
{
  "name": "dock_refresh",
  "description": "Re-render the current layout or advance the playlist and publish a new frame",
  "inputSchema": {
    "type": "object",
    "properties": {
      "advance": { "type": "boolean", "default": false }
    }
  }
}
```

The device still picks up the new frame on the next `sleep.enter`. `dock_refresh` updates the host store; it does not push to the reader.

## Security model

- Generate a high-entropy Funnel token on the host. Store it in host config and device `config.json`.
- Compare tokens in constant time.
- Redact tokens in access logs (`/d/<redacted>/sleep.bmp`).
- Funnel listener serves only frame GET/HEAD and optional status GET.
- MCP bind address is localhost; `tailscale serve` publishes it to the tailnet. Do not `tailscale funnel` the MCP port.
- Device TLS does not authenticate the Funnel certificate (no CA bundle). Treat URL + token as a capability. Rotate on leak.
- Reject BMP responses that exceed 1 MB at publish time.
- Example configs and docs use placeholders only.

## Dither pipeline

1. Rasterize or decode source to RGB at target size.
2. Convert to grayscale.
3. If `mono1`: threshold to 1-bit, encode BMP, done.
4. If `gray4`: map through the panel palette, apply ordered dither (UI/text) or Floyd–Steinberg (art/photos).
5. Encode uncompressed BMP. Confirm size and dimensions.
6. Atomically replace the frame store file (write temp, rename).

Palettes:

| Profile | Levels |
| --- | --- |
| `ssd1677` | 0, 89, 204, 255 |
| `uc8279` | 0, 43, 125, 255 |
| `uc8179` | 0, 60, 179, 255 |
| `default` | 0, 85, 170, 255 |

M0 records which profile the unit needs.

## Complexity tracking

No constitution violations. Firmware fork and native Tailnet stay in Phase 2 and are absent from this MVP plan.
