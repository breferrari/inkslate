# inkslate

**inkslate** is an open-source smart dock display platform for any device running [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward). A supported reader becomes a glanceable desk display: widgets, generative e-ink art, and ambient status. A host CLI and MCP server control the dock over Tailscale, so the device can pull fresh frames from any Wi-Fi network.

The reader stays a thin display client. Rendering, dithering, playlists, and control logic live on the host. Phase 0 and Phase 1 need no firmware changes on current stable CrossPoint: SD-card plugins, the CUSTOM sleep screen, the on-device HTTP server, and grayscale BMP display are already in stable releases. A CrossPoint SD plugin downloads a panel-sized BMP at sleep, and a token-gated Tailscale Funnel endpoint serves that frame from anywhere.

The Xteink X4 Pro is one reference device profile. A `DeviceProfile` describes a hardware model. A registered `Device` is one reader: its `device_id`, profile, `panel_variant`, orientation, pull token, and frame slot. Layouts, the renderer, and the HTTP/MCP APIs resolve the target device and do not hardcode a single board or a single pixel size. X4 Pro units may probe `SSD1677`, `UC8179`, or `UC8279`; the default reference preset is `SSD1677`.

Phases 0–1 render sleep-screen snapshots. The reader shows the latest frame when it enters sleep on stock CrossPoint stable, stamped like `Updated 14:32`. Phase 2 is a live dock implemented as a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) app in `/plugins/`, built with `dsn` and XPUI, C, or Rust. `dessen` is the Free-Ink sandboxed RISC-V app runtime for CrossPoint Reader; the name is the project name. That app path upgrades delivery from sleep snapshots to a live dock and does not require an inkslate firmware fork.

## Why this phasing?

Phases 0–1 exist because the host renderer, dithering pipeline, `DeviceProfile` / `Device` registry, and Tailnet MCP/CLI surface are the core of inkslate, about 80% of the platform. Shipping them first against stock CrossPoint stable lets contributors build and use the entire AI-to-e-ink workflow immediately on every CrossPoint device, without gating progress on a firmware fork or upstream PR [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). Phase 2 then upgrades the device-side delivery cadence from sleep-screen snapshots to a live dock: a `dessen` `/plugins/` app on a CrossPoint build that includes the [Free-Ink/dessen](https://github.com/Free-Ink/dessen) runtime.

## Current status

The repository is at the spec-and-architecture baseline. The host runtime and language choice is an explicit Decision Gate to lock before Phase 1 scaffolding begins.

All 11 upstream-documented CrossPoint targets are defined as profiles from day one. Each profile carries `verification_status`: `upstream-documented` or `hardware-verified`. Contributors can verify and tune their own hardware.

## On the panel

These frames are 1:1 captures from the e-ink simulator: SSD1677 palette, warm matte paper, 480×800 portrait. They preview the dock layouts. On stock CrossPoint stable, Phases 0–1 show those layouts as sleep-screen snapshots after each sleep, not as a live ticking display. Open [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) for modes, dithering, and the landscape Command layout.

| [Command](docs/ui-ux-mockup.md#modes) | [AI Art](docs/ui-ux-mockup.md#modes) | [Focus](docs/ui-ux-mockup.md#modes) | [Agent Feed](docs/ui-ux-mockup.md#modes) |
| --- | --- | --- | --- |
| <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/command-portrait.png" width="150" alt="Command mode on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/art-alps.png" width="150" alt="AI Art alpine ridge on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/focus-portrait.png" width="150" alt="Focus mode on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/agent-feed-portrait.png" width="150" alt="Agent Feed mode on a 480×800 e-ink panel"></a> |

## Documentation

| Document | Purpose |
| --- | --- |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Binding architectural principles and constraints |
| [`ROADMAP.md`](ROADMAP.md) | Phased delivery from zero-firmware prototype to always-on dock |
| [`docs/architecture.md`](docs/architecture.md) | Device profiles, remote-access paths, rendering pipeline, dock UX |
| [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) | CrossPoint device matrix, X4 Pro reference profile, firmware surfaces |
| [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) | Dock visual language, four modes, dither palettes, responsive rules |
| [`docs/mockup/index.html`](docs/mockup/index.html) | Interactive e-ink simulator (open locally, no build step) |
| [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md) | Phase 0 + Phase 1 MVP specification |

Implementation planning for the MVP lives in [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md) and [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md).

## Supported devices

inkslate targets every board that CrossPoint Reader currently ships in the latest stable release, and later stable releases. Phase 0 and Phase 1 (SD plugin, host renderer, Tailnet MCP/CLI, Funnel pull) run on all of them, including ESP32-C3 readers without PSRAM, because the host does the heavy work. A newly added CrossPoint device target may land first in a newer build; add its profile when that target is available to users.

| MCU | Devices |
| --- | --- |
| ESP32-C3 (no PSRAM, ~380 KB SRAM, 16 MB flash) | Xteink X4, Xteink X3 |
| ESP32-S3 (16 MB flash, 8 MB octal PSRAM) | Xteink X4 Pro, Xteink X4 Classic (X4C), Seeed reTerminal Sticky, M5Stack Paper Mono, Metalio E-Ink 4, EEGO Reader A4, Onyx Picco / BOOX Tiles, Waveshare ESP32-S3-ePaper-3.97 |
| ESP32-C61 (16 MB flash, 2 MB PSRAM) | OnePage Reader |

Resolutions, controllers, inputs, and verification status are in [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md). CrossPoint’s public device list: [crosspointreader.com/devices](https://crosspointreader.com/devices).

## System sketch

```mermaid
sequenceDiagram
  participant Client as "CLI or MCP client"
  participant Host as "Home host"
  participant Funnel as "Tailscale Funnel"
  participant Device as "CrossPoint reader"

  Client->>Host: "Private Tailnet MCP or CLI"
  Host->>Host: "Render DeviceProfile BMP and dither"
  Device->>Funnel: "sleep.enter GET with token"
  Funnel->>Host: "Read-only frame request"
  Host-->>Funnel: "Panel-sized BMP"
  Funnel-->>Device: "BMP written to /sleep.bmp"
```

Default remote path: MCP and CLI stay private on the tailnet with `tailscale serve --bg --https=443 http://127.0.0.1:8787`. The device pulls its latest frame from a separate public listener, `tailscale funnel --bg --https=8443 http://127.0.0.1:8788`. Serve and Funnel use different HTTPS ports and different local processes so Funnel cannot route to MCP endpoints. Phase 2 keeps that Funnel pull: the `dessen` dock app joins Wi-Fi and downloads the frame over HTTPS. The current `dessen` ABI has no Tailnet client, so Phase 2 does not fork CrossPoint to put the reader on the tailnet.

## Status

Documentation reflects the `DeviceProfile` plus registered `Device` model. Step 0 is a hardware spike: confirm whether the new `/sleep.bmp` appears on the same sleep cycle, and test a 4-level gray-ramp BMP before locking the quantizer. See [`ROADMAP.md`](ROADMAP.md) and [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md).

## Contributing device profiles and layouts

inkslate grows by adding profiles and layouts, without forking the renderer for each board.

**New device profile.** Add a `DeviceProfile` record with at least: `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controllers`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`, and `verification_status`. Register each physical reader as a `Device` with `device_id`, `profile_id`, `panel_variant`, `orientation`, and `pull_token`. Measure gray levels on the unit when the SDK default is uncalibrated. Mark the profile `hardware-verified` or `upstream-documented`. Update [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) in the same change.

**New widget layout.** Author a layout that reads `width`, `height`, `orientation`, and `inputs` from the active profile. Templates must reflow for portrait and landscape sizes used in the matrix (for example 480×800, 800×480, 528×792, 552×768, 768×552). Button-only devices get a control map that uses physical keys. Touch devices may add tap targets. Layouts must remain readable as still e-ink frames. Preview composition and dithering in [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) and [`docs/mockup/index.html`](docs/mockup/index.html).

Open a spec under `specs/NNN-<slug>/` before implementing a new capability. See the constitution for the spec-driven workflow.

## Target firmware and host

- Firmware: [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward) on [Free-Ink SDK](https://github.com/Free-Ink/freeink-sdk)
- Phase 2 device runtime: [Free-Ink/dessen](https://github.com/Free-Ink/dessen), a sandboxed RISC-V app runtime. Apps are `.bin` files in `/plugins/`, built with [`dsn`](https://github.com/Free-Ink/dessen-cli) and [XPUI](https://github.com/XPUI-Framework/xpui-framework), C, or Rust. CrossPoint integration is in review at [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). The runtime is pre-release v0.2.0. Reference apps live in [Free-Ink/dessen-apps](https://github.com/Free-Ink/dessen-apps).
- Host networking: Tailscale `serve` on HTTPS 443 for private MCP/CLI, and `funnel` on HTTPS 8443 for the public BMP pull
- Reference profile for early bring-up: Xteink X4 Pro, default panel preset SSD1677 (details in the hardware doc)
- Phases 0–1 stay on CrossPoint stable. Phase 2 needs a CrossPoint build that includes `dessen`. Until PR #4559 lands in a stable release, that build may be newer than the Phase 0–1 baseline. inkslate does not maintain a firmware fork for the live dock.

## License

inkslate is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) (`GPL-3.0`, matching CrossPoint Reader).
