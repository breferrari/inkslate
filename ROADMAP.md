# inkslate Roadmap

Phased delivery for an open-source smart dock on every CrossPoint Reader device. Phase 0 and Phase 1 target CrossPoint Reader (latest stable release forward). Each phase has a shippable outcome. Later phases depend on earlier contracts (DeviceProfile, Device, BMP frame, token, plugin config) remaining stable.

Related documents: [constitution](.specify/memory/constitution.md), [architecture](docs/architecture.md), [hardware and firmware](docs/hardware-and-firmware.md), [MVP spec](specs/001-smart-dock-mvp/spec.md).

## Why this phasing?

Phases 0–1 exist because the host renderer, dithering pipeline, `DeviceProfile` / `Device` registry, and Tailnet MCP/CLI surface are the core of inkslate. Shipping them first against stock CrossPoint stable lets contributors build and use the AI-to-e-ink workflow on every CrossPoint device, without gating progress on a firmware fork or upstream PR [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). Phase 2 then upgrades the device-side delivery cadence from sleep-screen snapshots to a live dock. That live dock is a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. `dessen` is the Free-Ink sandboxed RISC-V runtime for CrossPoint Reader; the name is the project name.

## Current status

The repository is at the spec-and-architecture baseline. The host runtime and language choice is an explicit Decision Gate to lock before Phase 0 renderer work (`T010`), ahead of M1.

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after real physical-device testing in Step 0. Contributors can verify and tune their own hardware.

## Capability tiers

| Tier | Who | What ships |
| --- | --- | --- |
| Phase 0–1 | Every CrossPoint device, including ESP32-C3 X3/X4 without PSRAM | Host renderer, SD plugin sleep pull, Tailnet MCP/CLI, Funnel GET |
| Phase 2 live dock | Boards whose CrossPoint build includes the `dessen` runtime | `/plugins/` dock app, Funnel frame pull, input map, return to reader |
| Phase 2 overlays | Profiles with `has_rtc`, `has_frontlight`, or a known `power_detect` | Clock/battery overlay and frontlight toggle inside the `dessen` app, when the runtime exposes them |
| Phase 2 C3 budget | ESP32-C3 X3/X4 | Dock app stays within the 64 KB `dessen` app limit; `dsn report` records the fit |
| Phase 2 PSRAM | ESP32-S3 + PSRAM boards | Larger `dessen` apps allowed; delivery stays Funnel HTTPS pull |

Button-only devices use physical-key maps. Touch devices may add tap targets. Missing frontlight, RTC, or charge-detect simply omits those controls.

## Phase 0 — Zero-Firmware Prototype (SD Plugin + Renderer)

**Decision Gate — host stack (before T010):**

Lock the host language and renderer stack in `specs/001-smart-dock-mvp/plan.md` before Phase 0 renderer work. This gate sits ahead of M1, not before Phase 1.

**Step 0 — hardware spike (do this first):**

1. Serve a static BMP over HTTPS and confirm whether `sleep.enter` displays the newly downloaded `/sleep.bmp` on the same sleep cycle or on the next one.
2. Show a 4-level gray-ramp BMP (`0, 85, 170, 255` versus the palette-table levels for the probed controller) and confirm whether CrossPoint maps standard BMP gray values or passes raw levels. Lock the quantizer table only after that result.
3. Record whether the sleep-screen plugin download verifies the HTTPS certificate. CrossPoint 2.1.0 and current `develop` `src/network/HttpDownloader.cpp` call `setInsecure()`. Step 0 checks whether the custom sleep-screen path uses that downloader or another path.

**Step 0 branches:**

- Same sleep cycle: Phase 0–1 acceptance stays “this sleep shows the frame fetched on this sleep.”
- Next sleep cycle only: `/sleep.bmp` is replaced on the fetch sleep, and the panel shows that new frame on the following sleep. Phase 1 UX and `dock_status` MUST say the newly rendered frame is queued for the next sleep. Acceptance criteria follow that recorded timing. Setup docs MUST tell the operator to sleep twice after the first install if Step 0 recorded next-cycle display.
- Gray-ramp mapped: quantizer uses the standard BMP levels the firmware displayed.
- Gray-ramp raw: quantizer emits the panel levels directly.
- Sleep pull verifies certificates: record the firmware version and that the Funnel certificate was accepted.
- Sleep pull does not verify certificates: keep the pull read-only, per-device, and revocable, and keep secrets off the frame.

**Goal:** An unmodified CrossPoint Reader (latest stable release forward) shows a host-rendered dock frame after sleep, from any Wi-Fi network. Bring-up may start on the X4 Pro reference profile with default panel preset SSD1677; the renderer and plugin contract are device-driven from the start. Phases 0–1 deliver sleep-screen snapshots, stamped `Updated HH:MM`.

**Outcome:**

- Host HTTP server renders a panel-calibrated BMP for the registered `Device`, using that unit’s profile size and `panel_variant`.
- CrossPoint SD plugin at `/plugins/inkslate/` with `device.json` `sleep.enter` downloading `/sleep.bmp`.
- Token-gated `tailscale funnel` read-only endpoint serves the current frame.
- Device pulls a fresh sleep image on any saved Wi-Fi that can reach the Funnel URL.
- No firmware fork. Plugins enabled, CUSTOM sleep mode reads `/sleep.bmp`.
- Firmware baseline: CrossPoint Reader latest stable release forward. SD plugins, CUSTOM sleep, and grayscale BMP display are stable features.
- Works on C3, S3, and C61 CrossPoint targets that ship in that stable line.

**Constraints carried from firmware:**

- Download cap 1 MB, streamed to SD.
- Sleep drain requires battery ≥ 20%, a saved network in range, 10 s Wi-Fi join, 15 s cooperative budget.
- TLS behavior of the sleep-screen download is a Step 0 result. CrossPoint 2.1.0 and current `develop` `HttpDownloader.cpp` call `setInsecure()`. If Step 0 finds the sleep pull unverified, an on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull endpoint stays strictly read-only, scoped to a single device’s latest frame, and revocable per device. Frames stay free of secrets.

**Exit criteria:**

- At least one reference profile verified on hardware (firmware version, panel controller, dock orientation, power-detect notes).
- Renderer accepts a second profile with a different resolution (for example 800×480 or 528×792) without code changes to layout constants.
- ESP32-C3 pull behavior is checked in [`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) or [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) (X4 Pro, X3, X4, and BOOX Picco), or on a physical C3 unit. A paper-only architecture note is not enough.
- A known BMP round-trips from host render → Funnel GET → `/sleep.bmp` → visible sleep screen.
- Failed token, low battery, and offline host leave the previous sleep image intact.

## Phase 1 — CLI & MCP Server over Tailscale

**Goal:** Operators and agents control the dock over the private tailnet. The device continues to pull frames; it does not join the tailnet.

**Outcome:**

- Private Tailnet CLI and streamable-HTTP MCP server (`tailscale serve`).
- MCP tools: `dock_render`, `dock_set_image`, `dock_set_layout`, `dock_update_widget`, `dock_playlist`, `dock_status`, `dock_refresh`, plus device register, update, remove, set-primary, and token rotate/revoke. Tools take a `device_id` and default to the primary registered device. Callers do not need to know `profile_id` or the panel chip.
- Layout content comes from caller-supplied structured payloads passed to MCP/CLI and persisted in the local state store. Agents or scripts push external sources through MCP/CLI. The daemon does not scrape those sources itself.
- Private MCP/CLI use `tailscale serve` on HTTPS 8443. The public BMP pull uses `tailscale funnel` on HTTPS 443, backed by a BMP-only local listener.
- Core dock layouts: `Command`, `AI Art`, `Focus`, `Agent Feed`. Phase 0–1 snapshots stamp `Updated HH:MM`. Snapshot `Command` shows last-rendered time. Snapshot `Focus` shows the focus target and session summary.
- Layouts render at the profile’s portrait and landscape sizes.
- Dithering uses `Device.gray_levels` when set, otherwise the palette table keyed by `panel_variant`.
- Funnel remains the device pull path from Phase 0.
- Phase 1 remains available on every CrossPoint device, including non-PSRAM C3 boards.

**Exit criteria:**

- Each MCP tool has a documented schema and a CLI equivalent.
- Each core layout renders for at least two profiles with different resolutions and survives a panel preview (or on-device sleep image).
- `dock_status` reports last render time, layout, device id, profile id, orientation, panel variant, and last successful device pull if known.
- MCP and CLI are unreachable from the public Funnel hostname.

## Phase 2 — Live dock as a `dessen` app

**What `dessen` is:** [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is a sandboxed RISC-V app runtime for CrossPoint Reader and the FreeInk SDK. The name is the Free-Ink project name. CrossPoint integration is in review at [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). The runtime is currently pre-release v0.2.0. A `dessen` app compiles to a `.bin` in `/plugins/` and runs inside the reader firmware. inkslate does not fork CrossPoint to ship the live dock.

**Goal:** A reader can sit as a live glanceable display, with a documented path back to reading. The device runtime is a `dessen` app built with [`dsn`](https://github.com/Free-Ink/dessen-cli) and [XPUI](https://github.com/XPUI-Framework/xpui-framework), C, or Rust. The host still renders the frame. Phases 0–1 stay sleep-screen snapshots on stock CrossPoint stable. Phase 2 needs a CrossPoint build that includes `dessen`. Until PR #4559 lands in a stable release, that build may be newer than the Phase 0–1 baseline.

**App shape:**

- Ship the dock as a `.bin` under `/plugins/`. ESP32-C3 boards run apps up to 64 KB. ESP32-S3 boards with PSRAM can run larger apps. Keep the C3 build inside that budget and record it with `dsn report`.
- Draw with reader fonts, shapes, and bitmaps. JPEG and PNG conversion uses the reader’s cover converter. The host-rendered BMP remains the frame contract; the app downloads and draws it.
- Use unified input events: taps, long presses, swipes, and physical keys, on touch and button-only boards.
- Join Wi-Fi, make HTTP/HTTPS requests with custom headers, and download the current frame to the SD card.
- Use SD storage and cache for the app’s own settings. The app may replace the home launcher and may hook firmware events, including sleep, book opened or finished, and reading stats.
- Crypto in the runtime (hashes, RSA, secure random, key store) is available. The dock uses it only if a later design stores an on-device secret.
- Input map from the profile: page keys or swipes for previous/next frame; a documented escape key, Back, or long-press returns to the reader; frontlight only when the profile has it and the runtime exposes the control.
- Periodic full refresh stays part of the dock policy, with extra care on UC8279-class panels.

**Tooling:**

- `dsn new`, `dsn check`, `dsn test` (golden screen tests at `480×800`, `800×480`, and `1448×1072`), `dsn report` (memory and board budget), `dsn run --board x4pro` (in the `eink-qemu` emulator), and `dsn install`.
- [`Free-Ink/dessen-apps`](https://github.com/Free-Ink/dessen-apps) is the XPUI reference-app set.

**Open Phase 2 items:**

1. Confirm whether `dessen` exposes a periodic timer-wake or timed-event syscall for live dock refreshes. The current [`abi/freeink.api`](https://github.com/Free-Ink/dessen/blob/master/abi/freeink.api) includes `wait_event`, `time`, and `clock`. Firmware events include `sleep.enter`. If a periodic wake is missing, propose adding one through `abi/freeink.api` upstream. Live ticking clocks and Pomodoro countdowns depend on that answer.
2. Confirm whether `dessen` and XPUI can draw 4-level grayscale frames, or whether the Phase 2 app must stay on the reader’s current draw path and bitmap formats. Record the answer before the live dock depends on host-calibrated 4-level BMPs.

**Delivery:**

- The dock app pulls the registered device’s frame over the Phase 0–1 Funnel HTTPS path. The current `dessen` network surface is Wi-Fi plus HTTP/HTTPS.
- The current `dessen` ABI has no Tailnet client. Phase 2 does not fork CrossPoint to add native Tailnet. Default deployments keep Funnel pull on every board, including ESP32-C3.

**Exit criteria:**

- The dock app installs as a `/plugins/` `.bin` and runs on a CrossPoint build with `dessen`, on at least one C3 board and one S3 board with PSRAM.
- `dsn test` goldens cover the dock screens at the CLI’s board sizes, and `dsn report` shows the C3 build within 64 KB.
- A documented escape returns from the dock to the reader.
- Timer-wake status is recorded: an existing syscall, or an upstream `abi/freeink.api` proposal.
- 4-level grayscale drawing support in `dessen` / XPUI is recorded.
- No inkslate firmware fork.

## Sequencing

```mermaid
flowchart TD
  P0["Phase 0: profile verify, host BMP, SD plugin, Funnel pull"]
  P1["Phase 1: Tailnet CLI and MCP, responsive layouts, calibrated dither, status"]
  P2["Phase 2: dessen /plugins/ dock app, dsn tooling, Funnel pull, timer-wake check"]
  P0 --> P1 --> P2
```

Phase 0 and Phase 1 together are the MVP specified in `specs/001-smart-dock-mvp/`.

## Explicitly later / out of current roadmap

- Multi-device fleets beyond per-device frame slots. Registered readers, including two units of the same model, each keep their own frame.
- On-device HTML/SVG rendering.
- Stock CrossPoint dashboard features (upstream SCOPE rejects these).
- Public write APIs or unauthenticated Funnel access.
- Boards that CrossPoint lists as not fully supported (for example M5Paper v1.1, LilyGo T5) until CrossPoint ships them.
