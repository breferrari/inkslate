# inkslate Roadmap

Phased delivery for an open-source smart dock on every CrossPoint Reader device. Phase 0 and Phase 1 target CrossPoint Reader (latest stable release forward). Each phase has a shippable outcome. Later phases depend on earlier contracts (DeviceProfile, BMP frame, token, plugin config) remaining stable.

Related documents: [constitution](.specify/memory/constitution.md), [architecture](docs/architecture.md), [hardware and firmware](docs/hardware-and-firmware.md), [MVP spec](specs/001-smart-dock-mvp/spec.md).

## Capability tiers

| Tier | Who | What ships |
| --- | --- | --- |
| Phase 0–1 | Every CrossPoint device, including ESP32-C3 X3/X4 without PSRAM | Host renderer, SD plugin sleep pull, Tailnet MCP/CLI, Funnel GET |
| Phase 2 always-on | Boards that can host a dock activity or plugin launcher | Timer poll, refresh policy, return to reader |
| Phase 2 overlays | Profiles with `has_rtc`, `has_frontlight`, or a known `power_detect` | Clock/battery overlay, frontlight toggle, dock/charge wake |
| Phase 2 native Tailnet | PSRAM boards (S3 8 MB class; C61 2 MB needs measurement) | Optional on-device Tailnet; C3 stays on Funnel pull |

Button-only devices use physical-key maps. Touch devices may add tap targets. Missing frontlight, RTC, or charge-detect simply omits those controls.

## Phase 0 — Zero-Firmware Prototype (SD Plugin + Renderer)

**Goal:** An unmodified CrossPoint Reader (latest stable release forward) shows a host-rendered dock frame after sleep, from any Wi-Fi network. Bring-up may start on the X4 Pro reference profile; the renderer and plugin contract are profile-driven from the start.

**Outcome:**

- Host HTTP server renders a panel-calibrated BMP at the active `DeviceProfile` size.
- CrossPoint SD plugin at `/plugins/inkslate/` with `device.json` `sleep.enter` downloading `/sleep.bmp`.
- Token-gated `tailscale funnel` read-only endpoint serves the current frame.
- Device pulls a fresh sleep image on any saved Wi-Fi that can reach the Funnel URL.
- No firmware fork. Plugins enabled, CUSTOM sleep mode reads `/sleep.bmp`.
- Firmware baseline: CrossPoint Reader latest stable release forward. SD plugins, CUSTOM sleep, and grayscale BMP display are stable features.
- Works on C3, S3, and C61 CrossPoint targets that ship in that stable line.

**Constraints carried from firmware:**

- Download cap 1 MB, streamed to SD.
- Sleep drain requires battery ≥ 20%, a saved network in range, 10 s Wi-Fi join, 15 s cooperative budget.
- Outbound TLS has no CA bundle; the Funnel token is the access control.

**Exit criteria:**

- At least one reference profile verified on hardware (firmware version, panel controller, dock orientation, power-detect notes).
- Renderer accepts a second profile with a different resolution (for example 800×480 or 528×792) without code changes to layout constants.
- A known BMP round-trips from host render → Funnel GET → `/sleep.bmp` → visible sleep screen.
- Failed token, low battery, and offline host leave the previous sleep image intact.

## Phase 1 — CLI & MCP Server over Tailscale

**Goal:** Operators and agents control the dock over the private tailnet. The device continues to pull frames; it does not join the tailnet.

**Outcome:**

- Private Tailnet CLI and streamable-HTTP MCP server (`tailscale serve`).
- MCP tools: `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_refresh`. Tools take a device profile id; they do not assume X4 Pro geometry.
- Core dock layouts: `Command`, `AI Art`, `Focus`, `Agent Feed`.
- Layouts render at the profile’s portrait and landscape sizes.
- Dithering pipeline calibrated to the profile’s gray levels.
- Funnel remains the device pull path from Phase 0.
- Phase 1 remains available on every CrossPoint device, including non-PSRAM C3 boards.

**Exit criteria:**

- Each MCP tool has a documented schema and a CLI equivalent.
- Each core layout renders for at least two profiles with different resolutions and survives a panel preview (or on-device sleep image).
- `dock_status` reports last render time, layout, profile id, orientation, panel palette, and last successful device pull if known.
- MCP and CLI are unreachable from the public Funnel hostname.

## Phase 2 — Always-On Dock Mode & Optional Native Tailnet

**Goal:** A reader can sit as a live glanceable display, with a documented path back to reading. Evaluate whether stock or upcoming plugin surfaces are enough before forking firmware. Enable extras only when the active profile has the hardware.

**Track A — Plugin evaluation (preferred):**

- Re-evaluate CrossPoint SD plugins and the upcoming runtime in [crosspoint-reader/crosspoint-reader#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) (dessen home-launcher / plugin surface with network access).
- Determine whether a home launcher or plugin can poll a frame on a timer, honor e-ink refresh rules, and exit cleanly to the reader.
- Stay on stock CrossPoint stable if that evaluation meets always-on dock requirements. If the #4559 runtime is still unreleased, that evaluation MAY use a newer or nightly build that contains it.
- Confirm the plugin path on both a PSRAM S3 board and a C3 board.

**Track B — GPL-3.0 `DockActivity` fork (only if Track A fails):**

Isolated firmware fork, gated by profile capabilities:

- `preventAutoSleep()` while docked.
- Timer polling of the current frame.
- Charge/dock wake using the profile’s `power_detect` method (`vbus`, `stat`, or `pmic`). X4 Pro uses GPIO21 STAT; see [#4454](https://github.com/crosspoint-reader/crosspoint-reader/pull/4454). Boards without a usable detect line skip wake-on-charge.
- Timer wake from deep sleep, building on [#3820](https://github.com/crosspoint-reader/crosspoint-reader/pull/3820).
- RTC clock and battery overlay when `has_rtc` is true.
- Frontlight toggle when `has_frontlight` is true.
- Periodic full refresh, with extra care on UC8279-class panels.
- Input map from the profile: page keys for previous/next frame; a documented reader-escape key or long-press; frontlight only when present.

**Track C — Optional native Tailnet transport:**

- Evaluate TailTiny or MicroLink on PSRAM boards, building on [junr03/crosspoint-reader#4725](https://github.com/crosspoint-reader/crosspoint-reader/pull/4725) (closed upstream; TailTiny transport for private sync/OPDS). Known candidates include X4 Pro, X4C, Sticky, Paper Mono, Metalio E-Ink 4, EEGO A4, Picco, and Waveshare 3.97. OnePage (2 MB PSRAM) needs a measurement before it is included.
- ESP32-C3 X3/X4 have no PSRAM and stay on Funnel pull.
- Target: zero public endpoints. Device joins the tailnet and pulls from the private host.
- Cost to accept only with eyes open: firmware fork, roughly 500 KB flash, roughly 4.5 KB static RAM, Tailscale auth-key management on device.

**Exit criteria:**

- Written decision record: plugin path vs `DockActivity` fork, with measurements on more than one MCU tier.
- If a fork ships: GPL-3.0 tree, reader escape hatch, refresh policy, and per-profile capability flags documented.
- Native Tailnet remains optional and PSRAM-tier. Default deployments still work with Funnel pull on every board.

## Sequencing

```mermaid
flowchart TD
  P0["Phase 0: profile verify, host BMP, SD plugin, Funnel pull"]
  P1["Phase 1: Tailnet CLI and MCP, responsive layouts, calibrated dither, status"]
  P2["Phase 2: evaluate PR 4559, optional DockActivity, optional native Tailnet on PSRAM"]
  P0 --> P1 --> P2
```

Phase 0 and Phase 1 together are the MVP specified in `specs/001-smart-dock-mvp/`.

## Explicitly later / out of current roadmap

- Multi-device fleets and per-device playlists beyond a single reader (profiles themselves are in scope).
- On-device HTML/SVG rendering.
- Stock CrossPoint dashboard features (upstream SCOPE rejects these).
- Public write APIs or unauthenticated Funnel access.
- Boards that CrossPoint lists as not fully supported (for example M5Paper v1.1, LilyGo T5) until CrossPoint ships them.
