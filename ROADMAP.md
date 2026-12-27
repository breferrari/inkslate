# inkslate Roadmap

Phased delivery for an open-source smart dock on every CrossPoint Reader device. Phase 0 and Phase 1 target CrossPoint Reader (latest stable release forward). Each phase has a shippable outcome. Later phases depend on earlier contracts (DeviceProfile, Device, BMP frame, token, plugin config) remaining stable.

Related documents: [constitution](.specify/memory/constitution.md), [decisions](docs/decisions.md), [architecture](docs/architecture.md), [hardware and firmware](docs/hardware-and-firmware.md), [MVP spec](specs/001-smart-dock-mvp/spec.md).

## Why this phasing?

The full rationale is in [`docs/decisions.md`](docs/decisions.md). Phases 0–1 ship the host renderer, dithering, device registry, and Tailnet MCP/CLI on stock CrossPoint stable, without waiting on a firmware fork or PR [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). Phase 2 upgrades sleep-screen snapshots to a live dock: a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. `dessen` is the Free-Ink sandboxed RISC-V runtime for CrossPoint Reader.

## Current status

The Phase 0–1 host is built: device registry, renderer, frame listener, playlists, CLI, and the MCP endpoint. One Xteink X4 Pro has pulled and shown all five layouts over Funnel. The open work is in [`backlog/`](backlog/tasks), as tasks with an `INK` id: `INK-4` to `INK-9` and `INK-11` are its checks on readers, on the tailnet, and of timing. The host stack is Rust: one self-contained binary for macOS, Linux, Raspberry Pi, and Windows, aligned with `Free-Ink/dessen-apps` and `dessen-cli`.

What has run on a reader, as of 2026-12-21:

| Part | Xteink X4 Pro | BOOX Tiles |
| --- | --- | --- |
| Sleep frame | All five layouts, over Funnel | Not tried, `INK-9` |
| Dock app | The four layouts, on a firmware build with the dessen runtime | Opened and drew |
| Approvals | An approval and a rejection, each read back on the host | `Approve` worked. `Reject` took no tap, which is open as `INK-2` |
| `WAITING` sleep frame | Seen in the emulator only, `INK-10` | Not tried, `INK-10` |

The other readers are untested. The frame deck, the macropad, and the cover and keys of Now Playing are built, and have run in the emulator only. Their checks on readers are `INK-13`, `INK-14`, and `INK-15`.

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after real physical-device testing in Step 0. Contributors can verify and tune their own hardware.

## Capability tiers

| Tier | Who | What ships |
| --- | --- | --- |
| Phase 0–1 | Every CrossPoint device, including ESP32-C3 X3/X4 without PSRAM | Host renderer, SD plugin sleep pull, Tailnet MCP/CLI, Funnel GET |
| Phase 2 live dock | Boards whose CrossPoint build includes the `dessen` runtime | `/plugins/` dock app, Funnel frame pull, input map, return to reader |
| Phase 2 overlays | Profiles with `has_rtc`, `has_frontlight`, or a known `power_detect` | Clock/battery overlay and frontlight toggle inside the `dessen` app, when the runtime exposes them. Open as `INK-28` |
| Phase 2 C3 budget | ESP32-C3 X3/X4 | Dock app stays within the 64 KB `dessen` app limit; `dsn report` records the fit |
| Phase 2 PSRAM | ESP32-S3 + PSRAM boards | An app that declares `requires` `psram` may ask for up to 4 MB; delivery stays Funnel HTTPS pull |

Button-only devices use physical-key maps. Touch devices may add tap targets. Missing frontlight, RTC, or charge-detect simply omits those controls.

## Phase 0 — Zero-Firmware Prototype (SD Plugin + Renderer)

**Host stack:** Rust, in one Cargo workspace. The crates are listed in the [plan](specs/001-smart-dock-mvp/plan.md#host-stack). `T010` scaffolds the workspace before the device CLI and M2.

**Step 0 — hardware spike (passed on an X4 Pro, 2026-12-21; grays measured from a phone photo, not yet in even light):**

Three hardware checks come before renderer work: same-sleep display of a newly downloaded `/sleep.bmp`, the 2-bit fast path with the gray-level model, and the plugin pull over Tailscale Funnel on HTTPS 443. The checks are tasks `T000a`–`T000c` in [`tasks.md`](specs/001-smart-dock-mvp/tasks.md#step-0--hardware-spike).

**Goal:** An unmodified CrossPoint Reader (latest stable release forward) shows a host-rendered dock frame after sleep, from any Wi-Fi network. Bring-up may start on the X4 Pro reference profile with default panel preset SSD1677; the renderer and plugin contract are device-driven from the start. Phases 0–1 deliver sleep-screen snapshots. Widget and status frames stamp `MMM DD · HH:MM`.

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
- The pull is unverified HTTPS plus a bearer token. The limits and mitigations are in [the TLS trade-off](docs/decisions.md#tls-trade-off).

**Exit criteria:**

- At least one reference profile verified on hardware (firmware version, panel controller, dock orientation, power-detect notes).
- Renderer accepts a second profile with a different resolution (for example 800×480 or 528×792) without code changes to layout constants.
- [`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) or [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verifies C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. A paper-only architecture note is not enough.
- A known BMP round-trips from host render → Funnel GET → `/sleep.bmp` → visible sleep screen.
- Failed token, low battery, and offline host leave the previous sleep image intact.

## Phase 1 — CLI & MCP Server over Tailscale

**Goal:** Operators and agents control the dock over the private tailnet. The device continues to pull frames; it does not join the tailnet.

**Outcome:**

- Private Tailnet CLI and streamable-HTTP MCP server (`tailscale serve`).
- MCP tools: `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`. Tools take a `device_id` and default to the primary registered device. Callers do not need to know `profile_id` or the panel chip. Device and token management is CLI-only: `inkslate device add|list|set-primary|remove|rotate-token`.
- Layout content comes from caller-supplied structured payloads passed to `dock_set_layout` or the matching CLI command and persisted in the local state store. Images are prepared by the caller and pushed with `dock_set_image`. The daemon does not fetch or generate those sources.
- Private MCP/CLI use `tailscale serve` on HTTPS 8443. The public BMP pull uses `tailscale funnel` on HTTPS 443, backed by a BMP-only local listener.
- Core dock layouts: `Command`, `AI Art`, `Focus`, `Agent Feed`, and `Now Playing`, each as a stamped sleep snapshot. The snapshot rules are in [the layout spec](docs/frame-layouts-mvp.md#modes).
- `Now Playing` is a Phase 1 sleep snapshot. A host script or agent pushes the track payload on change, for example from macOS Now Playing, the Spotify Web API, or Linux `playerctl`. The daemon does not call those APIs. In the dock app it also has the cover and up to three keys, by [spec 007](specs/007-now-playing/spec.md), built on 2026-12-22.
- A playlist advances when the daemon’s host-side scheduler tick renders the next item into the device frame slot. The reader frame GET stays read-only.
- Layouts render at the profile’s portrait and landscape sizes.
- Dithering uses `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. The served frame is a 2-bit native-palette BMP at `DeviceProfile.sleep_screen_size`. Rotate 90° only when `Device.orientation` differs from that sleep-screen size, using `landscape-cw` or `landscape-ccw`.
- Funnel remains the device pull path from Phase 0.
- Phase 1 remains available on every CrossPoint device, including non-PSRAM C3 boards.

**Exit criteria:**

- Each MCP tool has a documented schema and a CLI equivalent.
- Each core layout renders for at least two profiles with different resolutions and survives a panel preview (or on-device sleep image).
- `dock_status` reports last render time, layout, device id, profile id, orientation, panel variant, and last successful device pull if known.
- MCP and CLI are unreachable from the public Funnel hostname.

## Phase 2 — Live dock as a `dessen` app

The requirements, acceptance scenarios, and open questions are in [`specs/002-live-dock/spec.md`](specs/002-live-dock/spec.md). Its first increment, described screens, is built and ran on an X4 Pro on 2026-12-21. How the dock looks, awake and asleep, is in [`specs/003-one-design/spec.md`](specs/003-one-design/spec.md): one design for the dock app and the sleep frame. Its four layouts are built on both sides. Both faces were checked on an X4 Pro on 2026-12-21, and the owner accepted each pair.

**What `dessen` is:** [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is a sandboxed RISC-V app runtime for CrossPoint Reader and the FreeInk SDK. The name is the Free-Ink project name. CrossPoint merged the integration into its `develop` branch on 2026-12-25 ([PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559)). No stable release includes it yet: 2.1.0 does not. The runtime is currently pre-release v0.2.0. A `dessen` app compiles to a `.bin` in `/plugins/` and runs inside the reader firmware. inkslate does not fork CrossPoint to ship the live dock.

**Goal:** A reader can sit as a live glanceable display, with a documented path back to reading. The preferred device runtime is a `dessen` app built with [`dsn`](https://github.com/Free-Ink/dessen-cli) and [XPUI](https://github.com/XPUI-Framework/xpui-framework), C, or Rust. If `dessen` stalls, PR #4559 remains unmerged, or the runtime cannot expose the required syscalls, a documented firmware-fork fallback may be chosen through an ADR. Full layout composition stays on the host. The Phase 2 app may draw only lightweight live tick overlays (clock digits or an active countdown) on top of the host-rendered frame. Phases 0–1 stay sleep-screen snapshots on stock CrossPoint stable. Phase 2 needs a CrossPoint build that includes the chosen runtime. Until PR #4559 lands in a stable release, that build may be newer than the Phase 0–1 baseline.

**Three primitives.** The interactive dock stays small. Phase 1 remains host-rendered sleep snapshots. Phase 2 adds two device behaviors on top of that same host renderer.

1. **Phase 1 snapshots.** Layouts `command`, `focus`, `agent_feed`, `media`, and `image` already cover a daily brief, a do-not-disturb desk sign, agent status, and glanceable reference cards. Those uses are caller-supplied payloads. They do not add daemon features.
2. **Phase 2A — Local Frame Deck.** The host pre-renders a small read-only deck, for example Today, Agenda with drill-down detail cards, Agent and CI feed with expand, Reading Queue, Ambient Art, and Focus with a light device-side countdown overlay. Page keys or taps flip between those frames on the reader with no network round-trip. The deck has no write channel. [Spec 005](specs/005-frame-deck/spec.md) takes its first increment: one to eight pages in the existing layouts. It was built on 2026-12-22 and has run in the emulator only. Detail cards, art, and the countdown are not in it. They are open as `INK-22`, `INK-23`, and `INK-24`.
3. **Phase 2B — Declarative Macropad.** One host-rendered grid of labeled, stateful keys covers the interactive cases. Touch readers use 2×3 or 3×4 targets on 480×800. Button-only readers show a soft-key label row above the physical buttons, and page keys flip macropad pages. The same grid serves Agent Approvals, a media controller, task triage, home or lab toggles, meeting quick replies, and a habit check-in. Agent Approvals is the flagship first page, for example Approve, Show Diff, or Reject on “Merge PR #142?”. [Spec 006](specs/006-macropad/spec.md) takes its first increment, built on 2026-12-22: one page of up to six keys that run commands the operator added. More pages, icons, and quick replies are not in it. They are open as `INK-25`, `INK-26`, and `INK-27`.

**Hardened action channel:**

- Built on 2026-12-21 by [spec 004](specs/004-agent-approvals/spec.md), with Agent Approvals as the one page that uses it. Run on an X4 Pro the same day: an approval and a rejection, each read back on the host.
- The frame GET stays read-only. Presses go to a separate `POST /d/{device_id}/action`, limited to the actions of the active page and signed with a per-device secret that never travels.
- Every page the host serves to a reader with a secret is integrity-checked before the app enables a button.
- An agent asks with `dock_ask`, reads the outcome with `dock_answer`, and takes a request back with `dock_withdraw`, both by the id it was given. The reader is not told an approval is waiting; a request ends by itself at its time limit.
- A press settles in about 0.5–3 seconds over Wi-Fi and e-ink: right for approvals and toggles, wrong for push-to-talk.

The full contract is in [architecture](docs/architecture.md#phase-2-device-runtime--dessen-app), and the reasoning is in [decisions](docs/decisions.md#interactive-dock-primitives).

**App shape:**

- Ship the dock as a `.bin` under `/plugins/`. ESP32-C3 boards run apps up to 64 KB. On ESP32-S3 boards with PSRAM an app that declares `requires` `psram` may ask for up to 4 MB, and then installs on no C3 reader. Keep the C3 build inside that budget and record it with `dsn report`.
- Draw with reader fonts, shapes, and bitmaps. JPEG and PNG conversion uses the reader’s cover converter. The host-rendered BMP remains the frame contract; the app downloads and draws it.
- Use unified input events: taps, long presses, swipes, and physical keys, on touch and button-only boards.
- Join Wi-Fi, make HTTP/HTTPS requests with custom headers, and download the current frame to the SD card.
- Use SD storage and cache for the app’s own settings. The app may replace the home launcher and may hook firmware events, including sleep, book opened or finished, and reading stats.
- Crypto in the runtime (hashes, RSA, secure random, key store) is available, so the app can verify frame integrity with a shared secret. Verified TLS is not assumed.
- Input map from the profile: page keys or swipes for previous/next frame; a documented escape key, Back, or long-press returns to the reader; frontlight only when the profile has it and the runtime exposes the control.
- Periodic full refresh stays part of the dock policy, with extra care on UC8279-class panels. An app cannot ask for one yet, which is `INK-21`.

**Tooling:**

- `dsn new`, `dsn check`, `dsn test` (golden screen tests at `480×800`, `800×480`, and `1448×1072`), `dsn report` (memory and board budget), `dsn run --board x4pro` (in the `eink-qemu` emulator), and `dsn install`.
- [`Free-Ink/dessen-apps`](https://github.com/Free-Ink/dessen-apps) is the XPUI reference-app set.

**Open Phase 2 items:**

1. Confirm whether `dessen` exposes a periodic timer-wake or timed-event syscall for live dock refreshes. The current [`abi/freeink.api`](https://github.com/Free-Ink/dessen/blob/master/abi/freeink.api) includes `wait_event`, `time`, and `clock`. Firmware events include `sleep.enter`. If a periodic wake is missing, propose adding one through `abi/freeink.api` upstream. Live ticking clocks and Pomodoro countdowns depend on that answer. Open as `INK-18`. The refresh that builds on it is `INK-20`.
2. Confirm whether `dessen` and XPUI can draw 4-level grayscale frames, or whether the Phase 2 app must stay on the reader’s current draw path and bitmap formats. Record the answer before the live dock depends on host-calibrated 4-level BMPs. Answered for a frame on the X4 Pro, where its grays print as solid ink: see [decisions](docs/decisions.md#why-phase-2-uses-free-inkdessen).
3. Confirm whether the dock can stay awake, or prevent auto-sleep, while the reader is docked, or whether it must rely on a periodic timer wake. Record the answer before the live dock depends on it. Open as `INK-19`.

**Delivery:**

- The dock app pulls the registered device’s frame over the Phase 0–1 Funnel HTTPS path. The current `dessen` network surface is Wi-Fi plus HTTP/HTTPS.
- The current `dessen` ABI has no Tailnet client. Phase 2 does not fork CrossPoint to add native Tailnet. Default deployments keep Funnel pull on every board, including ESP32-C3.

**Exit criteria:**

- The dock app installs as a `/plugins/` `.bin` and runs on a CrossPoint build with `dessen`, on at least one C3 board and one S3 board with PSRAM. The C3 board is open as `INK-17`.
- `dsn test` goldens cover the dock screens at the CLI’s board sizes, and `dsn report` shows the C3 build within 64 KB.
- A documented escape returns from the dock to the reader.
- A working live dock is installed and running. An upstream `abi/freeink.api` proposal is a milestone, not a substitute for that live dock.
- Timer-wake status is recorded: an existing syscall, or an upstream proposal that has been resolved into a working refresh path.
- Stay-awake or periodic wake while docked is recorded and working.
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
