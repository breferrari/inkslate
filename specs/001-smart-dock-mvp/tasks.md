# Tasks: Smart Dock MVP

**Input**: [spec.md](./spec.md), [plan.md](./plan.md)  
**Prerequisites**: constitution, hardware notes, architecture

Checkboxes are the implementation queue. Complete milestones in order unless a task is marked `[P]` (parallelizable).

## M0 — Hardware verification

**Goal:** Close the open questions in `spec.md` on the actual X4 Pro.

- [ ] T001 Record Crosspoint Nightly version / git describe from the device or `/api/status`
- [ ] T002 Record panel controller probed at boot (serial log or firmware UI) and select palette `ssd1677`, `uc8279`, `uc8179`, or `default`
- [ ] T003 Photograph or note a stock sleep image in the intended dock orientation; confirm portrait 480×800 vs landscape 800×480 presentation
- [ ] T004 Observe charger STAT / GPIO21 behavior while charging, at 100% charge, and after unplug; note whether 100% reads as unplugged
- [ ] T005 Enable **Settings → Connectivity → Plugins** and confirm plugin roots are scanned
- [ ] T006 Set sleep mode to CUSTOM and confirm `/sleep.bmp` is the image source
- [ ] T007 Confirm the unit can HTTPS GET a public URL from the Nightly build (plugin or browser path) despite missing CA bundle
- [ ] T008 Write M0 notes into `specs/001-smart-dock-mvp/` or `docs/hardware-and-firmware.md` where facts changed

**Checkpoint:** Panel profile, firmware version, orientation, and GPIO21 notes exist. Phase 0 rendering can use the correct palette.

---

## M1 — Host renderer and dither pipeline

**Goal:** Produce a valid panel BMP on the host without involving the device.

- [ ] T009 Choose the host stack (see `plan.md`) and record the selection in `plan.md`
- [ ] T010 Create host project skeleton (`host/` or equivalent) with a frame store directory
- [ ] T011 Implement raster/decode to 480×800 and 800×480
- [ ] T012 Implement grayscale conversion and palettes for all four panel profiles
- [ ] T013 Implement ordered dither and Floyd–Steinberg for `gray4`
- [ ] T014 Implement optional `mono1` fast mode
- [ ] T015 Encode uncompressed BMP and reject outputs over 1 MB
- [ ] T016 Atomically publish `current.bmp` plus metadata JSON (layout, orientation, mode, palette, hash, timestamp)
- [ ] T017 [P] Add unit tests for dimensions, palette mapping, and the 1 MB cap
- [ ] T018 Render a calibration chart BMP for the selected profile and keep it as testdata

**Checkpoint:** `current.bmp` is a panel-sized file using the M0 palette. Golden tests pass.

---

## M2 — SD plugin and Tailscale Funnel pull

**Goal:** Unmodified Nightly downloads the host frame at sleep from any Wi-Fi.

- [ ] T019 Add origin HTTP server: `GET`/`HEAD` frame, token check, 401/405/503 behavior per `plan.md`
- [ ] T020 Redact tokens in access logs
- [ ] T021 Bind the origin server to localhost and publish it with `tailscale funnel`
- [ ] T022 Add `plugins/inkslate/manifest.json`, `device.json`, `config.example.json`, and plugin README
- [ ] T023 Install the plugin on the X4 Pro and write device `config.json` with Funnel URL and token
- [ ] T024 Sleep on home Wi-Fi and confirm `/sleep.bmp` updates and the CUSTOM sleep screen shows the frame
- [ ] T025 Sleep on a different Wi-Fi network and confirm the same pull succeeds
- [ ] T026 Confirm a bad token or stopped host leaves the previous sleep image in place
- [ ] T027 Confirm unauthenticated Funnel GET returns 401
- [ ] T028 Measure join + download time against the 10 s / 15 s firmware budgets

**Checkpoint:** Phase 0 exit criteria in `ROADMAP.md` are met.

---

## M3 — CLI and MCP server over Tailnet

**Goal:** Private control plane for operators and agents.

- [ ] T029 Implement CLI commands: render, set-image, playlist, status, refresh
- [ ] T030 Implement MCP streamable HTTP server with tools `dock_render`, `dock_set_image`, `dock_playlist`, `dock_status`, `dock_refresh`
- [ ] T031 Publish MCP with `tailscale serve` only; confirm it is absent from the Funnel hostname
- [ ] T032 Record Funnel pull time and outcome for `dock_status` when the origin server sees a GET
- [ ] T033 [P] Add contract tests for MCP tool schemas and CLI/MCP parity
- [ ] T034 Invoke each MCP tool from a tailnet client and confirm the frame store changes as specified

**Checkpoint:** Five tools work on the tailnet. Funnel remains read-only frame pull.

---

## M4 — Core dock layouts and art pipeline

**Goal:** Four glanceable layouts, both orientations, calibrated dither.

- [ ] T035 Implement `Command` layout (host health, last render, playlist position, short notice) using Lyra-like spacing
- [ ] T036 Implement `Focus` layout (single large metric or task, high contrast)
- [ ] T037 Implement `Agent Feed` layout (short event list, large type, bounded item count)
- [ ] T038 Implement `AI Art` layout (full-bleed image; owner-configured generative or curated source)
- [ ] T039 Render all four layouts in portrait and landscape to `gray4` BMPs
- [ ] T040 Render `Focus` and `Command` in `mono1` and confirm readability
- [ ] T041 Apply Floyd–Steinberg to `AI Art` and ordered dither to text-heavy layouts
- [ ] T042 Sleep-test each layout on the device at least once in the dock orientation from M0
- [ ] T043 On UC8279 (if that is the unit), check ghosting after successive sleep frames and note refresh guidance
- [ ] T044 Update README setup steps with the verified plugin install and Tailscale commands

**Checkpoint:** Phase 1 exit criteria in `ROADMAP.md` are met. MVP is complete.

---

## Dependencies

- M1 depends on M0 palette and orientation.
- M2 depends on M1 BMP output and M0 plugin/sleep settings.
- M3 depends on M1 frame store; Funnel pull from M2 should already work.
- M4 depends on M1 pipeline and M3 render entry points.

## Out of this task list

Phase 2 work (always-on `DockActivity`, GPIO21 wake, timer wake, native Tailnet, PR #4559 evaluation) stays on `ROADMAP.md` until a new spec directory is opened.
