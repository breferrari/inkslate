# Tasks: Smart Dock MVP

**Input**: [spec.md](./spec.md), [plan.md](./plan.md)  
**Prerequisites**: constitution, hardware notes, architecture

Checkboxes are the implementation queue. Complete milestones in order unless a task is marked `[P]` (parallelizable).

Firmware baseline for every on-device task: CrossPoint Reader (latest stable release forward).

## Step 0 — Hardware spike

**Goal:** Answer the two firmware questions that lock sleep timing and the quantizer, before renderer work depends on them. Use a reference CrossPoint stable unit, X4 Pro first.

- [ ] T000a Serve a static BMP over HTTPS and confirm whether `sleep.enter` displays the newly downloaded `/sleep.bmp` on the same sleep cycle or the next one. If the image appears only on the next cycle, record that Phase 1 acceptance and `dock_status` treat the new frame as queued until the following sleep, and that setup docs tell the operator to sleep twice after first install
- [ ] T000b Display a 4-level gray-ramp BMP (`0, 85, 170, 255` versus the palette-table levels for the probed controller) and record whether CrossPoint maps standard BMP gray values or passes raw levels
- [ ] T000c Record whether the sleep-screen plugin download verifies the HTTPS certificate. CrossPoint 2.1.0 and current `develop` `HttpDownloader.cpp` call `setInsecure()`. Write down the verified outcome or the unverified outcome

**Checkpoint:** Sleep-cycle timing, gray-ramp behavior, and sleep-pull certificate behavior are written down. Quantizer tables stay unlocked until T000b is done. The next-cycle branch, if recorded, is copied into Phase 1 acceptance notes.

---

## M0 — Hardware verification

**Goal:** Close the open questions in `spec.md` on a reference CrossPoint stable unit (X4 Pro first), and record profile and device fields needed by the renderer.

- [ ] T001 Record CrossPoint stable version / git describe from the device or `/api/status`
- [ ] T002 Record panel controller probed at boot as `Device.panel_variant` and select that variant’s palette, or store a `Device.gray_levels` override if the unit differs. Default X4 Pro reference preset is `ssd1677`
- [ ] T003 Photograph or note a stock sleep image in the intended dock orientation; confirm how the profile’s portrait and landscape sizes present on the panel
- [ ] T004 If the profile has `power_detect`, observe charge behavior while charging, at full charge, and after unplug
- [ ] T005 Enable **Settings → Connectivity → Plugins** and confirm plugin roots are scanned
- [ ] T006 Set sleep mode to CUSTOM and confirm `/sleep.bmp` is the image source
- [ ] T007 Confirm the unit can HTTPS GET the Funnel URL on port 443 from the stable build, and copy the T000c certificate result into the M0 notes
- [ ] T008 Write Step 0 and M0 notes into `specs/001-smart-dock-mvp/` or `docs/hardware-and-firmware.md` where facts changed. Mark the tested profile `hardware-verified` only after this physical-device pass
- [ ] T009 [P] Scaffold all 11 starter `DeviceProfile` files (`xteink-x4`, `xteink-x3`, `xteink-x4-pro`, `xteink-x4c`, `seeed-sticky`, `m5-papermono`, `metalio-eink4`, `eego-a4`, `boox-picco`, `waveshare-397`, `onepage`), each marked `upstream-documented`, plus a `Device` record with `panel_variant`, optional `gray_levels`, and `is_primary`

**Checkpoint:** Firmware version, panel variant, orientation, profile records, and Step 0 results exist. Phase 0 rendering can use the correct size and palette.

---

## Decision Gate — host stack

- [ ] T010 Choose the host stack (see `plan.md`) and record the selection in `plan.md` before any renderer implementation

**Checkpoint:** The stack is recorded. M1 renderer work may start.

---

## M1 — Host renderer and dither pipeline

**Goal:** Produce a valid profile-sized BMP on the host without involving the device.

- [ ] T011 Create host project skeleton (`host/` or equivalent) with a frame store directory and profile registry
- [ ] T012 Implement `DeviceProfile` and `Device` load/validate; reject unknown ids; never default geometry to 480×800
- [ ] T013 Implement raster/decode to the active profile width and height
- [ ] T014 Implement grayscale conversion using `Device.gray_levels` when set, otherwise the palette table keyed by `panel_variant`
- [ ] T015 Implement ordered dither and Floyd–Steinberg for `gray4`
- [ ] T016 Implement optional `mono1` fast mode
- [ ] T017 Encode uncompressed BMP and reject outputs over 1 MB
- [ ] T018 Atomically publish each device’s frame plus metadata JSON (device id, profile id, layout, orientation, mode, panel variant, hash, timestamp)
- [ ] T019 [P] Add unit tests for two profile sizes, palette mapping, unknown profile rejection, and the 1 MB cap
- [ ] T020 Render a calibration chart BMP for the reference profile and keep it as testdata

**Checkpoint:** Each registered device’s frame path matches that device’s profile size. Golden tests pass for at least two resolutions.

---

## M2 — SD plugin and Tailscale Funnel pull

**Goal:** Unmodified CrossPoint stable downloads the host frame at sleep from any Wi-Fi.

- [ ] T021 Add origin HTTP server: `GET`/`HEAD` `/d/{device_id}/{token}/frame.bmp`, token check, 401/405/503 behavior per `plan.md`
- [ ] T022 Redact tokens in access logs
- [ ] T023 Bind the BMP-only origin server to localhost and publish it with `tailscale funnel` on HTTPS 443, separate from MCP `serve` on HTTPS 8443
- [ ] T024 Add `plugins/inkslate/manifest.json`, `device.json`, `config.example.json`, and plugin README
- [ ] T025 Install the plugin on the reference reader and write device `config.json` with the Funnel URL on HTTPS 443, that device’s `device_id`, and that device’s pull token
- [ ] T026 Sleep on home Wi-Fi and confirm `/sleep.bmp` updates. Confirm the CUSTOM sleep screen shows the frame on the cycle recorded in T000a
- [ ] T027 Sleep on a different Wi-Fi network and confirm the same pull succeeds
- [ ] T028 Confirm a bad token or stopped host leaves the previous sleep image in place
- [ ] T029 Confirm unauthenticated Funnel GET returns 401
- [ ] T030 Measure join + download time against the 10 s / 15 s firmware budgets
- [ ] T031 Confirm the plugin install notes apply to a second CrossPoint stable board when a unit is available
- [ ] T031a Check the ESP32-C3 pull path in `crosspoint-reader/crosspoint-simulator` or `serialx/eink-qemu`, or on a physical C3 unit. Do not mark the C3 profile `hardware-verified` from a simulator run alone

**Checkpoint:** Phase 0 exit criteria in `ROADMAP.md` are met.

---

## M3 — CLI and MCP server over Tailnet

**Goal:** Private control plane for operators and agents, scoped by registered device.

- [ ] T032 Implement CLI commands: render, set-image, set-layout, update-widget, playlist, status, refresh, device register/update/remove, set-primary, and token rotate/revoke, each accepting `device_id` and defaulting to the primary registered device
- [ ] T033 Implement MCP streamable HTTP server with tools `dock_render`, `dock_set_image`, `dock_set_layout`, `dock_update_widget`, `dock_playlist`, `dock_status`, `dock_refresh`, `dock_device_register`, `dock_device_update`, `dock_device_remove`, `dock_device_set_primary`, `dock_token_rotate`, and `dock_token_revoke`
- [ ] T033a Persist caller-supplied layout payloads in the local state store. Do not scrape external sources from the daemon
- [ ] T034 Publish MCP with `tailscale serve --https=8443` only; confirm it is absent from the Funnel hostname on port 443
- [ ] T035 Record Funnel pull time and outcome for `dock_status` when the origin server sees a GET
- [ ] T036 [P] Add contract tests for MCP tool schemas, `device_id` defaulting, and CLI/MCP parity
- [ ] T037 Invoke each MCP tool from a tailnet client and confirm the frame store changes as specified

**Checkpoint:** Dock, layout, and device-management tools work on the tailnet. Exactly one device is primary. Funnel remains read-only frame pull.

---

## M4 — Core dock layouts and art pipeline

**Goal:** Four glanceable layouts that reflow to the active profile, with calibrated dither.

- [ ] T038 Implement snapshot `Command` layout using profile width/height and Lyra-like spacing scaled to the panel: last-rendered time and `Updated HH:MM`, not a live clock
- [ ] T039 Implement snapshot `Focus` layout: focus target, session summary, and `Updated HH:MM`, not a live Pomodoro countdown
- [ ] T039a Stamp every Phase 0–1 frame with `Updated HH:MM`
- [ ] T040 Implement `Agent Feed` layout (short event list, large type, bounded item count)
- [ ] T041 Implement `AI Art` layout (full-bleed image; owner-configured generative or curated source)
- [ ] T042 Render all four layouts for the reference profile and a second profile with different dimensions
- [ ] T043 Confirm buttons-only profiles do not require touch targets in layout output
- [ ] T044 Render `Focus` and `Command` in `mono1` and confirm readability
- [ ] T045 Apply Floyd–Steinberg to `AI Art` and ordered dither to text-heavy layouts
- [ ] T046 Sleep-test each layout on the reference device at least once in the dock orientation from M0
- [ ] T047 On UC8279-class panels, check ghosting after successive sleep frames and note refresh guidance
- [ ] T048 Update README setup steps with the verified plugin install and Tailscale commands

**Checkpoint:** Phase 1 exit criteria in `ROADMAP.md` are met. MVP is complete.

---

## Dependencies

- M0 depends on Step 0 sleep-cycle, gray-ramp, and certificate results.
- The host stack Decision Gate (`T010`) happens before M1 renderer work.
- M1 depends on M0 profile fields, panel variant, palette, orientation, and the recorded stack.
- M2 depends on M1 BMP output and M0 plugin/sleep settings.
- M3 depends on M1 frame store; Funnel pull from M2 should already work.
- M4 depends on M1 pipeline and M3 render entry points.

## Out of this task list

Phase 2 work (a `Free-Ink/dessen` `/plugins/` app, timer-wake check, 4-level grayscale drawing check) stays on `ROADMAP.md` until a new spec directory is opened. PR #4559 may require a newer CrossPoint build that includes `dessen`; that does not change the MVP stable baseline.
