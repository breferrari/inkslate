# Tasks: Smart Dock MVP

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md)  
**Prerequisites**: constitution, hardware notes, architecture

Checkboxes were the implementation queue. Milestones were completed in order unless a task was marked `[P]` (parallelizable).

Firmware baseline for every on-device task: CrossPoint Reader (latest stable release forward).

## Step 0 — Hardware spike

**Goal:** Complete the three Step 0 hardware checks before renderer work depends on them. Use a reference CrossPoint stable unit, X4 Pro first.

- [x] T000a Serve a static BMP on the local network and confirm on hardware that `sleep.enter` shows the newly downloaded `/sleep.bmp` on that same sleep. Upstream `docs/plugin-events.md` and `src/main.cpp` already document that the sleep-entry drain runs before the sleep screen renders **Result (2026-12-21, X4 Pro, UC8279):** confirmed. The chart numbered for a pull appeared on that same sleep, on the home network over plain HTTP.
- T000b is now `INK-4`, and the check of rotation on another reader as `INK-9`. It read: T000b Use the SDK palette table for the probed controller as the default dithering model. When a unit needs its own levels, show the four-band gray chart, photograph it, and run `tools/gray-levels/gray_levels.py` from the `Free-Ink/freeink-sdk` repository, then store the result as `Device.gray_levels`. Sleep with a 2-bit BMP whose palette is `0/85/170/255` at `sleep_screen_size`. Confirm the fast path draws it without a `/.crosspoint/` sleep cache. Set **Sleep Screen Cover Filter** to **None**. When a Sticky, Picco, or Waveshare unit is available, confirm rotation is applied only when orientation differs from `sleep_screen_size` **Result (2026-12-21, X4 Pro, UC8279):** partly done. A 480×800 2-bit BMP with palette `0/85/170/255` drew directly: `/sleep.bmp` was byte-identical to the served file and no `sleep_<hash>.bmp` conversion appeared in `/.crosspoint/`. The four bands were flat and distinct. Gray values are not measured yet; that needs a straight-on photo and `gray_levels.py`. The Rust encoder is tied to this result by a golden-file test: its output is byte-identical to the file format the reader drew. **Status (2026-12-21):** the X4 Pro was measured from a phone photo at about `0/100/220/255` and stored as its `Device.gray_levels`. The measurement was not made with `gray_levels.py` and needs repeating in even light.
- [x] T000c Confirm the plugin download uses Tailscale Funnel HTTPS 443. Confirm the `Authorization: Bearer` header from `device.json` reaches the origin through Funnel. Upstream `src/util/PluginEvents.cpp` downloads through `src/util/PluginHttp.cpp`, which calls `setInsecure()` because no CA bundle ships **Result (2026-12-21, X4 Pro, UC8279):** confirmed on a phone hotspot. The pull came through Funnel on HTTPS 443 with the bearer header intact. A pull that failed while the host was down left the previous image in place, and it was replayed on the next sleep, so the host saw two GETs.

**Checkpoint:** Same-sleep display, perceptual gray levels, fast-path BMP behavior, and the Funnel 443 pull are written down. Quantizer tables stay unlocked until T000b is done.

---

## M0 — Hardware verification

**Goal:** Close the open questions in `spec.md` on a reference CrossPoint stable unit (X4 Pro first), and record profile and device fields needed by the renderer.

- [x] T001 Record CrossPoint stable version / git describe from the device or `/api/status`. The test unit runs CrossPoint nightly 2026-12-20 (develop `1ecda606`), not a stable release
- [x] T002 Record panel controller probed at boot as `Device.panel_variant`. Use the SDK palette table for that controller. Store a T000b gray-chart measurement as `Device.gray_levels` only when the unit differs from the table. Default X4 Pro reference preset is `ssd1677`. The X4 Pro test unit probes as `uc8279`. Its measured grays, about `0/100/220/255`, are stored as its `gray_levels`
- [x] T003 Record `sleep_screen_size` and set `Device.orientation` to `portrait`, `landscape-cw`, or `landscape-ccw`. Confirm a rotated sleep BMP presents upright only when that orientation differs from `sleep_screen_size` **Status:** 480×800, registered as `portrait`. In the emulator on X4 Pro firmware on 2026-12-22, `landscape-cw` and `landscape-ccw` frames each filled the panel unscaled and read upright with the reader turned that way. A portrait frame is not rotated.
- T004 is now `INK-5`. It read: T004 If the profile has `power_detect`, observe charge behavior while charging, at full charge, and after unplug
- [x] T005 Enable **Settings → Connectivity → Plugins** and confirm plugin roots are scanned
- [x] T006 Set sleep mode to CUSTOM, set **Sleep Screen Cover Filter** to **None**, turn **Quick Resume on Auto-Sleep** off, and confirm `/sleep.bmp` is the image source
- T007 is now `INK-6`. It read: T007 Record whether this M0 unit was on USB power during the sleep pull. If the panel is UC8179, UC8279, or UC8279C, note the extra ~9 s `refreshVcom()` delay. SSD1677, SSD2677, and SSD1683 do not add that delay
- T008 is now `INK-7`. It read: T008 Write Step 0 and M0 notes into `specs/001-smart-dock-mvp/` or `docs/hardware-and-firmware.md` where facts changed. Mark the tested profile `hardware-verified` only after this physical-device pass
- [x] T009 [P] Scaffold all 11 starter `DeviceProfile` files (`xteink-x4`, `xteink-x3`, `xteink-x4-pro`, `xteink-x4c`, `seeed-sticky`, `m5-papermono`, `metalio-eink4`, `eego-a4`, `boox-picco`, `waveshare-397`, `onepage`), each marked `upstream-documented`, plus a `Device` record with `panel_variant`, optional `gray_levels`, and `is_primary`

**Checkpoint:** Firmware version, panel variant, perceptual gray levels, orientation, profile records, and Step 0 results exist. Phase 0 rendering can use the correct size and dithering model.

---

## Host workspace

- [x] T010 Scaffold the Rust Cargo workspace (`Cargo.toml`, `crates/inkslate-core`, `crates/inkslate-cli`, `crates/inkslate-server`, `crates/inkslate-render`) before the device CLI and M2
- [x] T010a Add a CI workflow that runs `cargo fmt --check`, `cargo clippy` with warnings denied, `cargo nextest run`, and the doctests on push and pull request
- [x] T011 Extend the Rust workspace with a profile registry in the repository and a frame store in the host data directory (`INKSLATE_DATA_DIR`). Device records, tokens, frames, and media stay outside the repository.
- [x] T012 Implement `DeviceProfile` and `Device` load/validate; reject unknown ids; never default geometry to 480×800

**Checkpoint:** The locked Rust workspace builds and CI is green. The profile registry and device records load. Device CLI and renderer work may start.

---

## Device registry — before plugin install

- [x] T032 Implement `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, and `inkslate device rotate-token` in the Rust CLI. `device list` does not print pull tokens. Register the reference reader and write its pull token before M2 plugin install

**Checkpoint:** The reference device is registered and has a pull token.

---

## M1 — Host renderer and dither pipeline

**Goal:** Produce a valid profile-sized BMP on the host without involving the device.

- [x] T013 Implement raster/decode to the active profile width and height
- [x] T014 Dither using `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. Encode a 2-bit BMP with native palette `0/85/170/255`. Do not write driver levels into the BMP palette
- [x] T015 Implement ordered dither and Floyd–Steinberg for `gray4` image regions, and a direct native-level path for text, rules, and fills
- [x] T016 Implement optional `mono1` fast mode. `--mode mono1` on the CLI and `mode` in MCP give a 1-bit BMP. Dark gray and light gray rules become ink, and a light gray fill becomes an outline. An X4 Pro drew a 1-bit Focus frame on 2026-12-21
- [x] T017 Encode the uncompressed native-palette BMP at `sleep_screen_size`. Rotate 90° only when the logical orientation size differs from `sleep_screen_size`, using `landscape-cw` or `landscape-ccw`. Reject outputs over 1 MB
- [x] T018 Atomically publish each device’s frame plus metadata JSON (device id, profile id, layout, orientation, mode, panel variant, hash, rendered_at, data_updated_at, show_stamp) **Status:** the frame and its metadata are two files, each replaced in one step under the slot's lock. The metadata holds its frame's hash, so a pull, `dock_status`, and `dock_playlist` never pair a frame with another's metadata, and `dock_status` reports a publish that was cut short. The playlist's position is kept in `playlist.json`, not in the frame metadata.
- [x] T019 [P] Add unit tests for two profile sizes, palette mapping, unknown profile rejection, and the 1 MB cap
- [x] T020 Render a calibration chart BMP for the reference profile and keep it as testdata. `inkslate set-chart` renders it for any registered reader; `testdata/chart-480x800.bmp` is the reference copy

**Checkpoint:** Each registered device’s frame path matches that device’s profile size. Golden tests pass for at least two resolutions.

---

## M2 — SD plugin and Tailscale Funnel pull

**Goal:** Unmodified CrossPoint stable downloads the host frame at sleep from any Wi-Fi.

- [x] T021 Add origin HTTP server: `GET`/`HEAD` `/d/{device_id}/frame.bmp`, `Authorization: Bearer` token check, 401/405 behavior per `plan.md`, and a `200` placeholder frame when nothing has been rendered yet. Frame GET stays read-only and does not advance a playlist. Compare tokens in constant time. Answer an unknown `device_id` with the same `401` as a bad token, answer every other path with `404`, bind to localhost only, and rate-limit requests per client address
- [x] T022 Keep the `Authorization` header out of access logs and confirm a token in the path or query string is rejected
- [x] T023 Bind the BMP-only origin server to localhost and publish it with `tailscale funnel` on HTTPS 443, separate from MCP `serve` on HTTPS 8443. Funnel on 443 reaches only the frame listener and `serve` on 8443 reaches only MCP, checked on 2026-12-21
- [x] T024 Add `plugins/inkslate/manifest.json`, `device.json`, `config.example.json`, and plugin README
- [x] T025 Install the plugin on the reference reader and write device `config.json` with the Funnel URL on HTTPS 443, that device’s `device_id`, and that device’s pull token. Leave USB drive mode afterwards, which restarts the reader and loads the plugin **Result (2026-12-21, X4 Pro, UC8279):** the reader pulled the Command frame rendered by the Rust host through Funnel and showed it on that sleep. `/sleep.bmp` on the card was byte-identical to the host's stored frame.
- [x] T026 Sleep on home Wi-Fi and confirm `/sleep.bmp` updates and the CUSTOM sleep screen shows that frame on the same sleep **Status:** in the emulator on X4 Pro and X3 firmware on 2026-12-22, two sleeps in a row each pulled the host's current frame and showed it on that same sleep. The network was the emulator's, not home Wi-Fi.
- [x] T027 Sleep on a different Wi-Fi network and confirm the same pull succeeds. A Step 0 pull over Funnel succeeded on a phone hotspot
- [x] T028 Confirm a bad token or stopped host leaves the previous sleep image in place **Status:** in the emulator on X4 Pro and X3 firmware on 2026-12-22, a wrong token (`401`) and, separately, a stopped host each left the previous image on screen, and `/sleep.bmp` was byte-identical to the last good frame. The unreachable host was also seen twice on a real X4 Pro.
- [x] T029 Confirm unauthenticated Funnel GET returns 401 **Result (2026-12-21):** 401 through Funnel without a token. Scanner requests to other paths got 404.
- [x] T030 Measure join + download time against the 10 s / 15 s firmware budgets. The owner reports about 2 to 3 seconds per sleep on the X4 Pro, well inside both budgets. Not instrumented
- [x] T031 Confirm the plugin install notes apply to a second CrossPoint stable board when a unit is available **Status:** the notes were followed from default settings on X3 firmware in the emulator on 2026-12-22, and the first sleep pulled and showed the frame. The firmware was a 2.1.0 development build, and the card was written directly, not over USB.
- T031a is now `INK-11`. It read: T031a Check C3 rendering, layout, and BMP compatibility in `crosspoint-reader/crosspoint-simulator` or `serialx/eink-qemu`. Verify Wi-Fi pull on real hardware, or in QEMU only if host networking is enabled. Do not mark the C3 profile `hardware-verified` from a simulator run alone **Status:** X3 passes in `eink-qemu` on 2026-12-22: pull, layout, and four grays. X4 passes for size, layout, BMP format, and a pull with Wi-Fi already up. Its 4-gray sleep images show inverted there, one that inkslate did not make included, and so do the Picco's, which has the same controller. `mono1` is right. It looks like an emulator fault, not proven, and needs a real X4. Both profiles stay `upstream-documented`.

**Checkpoint:** Phase 0 exit criteria in `ROADMAP.md` are met.

---

## M3 — CLI and MCP server over Tailnet

**Goal:** Private control plane for operators and agents, scoped by registered device. Device and token management stay on the CLI.

- [x] T032a Implement CLI commands for set-layout, set-image, playlist, status, and list-devices. Each layout command accepts `device_id` and defaults to the primary registered device The device listing is `inkslate device list`.
- [x] T033 Implement MCP streamable HTTP server with tools `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`, using the schemas in `spec.md`. Do not expose device or token mutation tools Built as `inkslate serve --mcp-port`, off by default, tested on localhost only. `mono1` and a per-call orientation are refused.
- [x] T033a Persist caller-supplied layout payloads. Accept `dock_set_image` as exactly one of `file_path` or `image_base64` with `media_type`, capped at 10 MB. Resolve `file_path` and `artwork_path` only inside the configured media directory. Apply the same image fields and sandbox to `dock_playlist` image entries. Do not fetch external URLs or run a generative backend inside the daemon
- [x] T033b Implement the host-side playlist scheduler tick. On the configured interval, render the next entry into that device’s frame slot. Reader frame GET does not advance the playlist The scheduler runs inside `inkslate serve` and checks every 15 seconds.
- [x] T034 Publish MCP with `tailscale serve --https=8443` only; confirm it is absent from the Funnel hostname on port 443. Published on 2026-12-21. Port 8443 answers MCP and has no frame route; the frame listener has no MCP route
- [x] T035 Record Funnel pull time and outcome for `dock_status` when the origin server sees a GET Only authenticated pulls are recorded, so an outside caller cannot make the host write.
- [x] T036 [P] Add contract tests for MCP tool schemas, `device_id` defaulting, read-only frame GET, and CLI device commands
- T037 is now `INK-8`. It read: T037 Invoke each MCP tool from a tailnet client and confirm the frame store changes as specified **Status:** all five tools were called from an MCP client on the host on 2026-12-21, and the reader then showed the frames they set. A second tailnet device has not called them yet.

**Checkpoint:** Layout, image, playlist, status, and read-only device listing work on the tailnet. Device and token management work only on the CLI. Exactly one device is primary. Funnel remains read-only frame pull.

---

## M4 — Core dock layouts and art pipeline

**Goal:** Five glanceable layouts that reflow to the active profile, with calibrated dither.

- [x] T038 Implement snapshot `Command` layout using profile width/height and Lyra-like spacing scaled to the panel. Show the freshness stamp `MMM DD · HH:MM` once. Do not draw a live clock or a second last-rendered time
- [x] T039 Implement snapshot `Focus` layout: focus target, session summary, and the freshness stamp `MMM DD · HH:MM`. Do not draw a live Pomodoro countdown
- [x] T039a Stamp Phase 0–1 widget and status frames with `MMM DD · HH:MM` from `data_updated_at` in the host timezone. A playlist re-render must keep that stamp. Omit the stamp for `dock_set_image` when `show_stamp` is false or omitted
- [x] T040 Implement `Agent Feed` layout (short event list, large type, bounded item count) with the freshness stamp
- [x] T041 Implement `AI Art` through one `dock_set_image` call, including `presentation`, optional `title` and `caption`, and `show_stamp`. Gallery presentation has no caption and no stamp. The daemon does not generate or fetch the image
- [x] T041a Implement snapshot `Now Playing` (`media`) as a `LAST PLAYED` card: dithered artwork, title, artist, album, source badge, and the payload-age stamp. Do not draw a progress bar or a playing badge. The host renders on track change; the reader shows that frame on the next `sleep.enter`
- [x] T042 Render all five layouts in portrait and landscape for 480×800, 528×792 (`xteink-x3`), and 552×768 (`eego-a4`). Check each against the composition rules in `docs/frame-layouts-mvp.md`. The four payload layouts were checked by eye at all three sizes in both orientations; the image frame at 480×800 and 800×480, and at every size in tests
- [x] T043 Confirm buttons-only profiles do not require touch targets in layout output. Phase 0–1 frames are still images and draw no touch targets
- [x] T044 Render `Focus` and `Command` in `mono1` and confirm readability. Focus was shown on the X4 Pro in 1-bit; Command was checked in a preview
- [x] T045 Apply Floyd–Steinberg to `AI Art` and album art. Draw text, rules, and fills in the native levels without dithering, following the type scale in `docs/frame-layouts-mvp.md`. Ordered dithering stays the default because its pattern is stable from frame to frame; `--dither floyd-steinberg` on the CLI and `dither` in MCP select error diffusion
- [x] T046 Sleep-test each layout on the reference device at least once in the dock orientation from M0. All five were shown on the X4 Pro in portrait by 2026-12-21, each pulled over Funnel on a single sleep
- [x] T047 On UC8279-class panels, check ghosting after successive sleep frames and note refresh guidance. Five successive frames on a UC8279 X4 Pro showed no ghosting in photos; the sleep screen is drawn with a full refresh. No extra refresh guidance is needed for sleep frames
- [x] T048 Update README setup steps with the verified plugin install and Tailscale commands. The steps are in `plugins/inkslate/README.md`, linked from the README

**Checkpoint:** Phase 1 exit criteria in `ROADMAP.md` are met. MVP is complete.

---

## Dependencies

- M0 depends on the three Step 0 checks.
- The Rust Cargo workspace (`T010`), the registry and frame store (`T011`), and profile and device loading (`T012`) come before the device CLI (`T032`) and before M2 (`T025`).
- M1 depends on M0 profile fields, panel variant, SDK gray levels, orientation, and the Rust workspace.
- Device registration (`T032`) happens before M2 plugin install (`T025`).
- M2 depends on M1 BMP output, M0 plugin/sleep settings, and a registered device token from `T032`.
- M3 depends on M1 frame store and the device registry from `T032`; Funnel pull from M2 should already work.
- M4 depends on M1 pipeline and M3 render entry points.

## Out of this task list

Phase 2 is specified in [`specs/002-live-dock/spec.md`](../002-live-dock/spec.md). Its plan and tasks wait on that spec’s open questions. That phase prefers a `Free-Ink/dessen` `/plugins/` app and still has to ship a working live dock. Open checks include timer-wake, stay-awake or periodic wake while docked, and 4-level grayscale drawing. PR #4559 may require a newer CrossPoint build that includes `dessen`; that does not change the MVP stable baseline.
