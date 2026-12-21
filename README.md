# inkslate

**inkslate** is an open-source smart-dock display and CLI/MCP server for [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) e-ink devices. A reader on the desk shows widgets, generative art, and ambient status. The host is one Rust binary for macOS, Linux, Raspberry Pi, and Windows. It decides what every screen shows, and the device pulls it over Tailscale from any Wi-Fi network: a finished frame for the sleep screen, and a short description that a small reader app draws while the reader is awake.

> **Status: early build.** Tested on one reader, an Xteink X4 Pro. **Asleep:** the host registers readers, renders its layouts as 2-bit BMPs at any profile size, dithers images for the panel, and serves the frame behind a bearer token. Playlists rotate frames on a timer, and an MCP endpoint lets agents on the tailnet set what a reader shows. This works on stock CrossPoint. **Awake:** a reader app draws the same four layouts from a description the host writes, and asks again on a tap. It ran on the X4 Pro on 2026-12-21, on a firmware build with the dessen runtime, which is not in a CrossPoint release yet. **Approvals:** an agent can ask the owner for a decision, and the owner answers on the reader with two taps on a signed button. This is built on the host and in the app, and ran on the X4 Pro on 2026-12-21: an approval and a rejection, each read back on the host. The sleep frame of a waiting request has been seen in the emulator and not yet on the panel. On a BOOX Tiles the same day the app drew and `Approve` worked, and `Reject` did not take a tap, which is open. The macropad and the frame deck are designed and not built. The dock app has also been opened once on a BOOX Tiles. The other readers are untested. See [`ROADMAP.md`](ROADMAP.md).

## Preview

These screens are 1:1 captures from the e-ink simulator, not photographs. The host and the reader app draw Command, Focus, Agent Feed, and Now Playing in this design. Agent Approvals is built too, with plainer buttons than its capture. The cover, the transport buttons on Now Playing, the Macropad, and the Frame Deck are designed and not built. Open the [layout notes](docs/ui-ux-mockup.md) or run the [interactive simulator](https://html-preview.github.io/?url=https://raw.githubusercontent.com/breferrari/inkslate/refs/heads/main/docs/mockup/index.html).

While the reader sleeps, it shows a frame the host rendered:

<p>
<img src="docs/mockup/previews/command-portrait.png" width="19%" alt="Command sleep frame on a 480×800 e-ink panel">
<img src="docs/mockup/previews/art-alps.png" width="19%" alt="AI Art alpine ridge on a 480×800 e-ink panel">
<img src="docs/mockup/previews/focus-portrait.png" width="19%" alt="Focus sleep frame on a 480×800 e-ink panel">
<img src="docs/mockup/previews/agent-feed-portrait.png" width="19%" alt="Agent Feed sleep frame on a 480×800 e-ink panel">
<img src="docs/mockup/previews/media-snapshot.png" width="19%" alt="Last Played sleep frame on a 480×800 e-ink panel">
</p>

Left to right: [Command](docs/ui-ux-mockup.md#command), [AI Art](docs/ui-ux-mockup.md#ai-art), [Focus](docs/ui-ux-mockup.md#focus), [Agent Feed](docs/ui-ux-mockup.md#agent-feed), and [Now Playing](docs/ui-ux-mockup.md#now-playing).

While it is awake, the dock app draws the same four layouts on the reader, with a corner that says when the host last answered. The screens below are where the app also takes input. Agent Approvals is built, and the others are the designed next step:

<p>
<img src="docs/mockup/previews/media-interactive.png" width="24%" alt="Now Playing in the dock app, with transport buttons">
<img src="docs/mockup/previews/agent-approval.png" width="24%" alt="Agent approval page in the dock app">
<img src="docs/mockup/previews/macropad.png" width="24%" alt="Macropad key grid in the dock app">
<img src="docs/mockup/previews/frame-deck.png" width="24%" alt="Frame deck in the dock app">
</p>

Left to right: [Now Playing](docs/ui-ux-mockup.md#now-playing), [Agent Approvals](docs/ui-ux-mockup.md#agent-approvals), [Macropad](docs/ui-ux-mockup.md#macropad), and [Frame Deck](docs/ui-ux-mockup.md#frame-deck). Their buttons need signed actions, which are not built.

## How it works

```mermaid
sequenceDiagram
  participant Client as CLI or MCP client
  participant Host as inkslate host
  participant Funnel as Tailscale Funnel
  participant Reader as CrossPoint reader

  Note over Client,Host: Private tailnet, HTTPS 8443
  Client->>Host: Set a layout or an image
  Host->>Host: Render the sleep frame and write the screen's description
  Note over Funnel,Reader: Any Wi-Fi network, HTTPS 443, bearer token
  rect rgba(128, 128, 128, 0.12)
    Note over Reader: Awake, in the dock app
    Reader->>Funnel: On open and on each tap, GET the description
    Funnel->>Host: Forward to the pull-only listener
    Host-->>Reader: A few hundred bytes of text, with the time it answered
    Reader->>Reader: Lay it out and draw it with the reader's own fonts
  end
  rect rgba(128, 128, 128, 0.12)
    Note over Reader: Going to sleep
    Reader->>Funnel: GET the frame
    Funnel->>Host: Forward to the pull-only listener
    Host-->>Reader: Panel-sized 2-bit BMP
    Reader->>Reader: Show it as the sleep screen
  end
```

- The host owns layouts, dithering, playlists, and control. A new screen is a change on the host, not in the reader app.
- The reader has two faces. Asleep, it shows the frame the host rendered, which works on every CrossPoint reader with the stock firmware. Awake, the dock app in [`apps/dock/`](apps/dock) draws the screen the host describes and asks again on a tap. The app needs a firmware with [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen), which no stable CrossPoint release has yet.
- Neither face has a timer, so a screen never counts time by itself. The app's corner says when the host last answered, and a sleep frame says when its content was set.
- CLI and MCP stay on the private tailnet. The public side is three URLs per device behind one bearer token: the frame and the description, both read-only, and one route that takes a button press.
- A press is signed with a secret that never travels, names the page it came from, and is taken once. The host signs every page it serves to a reader with that secret, and the app enables a button only on a page that verifies.
- An agent asks for an approval with `dock_ask` and reads the outcome with `dock_answer`. The request takes the reader's screen and its sleep frame until it is answered, withdrawn, or past its time limit. The reader is not told when one is waiting: the owner sees it when they next look.
- Still to come: the macropad, and a deck of frames the reader flips with no network round-trip. The reasons for this split are in [`docs/decisions.md`](docs/decisions.md).

## Supported devices

inkslate targets all 11 CrossPoint Reader devices in the latest stable release, and later stable releases: Xteink X4, Xteink X3, Xteink X4 Pro, Xteink X4 Classic, Seeed reTerminal Sticky, M5Stack Paper Mono, Metalio E-Ink 4, EEGO Reader A4, Onyx Picco / BOOX Tiles, Waveshare ESP32-S3-ePaper-3.97, and OnePage Reader.

The sleep frame is built for every one of them, including ESP32-C3 readers without PSRAM, because the host does the rendering. The dock app is held to the memory every board gives an app, 61,440 bytes, and asks for 58,432. The Xteink X4 Pro has been tested for both faces, and the dock app was opened once on a BOOX Tiles. Resolutions, panel notes, and simulators are in [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md).

## Design

The sleep frame and the dock app share one design, made only of what the app can draw: a band across the top, one labelled card, pills, session squares, large digits, ink and paper. Only pictures are dithered. The host renders the four layouts in it, the app draws them from a description the host writes, and both ran on an X4 Pro on 2026-12-21. The design is in the [layout notes](docs/ui-ux-mockup.md#two-faces). The earlier look is on record in the [MVP frame layouts](docs/frame-layouts-mvp.md).

## Development

The host is a Rust workspace under [`crates/`](crates). It needs the current stable Rust and [cargo-nextest](https://nexte.st/).

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace --profile ci
cargo test --workspace --doc
```

[`AGENTS.md`](AGENTS.md#rust-standards) has the code standards.

The reader app in [`apps/dock/`](apps/dock) is a separate build for the reader's app runtime, with its own checks. Its [README](apps/dock/README.md) says how to get its tools and how to run it on a reader's real firmware in an emulator, with no reader.

What works today:

```bash
inkslate device add desk --profile xteink-x4-pro   # prints the pull token once
inkslate set-layout command --payload command.json # or focus, agent_feed, media
inkslate set-image art.png --presentation captioned # PNG, JPEG, BMP, or WebP
inkslate set-layout focus --payload f.json --mode mono1 # 1-bit, for text-heavy frames
inkslate set-chart                                 # gray calibration bands
inkslate serve                                     # pull listener on 127.0.0.1:8788
inkslate serve --mcp-port 8787                     # also MCP, for tailscale serve
inkslate playlist set rotation.json                # rotate layouts and images on a timer
inkslate status                                    # what shows next, and the last pull
inkslate device actions enable desk                # turn buttons on: prints the secret once
inkslate approval ask --asker ci --question "Ship it?" # ask the owner; also status, withdraw
```

The payload shape is in the [spec](specs/001-smart-dock-mvp/spec.md#layout-payloads). Setting a layout stores both the sleep frame and the description the dock app reads. The listener is reachable from outside only through `tailscale funnel`. Reader setup, with the Funnel command, is in the [plugin README](plugins/inkslate/README.md).

## Documentation

| Document | What it covers |
| --- | --- |
| [`docs/architecture.md`](docs/architecture.md) | System design, Tailscale Funnel and serve ports, rendering, and the device model |
| [`docs/decisions.md`](docs/decisions.md) | Why the phases, ports, sleep snapshots, `dessen`, TLS trade-offs, stack gate, and simulators |
| [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) | The 11-device CrossPoint matrix, panel notes, and simulators |
| [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) | The design the dock app and the sleep frame share, panel rules, and the interactive simulator |
| [`docs/frame-layouts-mvp.md`](docs/frame-layouts-mvp.md) | The sleep-frame layouts the host rendered before that design, on record |
| [`docs/mockup/index.html`](docs/mockup/index.html) | Interactive e-ink simulator source ([run it](https://html-preview.github.io/?url=https://raw.githubusercontent.com/breferrari/inkslate/refs/heads/main/docs/mockup/index.html)) |
| [`ROADMAP.md`](ROADMAP.md) | Phasing and milestones |
| [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md) | MVP specification |
| [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md) | MVP implementation plan |
| [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md) | MVP task list |
| [`specs/002-live-dock/spec.md`](specs/002-live-dock/spec.md) | Phase 2 live dock specification (draft) |
| [`specs/002-live-dock/plan.md`](specs/002-live-dock/plan.md) | Plan for its first increment, described screens |
| [`specs/003-one-design/spec.md`](specs/003-one-design/spec.md) | One design for the dock app and the sleep frame |
| [`specs/003-one-design/plan.md`](specs/003-one-design/plan.md) | Its plan |
| [`specs/003-one-design/tasks.md`](specs/003-one-design/tasks.md) | Its task list |
| [`specs/004-agent-approvals/spec.md`](specs/004-agent-approvals/spec.md) | Agent Approvals: buttons, signed presses, and one page that uses them (built, with its [plan](specs/004-agent-approvals/plan.md) and [tasks](specs/004-agent-approvals/tasks.md)) |
| [`specs/003-one-design/contracts/screen-description.md`](specs/003-one-design/contracts/screen-description.md) | The format of a described screen, version 2 |
| [`specs/004-agent-approvals/contracts/actions.md`](specs/004-agent-approvals/contracts/actions.md) | What version 3 adds: buttons, a page's tag, and the signed press |
| [`apps/dock/README.md`](apps/dock/README.md) | The reader app: settings, tools, checks, and running it without a reader |
| [`plugins/inkslate/README.md`](plugins/inkslate/README.md) | Setting up a reader for the sleep frame, with the Funnel command |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Binding principles |
| [`AGENTS.md`](AGENTS.md) | Contributor workflow and Spec Kit commands |

## License

inkslate is licensed under the GNU General Public License v3.0. See [LICENSE](LICENSE) (`GPL-3.0`, matching CrossPoint Reader).

The bundled Noto Sans fonts are licensed under the SIL Open Font License 1.1. See [`crates/inkslate-render/fonts/OFL.txt`](crates/inkslate-render/fonts/OFL.txt).
