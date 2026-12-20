# Decisions

This note records why inkslate is shaped the way it is. The system design lives in [`architecture.md`](architecture.md). Phasing and milestones live in [`../ROADMAP.md`](../ROADMAP.md). Binding rules live in the [constitution](../.specify/memory/constitution.md).

## Why Phases 0–1 ship first

The host renderer, dithering pipeline, `DeviceProfile` / `Device` registry, and Tailnet MCP/CLI surface are the core of inkslate. Shipping them first against stock CrossPoint stable lets contributors build and use the AI-to-e-ink workflow on every CrossPoint device, without gating progress on a firmware fork or upstream PR [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559).

Phase 0 and Phase 1 need no firmware changes on current stable CrossPoint. SD-card plugins, the CUSTOM sleep screen, the on-device HTTP server, and grayscale BMP display are already in stable releases. A CrossPoint SD plugin downloads a panel-sized BMP at sleep, and a token-gated Tailscale Funnel endpoint serves that frame from anywhere.

The reader stays a thin display client. Rendering, dithering, playlists, and control logic live on the host. That split is what lets ESP32-C3 readers without PSRAM show the same dock frames as S3 boards.

## Why Phases 0–1 use sleep-screen snapshots

Stock CrossPoint stable can download `/sleep.bmp` at `sleep.enter` and show it as the CUSTOM sleep screen. That path works on every current CrossPoint target without a new firmware activity.

Those frames are snapshots. Widget and status frames stamp `MMM DD · HH:MM`, for example `Dec 20 · 14:32`. Snapshot `Command` shows that stamp once. Snapshot `Focus` shows the focus target and session summary plus that stamp. `AI Art` gallery presentation and a default `dock_set_image` frame omit the stamp so the artwork stays uncaptioned. They do not tick a clock or run a live countdown. Layout rules are in [`ui-ux-mockup.md`](ui-ux-mockup.md).

Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, and CUSTOM sleep reads `/sleep.bmp` first. The fetched image appears on that same sleep. Step 0 confirms that on hardware.

## Why Funnel is on HTTPS 443

The device pull is published with Tailscale Funnel on HTTPS 443, so guest and corporate Wi-Fi networks that allow only outbound 443 can still reach the reader.

```bash
tailscale funnel --bg --https=443 http://127.0.0.1:8788
tailscale serve --bg --https=8443 http://127.0.0.1:8787
```

MCP and the admin API stay private on the tailnet with `tailscale serve` on HTTPS 8443. Serve and Funnel use different HTTPS ports and different local listeners, so Funnel cannot route to MCP endpoints. The pull URL is `/d/{device_id}/{token}/frame.bmp`.

Phase 2 keeps that Funnel pull. The current `dessen` ABI has no Tailnet client, so Phase 2 does not fork CrossPoint to put the reader on the tailnet.

## Device model

A `DeviceProfile` describes a hardware model. A registered `Device` is one reader: `device_id`, `profile_id`, `panel_variant`, optional `gray_levels` override, `orientation`, `is_primary`, pull token, and frame slot. Exactly one registered device is primary. Tools accept an optional `device_id` and default to that primary device.

Layouts, the renderer, and the HTTP/MCP APIs resolve the target device. They do not hardcode a single board or a single pixel size. The Xteink X4 Pro is one reference profile. X4 Pro units may probe `SSD1677`, `UC8179`, or `UC8279`. The default reference preset is `SSD1677`. Dithering uses `Device.gray_levels` when set, otherwise the palette table keyed by `panel_variant`.

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after real physical-device testing in Step 0. Field notes can still say a value needs confirmation.

## Why Phase 2 uses Free-Ink/dessen

Phase 2 upgrades delivery from sleep-screen snapshots to a live dock. [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is the preferred Free-Ink sandboxed RISC-V app runtime for CrossPoint Reader. The name is the project name. If `dessen` stalls, or PR #4559 remains unmerged, a recorded fallback runtime may be chosen. Phase 2 cannot close without a working live dock. An upstream proposal is a milestone, not a substitute for that dock.

Apps compile to `.bin` files in `/plugins/` and run without an inkslate firmware fork. They can be written in Rust with [XPUI](https://github.com/XPUI-Framework/xpui-framework), in C, or in Zig. Build and install them with [`dsn`](https://github.com/Free-Ink/dessen-cli). Reference apps live in [Free-Ink/dessen-apps](https://github.com/Free-Ink/dessen-apps).

CrossPoint integration is in review at [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). The runtime is pre-release v0.2.0. Until that runtime lands in a stable release, Phase 2 may use a newer CrossPoint build that includes it. Phases 0–1 stay on stable.

ESP32-C3 boards run `dessen` apps up to 64 KB. ESP32-S3 boards with PSRAM can run larger apps. Full layout composition and rendering stay on the host. In Phase 2 the device app may draw only lightweight live tick overlays, such as clock digits or an active countdown, on top of the host-rendered frame. The dock app joins Wi-Fi, downloads the frame over HTTPS, draws it, and returns to the reader.

Three Phase 2 questions stay open:

1. Whether `dessen` exposes a periodic timer-wake or timed-event syscall, or whether that call should be proposed in `abi/freeink.api`.
2. Whether `dessen` and XPUI can draw 4-level grayscale frames.
3. Whether the dock can stay awake, or prevent auto-sleep, while the reader is docked, or whether it must use a periodic timer wake.

## TLS trade-off

Plugin downloads go through `src/util/PluginHttp.cpp`. That client calls `setInsecure()` because no CA bundle ships. Phase 1 relies on unverified HTTPS plus a high-entropy path token. An on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull stays read-only, scoped to one device, and revocable. Frames stay free of secrets.

Phase 2 does not assume TLS becomes verified. A `dessen` app can add frame integrity verification, for example HMAC-SHA256 of the frame payload with a shared secret, using `dessen` crypto APIs.

## Control surface

MCP tools are `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`. Device and token management stays on the operator CLI: `inkslate device add|list|set-primary|remove|rotate-token`. An MCP agent on the tailnet cannot rotate a pull token, delete a device, or read pull secrets into agent context.

A playlist advances when the daemon’s host-side scheduler tick renders the next item into the device frame slot. The reader `GET /d/{device_id}/{token}/frame.bmp` stays read-only and idempotent.

## Gray levels and cover filter

Upstream `SleepActivity.cpp` dithers sleep images to the panel driver’s own four gray levels unless a cover filter is set. Step 0 records those driver levels. The host emits the same levels so firmware re-dithering is a no-op. Device setup sets **Sleep Screen Cover Filter** to **None**.

## Stack gate and simulators

The repository is at the spec-and-architecture baseline. The host language and renderer stack is an explicit Decision Gate. Lock it in [`../specs/001-smart-dock-mvp/plan.md`](../specs/001-smart-dock-mvp/plan.md) before Phase 0 renderer work (`T010`), ahead of M1.

Step 0 records the panel driver’s four gray levels before the quantizer is locked.

[`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) and [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verify C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. A simulator run does not mark a profile `hardware-verified`.

## Target firmware and host

- Firmware: [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward) on [Free-Ink SDK](https://github.com/Free-Ink/freeink-sdk).
- Phase 2 device runtime: preferred `Free-Ink/dessen`, with a recorded fallback if that runtime stalls, as described above.
- Host networking: Tailscale Funnel on HTTPS 443 for the public BMP pull, and `serve` on HTTPS 8443 for private MCP/CLI.
- Reference profile for early bring-up: Xteink X4 Pro, default panel preset SSD1677. Details are in [`hardware-and-firmware.md`](hardware-and-firmware.md).

## Adding a profile or layout

inkslate grows by adding profiles and layouts, without forking the renderer for each board.

**New device profile.** Add a `DeviceProfile` with `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controllers`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`, and `verification_status`. Start it as `upstream-documented`. Mark it `hardware-verified` only after physical-device testing. Register each reader as a `Device` with `device_id`, `profile_id`, `panel_variant`, optional `gray_levels`, `orientation`, `is_primary`, and `pull_token`. Update [`hardware-and-firmware.md`](hardware-and-firmware.md) in the same change.

**New widget layout.** Author a layout that reads `width`, `height`, `orientation`, and `inputs` from the active profile. Templates reflow for the matrix sizes, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices use physical keys. Touch devices may add tap targets. Preview the result in [`ui-ux-mockup.md`](ui-ux-mockup.md) and [`mockup/index.html`](mockup/index.html).

Open a spec under `specs/NNN-<slug>/` before implementing a new capability.
