# inkslate

**inkslate** is an open-source smart-dock display and CLI/MCP server for [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) e-ink devices. A reader on the desk shows widgets, generative art, and ambient status. The host is one Rust binary for macOS, Linux, Raspberry Pi, and Windows. It renders each frame, and the device pulls it over Tailscale from any Wi-Fi network.

> **Status: design stage.** The specs, architecture, and simulator are ready. No host code exists yet. Next is the Step 0 hardware spike, then the Cargo workspace and renderer. See [`ROADMAP.md`](ROADMAP.md) and the [task list](specs/001-smart-dock-mvp/tasks.md).

## Preview

These frames are 1:1 captures from the e-ink simulator. Open the [layout notes](docs/ui-ux-mockup.md) or the [interactive simulator](docs/mockup/index.html).

| [Command](docs/ui-ux-mockup.md#modes) | [AI Art](docs/ui-ux-mockup.md#modes) | [Focus](docs/ui-ux-mockup.md#modes) | [Agent Feed](docs/ui-ux-mockup.md#modes) | [Now Playing](docs/ui-ux-mockup.md#modes) |
| --- | --- | --- | --- | --- |
| <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/command-portrait.png" width="150" alt="Command snapshot on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/art-alps.png" width="150" alt="AI Art alpine ridge on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/focus-portrait.png" width="150" alt="Focus snapshot on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/agent-feed-portrait.png" width="150" alt="Agent Feed snapshot on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md"><img src="docs/mockup/previews/media-snapshot.png" width="150" alt="Now Playing snapshot on a 480×800 e-ink panel"></a> |

These previews are Phase 1 sleep snapshots, stamped `MMM DD · HH:MM`.

Phase 2 keeps the host renderer and adds a local frame deck plus a signed macropad. Agent Approvals is the first interactive page.

| [Agent Approvals](docs/ui-ux-mockup.md#agent-approvals) | [Macropad](docs/ui-ux-mockup.md#macropad) | [Frame Deck](docs/ui-ux-mockup.md#frame-deck) |
| --- | --- | --- |
| <a href="docs/ui-ux-mockup.md#agent-approvals"><img src="docs/mockup/previews/agent-approval.png" width="150" alt="Agent approval card on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md#macropad"><img src="docs/mockup/previews/macropad.png" width="150" alt="Macropad key grid on a 480×800 e-ink panel"></a> | <a href="docs/ui-ux-mockup.md#frame-deck"><img src="docs/mockup/previews/frame-deck.png" width="150" alt="Local frame deck on a 480×800 e-ink panel"></a> |

## How it works

```mermaid
sequenceDiagram
  participant Client as CLI or MCP client
  participant Host as inkslate host
  participant Funnel as Tailscale Funnel
  participant Reader as CrossPoint reader

  Note over Client,Host: Private tailnet, HTTPS 8443
  Client->>Host: Set a layout or an image
  Host->>Host: Render the frame and store it
  Note over Funnel,Reader: Any Wi-Fi network, HTTPS 443
  Reader->>Funnel: On sleep, GET the frame with a bearer token
  Funnel->>Host: Forward to the frame-only listener
  Host-->>Reader: Panel-sized 2-bit BMP
  Reader->>Reader: Show it as the sleep screen
```

- The host owns layouts, dithering, playlists, and control.
- The reader stays a thin display. On current CrossPoint stable it shows the latest frame as a sleep-screen snapshot.
- CLI and MCP stay on the private tailnet. The public side is one read-only frame URL per device, gated by a bearer token.
- Phase 2 upgrades that sleep snapshot to a live dock, preferably with a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) app. The reader can flip a local frame deck with no network round-trip, and macropad presses travel on a separate signed action channel. The reasons for this split are in [`docs/decisions.md`](docs/decisions.md).

## Supported devices

inkslate targets all 11 CrossPoint Reader devices in the latest stable release, and later stable releases: Xteink X4, Xteink X3, Xteink X4 Pro, Xteink X4 Classic, Seeed reTerminal Sticky, M5Stack Paper Mono, Metalio E-Ink 4, EEGO Reader A4, Onyx Picco / BOOX Tiles, Waveshare ESP32-S3-ePaper-3.97, and OnePage Reader.

Phase 0 and Phase 1 run on every one of them, including ESP32-C3 readers without PSRAM. Resolutions, panel notes, and simulators are in [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md).

## Design

Frames are built for a glance from across the desk: one headline per screen, four flat gray levels, and dithering only inside images. The type scale and the rules behind it are in the [layout notes](docs/ui-ux-mockup.md#visual-language).

## Documentation

| Document | What it covers |
| --- | --- |
| [`docs/architecture.md`](docs/architecture.md) | System design, Tailscale Funnel and serve ports, rendering, and the device model |
| [`docs/decisions.md`](docs/decisions.md) | Why the phases, ports, sleep snapshots, `dessen`, TLS trade-offs, stack gate, and simulators |
| [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) | The 11-device CrossPoint matrix, panel notes, and simulators |
| [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) | Layouts, 1-bit and 4-level gray rules, and the interactive simulator |
| [`docs/mockup/index.html`](docs/mockup/index.html) | Interactive e-ink simulator |
| [`ROADMAP.md`](ROADMAP.md) | Phasing and milestones |
| [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md) | MVP specification |
| [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md) | MVP implementation plan |
| [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md) | MVP task list |
| [`specs/002-live-dock/spec.md`](specs/002-live-dock/spec.md) | Phase 2 live dock specification (draft) |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Binding principles |
| [`AGENTS.md`](AGENTS.md) | Contributor workflow and Spec Kit commands |

## License

inkslate is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) (`GPL-3.0`, matching CrossPoint Reader).
