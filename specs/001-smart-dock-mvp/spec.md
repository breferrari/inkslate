# Feature Specification: Smart Dock MVP

**Feature Branch**: `001-smart-dock-mvp`  
**Created**: 2026-12-20  
**Status**: Draft  
**Input**: Phase 0 + Phase 1 of the inkslate roadmap — zero-firmware sleep-image dock, then CLI and MCP control over Tailscale.

## Problem statement

An XTEINK X4 Pro running Crosspoint Nightly is a capable e-reader that spends idle time showing a static sleep image. The owner wants that idle panel to act as a desk dock: glanceable widgets, generative e-ink art, and ambient status, controllable from a CLI and from MCP clients, including when the reader and the home server sit on different networks.

Stock Crosspoint will not grow a dashboard or a new network protocol (`SCOPE.md`; closed PRs #408, #1083, #1555, #3588, #4725). The MVP therefore renders on a host, serves a finished BMP, and uses the existing SD plugin `sleep.enter` download to place `/sleep.bmp` on the device. Remote reachability uses Tailscale: private MCP/CLI on the tailnet, token-gated Funnel HTTPS for the device pull.

## User scenarios and testing

### User Story 1 — Sleep image becomes the dock frame (Priority: P1)

The owner puts the X4 Pro to sleep on the desk. The reader joins Wi-Fi, downloads the latest host-rendered BMP, and shows it as the sleep screen. This works on home Wi-Fi and on any other network that can reach the Funnel URL.

**Why this priority**: Without a visible frame on unmodified firmware, nothing else in the product matters.

**Independent Test**: Enable the inkslate SD plugin, sleep the device, and confirm the panel shows the host BMP rather than the previous sleep image.

**Acceptance Scenarios**:

1. **Given** a rendered 480×800 BMP in the host frame store and a valid plugin token, **When** the device enters sleep with battery ≥ 20% and a saved network in range, **Then** `/sleep.bmp` is replaced and the CUSTOM sleep screen shows that frame.
2. **Given** the device is on a Wi-Fi network other than the host LAN, **When** it sleeps, **Then** it still fetches the frame through the Funnel HTTPS URL.
3. **Given** the Funnel token is wrong or the host is down, **When** the device sleeps, **Then** the previous `/sleep.bmp` remains and the reader still enters sleep.

---

### User Story 2 — Operator renders and inspects frames from the CLI (Priority: P1)

The owner runs a CLI on a tailnet machine to render a layout, push a prepared image, inspect status, and request a refresh of the stored frame.

**Why this priority**: Phase 0 needs a way to produce frames; Phase 1 makes that operable without hand-editing files.

**Independent Test**: From a tailnet client, run the CLI against the host and confirm a new BMP appears in the frame store and on the Funnel GET.

**Acceptance Scenarios**:

1. **Given** the host is running, **When** the operator runs the render command for layout `Focus` in portrait, **Then** the frame store holds a 480×800 BMP calibrated to the configured panel palette.
2. **Given** a PNG or BMP source image, **When** the operator sets it as the current frame, **Then** the pipeline dithers and stores a panel-sized BMP.
3. **Given** a successful render, **When** the operator requests status, **Then** the CLI prints layout, orientation, panel profile, content hash, and last render time.

---

### User Story 3 — Agent controls the dock over MCP (Priority: P2)

An MCP client on the tailnet calls `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_refresh` to drive the same control plane as the CLI.

**Why this priority**: Agent-driven ambient status and art are core to the product, after a human can already operate the host.

**Independent Test**: Point a streamable-HTTP MCP client at the tailnet serve URL and invoke each tool once.

**Acceptance Scenarios**:

1. **Given** MCP is published with `tailscale serve` only, **When** a tailnet client lists tools, **Then** the five dock tools are present with documented schemas.
2. **Given** a public Funnel hostname, **When** a client off the tailnet requests the MCP path, **Then** the request does not reach the MCP server.
3. **Given** `dock_playlist` with an ordered list of layouts or images, **When** `dock_refresh` or a scheduled tick runs, **Then** the frame store advances according to the playlist policy.

---

### User Story 4 — Core layouts in both orientations (Priority: P2)

The owner selects `Command`, `AI Art`, `Focus`, or `Agent Feed` and views it in portrait or landscape, dithered for the panel.

**Why this priority**: The dock needs a small, stable set of glanceable frames before more layouts are added.

**Independent Test**: Render each layout in both orientations to files and inspect dimensions, palette, and readability.

**Acceptance Scenarios**:

1. **Given** panel profile `uc8279`, **When** `AI Art` is rendered in portrait, **Then** the BMP is 480×800 and uses gray levels 0/43/125/255 with dithering.
2. **Given** orientation `landscape`, **When** `Command` is rendered, **Then** the BMP is 800×480.
3. **Given** 1-bit fast mode, **When** `Focus` is rendered, **Then** the BMP is 1-bit and still panel-sized.

---

### Edge cases

- Battery below 20%: firmware skips the sleep Wi-Fi join; the previous sleep image stays.
- Wi-Fi join exceeds 10 seconds, or the 15 second drain budget expires: download fails; previous `/sleep.bmp` stays.
- BMP larger than 1 MB: firmware rejects the download; host MUST refuse to publish such a file.
- Plugins setting disabled: `sleep.enter` never runs; setup docs MUST call this out.
- CUSTOM sleep mode not selected: `/sleep.bmp` may be ignored; setup docs MUST require CUSTOM sleep.
- Token leaked via URL query string in logs: host logs MUST redact the token.
- UC8279 ghosting: frames MUST remain readable after a full refresh; verification includes a ghosting check on that controller if the unit has it.
- Landscape sleep-image presentation differs from host raster orientation: record the actual panel result and adjust the pipeline.
- Charge termination at 100% reads GPIO21 as idle: Phase 0–1 do not depend on GPIO21; record the measurement for Phase 2.

## Requirements

### Functional requirements

- **FR-001**: Host MUST rasterize dock content to 480×800 or 800×480 and encode an uncompressed BMP under 1 MB.
- **FR-002**: Host MUST dither to 4-level grayscale using the configured panel palette (SSD1677, UC8279, UC8179, or default 0/85/170/255).
- **FR-003**: Host MUST offer optional 1-bit fast mode.
- **FR-004**: Host MUST store the current frame and metadata (layout, orientation, palette, hash, timestamps).
- **FR-005**: Host MUST serve the current frame over HTTP GET, suitable for `tailscale funnel`.
- **FR-006**: Funnel frame GET MUST require a bearer token and MUST reject unauthenticated requests with 401.
- **FR-007**: Funnel MUST expose a read-only surface. Write methods MUST be rejected.
- **FR-008**: MCP and CLI MUST be reachable on the tailnet and MUST NOT be published on Funnel.
- **FR-009**: Repository MUST include an SD plugin with `device.json` `sleep.enter` download to `/sleep.bmp`.
- **FR-010**: Plugin config MUST hold the Funnel base URL and token without committing secrets.
- **FR-011**: CLI MUST support render, set-image, playlist, status, and refresh operations.
- **FR-012**: MCP server MUST implement streamable HTTP and tools `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_refresh`.
- **FR-013**: Host MUST render layouts `Command`, `AI Art`, `Focus`, and `Agent Feed`.
- **FR-014**: Each core layout MUST render in portrait and landscape.
- **FR-015**: Failed device downloads MUST leave the previous `/sleep.bmp` in place (firmware stages the transfer; host MUST NOT publish partial files).
- **FR-016**: `dock_status` MUST report enough state for an operator to know what the next sleep should show.

### Non-functional requirements

- **NFR-001**: Frame updates are glanceable. The MVP refresh trigger is device sleep, measured in minutes or longer.
- **NFR-002**: Default visual path is calibrated 4-level grayscale. 1-bit is optional.
- **NFR-003**: Device remains a Crosspoint reader. MVP requires no firmware flash.
- **NFR-004**: Device pull works on any Wi-Fi that can reach the Funnel hostname.
- **NFR-005**: Secrets stay out of git. Example configs use placeholders.
- **NFR-006**: Host logs include request outcome and frame hash, with tokens redacted.
- **NFR-007**: Full-refresh guidance is documented for operators, with extra caution for UC8279.

### Key entities

- **Frame**: Current BMP bytes plus metadata (layout id, orientation, palette, mode, hash, rendered_at).
- **Panel profile**: Controller id and four gray levels used by the dither pipeline.
- **Playlist**: Ordered entries (layout or image), current index, advance policy.
- **Plugin config**: Funnel base URL, token, optional orientation hint.
- **Pull token**: Shared secret for Funnel GET.

## Success criteria

- **SC-001**: On the target X4 Pro, a sleep cycle on a non-LAN Wi-Fi network replaces the sleep screen with the host frame.
- **SC-002**: Unauthenticated Funnel GET returns 401; authenticated GET returns the current BMP.
- **SC-003**: MCP tool list and CLI help both expose the five control operations.
- **SC-004**: Four layouts × two orientations produce correctly sized BMPs using the unit’s palette.
- **SC-005**: Hardware verification checklist in this spec is filled in and stored with the milestone notes.
- **SC-006**: A failed pull (bad token or host offline) leaves the previous sleep image visible.

## Out of scope

- Always-on dock activity, `preventAutoSleep()`, timer wake, GPIO21 wake-on-charge.
- Native Tailnet client on the ESP32-S3.
- Firmware fork of any kind.
- On-device HTML/SVG rendering.
- Multi-device management.
- Public MCP or unauthenticated frame URLs.
- Stock Crosspoint dashboard features.
- X3 / non-Pro X4 / other boards.

## Assumptions

- Target unit runs Crosspoint Nightly with SD plugins available.
- Owner can enable Plugins and CUSTOM sleep mode.
- Owner can run Tailscale on the host and publish Funnel.
- Host has network access to render sources (local templates; optional generative image backend configured by the owner).
- One X4 Pro is in scope for the MVP.

## Open questions (verify on hardware)

Record answers in milestone M0 notes before declaring Phase 0 complete.

1. Exact Crosspoint Nightly version / git describe on the unit.
2. Panel controller probed at boot (SSD1677, UC8279, or UC8179) and observed gray levels.
3. Intended dock orientation (portrait vs landscape) and how `/sleep.bmp` is rotated on the panel.
4. GPIO21 / charger STAT behavior at 100% charge, including whether the firmware reports charging vs unplugged.
5. Whether CUSTOM sleep + plugin download reliably shows the new BMP on the same sleep cycle.
6. Whether outbound HTTPS to the Funnel hostname succeeds on the Nightly build in use (TLS without CA bundle).
7. Measured sleep-drain timing on the owner’s Wi-Fi (join + download vs 10 s / 15 s budgets).
8. Frontlight and Home-pad behavior while the sleep image is showing (informational for Phase 2).

## Constitution alignment

This feature implements principles I–V: calibrated still frames, host-side rendering, Funnel pull plus private MCP, SD plugin on stock firmware, and this spec directory as the start of implementation.
