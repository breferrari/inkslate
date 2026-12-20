# inkslate

**inkslate** is an open-source smart dock display platform for any device running [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward). A supported reader becomes a glanceable desk display: widgets, generative e-ink art, and ambient status. A host CLI and MCP server control the dock over Tailscale, so the device can pull fresh frames from any Wi-Fi network.

The reader stays a thin display client. Rendering, dithering, playlists, and control logic live on the host. Phase 0 and Phase 1 need no firmware changes on current stable CrossPoint: SD-card plugins, the CUSTOM sleep screen, the on-device HTTP server, and grayscale BMP display are already in stable releases. A CrossPoint SD plugin downloads a panel-sized BMP at sleep, and a token-gated Tailscale Funnel endpoint serves that frame from anywhere.

The Xteink X4 Pro is one reference device profile. Layouts, the renderer, and the HTTP/MCP APIs take a `DeviceProfile` (resolution, orientation, panel palette, inputs, and power capabilities). They do not hardcode a single board or a single pixel size.

## On the panel

These frames are 1:1 captures from the e-ink simulator: SSD1677 palette, warm matte paper, 480×800 portrait. Open [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) for modes, dithering, and the landscape Command layout.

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

Default remote path: MCP and CLI stay private on the tailnet (`tailscale serve`). The device pulls the latest frame over a single read-only HTTPS Funnel URL. An optional Phase 2 firmware path can join the tailnet natively on PSRAM boards and drop the public endpoint.

## Status

Documentation reflects the all-device `DeviceProfile` model. Hardware verification and the host renderer are the first implementation work; see [`ROADMAP.md`](ROADMAP.md) and [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md).

## Contributing device profiles and layouts

inkslate grows by adding profiles and layouts, without forking the renderer for each board.

**New device profile.** Add a `DeviceProfile` record with at least: `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controller`, `gray_levels`, `inputs`, `has_frontlight`, `has_rtc`, and `power_detect`. Measure gray levels on the unit when the SDK default is uncalibrated. Note which fields are verified on hardware and which still need community confirmation. Update [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) in the same change.

**New widget layout.** Author a layout that reads `width`, `height`, `orientation`, and `inputs` from the active profile. Templates must reflow for portrait and landscape sizes used in the matrix (for example 480×800, 800×480, 528×792, 552×768, 768×552). Button-only devices get a control map that uses physical keys. Touch devices may add tap targets. Layouts must remain readable as still e-ink frames. Preview composition and dithering in [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) and [`docs/mockup/index.html`](docs/mockup/index.html).

Open a spec under `specs/NNN-<slug>/` before implementing a new capability. See the constitution for the spec-driven workflow.

## Target firmware and host

- Firmware: [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward) on [Free-Ink SDK](https://github.com/Free-Ink/freeink-sdk)
- Host networking: Tailscale (private serve + Funnel pull)
- Reference profile for early bring-up: Xteink X4 Pro (details in the hardware doc)
- Newer or nightly CrossPoint builds are mentioned only when a specific upcoming feature requires them, such as the plugin runtime in [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559)

## License

inkslate is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) (`GPL-3.0`, matching CrossPoint Reader).
