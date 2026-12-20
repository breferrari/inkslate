# Feature Specification: Smart Dock MVP

**Feature Branch**: `001-smart-dock-mvp`  
**Created**: 2026-12-20  
**Status**: Draft  
**Input**: Phase 0 + Phase 1 of the inkslate roadmap — zero-firmware sleep-image dock on CrossPoint Reader (latest stable release forward), then CLI and MCP control over Tailscale, driven by `DeviceProfile`.

## Problem statement

A CrossPoint reader spends idle time showing a static sleep image. inkslate turns that idle panel into a desk dock: glanceable widgets, generative e-ink art, and ambient status, controllable from a CLI and from MCP clients, including when the reader and the home server sit on different networks.

The product supports every device that CrossPoint Reader ships, not a single board. The Xteink X4 Pro is one reference profile used for early bring-up.

Stock CrossPoint will not grow a dashboard or a new network protocol (`SCOPE.md`; closed PRs #408, #1083, #1555, #3588, #4725). The MVP therefore renders on a host, serves a finished BMP sized for the active `DeviceProfile`, and uses the existing SD plugin `sleep.enter` download to place `/sleep.bmp` on the device. Those plugin, sleep-screen, HTTP, and grayscale BMP surfaces are in CrossPoint stable. Remote reachability uses Tailscale: private MCP/CLI on the tailnet, token-gated Funnel HTTPS for the device pull.

## User scenarios and testing

### User Story 1 — Sleep image becomes the dock frame (Priority: P1)

The owner puts a supported CrossPoint reader to sleep on the desk. The reader joins Wi-Fi, downloads the latest host-rendered BMP for its profile, and shows it as the sleep screen. This works on home Wi-Fi and on any other network that can reach the Funnel URL.

**Why this priority**: Without a visible frame on unmodified stable firmware, nothing else in the product matters.

**Independent Test**: Enable the inkslate SD plugin on a stable CrossPoint reader, sleep the device, and confirm the panel shows the host BMP rather than the previous sleep image.

**Acceptance Scenarios**:

1. **Given** a rendered BMP matching the active profile’s width and height and a valid plugin token, **When** the device enters sleep with battery ≥ 20% and a saved network in range, **Then** `/sleep.bmp` is replaced and the CUSTOM sleep screen shows that frame.
2. **Given** the device is on a Wi-Fi network other than the host LAN, **When** it sleeps, **Then** it still fetches the frame through the Funnel HTTPS URL.
3. **Given** the Funnel token is wrong or the host is down, **When** the device sleeps, **Then** the previous `/sleep.bmp` remains and the reader still enters sleep.
4. **Given** an ESP32-C3 profile such as `xteink-x4`, **When** the same sleep pull runs, **Then** the frame appears without requiring PSRAM or a firmware fork.

---

### User Story 2 — Operator renders and inspects frames from the CLI (Priority: P1)

The owner runs a CLI on a tailnet machine to select a device profile, render a layout, push a prepared image, inspect status, and request a refresh of the stored frame.

**Why this priority**: Phase 0 needs a way to produce frames; Phase 1 makes that operable without hand-editing files.

**Independent Test**: From a tailnet client, run the CLI against the host with a profile id and confirm a new BMP of that profile’s size appears in the frame store and on the Funnel GET.

**Acceptance Scenarios**:

1. **Given** the host is running and profile `xteink-x4-pro` is selected, **When** the operator renders layout `Focus` in portrait, **Then** the frame store holds a BMP at that profile’s portrait size, calibrated to the profile palette.
2. **Given** profile `eego-a4` or `xteink-x3`, **When** the operator renders the same layout, **Then** the BMP uses that profile’s dimensions rather than 480×800.
3. **Given** a PNG or BMP source image, **When** the operator sets it as the current frame, **Then** the pipeline dithers and stores a profile-sized BMP.
4. **Given** a successful render, **When** the operator requests status, **Then** the CLI prints profile id, layout, orientation, panel palette, content hash, and last render time.

---

### User Story 3 — Agent controls the dock over MCP (Priority: P2)

An MCP client on the tailnet calls `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_refresh` to drive the same control plane as the CLI. Each tool accepts a device profile id.

**Why this priority**: Agent-driven ambient status and art are core to the product, after a human can already operate the host.

**Independent Test**: Point a streamable-HTTP MCP client at the tailnet serve URL and invoke each tool once.

**Acceptance Scenarios**:

1. **Given** MCP is published with `tailscale serve` only, **When** a tailnet client lists tools, **Then** the five dock tools are present with documented schemas that include `profile_id`.
2. **Given** a public Funnel hostname, **When** a client off the tailnet requests the MCP path, **Then** the request does not reach the MCP server.
3. **Given** `dock_playlist` with an ordered list of layouts or images, **When** `dock_refresh` or a scheduled tick runs, **Then** the frame store advances according to the playlist policy.

---

### User Story 4 — Core layouts follow the device profile (Priority: P2)

The owner selects `Command`, `AI Art`, `Focus`, or `Agent Feed` and views it in a supported orientation of the active profile, dithered for that panel. Layouts reflow for different resolutions and degrade controls for button-only devices. Visual structure, type scale, and panel preview rules are specified in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md); the interactive simulator is [`docs/mockup/index.html`](../../docs/mockup/index.html).

**Why this priority**: The dock needs a small, stable set of glanceable frames that work across the CrossPoint matrix.

**Independent Test**: Render each layout for at least two profiles with different resolutions and inspect dimensions, palette, and readability.

**Acceptance Scenarios**:

1. **Given** profile `xteink-x4-pro` with palette `uc8279`, **When** `AI Art` is rendered in portrait, **Then** the BMP matches that profile’s portrait size and uses gray levels 0/43/125/255 with dithering.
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
- Token leaked via URL query string in logs: host logs MUST redact the token.
- UC8279-class ghosting: frames MUST remain readable after a full refresh.
- Sleep-image rotation differs from host raster orientation: record the actual panel result per profile and adjust the pipeline.
- Unknown `profile_id`: CLI and MCP MUST reject the request rather than falling back to a hardcoded X4 Pro size.
- Charge-detect behavior at 100% (for example X4 Pro GPIO21): Phase 0–1 do not depend on `power_detect`; record the measurement for Phase 2.

## Requirements

### Functional requirements

- **FR-001**: Host MUST load a `DeviceProfile` and rasterize dock content to that profile’s width and height for the chosen orientation, then encode an uncompressed BMP under 1 MB.
- **FR-002**: Host MUST dither using the profile’s `gray_levels`.
- **FR-003**: Host MUST offer optional 1-bit fast mode.
- **FR-004**: Host MUST store the current frame and metadata (profile id, layout, orientation, palette, hash, timestamps).
- **FR-005**: Host MUST serve the current frame over HTTP GET, suitable for `tailscale funnel`.
- **FR-006**: Funnel frame GET MUST require a bearer token and MUST reject unauthenticated requests with 401.
- **FR-007**: Funnel MUST expose a read-only surface. Write methods MUST be rejected.
- **FR-008**: MCP and CLI MUST be reachable on the tailnet and MUST NOT be published on Funnel.
- **FR-009**: Repository MUST include an SD plugin with `device.json` `sleep.enter` download to `/sleep.bmp`.
- **FR-010**: Plugin config MUST hold the Funnel base URL, token, and profile id without committing secrets.
- **FR-011**: CLI MUST support render, set-image, playlist, status, and refresh operations, each scoped by profile.
- **FR-012**: MCP server MUST implement streamable HTTP and tools `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_refresh`.
- **FR-013**: Host MUST render layouts `Command`, `AI Art`, `Focus`, and `Agent Feed` using the structure in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md).
- **FR-014**: Each core layout MUST render for the orientations declared by the active profile.
- **FR-015**: Failed device downloads MUST leave the previous `/sleep.bmp` in place (firmware stages the transfer; host MUST NOT publish partial files).
- **FR-016**: `dock_status` MUST report enough state for an operator to know what the next sleep should show, including profile id.
- **FR-017**: Renderer, layout engine, and HTTP/MCP APIs MUST NOT hardcode 480×800 or the X4 Pro as the only geometry.
- **FR-018**: Layouts MUST reflow for matrix sizes including 480×800, 800×480, 528×792, 552×768, and 768×552.
- **FR-019**: Phase 0–1 MUST run on CrossPoint Reader latest stable release forward, including ESP32-C3 devices without PSRAM.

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

- **DeviceProfile**: `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controller`, `gray_levels`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`.
- **Frame**: Current BMP bytes plus metadata (profile id, layout id, orientation, palette, mode, hash, rendered_at).
- **Playlist**: Ordered entries (layout or image), current index, advance policy.
- **Plugin config**: Funnel base URL, token, profile id, optional orientation hint.
- **Pull token**: Shared secret for Funnel GET.

## Success criteria

- **SC-001**: On a reference CrossPoint stable reader, a sleep cycle on a non-LAN Wi-Fi network replaces the sleep screen with the host frame.
- **SC-002**: Unauthenticated Funnel GET returns 401; authenticated GET returns the current BMP.
- **SC-003**: MCP tool list and CLI help both expose the five control operations and a profile selector.
- **SC-004**: Four layouts produce correctly sized BMPs for at least two profiles with different resolutions, using each profile’s palette.
- **SC-005**: Hardware verification checklist in this spec is filled in for the reference unit and stored with the milestone notes.
- **SC-006**: A failed pull (bad token or host offline) leaves the previous sleep image visible.
- **SC-007**: A C3 profile can complete the Phase 0 pull path on paper from the architecture; on-device C3 confirmation is recorded when a unit is available.

## Out of scope

- Always-on dock activity, `preventAutoSleep()`, timer wake, charge wake.
- Native Tailnet client on device.
- Firmware fork of any kind.
- On-device HTML/SVG rendering.
- Multi-device fleets and per-device playlists (profiles themselves are in scope).
- Public MCP or unauthenticated frame URLs.
- Stock CrossPoint dashboard features.
- Boards CrossPoint does not yet fully support.
- Nightly-only firmware as the Phase 0–1 baseline.

## Assumptions

- Reference unit runs CrossPoint Reader latest stable, or a later stable release, with SD plugins available.
- Owner can enable Plugins and CUSTOM sleep mode.
- Owner can run Tailscale on the host and publish Funnel.
- Host has network access to render sources (local templates; optional generative image backend configured by the owner).
- One reader is attached to a given host frame store in the MVP; the renderer still keys output by profile.

## Open questions (verify on hardware)

Record answers in milestone M0 notes before declaring Phase 0 complete. Start with the X4 Pro reference profile; repeat the geometry and sleep-image checks for each additional profile as units become available.

1. Exact CrossPoint stable version / git describe on the unit.
2. Panel controller probed at boot and observed gray levels.
3. Intended dock orientation and how `/sleep.bmp` is rotated on the panel.
4. `power_detect` behavior at full charge, where the profile has a charge line (X4 Pro GPIO21 STAT).
5. Whether CUSTOM sleep + plugin download reliably shows the new BMP on the same sleep cycle.
6. Whether outbound HTTPS to the Funnel hostname succeeds on the stable build in use (TLS without CA bundle).
7. Measured sleep-drain timing on the owner’s Wi-Fi (join + download vs 10 s / 15 s budgets).
8. Frontlight, touch, and Home-pad behavior while the sleep image is showing, when the profile has those inputs (informational for Phase 2).
9. Whether the same plugin install steps work on a second profile with a different resolution.

## Constitution alignment

This feature implements principles I–VI: calibrated still frames, host-side rendering, Funnel pull plus private MCP, SD plugin on stock CrossPoint stable, spec-driven workflow, and `DeviceProfile` as the geometry and capability source.
