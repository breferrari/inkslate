# inkslate Constitution

**Version**: 1.0.0  
**Ratified**: 2026-12-20  
**Status**: Binding

inkslate turns an XTEINK X4 Pro running Crosspoint Nightly into a smart desk dock display. These principles govern every spec, plan, and implementation. A change that violates a principle requires an explicit constitution amendment before it lands.

## Core Principles

### I. Respect e-ink physics (NON-NEGOTIABLE)

The panel is a 4.3" 480×800, 4-level grayscale e-ink display. Updates are glanceable and measured in minutes. Animation, sub-second refresh loops, and LCD-style dashboards are out of scope.

- Dock frames MUST be designed for still, high-contrast layouts that remain readable after a full refresh.
- The host and any firmware path MUST schedule periodic full refreshes to clear ghosting. UC8279 panels are especially sensitive (see Crosspoint issue #4154).
- Default output MUST be panel-calibrated 4-level grayscale with ordered or Floyd–Steinberg dithering, using the measured gray levels for the probed controller (SSD1677, UC8279, UC8179, or the even-spaced default).
- A 1-bit fast mode MAY be offered for text-heavy frames. It MUST remain optional and MUST NOT replace the calibrated 4-level path as the default for art and mixed layouts.
- Partial or fast updates, when used later, MUST still yield to a full refresh on a documented cadence.

**Rationale:** E-ink retains charge. Ignoring refresh physics produces ghosting, crushed midtones, and unreadable dock frames.

### II. Thin device, smart host (NON-NEGOTIABLE)

Rendering and control stay on the host. The X4 Pro displays a finished frame.

- HTML, SVG, photographs, and generative art MUST be composed and rasterized on the host to 480×800 (portrait) or 800×480 (landscape).
- Dithering, grayscale quantization, and BMP encoding MUST run on the host.
- MCP tools and the CLI MUST run on the host.
- Device-side work MUST stay limited to fetching a frame, writing it to SD, and showing it (sleep image in Phase 0–1; a dock activity in a later firmware path).
- The device MUST remain usable as a Crosspoint reader. Dock mode MUST provide a clear return path to the reader.

**Rationale:** The ESP32-S3 can fetch and blit a BMP. Layout engines, font stacks, and image models belong on a machine with RAM, TLS trust stores, and a real filesystem.

### III. Remote-first networking (NON-NEGOTIABLE)

The dock MUST work on any Wi-Fi network. Placement of the device and the home server MUST NOT matter.

- Default path (Phase 0–1): MCP and CLI stay private on the tailnet (`tailscale serve`). The device pulls the latest frame from a single token-gated, read-only HTTPS endpoint published with `tailscale funnel`.
- The Funnel surface MUST be read-only, token-authenticated, and limited to the current frame (and, if needed, a small status document). Write APIs, MCP, and the CLI MUST remain off Funnel.
- Crosspoint outbound TLS currently ships without a CA bundle. Tokens MUST be treated as bearer secrets, rotated, and kept out of logs and public READMEs.
- An optional Phase 2 firmware fork MAY join the tailnet natively (TailTiny or MicroLink, building on `junr03/crosspoint-reader` work related to upstream PR #4725) so the public Funnel endpoint can be removed. That path is optional and MUST remain isolated from the default host design.

**Rationale:** The reader already joins ordinary Wi-Fi and can HTTPS GET. Tailscale gives the host a stable private control plane and a narrow public pull URL without requiring the device to sit on the home LAN.

### IV. Upstream Crosspoint hygiene (NON-NEGOTIABLE)

inkslate prefers stock Crosspoint Nightly plus SD-card plugins. Firmware forks are a last resort.

- Phase 0–1 MUST use the existing SD plugin surfaces (`/plugins/<name>/device.json`, `sleep.enter` download to `/sleep.bmp`) and MUST NOT require a custom firmware build.
- The in-progress Crosspoint plugin runtime in PR #4559 MUST be evaluated before any `DockActivity` fork is started.
- A custom `DockActivity` firmware fork, if required for always-on dock mode, MUST live in a clearly isolated tree, remain GPL-3.0, and keep reader behavior intact.
- Upstream `SCOPE.md` rejects dashboards, active connectivity, and new core network protocols. inkslate MUST treat those features as downstream work and MUST NOT depend on them landing in stock Crosspoint.

**Rationale:** Nightly firmware moves quickly. SD plugins survive upgrades. A dirty fork becomes unmaintainable within weeks.

### V. Spec-driven development (NON-NEGOTIABLE)

Every feature starts as a numbered spec directory before implementation.

- New work MUST land as `specs/NNN-<slug>/spec.md`, then `plan.md`, then `tasks.md`.
- `spec.md` defines the problem, user stories, requirements, out-of-scope items, and open hardware questions.
- `plan.md` records the technical approach, contracts, and constitution check.
- `tasks.md` is an ordered, checkable implementation list.
- Implementation MUST NOT start until those three files exist and the constitution check in `plan.md` passes.
- Hardware facts that are still unverified on the target unit MUST be listed as open questions and closed during the hardware-verification milestone.

**Rationale:** The product spans host software, Tailscale, SD plugins, and possibly a GPL firmware fork. Specs keep those surfaces aligned.

## Additional constraints

- Target device is the XTEINK X4 Pro. Other Crosspoint boards are out of scope until a later spec.
- Target firmware is Crosspoint Nightly on Free-Ink SDK.
- Host control plane is Tailscale. Public exposure is limited to the token-gated Funnel pull endpoint in the default path.
- Frame contract for the MVP is an uncompressed BMP at panel resolution, under the plugin download cap of 1 MB.
- Secrets (Funnel tokens, Tailscale auth keys) MUST stay in host config and device plugin config files. They MUST NOT be committed.

## Governance

This constitution supersedes informal design notes. Amendments require an update to this file, a version bump, and a short rationale in the commit that changes it.

Every `plan.md` MUST include a constitution check covering principles I–V. A justified exception MUST be recorded in that plan’s complexity table before implementation proceeds.

Hardware measurements that contradict `docs/hardware-and-firmware.md` MUST update that document and any affected specs before dependent implementation continues.
