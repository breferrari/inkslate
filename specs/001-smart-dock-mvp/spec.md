# Feature Specification: Smart Dock MVP

**Feature Branch**: `001-smart-dock-mvp`  
**Created**: 2026-12-20  
**Status**: Draft  
**Input**: Phase 0 + Phase 1 of the inkslate roadmap — zero-firmware sleep-image dock on CrossPoint Reader (latest stable release forward), then CLI and MCP control over Tailscale, driven by `DeviceProfile` and registered `Device` records.

## Why this phasing?

See [`docs/decisions.md`](../../docs/decisions.md) and [`ROADMAP.md`](../../ROADMAP.md#why-this-phasing). This MVP is the Phase 0–1 sleep-snapshot path on stock CrossPoint stable. Phase 2 is a later live dock. [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is the preferred Phase 2 runtime.

## Current status

The repository is at the spec-and-architecture baseline. The host stack is locked to Rust before Phase 0 renderer work (`T010`), and before M1 kickoff.

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after physical-device testing in Step 0.

## Problem statement

A CrossPoint reader spends idle time showing a static sleep image. inkslate turns that idle panel into a desk dock: glanceable widgets, curated or caller-supplied e-ink art, and ambient status, controllable from a CLI and from MCP clients, including when the reader and the home server sit on different networks.

The product supports every device that CrossPoint Reader ships, not a single board. The Xteink X4 Pro is one reference profile used for early bring-up.

Stock CrossPoint will not grow a dashboard or a new network protocol (`SCOPE.md`; closed PRs #408, #1083, #1555, #3588, #4725). The MVP therefore renders on a host, serves a finished BMP for a registered `Device`, and uses the existing SD plugin `sleep.enter` download to place `/sleep.bmp` on the device. Those plugin, sleep-screen, HTTP, and grayscale BMP surfaces are in CrossPoint stable.

Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, and CUSTOM sleep reads `/sleep.bmp` first, so the fetched image appears on that same sleep. Step 0 confirms that on hardware.

Phases 0–1 deliver sleep-screen snapshots. Widget and status frames carry one payload-age stamp (FR-014); the per-layout snapshot rules are in [`docs/frame-layouts-mvp.md`](../../docs/frame-layouts-mvp.md#modes). The reader pulls only on `sleep.enter`. Remote reachability uses Tailscale: public Funnel HTTPS on port 443 for the device pull, private MCP/CLI on tailnet port 8443.

The served frame is a 2-bit BMP, or an indexed BMP with palette `0/85/170/255`, at the exact sleep-screen size. `Device.gray_levels` is only the host dithering model.

Step 0, before renderer lock-in, has three hardware checks:

1. Same-sleep display of a newly downloaded `/sleep.bmp`.
2. The 2-bit native-palette fast path, with the gray-level model for the probed panel.
3. The plugin pull over Tailscale Funnel HTTPS 443.

The full steps are `T000a`–`T000c` in [`tasks.md`](./tasks.md#step-0--hardware-spike).

## User scenarios and testing

### User Story 1 — Sleep image becomes the dock frame (Priority: P1)

The owner puts a supported CrossPoint reader to sleep on the desk. The reader joins Wi-Fi, downloads the latest host-rendered BMP for its registered `Device`, and shows it as the sleep screen on that same sleep. This works on home Wi-Fi and on any other network that can reach the Funnel URL.

**Why this priority**: Without a visible frame on unmodified stable firmware, nothing else in the product matters.

**Independent Test**: Enable the inkslate SD plugin on a stable CrossPoint reader, sleep the device, and confirm the panel shows the host BMP rather than the previous sleep image.

**Acceptance Scenarios**:

1. **Given** a rendered BMP matching the registered device’s profile size and a valid per-device pull token, **When** the device enters sleep with battery ≥ 20% and a saved network in range, **Then** `/sleep.bmp` is replaced and the CUSTOM sleep screen shows that frame on this sleep.
2. **Given** the device is on a Wi-Fi network other than the host LAN, **When** it sleeps, **Then** it still fetches the frame through the Funnel HTTPS URL on port 443.
3. **Given** the Funnel token is wrong or the host is down, **When** the device sleeps, **Then** the previous `/sleep.bmp` remains and the reader still enters sleep.
4. **Given** an ESP32-C3 profile such as `xteink-x4`, **When** the same sleep pull runs, **Then** the frame appears without requiring PSRAM or a firmware fork.

---

### User Story 2 — Operator renders and inspects frames from the CLI (Priority: P1)

The owner runs a CLI on a tailnet machine to register a device, select it, set a layout, push a prepared image, inspect status, and manage that device’s pull token.

**Why this priority**: Phase 0 needs a way to produce frames; Phase 1 makes that operable without hand-editing files.

**Independent Test**: From a tailnet client, run the CLI against the host with a `device_id`, or with no id when a primary device is registered, and confirm a new BMP of that device’s profile size appears in its frame slot and on the Funnel GET for its pull token.

**Acceptance Scenarios**:

1. **Given** the host is running and a registered X4 Pro device is selected, **When** the operator sets layout `Focus` in portrait, **Then** that device’s frame slot holds a BMP at the profile portrait size, calibrated to the unit’s `panel_variant`.
2. **Given** registered devices for `eego-a4` or `xteink-x3`, **When** the operator sets the same layout, **Then** the BMP uses that profile’s dimensions rather than 480×800.
3. **Given** a PNG or BMP source image, **When** the operator sets it as the current frame, **Then** the pipeline dithers and stores a device-sized BMP.
4. **Given** a successful render, **When** the operator requests status, **Then** the CLI prints device id, profile id, layout, orientation, panel variant, content hash, and last render time.
5. **Given** two registered readers of the same model, **When** each reader pulls with its own token, **Then** each receives only its own frame.
6. **Given** the operator CLI, **When** the owner adds, lists, sets primary, removes, or rotates a token, **Then** those operations succeed on the CLI and are absent from the MCP tool list.

---

### User Story 3 — Agent controls the dock over MCP (Priority: P2)

An MCP client on the tailnet calls the dock tools to drive layout content, images, playlists, and status. Each tool accepts an optional `device_id` and defaults to the primary registered device. Layout content is a caller-supplied structured payload persisted in the local state store. The daemon does not fetch or generate external sources. Device and token management stay on the CLI.

**Why this priority**: Agent-driven ambient status and art are core to the product, after a human can already operate the host.

**Independent Test**: Point a streamable-HTTP MCP client at the tailnet serve URL and invoke each tool once.

**Acceptance Scenarios**:

1. **Given** MCP is published with `tailscale serve` on HTTPS 8443 only, **When** a tailnet client lists tools, **Then** `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices` are present with the schemas in this spec, and device or token mutation tools are absent.
2. **Given** a public Funnel hostname, **When** a client off the tailnet requests the MCP path, **Then** the request does not reach the MCP server.
3. **Given** `dock_playlist` with an ordered list and an interval, **When** the daemon’s host-side scheduler tick fires, **Then** the next item is rendered into that device’s frame slot. A later reader `GET` returns that stored frame and does not advance the playlist.

---

### User Story 4 — Core layouts follow the device profile (Priority: P2)

The owner selects `Command`, `AI Art`, `Focus`, `Agent Feed`, or `Now Playing` and views it in a supported orientation of the active profile, dithered for that panel. Layouts reflow for different resolutions and degrade controls for button-only devices. Visual structure, type scale, and panel preview rules are specified in [`docs/frame-layouts-mvp.md`](../../docs/frame-layouts-mvp.md); the interactive simulator is [`docs/mockup/index.html`](../../docs/mockup/index.html).

**Why this priority**: The dock needs a small, stable set of glanceable frames that work across the CrossPoint matrix.

**Independent Test**: Render each layout for at least two profiles with different resolutions and inspect dimensions, palette, and readability.

**Acceptance Scenarios**:

1. **Given** a registered `xteink-x4-pro` device whose `panel_variant` is `uc8279` and no `gray_levels` override, **When** `AI Art` is rendered in portrait, **Then** the host dithers with the `uc8279` perceptual levels 0/43/125/255 and serves a 2-bit BMP at that profile’s portrait sleep size with native palette `0/85/170/255`. A default X4 Pro reference device dithers with `ssd1677` perceptual levels 0/89/204/255 unless Step 0 stores a `Device.gray_levels` override.
2. **Given** `Device.orientation` is `landscape-cw` or `landscape-ccw` and `sleep_screen_size` is 480×800, **When** `Command` is rendered, **Then** the layout is composed at 800×480 and the served BMP is rotated 90° in that direction into 480×800. If the logical size already matches `sleep_screen_size`, the host does not rotate.
3. **Given** profile `xteink-x3`, **When** `Focus` is rendered, **Then** the BMP is 528×792 in portrait.
4. **Given** 1-bit fast mode, **When** `Focus` is rendered, **Then** the BMP is 1-bit and still profile-sized.
5. **Given** a buttons-only profile, **When** a layout is composed, **Then** it does not depend on touch targets.
6. **Given** `dock_set_image` with `presentation` `gallery` and `show_stamp` omitted or false, **When** the frame is rendered, **Then** the image has no freshness stamp.
7. **Given** a `media` payload with title, artist, album, and source, **When** the Phase 1 `Now Playing` snapshot is rendered, **Then** the frame is a `LAST PLAYED` card with dithered artwork, those fields, and the payload-age stamp, and it has no progress bar.

---

### Edge cases

- Battery below 20%: firmware skips the sleep Wi-Fi join; the previous sleep image stays.
- Wi-Fi join exceeds 10 seconds, or the 15 second drain budget expires: download fails; previous `/sleep.bmp` stays.
- BMP larger than 1 MB: firmware rejects the download; host MUST refuse to publish such a file.
- Plugins setting disabled: `sleep.enter` never runs; setup docs MUST call this out.
- CUSTOM sleep mode not selected: `/sleep.bmp` may be ignored; setup docs MUST require CUSTOM sleep.
- **Sleep Screen Cover Filter** other than **None**: firmware applies a contrast or inverted filter instead of the panel’s four gray levels. Setup docs MUST require **None**.
- Failed pull (bad token, host down, non-2xx answer): firmware keeps `sleep.enter` in the plugin outbox and replays it on later sleeps and Wi-Fi connects. A backlog can spend the four-operation drain budget shared with other plugins, and downloads the same frame up to four times once the host is back. The host MUST answer `200` with a placeholder frame when no frame exists yet, and setup docs MUST describe the replay.
- Plugin copied to the card: CrossPoint loads it at boot, on leaving USB drive mode, or when the Plugins screen is opened. Setup docs MUST say to open the Plugins screen or restart if the first sleep does not pull.
- **Quick Resume on Auto-Sleep** enabled: an inactivity sleep keeps the last screen and skips `/sleep.bmp`. Setup docs MUST require it off.
- Token leaking through logs: the pull token travels in the `Authorization` header, never in the path or query string. Host logs MUST NOT record that header.
- Sleep-pull TLS: the plugin pull is unverified HTTPS plus a bearer token; see [the TLS trade-off](../../docs/decisions.md#tls-trade-off). The endpoint MUST stay read-only, scoped to one device’s latest frame, and revocable per device. Frames MUST NOT carry sensitive secrets.
- UC8279-class ghosting: frames MUST remain readable after a full refresh.
- Sleep-image rotation differs from host raster orientation: record the actual panel result per profile and adjust the pipeline.
- Unknown `device_id`: CLI and MCP MUST reject the request rather than falling back to a hardcoded X4 Pro size.
- Missing `device_id`: CLI and MCP MUST use the primary registered device.
- Charge-detect behavior at 100% (for example X4 Pro GPIO21): Phase 0–1 do not depend on `power_detect`; record the measurement for Phase 2.
- Reader `GET /d/{device_id}/frame.bmp`: the request MUST be read-only and idempotent. It MUST NOT advance a playlist or otherwise change host state beyond recording pull metadata for status.

## Requirements

### Functional requirements

- **FR-001**: Host MUST resolve a `Device`, load its `DeviceProfile`, and rasterize dock content to the logical size for `Device.orientation` (`portrait`, `landscape-cw`, or `landscape-ccw`). The served BMP MUST match `DeviceProfile.sleep_screen_size`. The host MUST rotate 90° only when the logical size differs from `sleep_screen_size`, using the direction named by the orientation. The host MUST then encode an uncompressed BMP under 1 MB.
- **FR-002**: Host MUST draw interface text, rules, and fills in the four native gray levels without dithering, and MUST dither image regions. Dithering MUST use `Device.gray_levels` when that override is set; otherwise it MUST use the perceptual table keyed by `profile_id` and `panel_variant`. Those levels model how the panel displays the four native grays. The served BMP MUST be 2-bit, or indexed with palette `0/85/170/255`, at the exact sleep-screen size. Driver levels MUST NOT be written into the BMP palette.
- **FR-003**: Host MUST offer optional 1-bit fast mode.
- **FR-004**: Host MUST store each device’s current frame and metadata (device id, profile id, layout, orientation, panel variant, hash, timestamps).
- **FR-005**: Host MUST serve each device’s current frame over HTTP GET on the Funnel listener, published with `tailscale funnel` on HTTPS 443, separate from the MCP `serve` listener on HTTPS 8443.
- **FR-006**: Funnel frame GET MUST use `/d/{device_id}/frame.bmp` with the pull token in an `Authorization: Bearer` header. The host MUST check that token against the registered `Device` named in the path and reject a missing or wrong token with 401.
- **FR-007**: Funnel MUST expose a read-only surface. Write methods MUST be rejected. `GET` and `HEAD` of the frame MUST NOT advance playlists or mutate layout state.
- **FR-008**: MCP and CLI MUST be reachable on the tailnet and MUST NOT be published on Funnel.
- **FR-009**: Repository MUST include an SD plugin with `device.json` `sleep.enter` download to `/sleep.bmp`.
- **FR-010**: Plugin config MUST hold the Funnel base URL, that device’s `device_id`, and that device’s pull token without committing secrets.
- **FR-011**: CLI MUST support set-layout, set-image, playlist, status, and list-devices, each scoped by `device_id` and defaulting to the primary registered device. CLI MUST also support `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, and `inkslate device rotate-token`.
- **FR-012**: MCP server MUST implement streamable HTTP and only these tools: `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`, and the three [spec 004](../004-agent-approvals/spec.md) added for approvals: `dock_ask`, `dock_answer`, and `dock_withdraw`, and `dock_deck` from [spec 005](../005-frame-deck/spec.md). Each tool MUST publish the input and output schema in this spec. Device add, remove, set-primary, and token rotation MUST NOT be MCP tools.
- **FR-013**: Host MUST render layouts `Command`, `AI Art`, `Focus`, `Agent Feed`, and `Now Playing` using the snapshot-mode structure in [`docs/frame-layouts-mvp.md`](../../docs/frame-layouts-mvp.md). Snapshot `Command` MUST show the freshness stamp once. Snapshot `Focus` MUST show the focus target and session summary. Snapshot `Now Playing` MUST show a `LAST PLAYED` card with title, artist, album, and source, and MUST NOT show a progress bar.
- **FR-014**: Phase 0–1 widget and status frames MUST render a freshness stamp in the form `MMM DD · HH:MM`. The stamp MUST show `data_updated_at`, the time the payload was last set, in the host’s configured timezone. A re-render or playlist tick MUST NOT replace that stamp with the render time. Snapshot layouts MUST NOT present a live ticking clock or a live Pomodoro countdown. `dock_set_image` when `show_stamp` is false or omitted MUST omit the stamp.
- **FR-015**: Each core layout MUST render for the orientations declared by the active profile.
- **FR-016**: Failed device downloads MUST leave the previous `/sleep.bmp` in place (firmware stages the transfer; host MUST NOT publish partial files).
- **FR-017**: `dock_status` MUST report enough state for an operator to know what the next sleep should show, including device id, profile id, and that this sleep shows the frame fetched on this sleep.
- **FR-018**: Renderer, layout engine, and HTTP/MCP APIs MUST NOT hardcode 480×800 or the X4 Pro as the only geometry.
- **FR-019**: Layouts MUST reflow for matrix sizes including 480×800, 800×480, 528×792, 552×768, and 768×552.
- **FR-020**: Phase 0–1 MUST run on CrossPoint Reader latest stable release forward, including ESP32-C3 devices without PSRAM.
- **FR-021**: The operator CLI MUST register, list, and remove a `Device`; set the primary device; and rotate a device’s pull token. Exactly one registered device MUST have `is_primary: true`. Those operations MUST NOT be exposed as MCP tools. CLI list output MUST NOT print pull tokens.
- **FR-022**: Layout payloads and images MUST be caller-supplied. The host daemon MUST NOT fetch external URLs, scrape sources, or run a generative image backend. AI Art and custom images are generated or fetched by the caller or agent and pushed with `dock_set_image` or the matching CLI command.
- **FR-023**: The repository MUST scaffold all 11 current CrossPoint targets as `DeviceProfile` files marked `upstream-documented` until a physical unit of that model is tested.
- **FR-024**: A playlist advances only when the daemon’s host-side scheduler tick fires, or when an operator explicitly advances it from the CLI or `dock_playlist`. That advance renders the next item into the device’s frame slot. The reader frame GET stays read-only.
- **FR-025**: `dock_list_devices` MUST be read-only and MUST NOT return pull tokens or other secrets.

### Non-functional requirements

- **NFR-001**: Frame updates are glanceable. The MVP refresh trigger is device sleep, measured in minutes or longer. In Phases 0–1 the dock refreshes on every manual sleep and every inactivity auto-sleep, and at no other time. Stock CrossPoint deep sleep has no timer wake.
- **NFR-002**: Default visual path is calibrated grayscale. 1-bit is optional.
- **NFR-003**: Device remains a CrossPoint reader. MVP requires no firmware flash beyond a current stable CrossPoint install.
- **NFR-004**: Device pull works on any Wi-Fi that can reach the Funnel hostname.
- **NFR-005**: Secrets stay out of git. Example configs use placeholders.
- **NFR-006**: Host logs include request outcome and frame hash. They never include the `Authorization` header.
- **NFR-007**: Full-refresh guidance is documented for operators, with extra caution for UC8279-class panels.
- **NFR-008**: Adding a CrossPoint board is a new profile record plus verification notes, not a renderer fork.

### Key entities

- **DeviceProfile**: `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `sleep_screen_size`, `orientations`, `panel_controllers`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`, `verification_status`.
- **Device**: `device_id`, `profile_id`, `panel_variant`, optional `gray_levels`, `orientation` (`portrait`, `landscape-cw`, or `landscape-ccw`), `is_primary`, `pull_token`, and a per-device frame slot.
- **Frame**: Current BMP bytes plus metadata (device id, profile id, layout id, orientation, panel variant, mode, hash, rendered_at, show_stamp).
- **Playlist**: Ordered entries (layout payload or image), current index, interval, scoped to a device. Advance is a host scheduler action.
- **Plugin config**: Funnel base URL, that device’s `device_id`, and that device’s pull token, optional orientation hint.
- **Pull token**: Per-device secret for Funnel GET. The host maps the token to one registered `Device`. Tokens are managed only from the operator CLI.

## MCP tool schemas

Transport: streamable HTTP on the tailnet, at `POST /mcp`, answering in plain JSON. The server speaks MCP revision `2026-07-28` and the handshake revisions `2025-11-25`, `2025-06-18`, and `2025-03-26`. It has no authentication of its own: it binds to localhost and is reached through `tailscale serve`. A request with a browser `Origin` other than this machine or a listed origin is refused. Every tool accepts optional `device_id` and defaults to the primary registered device. Unknown `device_id` fails closed.

Shared render result:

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

`width` and `height` are the served BMP size after any landscape-to-portrait rotation. `data_updated_at` is when the payload was last set.

### Layout payloads

`dock_set_layout` is the only way to set structured layout content. There is no separate widget-update tool and no free-form `params` bag on another render tool.

**`command`**

```json
{
  "up_next": { "title": "Release review", "detail": "22:00 · 25 min · inkslate-host" },
  "feeds": [
    { "name": "ci-runner", "detail": "main green", "badge": "OK" }
  ]
}
```

`feeds` has at most three items. The freshness stamp is drawn once by the renderer. The payload MUST NOT include a second last-rendered time.

**`focus`**

```json
{
  "session": "FOCUS SESSION 2 / 4",
  "target": "Draft dither notes",
  "progress": "2 of 4 sessions",
  "sessions": { "done": 2, "total": 4 },
  "next": "panel calibration notes"
}
```

`sessions` and `next` are optional. So are `starts` and `ends`, each `HH:MM` on a 24-hour clock, which [spec 003](../003-one-design/spec.md) added: the description of the screen shows `ends` in large digits, and the sleep frame does not draw either yet. When `sessions` is given, the renderer draws one square per planned session, at most eight, filled when done.

**`agent_feed`**

```json
{
  "items": [
    { "sender": "release-watch", "timestamp": "14:10", "summary": "Tag v0.1.0 published" }
  ]
}
```

`items` has at most three entries in portrait.

**`media`**

```json
{
  "title": "Night Ferry",
  "artist": "Harbor Line",
  "album": "Low Tide",
  "source": "Apple Music",
  "artwork_base64": null,
  "artwork_path": null,
  "progress_sec": 84,
  "duration_sec": 214,
  "is_playing": true
}
```

`source` is a caller-supplied label such as `Apple Music` or `Spotify`. Artwork is optional and uses either `artwork_base64` or `artwork_path`. `artwork_base64` MUST be rejected above 10 MB decoded. `artwork_path` MUST resolve inside the configured host media directory after canonicalization. A host script or agent pushes this payload on track change. The daemon does not call Apple Music, Spotify, or `playerctl`. In Phase 1 the reader pulls only on `sleep.enter`, so the snapshot is the last played track from that sleep. Progress and playing state are stored for Phase 2 and are not drawn on the Phase 1 snapshot. [Spec 007](../007-now-playing/contracts/now-playing.md) adds an optional `keys`: one to three names of the operator's actions, shown in the dock app only.

### `dock_set_layout`

Input:

```json
{
  "type": "object",
  "properties": {
    "device_id": { "type": "string" },
    "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media"] },
    "orientation": { "type": "string", "enum": ["portrait", "landscape-cw", "landscape-ccw"] },
    "mode": { "type": "string", "enum": ["gray4", "mono1"], "default": "gray4" },
    "dither": { "type": "string", "enum": ["ordered", "floyd_steinberg"], "default": "ordered" },
    "payload": { "type": "object" }
  },
  "required": ["layout", "payload"]
}
```

`payload` MUST match the schema for `layout`. `mode` `mono1` gives a 1-bit BMP: dark gray and light gray rules become ink, and a light gray fill becomes an outline. `dither` applies to image areas only. `orientation` MUST match the orientation the reader is registered with; it is changed on the operator CLI. Output: the shared render result.

### `dock_set_image`

Input:

```json
{
  "type": "object",
  "properties": {
    "device_id": { "type": "string" },
    "file_path": { "type": "string", "description": "Path inside the configured host media directory" },
    "image_base64": { "type": "string", "description": "Inline image bytes for a remote tailnet caller" },
    "media_type": { "type": "string", "enum": ["image/png", "image/jpeg", "image/bmp", "image/webp"] },
    "orientation": { "type": "string", "enum": ["portrait", "landscape-cw", "landscape-ccw"] },
    "mode": { "type": "string", "enum": ["gray4", "mono1"], "default": "gray4" },
    "dither": { "type": "string", "enum": ["ordered", "floyd_steinberg"], "default": "ordered" },
    "fit": { "type": "string", "enum": ["contain", "cover"], "default": "cover" },
    "presentation": { "type": "string", "enum": ["gallery", "framed", "captioned"], "default": "gallery" },
    "title": { "type": "string" },
    "caption": { "type": "string" },
    "show_stamp": { "type": "boolean", "default": false }
  },
  "oneOf": [
    { "required": ["file_path"] },
    { "required": ["image_base64", "media_type"] }
  ]
}
```

The caller supplies exactly one of `file_path` or `image_base64`. `file_path` MUST canonicalize inside one configured host media directory. The host MUST reject `..` traversal and any symlink that escapes that root. Inline bytes require `media_type` and MUST be rejected above 10 MB decoded. The daemon does not download a remote URL. Presentation, caption, title, and stamp are part of this one call. `gallery` is the image alone, edge to edge. `framed` puts it inside a paper margin and an ink border. `captioned` puts it above a strip that shows `title` and `caption`; the other two presentations ignore those fields. An image wider or taller than 8192 pixels is rejected. The operator CLI command reads the file it is given directly, since the operator already has that access. Output: the shared render result, with `layout` set to `image`.

### `dock_playlist`

Input:

```json
{
  "type": "object",
  "properties": {
    "device_id": { "type": "string" },
    "action": { "type": "string", "enum": ["get", "set", "advance"] },
    "interval_seconds": { "type": "integer", "minimum": 60 },
    "entries": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "layout": { "type": "string", "enum": ["command", "focus", "agent_feed", "media", "image"] },
          "payload": { "type": "object" },
          "file_path": { "type": "string" },
          "image_base64": { "type": "string" },
          "media_type": { "type": "string", "enum": ["image/png", "image/jpeg", "image/bmp", "image/webp"] },
          "presentation": { "type": "string", "enum": ["gallery", "framed", "captioned"] },
          "title": { "type": "string" },
          "caption": { "type": "string" },
          "show_stamp": { "type": "boolean" }
        }
      }
    }
  },
  "required": ["action"]
}
```

`set` replaces the ordered entries and the interval. A layout entry uses the layout enum above. An `image` entry accepts exactly one of `file_path` or `image_base64`, plus `presentation`, `caption`, and `title`, with the same media-directory sandbox and 10 MB cap as `dock_set_image`. The daemon scheduler tick, on that interval, renders the next entry into the device frame slot. `advance` does the same immediately for an operator or agent. Neither action is triggered by the reader GET. A `dock_set_layout` or `dock_set_image` call that succeeds removes the device’s playlist, so the frame it set stays until the next call; a call that fails leaves the playlist in place. A playlist holds 1 to 32 entries. Every entry is rendered once when the playlist is set, so one invalid entry rejects the whole call and leaves the previous playlist in place. Every entry carries the stamp of the time the playlist was set. An entry that fails at a later tick is skipped and the reader keeps its last frame. The scheduler runs inside the host daemon, so playlists advance only while it is running. The operator CLI can also remove a playlist, which leaves the current frame in place.

Output:

```json
{
  "device_id": "desk-x4-pro",
  "index": 0,
  "interval_seconds": 3600,
  "entries": [],
  "frame": {}
}
```

`frame` is the shared render result after `set` or `advance`, and the current frame metadata after `get`.

### `dock_status`

Input:

```json
{
  "type": "object",
  "properties": {
    "device_id": { "type": "string" }
  }
}
```

Output: device id, profile id, layout, orientation, mode, panel variant, hash, `rendered_at`, `show_stamp`, playlist index, last Funnel GET time and outcome if the origin server records pulls, and whether an approval is pending. It MUST NOT give an approval's outcome, which is read by id with `dock_answer`. Output MUST NOT include the pull token.

### `dock_list_devices`

Input:

```json
{
  "type": "object",
  "properties": {}
}
```

Output: an array of `{ "device_id", "profile_id", "panel_variant", "orientation", "is_primary" }`. Read-only. No pull tokens.

## Success criteria

- **SC-001**: On a reference CrossPoint stable reader, a sleep on a non-LAN Wi-Fi network fetches the host frame over Funnel HTTPS 443. The sleep screen shows that frame on the same sleep.
- **SC-002**: Unauthenticated Funnel GET returns 401; a GET of `/d/{device_id}/frame.bmp` with the matching bearer token returns the current BMP and does not change playlist state.
- **SC-003**: MCP tool list exposes `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`, and since [spec 004](../004-agent-approvals/spec.md) `dock_ask`, `dock_answer`, and `dock_withdraw`, and since [spec 005](../005-frame-deck/spec.md) `dock_deck`. CLI help exposes those operations plus `inkslate device add|list|set-primary|remove|rotate-token`. MCP does not expose device or token mutation.
- **SC-004**: Five layouts, including `Now Playing`, produce correctly sized native-palette BMPs for at least two profiles with different resolutions, dithered with each device’s `gray_levels` override or the perceptual table keyed by `profile_id` and `panel_variant`.
- **SC-005**: Hardware verification checklist in this spec is filled in for the reference unit and stored with the milestone notes.
- **SC-006**: A failed pull (bad token or host offline) leaves the previous sleep image visible.
- **SC-007**: [`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) or [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verifies C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. A paper-only architecture note does not satisfy this criterion. Simulator success does not mark the profile `hardware-verified`.

## Out of scope

- Phase 2 live dock. That later phase prefers a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. Timer-wake, stay-awake or periodic wake while docked, and 4-level grayscale drawing are open Phase 2 checks. Phase 2 cannot close without a working live dock.
- Native Tailnet client on device. Phase 2 keeps Funnel HTTPS pull.
- Firmware fork of any kind for the MVP.
- On-device HTML/SVG rendering, and on-device layout composition.
- Multi-device fleets beyond per-device frame slots and per-device playlists. Each registered device keeps its own playlist.
- Public MCP or unauthenticated frame URLs.
- MCP tools that add, remove, or re-key a device.
- A generative image backend inside the daemon.
- Stock CrossPoint dashboard features.
- Boards CrossPoint does not yet fully support.
- Nightly-only firmware as the Phase 0–1 baseline.

## Assumptions

- Reference unit runs CrossPoint Reader latest stable, or a later stable release, with SD plugins available.
- Owner can enable Plugins, CUSTOM sleep mode, and **Sleep Screen Cover Filter: None**.
- Owner can run Tailscale on the host and publish Funnel.
- Callers and agents prepare images and layout payloads outside the daemon, then push them through MCP or the CLI.
- Each registered reader has its own frame slot. Two readers of the same model do not share a frame. The primary registered device is the default tool target.

## Open questions (verify on hardware)

Record answers in milestone M0 notes before declaring Phase 0 complete. Start with the X4 Pro reference profile; repeat the geometry and sleep-image checks for each additional profile as units become available.

1. Exact CrossPoint stable version / git describe on the unit.
2. Panel controller probed at boot, stored as `Device.panel_variant`, and the SDK palette levels for that controller. A per-unit override comes from the gray-chart measurement. Those levels are the host dithering model. Step 0 also confirms a 2-bit BMP takes the fast path and that **Sleep Screen Cover Filter** is **None**.
3. `sleep_screen_size`, `Device.orientation` (`portrait`, `landscape-cw`, or `landscape-ccw`), and whether a 90° rotation is required on natively landscape boards such as Sticky, Picco, and Waveshare.
4. `power_detect` behavior at full charge, where the profile has a charge line (X4 Pro GPIO21 STAT).
5. Hardware confirmation that CUSTOM sleep plus the plugin download shows the new BMP on that same sleep, as upstream `docs/plugin-events.md` and `src/main.cpp` document.
6. Hardware confirmation that the plugin pull succeeds over Tailscale Funnel HTTPS 443. Upstream plugin downloads use `src/util/PluginHttp.cpp` and `setInsecure()`.
7. Measured sleep-drain timing on the owner’s Wi-Fi (join + download vs 10 s / 15 s budgets).
8. Frontlight, touch, and Home-pad behavior while the sleep image is showing, when the profile has those inputs (informational for Phase 2).
9. Whether the same plugin install steps work on a second profile with a different resolution.

## Constitution alignment

This feature implements principles I–VI: calibrated still frames, host-side rendering, private control plus a token-gated public pull, SD plugin on stock CrossPoint stable, spec-driven workflow, and `DeviceProfile` plus registered `Device` records as the geometry, panel-variant, and capability source.
