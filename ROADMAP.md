# inkslate Roadmap

Phased delivery for the XTEINK X4 Pro smart dock. Each phase has a shippable outcome. Later phases depend on earlier contracts (BMP frame, token, plugin config) remaining stable.

Related documents: [constitution](.specify/memory/constitution.md), [architecture](docs/architecture.md), [hardware and firmware](docs/hardware-and-firmware.md), [MVP spec](specs/001-smart-dock-mvp/spec.md).

## Phase 0 — Zero-Firmware Prototype (SD Plugin + Renderer)

**Goal:** An unmodified Crosspoint Nightly X4 Pro shows a host-rendered dock frame after sleep, from any Wi-Fi network.

**Outcome:**

- Host HTTP server renders a 480×800 panel-calibrated 4-level BMP.
- Crosspoint SD plugin at `/plugins/inkslate/` with `device.json` `sleep.enter` downloading `/sleep.bmp`.
- Token-gated `tailscale funnel` read-only endpoint serves the current frame.
- Device pulls a fresh sleep image on any saved Wi-Fi that can reach the Funnel URL.
- No firmware fork. Plugins enabled, CUSTOM sleep mode reads `/sleep.bmp`.

**Constraints carried from firmware:**

- Download cap 1 MB, streamed to SD.
- Sleep drain requires battery ≥ 20%, a saved network in range, 10 s Wi-Fi join, 15 s cooperative budget.
- Outbound TLS has no CA bundle; the Funnel token is the access control.

**Exit criteria:**

- Hardware verification notes recorded (firmware version, panel controller, dock orientation, GPIO21 at 100% charge).
- A known BMP round-trips from host render → Funnel GET → `/sleep.bmp` → visible sleep screen.
- Failed token, low battery, and offline host leave the previous sleep image intact.

## Phase 1 — CLI & MCP Server over Tailscale

**Goal:** Operators and agents control the dock over the private tailnet. The device continues to pull frames; it does not join the tailnet.

**Outcome:**

- Private Tailnet CLI and streamable-HTTP MCP server (`tailscale serve`).
- MCP tools: `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_refresh`.
- Core dock layouts: `Command`, `AI Art`, `Focus`, `Agent Feed`.
- Portrait (480×800) and landscape (800×480) compositions.
- Dithering pipeline calibrated to measured panel gray levels for the unit’s controller.
- Funnel remains the device pull path from Phase 0.

**Exit criteria:**

- Each MCP tool has a documented schema and a CLI equivalent.
- Each core layout renders in both orientations and survives a panel preview (or on-device sleep image).
- `dock_status` reports last render time, layout, orientation, panel profile, and last successful device pull if known.
- MCP and CLI are unreachable from the public Funnel hostname.

## Phase 2 — Always-On Dock Mode & Optional Native Tailnet

**Goal:** The reader can sit on the magnetic dock as a live glanceable display, with a documented path back to reading. Evaluate whether stock or upcoming plugin surfaces are enough before forking firmware.

**Track A — Plugin evaluation (preferred):**

- Re-evaluate Crosspoint SD plugins and the upcoming runtime in [crosspoint-reader/crosspoint-reader#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) (dessen home-launcher / plugin surface with network access).
- Determine whether a home launcher or plugin can poll a frame on a timer, honor e-ink refresh rules, and exit cleanly to the reader.
- Stay on stock Nightly if that evaluation meets always-on dock requirements.

**Track B — GPL-3.0 `DockActivity` fork (only if Track A fails):**

Isolated firmware fork with:

- `preventAutoSleep()` while docked.
- Timer polling of the current frame.
- GPIO21 wake-on-charge, inspired by [#4454](https://github.com/crosspoint-reader/crosspoint-reader/pull/4454) (STAT line; no confirmed VBUS pin; 100% charge may read as unplugged).
- Timer wake from deep sleep, building on [#3820](https://github.com/crosspoint-reader/crosspoint-reader/pull/3820).
- BM8563 RTC clock and battery overlay.
- Periodic full refresh, with extra care on UC8279 panels.
- Side buttons for previous/next frame; long-press Home returns to the reader; double-click Power toggles the frontlight.

**Track C — Optional native Tailnet transport:**

- Evaluate TailTiny or MicroLink on the X4 Pro’s 8 MB PSRAM, building on [junr03/crosspoint-reader#4725](https://github.com/crosspoint-reader/crosspoint-reader/pull/4725) (closed upstream; TailTiny transport for private sync/OPDS).
- Target: zero public endpoints. Device joins the tailnet and pulls from the private host.
- Cost to accept only with eyes open: firmware fork, roughly 500 KB flash, roughly 4.5 KB static RAM, Tailscale auth-key management on device.

**Exit criteria:**

- Written decision record: plugin path vs `DockActivity` fork, with measurements.
- If a fork ships: GPL-3.0 tree, reader escape hatch, refresh policy, and dock power behavior documented.
- Native Tailnet remains optional. Default deployments still work with Funnel pull.

## Sequencing

```
Phase 0  hardware verify → host BMP → SD plugin → Funnel pull
   │
   ▼
Phase 1  tailnet CLI/MCP → layouts → calibrated dither → status
   │
   ▼
Phase 2  evaluate #4559 → optional DockActivity → optional native Tailnet
```

Phase 0 and Phase 1 together are the MVP specified in `specs/001-smart-dock-mvp/`.

## Explicitly later / out of current roadmap

- Multi-device fleets and per-device playlists beyond a single X4 Pro.
- On-device HTML/SVG rendering.
- Stock Crosspoint dashboard features (upstream SCOPE rejects these).
- Public write APIs or unauthenticated Funnel access.
- Support for X3, X4 (non-Pro), or other Free-Ink boards.
