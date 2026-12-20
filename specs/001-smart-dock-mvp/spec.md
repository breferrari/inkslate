# Feature Specification: Smart Dock MVP

**Feature Branch**: `001-smart-dock-mvp`  
**Created**: 2026-12-20  
**Status**: Draft  
**Input**: Phase 0 + Phase 1 of the inkslate roadmap — zero-firmware sleep-image dock on CrossPoint Reader (latest stable release forward), then CLI and MCP control over Tailscale, driven by `DeviceProfile` and registered `Device` records.

## Why this phasing?

See [`docs/decisions.md`](../../docs/decisions.md) and [`ROADMAP.md`](../../ROADMAP.md#why-this-phasing). This MVP is the Phase 0–1 sleep-snapshot path on stock CrossPoint stable. Phase 2 is a later [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app.

## Current status

The repository is at the spec-and-architecture baseline. The host runtime and language choice is locked at the Decision Gate before Phase 0 renderer work (`T010`).

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after physical-device testing in Step 0.

## Problem statement

A CrossPoint reader spends idle time showing a static sleep image. inkslate turns that idle panel into a desk dock: glanceable widgets, generative e-ink art, and ambient status, controllable from a CLI and from MCP clients, including when the reader and the home server sit on different networks.

The product supports every device that CrossPoint Reader ships, not a single board. The Xteink X4 Pro is one reference profile used for early bring-up.

Stock CrossPoint will not grow a dashboard or a new network protocol (`SCOPE.md`; closed PRs #408, #1083, #1555, #3588, #4725). The MVP therefore renders on a host, serves a finished BMP for a registered `Device`, and uses the existing SD plugin `sleep.enter` download to place `/sleep.bmp` on the device. Those plugin, sleep-screen, HTTP, and grayscale BMP surfaces are in CrossPoint stable. Phases 0–1 deliver sleep-screen snapshots, stamped `Updated HH:MM`. Snapshot `Command` shows last-rendered time plus that stamp. Snapshot `Focus` shows the focus target and session summary plus that stamp. Remote reachability uses Tailscale: public Funnel HTTPS on port 443 for the device pull, private MCP/CLI on tailnet port 8443.

Step 0, before renderer lock-in: confirm whether the new `/sleep.bmp` appears on the same sleep cycle or the next one; display a 4-level gray-ramp BMP; and record whether the sleep-screen download verifies HTTPS certificates. If the image appears only on the next cycle, Phase 1 acceptance says the newly rendered frame is queued and becomes visible after the following sleep.

## User scenarios and testing

### User Story 1 — Sleep image becomes the dock frame (Priority: P1)

The owner puts a supported CrossPoint reader to sleep on the desk. The reader joins Wi-Fi, downloads the latest host-rendered BMP for its registered `Device`, and shows it as the sleep screen. This works on home Wi-Fi and on any other network that can reach the Funnel URL.

**Why this priority**: Without a visible frame on unmodified stable firmware, nothing else in the product matters.

**Independent Test**: Enable the inkslate SD plugin on a stable CrossPoint reader, sleep the device, and confirm the panel shows the host BMP rather than the previous sleep image.

**Acceptance Scenarios**:

1. **Given** a rendered BMP matching the registered device’s profile size and a valid per-device pull token, **When** the device enters sleep with battery ≥ 20% and a saved network in range, **Then** `/sleep.bmp` is replaced. If Step 0 recorded same-cycle display, the CUSTOM sleep screen shows that frame on this sleep. If Step 0 recorded next-cycle display, this sleep stores the frame and the following sleep shows it.
2. **Given** the device is on a Wi-Fi network other than the host LAN, **When** it sleeps, **Then** it still fetches the frame through the Funnel HTTPS URL.
3. **Given** the Funnel token is wrong or the host is down, **When** the device sleeps, **Then** the previous `/sleep.bmp` remains and the reader still enters sleep.
4. **Given** an ESP32-C3 profile such as `xteink-x4`, **When** the same sleep pull runs, **Then** the frame appears without requiring PSRAM or a firmware fork.

---

### User Story 2 — Operator renders and inspects frames from the CLI (Priority: P1)

The owner runs a CLI on a tailnet machine to select a registered device, render a layout, push a prepared image, inspect status, and request a refresh of that device’s stored frame.

**Why this priority**: Phase 0 needs a way to produce frames; Phase 1 makes that operable without hand-editing files.

**Independent Test**: From a tailnet client, run the CLI against the host with a `device_id`, or with no id when a primary device is registered, and confirm a new BMP of that device’s profile size appears in its frame slot and on the Funnel GET for its pull token.

**Acceptance Scenarios**:

1. **Given** the host is running and a registered X4 Pro device is selected, **When** the operator renders layout `Focus` in portrait, **Then** that device’s frame slot holds a BMP at the profile portrait size, calibrated to the unit’s `panel_variant`.
2. **Given** registered devices for `eego-a4` or `xteink-x3`, **When** the operator renders the same layout, **Then** the BMP uses that profile’s dimensions rather than 480×800.
3. **Given** a PNG or BMP source image, **When** the operator sets it as the current frame, **Then** the pipeline dithers and stores a device-sized BMP.
4. **Given** a successful render, **When** the operator requests status, **Then** the CLI prints device id, profile id, layout, orientation, panel variant, content hash, and last render time.
5. **Given** two registered readers of the same model, **When** each reader pulls with its own token, **Then** each receives only its own frame.

---

### User Story 3 — Agent controls the dock over MCP (Priority: P2)

An MCP client on the tailnet calls the dock tools to drive the same control plane as the CLI. Each tool accepts an optional `device_id` and defaults to the primary registered device. Layout content is a caller-supplied structured payload persisted in the local state store. The daemon does not scrape external sources.

**Why this priority**: Agent-driven ambient status and art are core to the product, after a human can already operate the host.

**Independent Test**: Point a streamable-HTTP MCP client at the tailnet serve URL and invoke each tool once.

**Acceptance Scenarios**:

1. **Given** MCP is published with `tailscale serve` on HTTPS 8443 only, **When** a tailnet client lists tools, **Then** the dock, layout, and device-management tools are present with documented schemas that accept `device_id`.
2. **Given** a public Funnel hostname, **When** a client off the tailnet requests the MCP path, **Then** the request does not reach the MCP server.
3. **Given** `dock_playlist` with an ordered list of layouts or images, **When** `dock_refresh` or a scheduled tick runs, **Then** the frame store advances according to the playlist policy.

---

### User Story 4 — Core layouts follow the device profile (Priority: P2)

The owner selects `Command`, `AI Art`, `Focus`, or `Agent Feed` and views it in a supported orientation of the active profile, dithered for that panel. Layouts reflow for different resolutions and degrade controls for button-only devices. Visual structure, type scale, and panel preview rules are specified in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md); the interactive simulator is [`docs/mockup/index.html`](../../docs/mockup/index.html).

**Why this priority**: The dock needs a small, stable set of glanceable frames that work across the CrossPoint matrix.

**Independent Test**: Render each layout for at least two profiles with different resolutions and inspect dimensions, palette, and readability.

**Acceptance Scenarios**:

1. **Given** a registered `xteink-x4-pro` device whose `panel_variant` is `uc8279` and no `gray_levels` override, **When** `AI Art` is rendered in portrait, **Then** the BMP matches that profile’s portrait size and uses the `uc8279` palette-table levels 0/43/125/255 with dithering. A default X4 Pro reference device uses `ssd1677` and table levels 0/89/204/255 unless Step 0 stores a `Device.gray_levels` override.
2. **Given** a landscape orientation on an 800×480 native panel, **When** `Command` is rendered, **Then** the BMP is 800×480.
3. **Given** profile `xteink-x3`, **When** `Focus` is rendered, **Then** the BMP is 528×792 in portrait.
4. **Given** 1-bit fast mode, **When** `Focus` is rendered, **Then** the BMP is 1-bit and still profile-sized.
5. **Given** a buttons-only profile, **When** a layout is composed, **Then** it does not depend on touch targets.

---

### Edge cases

- Battery below 20%: firmware skips the sleep Wi-Fi join; the previous sleep image stays.
- Wi-Fi join exceeds 10 seconds, or the 15 second drain budget expires: download fails; previous `/sleep.bmp` stays.
- BMP larger than 1 MB: firmware rejects the download; host MUST refuse to publish such a file.
- Plugins setting disabled: `sleep.enter` never runs; setup docs MUST call this out.
- CUSTOM sleep mode not selected: `/sleep.bmp` may be ignored; setup docs MUST require CUSTOM sleep.
- Token in the path URL appears in logs: host logs MUST redact the token.
- Sleep-pull TLS: CrossPoint 2.1.0 and current `develop` `src/network/HttpDownloader.cpp` call `setInsecure()`. Step 0 MUST record whether the sleep-screen download uses that unverified path or a path that checks the certificate. If the pull is unverified, the endpoint MUST stay read-only, scoped to one device’s latest frame, and revocable per device. Frames MUST NOT carry sensitive secrets.
- Next-cycle sleep image: if Step 0 records that a fresh `/sleep.bmp` appears only on the following sleep, status and acceptance MUST describe the frame as queued until that next sleep.
- UC8279-class ghosting: frames MUST remain readable after a full refresh.
- Sleep-image rotation differs from host raster orientation: record the actual panel result per profile and adjust the pipeline.
- Unknown `device_id`: CLI and MCP MUST reject the request rather than falling back to a hardcoded X4 Pro size.
- Missing `device_id`: CLI and MCP MUST use the primary registered device.
- Charge-detect behavior at 100% (for example X4 Pro GPIO21): Phase 0–1 do not depend on `power_detect`; record the measurement for Phase 2.

## Requirements

### Functional requirements

- **FR-001**: Host MUST resolve a `Device`, load its `DeviceProfile`, and rasterize dock content to that profile’s width and height for the device orientation, then encode an uncompressed BMP under 1 MB.
- **FR-002**: Host MUST dither using `Device.gray_levels` when that override is set; otherwise it MUST use the palette table keyed by `Device.panel_variant`.
- **FR-003**: Host MUST offer optional 1-bit fast mode.
- **FR-004**: Host MUST store each device’s current frame and metadata (device id, profile id, layout, orientation, panel variant, hash, timestamps).
- **FR-005**: Host MUST serve each device’s current frame over HTTP GET on the Funnel listener, published with `tailscale funnel` on HTTPS 443, separate from the MCP `serve` listener on HTTPS 8443.
- **FR-006**: Funnel frame GET MUST use `/d/{device_id}/{token}/frame.bmp`, map that path token to one registered `Device`, and reject unauthenticated requests with 401.
- **FR-007**: Funnel MUST expose a read-only surface. Write methods MUST be rejected.
- **FR-008**: MCP and CLI MUST be reachable on the tailnet and MUST NOT be published on Funnel.
- **FR-009**: Repository MUST include an SD plugin with `device.json` `sleep.enter` download to `/sleep.bmp`.
- **FR-010**: Plugin config MUST hold the Funnel base URL and that device’s pull token without committing secrets.
- **FR-011**: CLI MUST support render, set-image, set-layout, update-widget, playlist, status, and refresh operations, each scoped by `device_id` and defaulting to the primary registered device.
- **FR-012**: MCP server MUST implement streamable HTTP and tools `dock_render`, `dock_set_image`, `dock_set_layout`, `dock_update_widget`, `dock_playlist`, `dock_status`, and `dock_refresh`.
- **FR-013**: Host MUST render layouts `Command`, `AI Art`, `Focus`, and `Agent Feed` using the snapshot-mode structure in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md). Snapshot `Command` MUST show last-rendered time. Snapshot `Focus` MUST show the focus target and session summary.
- **FR-014**: Phase 0–1 frames MUST render an `Updated HH:MM` stamp. Snapshot layouts MUST NOT present a live ticking clock or a live Pomodoro countdown.
- **FR-015**: Each core layout MUST render for the orientations declared by the active profile.
- **FR-016**: Failed device downloads MUST leave the previous `/sleep.bmp` in place (firmware stages the transfer; host MUST NOT publish partial files).
- **FR-017**: `dock_status` MUST report enough state for an operator to know what the next sleep should show, including device id and profile id. If Step 0 recorded next-cycle display, status MUST say the new frame is queued for the following sleep.
- **FR-018**: Renderer, layout engine, and HTTP/MCP APIs MUST NOT hardcode 480×800 or the X4 Pro as the only geometry.
- **FR-019**: Layouts MUST reflow for matrix sizes including 480×800, 800×480, 528×792, 552×768, and 768×552.
- **FR-020**: Phase 0–1 MUST run on CrossPoint Reader latest stable release forward, including ESP32-C3 devices without PSRAM.
- **FR-021**: CLI and MCP MUST register, update, and remove a `Device`; set the primary device; and rotate or revoke a device’s pull token. Exactly one registered device MUST have `is_primary: true`.
- **FR-022**: Layout payloads MUST be caller-supplied structured data persisted in the local state store. The host daemon MUST NOT scrape external sources.
- **FR-023**: The repository MUST scaffold all 11 current CrossPoint targets as `DeviceProfile` files marked `upstream-documented` until a physical unit of that model is tested.

### Non-functional requirements

- **NFR-001**: Frame updates are glanceable. The MVP refresh trigger is device sleep, measured in minutes or longer.
- **NFR-002**: Default visual path is calibrated grayscale. 1-bit is optional.
- **NFR-003**: Device remains a CrossPoint reader. MVP requires no firmware flash beyond a current stable CrossPoint install.
- **NFR-004**: Device pull works on any Wi-Fi that can reach the Funnel hostname.
- **NFR-005**: Secrets stay out of git. Example configs use placeholders.
- **NFR-006**: Host logs include request outcome and frame hash, with tokens redacted.
- **NFR-007**: Full-refresh guidance is documented for operators, with extra caution for UC8279-class panels.
- **NFR-008**: Adding a CrossPoint board is a new profile record plus verification notes, not a renderer fork.

### Key entities

- **DeviceProfile**: `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controllers`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`, `verification_status`.
- **Device**: `device_id`, `profile_id`, `panel_variant`, optional `gray_levels`, `orientation`, `is_primary`, `pull_token`, and a per-device frame slot.
- **Frame**: Current BMP bytes plus metadata (device id, profile id, layout id, orientation, panel variant, mode, hash, rendered_at).
- **Playlist**: Ordered entries (layout or image), current index, advance policy, scoped to a device.
- **Plugin config**: Funnel base URL and that device’s pull token, optional orientation hint.
- **Pull token**: Per-device secret for Funnel GET. The host maps the token to one registered `Device`.

## Success criteria

- **SC-001**: On a reference CrossPoint stable reader, a sleep on a non-LAN Wi-Fi network fetches the host frame. The sleep screen shows that frame on the cycle Step 0 recorded: the same sleep, or the following sleep.
- **SC-002**: Unauthenticated Funnel GET returns 401; a GET of `/d/{device_id}/{token}/frame.bmp` with the matching token returns the current BMP.
- **SC-003**: MCP tool list and CLI help both expose the control, layout, and device-management operations and a device selector.
- **SC-004**: Four layouts produce correctly sized BMPs for at least two profiles with different resolutions, using each device’s `gray_levels` override or the palette keyed by `panel_variant`.
- **SC-005**: Hardware verification checklist in this spec is filled in for the reference unit and stored with the milestone notes.
- **SC-006**: A failed pull (bad token or host offline) leaves the previous sleep image visible.
- **SC-007**: A C3 profile completes the Phase 0 pull path in [`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) or [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu), or on a physical C3 unit. A paper-only architecture note does not satisfy this criterion. Simulator success does not mark the profile `hardware-verified`.

## Out of scope

- Phase 2 live dock. That later phase is a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app on a CrossPoint build that includes the `dessen` runtime, not a firmware fork. Timer-wake support and 4-level grayscale drawing in `dessen` / XPUI are open Phase 2 checks.
- Native Tailnet client on device. The current `dessen` ABI has no Tailnet client; Phase 2 keeps Funnel HTTPS pull.
- Firmware fork of any kind.
- On-device HTML/SVG rendering.
- Multi-device fleets beyond per-device frame slots and per-device playlists. Each registered device keeps its own playlist.
- Public MCP or unauthenticated frame URLs.
- Stock CrossPoint dashboard features.
- Boards CrossPoint does not yet fully support.
- Nightly-only firmware as the Phase 0–1 baseline.

## Assumptions

- Reference unit runs CrossPoint Reader latest stable, or a later stable release, with SD plugins available.
- Owner can enable Plugins and CUSTOM sleep mode.
- Owner can run Tailscale on the host and publish Funnel.
- Host has network access to render sources (local templates; optional generative image backend configured by the owner).
- Each registered reader has its own frame slot. Two readers of the same model do not share a frame. The primary registered device is the default tool target.

## Open questions (verify on hardware)

Record answers in milestone M0 notes before declaring Phase 0 complete. Start with the X4 Pro reference profile; repeat the geometry and sleep-image checks for each additional profile as units become available.

1. Exact CrossPoint stable version / git describe on the unit.
2. Panel controller probed at boot, stored as `Device.panel_variant`, and gray levels observed on that unit. Step 0 also compares a gray-ramp BMP (`0, 85, 170, 255` versus the palette-table levels for that controller) to see whether firmware maps standard BMP grays or passes raw levels.
3. Intended dock orientation and how `/sleep.bmp` is rotated on the panel.
4. `power_detect` behavior at full charge, where the profile has a charge line (X4 Pro GPIO21 STAT).
5. Whether CUSTOM sleep + plugin download shows the new BMP on the same sleep cycle or the next one. This is a Step 0 check. The next-cycle branch changes Phase 1 acceptance as described above.
6. Whether the sleep-screen plugin download verifies the Funnel HTTPS certificate. CrossPoint 2.1.0 and current `develop` `HttpDownloader.cpp` call `setInsecure()`. Record the sleep-pull outcome plainly: verified, or unverified.
7. Measured sleep-drain timing on the owner’s Wi-Fi (join + download vs 10 s / 15 s budgets).
8. Frontlight, touch, and Home-pad behavior while the sleep image is showing, when the profile has those inputs (informational for Phase 2).
9. Whether the same plugin install steps work on a second profile with a different resolution.

## Constitution alignment

This feature implements principles I–VI: calibrated still frames, host-side rendering, Funnel pull plus private MCP, SD plugin on stock CrossPoint stable, spec-driven workflow, and `DeviceProfile` plus registered `Device` records as the geometry, panel-variant, and capability source.
