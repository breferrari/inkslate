# inkslate Constitution

**Version**: 1.8.0  
**Ratified**: 2026-12-20  
**Amended**: 2026-12-27  
**Status**: Binding

inkslate is an open-source smart dock display platform for every device supported by CrossPoint Reader. A `DeviceProfile` describes a hardware model. A registered `Device` is one reader. The Xteink X4 Pro is one reference profile. These principles govern every spec, plan, and implementation. A change that violates a principle requires an explicit constitution amendment before it lands.

Implementation details such as listen ports, URL paths, layout field lists, and the preferred Phase 2 runtime live in [`docs/decisions.md`](../../docs/decisions.md), [`docs/architecture.md`](../../docs/architecture.md), and the active plan. Changing those details does not require a constitution amendment.

## Amendment log

- **1.1.0** (2026-12-20): Scope expanded from a single X4 Pro product to all CrossPoint devices. Renderer, layout engine, and HTTP/MCP APIs MUST be driven by `DeviceProfile`. Phase 0–1 target CrossPoint Reader latest stable release forward.
- **1.2.0** (2026-12-20): Split shared model specs (`DeviceProfile`) from per-unit records (`Device`). A `Device` carries `panel_variant`, optional `gray_levels`, `orientation`, `is_primary`, pull token, and frame slot. APIs accept optional `device_id` and default to the primary registered device. Profile `verification_status` is `upstream-documented` until a physical unit is tested, then `hardware-verified`.
- **1.3.0** (2026-12-20): Keep durable principles here. Move ports, the frame URL path, Command layout fields, and Phase 2 runtime exclusivity into decisions, architecture, and the plan. Full layout composition stays on the host. Device and token management stay on the operator CLI. Phase 2 prefers `Free-Ink/dessen` and may use a recorded fallback if that runtime stalls.
- **1.4.0** (2026-12-20): The sleep-frame contract is a native-palette BMP at the sleep screen’s exact size, so CrossPoint can draw it on the fast path. `Device.gray_levels` is a host-side perceptual model used while dithering, not the BMP palette. Phase 2 still prefers `Free-Ink/dessen`, and a documented firmware-fork fallback is allowed through an ADR if that runtime stalls or cannot expose the required syscalls.
- **1.5.0** (2026-12-21): Interactive pages MUST verify frame and action-map integrity, and action signing keys MUST NOT travel in a URL. The gray-level table is keyed by `profile_id` and `panel_variant`, because upstream drivers report measured levels per board. Adds `sleep_screen_size` to the required `DeviceProfile` fields.
- **1.5.1** (2026-12-21): Principle V requires the host stack to be recorded in the plan and no longer names the stack itself. The choice lives in `plan.md`.
- **1.6.0** (2026-12-21): Interface text, rules, and fills MUST use the native gray levels without dithering. Dithering applies to images.
- **1.6.1** (2026-12-21): The full-refresh duty applies to whichever runtime controls refresh. In Phases 0–1 that is the firmware, so the project documents operator guidance instead.
- **1.6.2** (2026-12-21): The frame contract names `sleep_screen_size`, matching principle I, instead of the profile’s resolution.
- **1.7.0** (2026-12-21): In Phase 2 a device app MAY lay out and draw a host-sent description built from a fixed component vocabulary. On an X4 Pro, a full host frame took seconds to draw inside the app sandbox, printed every gray as solid ink, and could not mark a button. The host still decides the content, and pictures are still rendered on the host.
- **1.7.1** (2026-12-21): Principle III names the screen description beside the frame as something the device pulls from the read-only endpoint. It adds no write route.
- **1.8.0** (2026-12-27): Principle V keeps the tasks of a feature in `backlog/`, where each points at its spec. No `tasks.md` is written for new work. The `tasks.md` of an earlier spec stays as the record of what was done.

## Core Principles

### I. Respect e-ink physics (NON-NEGOTIABLE)

Every supported panel is e-ink. Updates are glanceable and measured in minutes. Animation, sub-second refresh loops, and LCD-style dashboards are out of scope.

- Dock frames MUST be designed for still, high-contrast layouts that remain readable after a full refresh.
- Any runtime that controls refresh MUST schedule periodic full refreshes to clear ghosting. In Phases 0–1 the firmware draws the sleep screen and the host cannot schedule a refresh, so operator guidance MUST be documented instead. UC8279-class panels are especially sensitive (see CrossPoint issue #4154).
- Default output MUST be panel-calibrated grayscale. Images MUST be dithered, with ordered or Floyd–Steinberg dithering. Interface text, rules, and fills MUST be drawn in the native gray levels without dithering, so flat areas stay flat on the panel. Use the registered `Device.gray_levels` override when present; otherwise use the palette table keyed by `profile_id` and `panel_variant`. Those levels are a host-side perceptual model of how the panel shows the four native grays. They MUST NOT be written into the BMP palette.
- The served sleep frame MUST be a 2-bit BMP, or an indexed BMP whose palette is `0/85/170/255`, at the exact size the sleep screen draws. That native palette is what lets CrossPoint take the direct-draw fast path.
- A 1-bit fast mode MAY be offered for text-heavy frames. It MUST remain optional and MUST NOT replace the calibrated grayscale path as the default for art and mixed layouts.
- Partial or fast updates, when used later, MUST still yield to a full refresh on a documented cadence.
- Frame dimensions MUST come from the active profile (`width` × `height` for the chosen orientation). Layouts MUST reflow; they MUST NOT assume 480×800. When the sleep screen draws in a fixed orientation, the host MUST rotate the composed frame into that exact size before serving it.
- Phase 0–1 frames are sleep-screen snapshots. Widget and status frames MUST show one freshness stamp with a short date and time. That stamp MUST show when the payload was last set, in the host’s configured timezone, not the time of a later re-render. Pure artwork frames MAY omit that stamp. Snapshots MUST NOT present a live ticking clock or a live countdown.

**Rationale:** E-ink retains charge. Ignoring refresh physics produces ghosting, crushed midtones, and unreadable dock frames. Boards in the CrossPoint matrix do not share one resolution.

### II. Thin device, smart host (NON-NEGOTIABLE)

The host decides what every screen shows. In Phase 0–1 the reader displays a finished frame. In Phase 2 the reader may also draw a screen the host describes.

- HTML, SVG, photographs, and generative art MUST be composed and rasterized on the host to the active profile’s pixel size.
- Dithering, grayscale quantization, and BMP encoding MUST run on the host.
- MCP tools and the CLI MUST run on the host.
- Device-side work in Phase 0–1 MUST stay limited to fetching a frame, writing it to SD, and showing it as the sleep image.
- In Phase 2, a device app MAY fetch the host frame, draw it, handle input, and draw lightweight live tick overlays (clock digits or an active countdown) on top of that host-rendered frame.
- In Phase 2, a device app MAY also lay out and draw a description the host sends, built from a fixed component vocabulary that the spec defines. The host MUST choose the content and the components. The app MUST NOT fetch content from anywhere else, and MUST refuse a description version it does not know.
- Pictures in a described screen MUST still be rendered, dithered, and encoded on the host.
- The device MUST remain usable as a CrossPoint reader. Dock mode MUST provide a clear return path to the reader.
- Phase 0–1 MUST work on ESP32-C3 devices without PSRAM. Host-side rendering is what makes that possible.

**Rationale:** CrossPoint boards range from ~380 KB SRAM C3 readers to S3 boards with 8 MB PSRAM. Layout engines, font stacks, and image models belong on a machine with RAM and a real filesystem.

### III. Remote-first networking (NON-NEGOTIABLE)

The dock MUST work on any Wi-Fi network. Placement of the device and the home server MUST NOT matter.

- The control plane stays private on the operator’s tailnet. The device pulls the latest frame, and in Phase 2 the latest screen description, from a public, token-gated, read-only HTTPS endpoint.
- The public pull surface MUST NOT expose MCP, CLI, or general write APIs. Phase 1 frame GET stays read-only. Phase 2 MAY add one token-gated action route for reader button presses.
- Pull credentials MUST be treated as bearer secrets, rotated per device, and kept out of logs, agent context, and public READMEs.
- Device registration, primary-device selection, removal, and token rotation MUST stay on the operator CLI. They MUST NOT be MCP tools.
- Phase 1 relies on unverified HTTPS plus a high-entropy bearer token. Frames MUST NOT carry sensitive secrets. Phase 2 MAY add frame-integrity verification with a shared secret. Verified TLS is not assumed to appear automatically.
- Any page that offers actions MUST verify the integrity of its frame and action map with a per-device secret before it is shown as interactive. Action presses MUST be signed with a per-device secret that is never placed in a URL or sent over the network, and MUST carry a replay counter.
- Phase 2 keeps the public pull path. inkslate MUST NOT fork CrossPoint to add a Tailnet client on the reader.

**Rationale:** Every CrossPoint reader already joins ordinary Wi-Fi and can HTTPS GET. Tailscale gives the host a stable private control plane and a narrow public pull URL.

### IV. Upstream CrossPoint hygiene (NON-NEGOTIABLE)

inkslate prefers stock CrossPoint Reader (latest stable release forward) plus SD-card plugins. Phase 0–1 do not require a CrossPoint firmware fork. A Phase 2 firmware-fork fallback is allowed only when an ADR records that the preferred runtime cannot ship the live dock.

- Phase 0–1 MUST use the existing SD plugin surfaces (`/plugins/<name>/device.json`, `sleep.enter` download to `/sleep.bmp`) on the latest stable CrossPoint release and later stable releases. They MUST NOT require a custom firmware build or a nightly-only channel.
- SD-card plugins, CUSTOM sleep screens, the on-device HTTP server, and grayscale BMP display are stable CrossPoint features. Specs MUST treat them as available on stable.
- Phase 2 prefers a sandboxed `/plugins/` app on an upstream CrossPoint runtime. [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is the preferred runtime. If `dessen` stalls, its CrossPoint integration remains unmerged, or it cannot expose the syscalls the live dock needs, a documented firmware-fork fallback MAY be chosen. That fallback MUST be recorded in an ADR before implementation.
- Newer or nightly CrossPoint builds MAY be required only for a specific upcoming feature, such as a Phase 2 runtime that has not yet reached stable, or a newly added device target.
- Upstream `SCOPE.md` rejects dashboards, active connectivity, and new core network protocols. inkslate MUST treat those features as downstream work and MUST NOT depend on them landing in stock CrossPoint.
- Device support MUST track CrossPoint’s supported board list. A new CrossPoint target becomes an inkslate profile, not a one-off renderer fork.

**Rationale:** Stable CrossPoint already ships the surfaces Phase 0–1 need. SD plugins and later `/plugins/` apps survive upgrades. A dirty fork becomes unmaintainable within weeks.

### V. Spec-driven development (NON-NEGOTIABLE)

Every feature starts as a numbered spec directory before implementation.

- New work MUST land as `specs/NNN-<slug>/spec.md`, then `plan.md`, then tasks in `backlog/` that point at the spec.
- `spec.md` defines the problem, user stories, requirements, out-of-scope items, and open hardware questions.
- `plan.md` records the technical approach, contracts, and constitution check.
- The tasks of a feature are an ordered, checkable list: each has criteria that can be checked, and their order is their dependencies.
- Implementation MUST NOT start until the spec, the plan and the tasks exist and the constitution check in `plan.md` passes.
- The host stack MUST be recorded in `plan.md` before renderer work starts.
- Hardware facts that are still unverified on a given profile MUST be listed as open questions and closed during hardware verification for that profile.

**Rationale:** The product spans host software, Tailscale, SD plugins, many boards, and a later device app. Specs keep those surfaces aligned.

### VI. Device profiles and registered devices are first-class (NON-NEGOTIABLE)

The renderer, layout engine, frame store, CLI, and MCP/HTTP APIs MUST resolve a `device_id` to a registered `Device`, then use that unit’s `DeviceProfile`. They MUST NOT hardcode `480×800`, `X4 Pro`, or any other single board. A missing `device_id` MUST use the primary registered device. Exactly one registered device MUST have `is_primary: true`.

A `DeviceProfile` MUST include shared model specs:

| Field | Meaning |
| --- | --- |
| `id` | Stable slug, for example `xteink-x4-pro` |
| `name` | Human-readable device name |
| `mcu` | `esp32-c3`, `esp32-s3`, or `esp32-c61` |
| `has_psram` | Whether the board has PSRAM |
| `width`, `height` | Pixel size for the default orientation |
| `sleep_screen_size` | Exact size the sleep screen draws; the served frame matches it |
| `orientations` | Supported orientations and their pixel sizes |
| `panel_controllers` | Controllers this model may probe |
| `inputs` | Touch, buttons-only, tilt, and named keys |
| `has_frontlight` | Frontlight present |
| `has_rtc` | Hardware RTC present |
| `power_detect` | `vbus`, `stat`, `pmic`, or `none` |
| `verification_status` | `upstream-documented` or `hardware-verified` |

A registered `Device` MUST include per-unit fields:

| Field | Meaning |
| --- | --- |
| `device_id` | Stable id for one reader |
| `profile_id` | Model this unit belongs to |
| `panel_variant` | Controller probed on this unit |
| `gray_levels` | Optional host-side perceptual levels; otherwise the table keyed by `profile_id` and `panel_variant`. Not the BMP palette |
| `orientation` | Dock orientation for this unit’s frame |
| `is_primary` | True for exactly one registered device |
| `pull_token` | Per-device pull secret |
| frame slot | This unit’s latest BMP and metadata |

- `verification_status: upstream-documented` means the profile fields come from CrossPoint source or docs and have not been confirmed on an inkslate unit.
- `verification_status: hardware-verified` MAY be set only after real physical-device testing in Step 0 / M0. Simulator or QEMU runs do not by themselves make a profile `hardware-verified`.
- All 11 current CrossPoint targets MUST be scaffolded as profiles marked `upstream-documented` until a unit of that model is hardware-verified.
- Layouts MUST adapt to arbitrary portrait and landscape dimensions in the supported matrix.
- Control hints MUST degrade cleanly: button-only devices omit touch targets; devices without a frontlight or RTC omit those overlays and toggles.
- Phase 2 features MUST declare the hardware tier they need (PSRAM, frontlight, RTC, power-detect method, app budget).

**Rationale:** One hardcoded X4 Pro pipeline would exclude C3 readers, the EEGO A4 aspect ratio, and every later CrossPoint board. Two units of the same model can probe different controllers.

## Additional constraints

- Target devices are all boards supported by CrossPoint Reader. See `docs/hardware-and-firmware.md`.
- Target firmware is CrossPoint Reader (latest stable release forward) on Free-Ink SDK. Phase 2 additionally needs a CrossPoint build that includes the chosen device runtime.
- Host control plane is Tailscale. Public exposure is limited to the token-gated frame pull.
- Frame contract for the MVP is an uncompressed native-palette BMP at the active profile’s `sleep_screen_size`, under the plugin download cap of 1 MB.
- Secrets (pull tokens, Tailscale auth keys) MUST stay in host config and device plugin config files. They MUST NOT be committed.
- New profiles and layouts are welcome contributions. Each profile MUST record `upstream-documented` versus `hardware-verified`, and field notes MUST say when a value still needs confirmation.

## Governance

This constitution supersedes informal design notes. Amendments require an update to this file, a version bump, and a short rationale in the commit that changes it.

Every `plan.md` MUST include a constitution check covering principles I–VI. A justified exception MUST be recorded in that plan’s complexity table before implementation proceeds.

Hardware measurements that contradict `docs/hardware-and-firmware.md` MUST update that document and any affected specs before dependent implementation continues.
