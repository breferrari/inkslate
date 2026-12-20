# inkslate

**inkslate** turns an XTEINK X4 Pro running Crosspoint Nightly into a smart desk dock display. The panel shows glanceable widgets, generative e-ink art, and ambient status. A host CLI and MCP server control the dock over Tailscale, so the device can pull fresh frames from any Wi-Fi network.

The X4 Pro stays a thin display client. Rendering, dithering, playlists, and control logic live on the host. Phase 0 needs no firmware changes: a Crosspoint SD plugin downloads a 480×800 BMP at sleep, and a token-gated Tailscale Funnel endpoint serves that frame from anywhere.

## Documentation

| Document | Purpose |
| --- | --- |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Binding architectural principles and constraints |
| [`ROADMAP.md`](ROADMAP.md) | Phased delivery from zero-firmware prototype to always-on dock |
| [`docs/architecture.md`](docs/architecture.md) | Remote-access paths, rendering pipeline, dock UX |
| [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) | X4 Pro hardware facts and Crosspoint Nightly surfaces |
| [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md) | Phase 0 + Phase 1 MVP specification |

Implementation planning for the MVP lives in [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md) and [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md).

## System sketch

```
  CLI / MCP clients                 Home host                         X4 Pro
  (any tailnet node)                (renderer + MCP)                  (Crosspoint Nightly)
         |                                |                                  |
         |  private Tailnet MCP           |                                  |
         +------------------------------->|  render 480x800 BMP              |
         |                                |  dither to panel gray levels     |
         |                                |                                  |
         |                                |  tailscale funnel (token GET)    |
         |                                +--------------------------------->|
         |                                |     sleep.enter downloads        |
         |                                |     /sleep.bmp                   |
```

Default remote path: MCP and CLI stay private on the tailnet (`tailscale serve`). The device pulls the latest frame over a single read-only HTTPS Funnel URL. An optional Phase 2 firmware fork can join the tailnet natively and drop the public endpoint.

## Status

Repository initialization. Specs and roadmap are in place. Hardware verification and the host renderer are the first implementation work; see [`ROADMAP.md`](ROADMAP.md) and [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md).

## Target hardware and firmware

- Device: XTEINK X4 Pro (ESP32-S3, 4.3" 480×800 4-level grayscale e-ink)
- Firmware: [Crosspoint Nightly](https://github.com/crosspoint-reader/crosspoint-reader) on [Free-Ink SDK](https://github.com/Free-Ink/freeink-sdk)
- Host networking: Tailscale (private serve + Funnel pull)

Details: [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md).
