# Architecture

inkslate splits into a smart host and a thin CrossPoint reader. The host renders frames for a registered `Device`, using that unit’s `DeviceProfile` and `panel_variant`, and exposes control. The reader fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [decisions](decisions.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

Phase 0 and Phase 1 run on CrossPoint Reader (latest stable release forward). SD-card plugins, CUSTOM sleep, the on-device HTTP server, and grayscale BMP display are stable features. Phase 2 needs a CrossPoint build that includes [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen). Until [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) lands in a stable release, that build may be newer than the Phase 0–1 baseline.

## Step 0 branches

Step 0 records sleep-cycle timing, gray-ramp mapping, and sleep-pull certificate checks before renderer lock-in.

- If the new `/sleep.bmp` appears only on the next sleep cycle, Phase 1 UX and acceptance criteria say the newly rendered frame is queued and becomes visible after the following sleep. `dock_status` reports that queued state.
- If the new image appears on the same sleep cycle, acceptance stays “this sleep shows the frame fetched on this sleep.”

## DeviceProfile and Device

`DeviceProfile` describes a hardware model. `Device` describes one registered reader. The renderer, layout engine, frame store, CLI, and MCP/HTTP APIs resolve a `device_id` to that unit, then use its profile for geometry and `Device.gray_levels` or the `panel_variant` palette for dithering. They do not hardcode `480×800` or the X4 Pro.

```mermaid
flowchart LR
  DeviceRec["Device"]
  Profile["DeviceProfile"]
  Layout["Layout engine"]
  Dither["Dither and BMP"]
  API["CLI and MCP"]
  Pull["Funnel frame GET"]

  API --> DeviceRec
  Pull --> DeviceRec
  DeviceRec --> Profile
  DeviceRec --> Dither
  Profile --> Layout
  Profile --> Dither
```

### DeviceProfile

| Field | Role |
| --- | --- |
| `id`, `name` | Stable model slug and display name |
| `mcu`, `has_psram` | Hardware tier for the Phase 2 `dessen` app budget: C3 apps up to 64 KB; S3 + PSRAM may run larger apps |
| `width`, `height`, `orientations` | Raster size for each supported orientation |
| `panel_controllers` | Controllers this model may probe, for example `ssd1677`, `uc8179`, `uc8279` |
| `inputs` | Touch, buttons-only, tilt, named keys |
| `has_frontlight`, `has_rtc` | Optional overlays and toggles |
| `power_detect` | `vbus`, `stat`, `pmic`, or `none` |
| `verification_status` | `upstream-documented` from CrossPoint source or docs; `hardware-verified` only after physical-device testing in Step 0 |

X4 Pro supports `SSD1677` / `UC8179` / `UC8279`. The default reference preset is `SSD1677`. The controller on a given unit is stored on `Device.panel_variant`, not frozen on the model profile.

### Device

| Field | Role |
| --- | --- |
| `device_id` | Stable id for one registered reader |
| `profile_id` | Hardware model this unit belongs to |
| `panel_variant` | Controller probed on this unit, for example `ssd1677`, `uc8179`, or `uc8279` |
| `gray_levels` | Optional palette override; otherwise the table keyed by `panel_variant` |
| `orientation` | Dock orientation used when rendering this unit’s frame |
| `is_primary` | True for exactly one registered device; the default tool target |
| `pull_token` | Per-device Funnel secret; maps the pull to this `Device` |
| frame slot | This unit’s latest BMP and metadata |

Two readers of the same model are two `Device` records. Each pull token returns only that unit’s frame. Exactly one registered device has `is_primary: true`.

Device management, on the CLI and as MCP tools, covers register, update, and remove; set the primary device; and rotate or revoke that device’s pull token. Removing the primary device requires naming a new primary.

Layouts reflow to the profile size, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices omit touch targets. Missing frontlight or RTC omits those controls.

Phase 0–1 frames are sleep-screen snapshots. They show `Updated HH:MM`. Snapshot `Command` shows last-rendered time plus that stamp. Snapshot `Focus` shows the focus target and session summary plus that stamp. They do not tick a clock, run a live countdown, or present an interactive hint bar. Phase 2 is a live dock implemented as a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. `dessen` is the Free-Ink sandboxed RISC-V app runtime for CrossPoint Reader; the name is the project name. The app is built with `dsn` and XPUI, C, or Rust. Live clocks and Pomodoro countdowns depend on whether `dessen` exposes a periodic timer-wake or timed-event syscall. If it does not, Phase 2 proposes that call through `abi/freeink.api` upstream.

## Components

```mermaid
flowchart TB
  subgraph host ["Host on the tailnet"]
    CLI["CLI"]
    MCP["MCP streamable HTTP"]
    Control["Control plane"]
    Layout["Layout engine"]
    Dither["Dither and BMP"]
    Store["Frame store"]
    Serve["tailscale serve"]
    Funnel["tailscale funnel"]
    CLI --> Control
    MCP --> Control
    Control --> Layout --> Dither --> Store
    Serve --- MCP
    Funnel --- Store
  end

  Device["CrossPoint reader SD plugin"]
  Funnel -->|"HTTPS pull"| Device
```

| Component | Responsibility |
| --- | --- |
| DeviceProfile registry | Model geometry, supported controllers, inputs, and capability flags |
| Device registry | Registered units, `panel_variant`, optional `gray_levels`, orientation, `is_primary`, pull token, and frame slot |
| Layout state | Caller-supplied structured payloads from MCP/CLI, persisted locally; the daemon does not scrape external sources |
| Layout engine | Compose snapshot `Command`, `AI Art`, `Focus`, `Agent Feed` at the profile size, with `Updated HH:MM` |
| Dither pipeline | Resize, grayscale, `Device.gray_levels` or `panel_variant` palette, ordered or Floyd–Steinberg, BMP encode |
| Frame store | Per-device BMP plus metadata (device id, profile id, layout, orientation, timestamps, hash) |
| CLI | Local and tailnet operator commands mirroring MCP tools |
| MCP server | Streamable HTTP on the tailnet for agent control |
| Funnel endpoint | Token-gated read-only GET of one device’s latest frame |
| SD plugin | Phase 0–1 device-side fetch at `sleep.enter` |
| `dessen` dock app | Phase 2 `/plugins/` `.bin`: Wi-Fi, HTTPS frame download, draw, input, return to reader |

## Capability tiers

```mermaid
flowchart TD
  All["Phase 0 and 1: every CrossPoint device"]
  C3["ESP32-C3: Funnel pull only"]
  PSRAM["PSRAM boards: Funnel pull, larger dessen apps"]
  Overlays["RTC, frontlight, power_detect: optional Phase 2 extras"]

  All --> C3
  All --> PSRAM
  All --> Overlays
```

Phase 0–1 work on C3, S3, and C61 boards because the host renders the frame. Phase 2 keeps Funnel pull and runs a `dessen` app: C3 apps stay within 64 KB, and S3 boards with PSRAM may run larger apps. Overlays appear only when the profile has the hardware and the runtime exposes the control.

## Remote-access paths

One path delivers a frame to a device that is not on the home LAN. Path A is the default for Phase 0, Phase 1, and the Phase 2 `dessen` dock app. The current `dessen` ABI has Wi-Fi and HTTP/HTTPS, and no Tailnet client. Phase 2 does not fork CrossPoint to add one.

### Path A — Private Tailnet MCP + Tailscale Funnel pull (default)

```mermaid
sequenceDiagram
  participant Client as "Operator or agent"
  participant Host as "Host renderer"
  participant Serve as "tailscale serve"
  participant Funnel as "tailscale funnel"
  participant Device as "CrossPoint reader"

  Client->>Serve: "MCP or CLI on the tailnet"
  Serve->>Host: "Render and store frame"
  Device->>Funnel: "sleep.enter HTTPS GET"
  Funnel->>Host: "Token-gated read of current BMP"
  Host-->>Funnel: "Profile-sized BMP"
  Funnel-->>Device: "Write /sleep.bmp"
```

```mermaid
flowchart LR
  subgraph tailnet ["Private tailnet"]
    CLI["CLI"]
    MCP["MCP streamable HTTP"]
    Host["Host renderer"]
    CLI --> Host
    MCP --> Host
  end

  Host --> Store["Frame store"]
  Store --> Funnel["tailscale funnel HTTPS"]
  Funnel -->|"token GET"| Device["CrossPoint SD plugin"]
  Device --> Sleep["/sleep.bmp"]
```

**Properties:**

- Works on any Wi-Fi that can reach the public Funnel hostname.
- Zero firmware changes on CrossPoint stable.
- MCP and CLI never leave the tailnet.
- One public read-only URL per deployment, gated by a per-device bearer token.
- CrossPoint 2.1.0 and current `develop` `src/network/HttpDownloader.cpp` call `setInsecure()` before HTTPS requests. Step 0 records whether the sleep-screen plugin download uses that path or a path that checks the certificate. If the sleep pull is unverified, an on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull endpoint stays strictly read-only, scoped to a single device’s latest frame, and revocable per device. Frames stay free of secrets.
- Available on every CrossPoint device, including ESP32-C3 readers without PSRAM.

**Host commands (illustrative):**

```bash
tailscale funnel --bg --https=443 http://127.0.0.1:8788   # BMP pull, public, HTTPS 443
tailscale serve --bg --https=8443 http://127.0.0.1:8787   # MCP/CLI, tailnet only
```

Private MCP/CLI and the public BMP pull use two distinct HTTPS ports and two distinct local listeners. `funnel` stays on `443` and points only at the BMP-only listener on `127.0.0.1:8788`, so guest and corporate Wi-Fi networks that allow only outbound 443 can still reach the reader pull. `serve` uses `8443` and points only at the MCP/CLI process on `127.0.0.1:8787`. Sharing one HTTPS port, or pointing Funnel at the MCP listener, would let a public request reach control endpoints if a path mount were wrong. Separate ports and separate processes keep Funnel from routing to MCP even by misconfiguration.

The invariant is: frame pull public and read-only on `funnel:443`, control plane private on `serve:8443`. The frame URL is `/d/{device_id}/{token}/frame.bmp`.

### Phase 2 device runtime — `dessen` app

[`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) runs sandboxed RISC-V apps from `/plugins/` on CrossPoint Reader. CrossPoint integration is in review at [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559). The runtime is pre-release v0.2.0. The Phase 2 dock is one such app, built with [`dsn`](https://github.com/Free-Ink/dessen-cli) and [XPUI](https://github.com/XPUI-Framework/xpui-framework), C, or Rust. [`Free-Ink/dessen-apps`](https://github.com/Free-Ink/dessen-apps) holds XPUI reference apps.

```mermaid
sequenceDiagram
  participant Client as "Operator or agent"
  participant Host as "Host renderer"
  participant Funnel as "tailscale funnel"
  participant App as "dessen dock app"

  Client->>Host: "MCP or CLI on the tailnet"
  Host->>Host: "Render and store frame"
  App->>Funnel: "HTTPS GET current frame"
  Funnel->>Host: "Token-gated read of current BMP"
  Host-->>Funnel: "Profile-sized BMP"
  Funnel-->>App: "Download to SD and draw"
```

The app uses `dessen` drawing, unified input, Wi-Fi, HTTP/HTTPS with headers, and SD downloads. `dsn test` checks screens at `480×800`, `800×480`, and `1448×1072`. `dsn report` checks the memory and board budget. `dsn run --board x4pro` runs the app in `eink-qemu`. `dsn install` copies the `.bin` to the card.

Open items:

1. Confirm whether `dessen` exposes a periodic timer-wake or timed-event syscall. Current `abi/freeink.api` has `wait_event`, `time`, and `clock`. If a periodic wake is missing, propose it upstream in `abi/freeink.api`.
2. Confirm whether `dessen` and XPUI can draw 4-level grayscale frames, or whether the Phase 2 app must stay on the reader’s current draw path and bitmap formats.

### Path comparison

| Topic | Phase 0–1 Path A | Phase 2 `dessen` app |
| --- | --- | --- |
| Firmware | Stock CrossPoint Reader (latest stable forward) | CrossPoint build that includes `dessen`; no inkslate fork |
| Device runtime | SD plugin `sleep.enter` | `/plugins/` `.bin` |
| Public endpoint | One token-gated HTTPS GET | Same Funnel GET |
| Works on any Wi-Fi | Yes | Yes |
| Device identity | Funnel token in plugin config | Same per-device pull token |
| Hardware tier | Every CrossPoint device | C3 within 64 KB; S3 + PSRAM may run larger apps |
| Host complexity | `serve` + `funnel` | `serve` + `funnel` |
| Phase | 0–1 default | 2 live dock |

Path A ships first. Phase 2 reuses that pull path from inside the `dessen` app.

## Rendering and dithering pipeline

```mermaid
flowchart TD
  Src["HTML, SVG, image, or generative art"]
  Profile["Registered Device and profile"]
  Raster["Rasterize to profile width x height"]
  Gray["Convert to grayscale"]
  Mode{"Output mode"}
  Pal["Quantize to Device gray_levels or panel_variant palette"]
  Dither["Ordered or Floyd-Steinberg"]
  OneBit["1-bit threshold"]
  BMP["Uncompressed BMP at most 1 MB"]
  Serve["Frame store and Funnel"]

  Profile --> Raster
  Src --> Raster --> Gray --> Mode
  Mode -->|"default"| Pal --> Dither --> BMP
  Mode -->|"fast"| OneBit --> BMP
  BMP --> Serve
```

**Pipeline rules:**

- Compose at the registered device’s orientation and the profile’s pixel size.
- Default mode is calibrated grayscale with dithering. Use `Device.gray_levels` when set; otherwise use the palette table keyed by `panel_variant`.
- 1-bit fast mode is optional, intended for high-contrast text (`Command`, `Focus`).
- Encode uncompressed BMP. Keep the file under the 1 MB plugin download cap. Size scales with pixel count; a 480×800 8-bit BMP is about 384 KB plus headers and fits. Larger panels such as EEGO A4 still need a size check against the 1 MB cap.
- Keep a content hash so identical frames can skip unnecessary panel refreshes once an always-on path exists. Phase 0 still downloads on each `sleep.enter`; the firmware replaces `/sleep.bmp` only after a complete transfer.

TRMNL BYOS is a useful contract analogy: the device wakes, requests a display image, and draws a BMP. inkslate differs in three ways: the CrossPoint pull is a plugin sleep download rather than a TRMNL firmware client; frames use the active profile’s size and calibrated palette; control stays on Tailscale MCP/CLI.

## Dock UX and hardware mapping

### Layouts

| Layout | Purpose | Typical cadence |
| --- | --- | --- |
| `Command` | Snapshot: last-rendered time, host health, playlist position, short notices, `Updated HH:MM`. Not a live clock | On change, or every sleep |
| `AI Art` | Full-bleed generative or curated e-ink artwork, stamped `Updated HH:MM` in Phases 0–1 | Hours, or on request |
| `Focus` | Snapshot: focus target and session summary, `Updated HH:MM`. Not a live countdown | Tens of minutes |
| `Agent Feed` | Short list of recent agent or job events, large type | On new events, bounded rate |

All four layouts render for every supported orientation of the active profile. Lyra metrics (header band, 3 px underline, row heights, 6 px radius, Noto Sans / Ubuntu) scale to the panel.

### Orientation

The physical dock may hold the reader in portrait or landscape. Hardware verification records the intended dock orientation on the registered `Device`. The host stores `orientation` in that device’s frame metadata and rasterizes to the matching pixel size from `DeviceProfile.orientations`. Sleep-image presentation is confirmed on device before a new orientation is declared done.

### Inputs (always-on dock, Phase 2)

Until the Phase 2 `dessen` dock app exists, Phase 0–1 frames appear as the sleep image. The Phase 2 map comes from `inputs`, delivered as `dessen` taps, long presses, swipes, and physical keys:

| Profile inputs | Action |
| --- | --- |
| Page or side keys | Previous / next frame |
| Documented escape key or long-press | Return to reader |
| Frontlight control, if `has_frontlight` | Toggle frontlight |
| Touch, if present | Optional tap targets; buttons remain sufficient |

X4 Pro reference mapping: side Page L/R previous/next; long-press Home returns to the reader; double-click Power toggles the frontlight; short Home tap is ignored. Button-only boards such as X4, X4C, and Waveshare 3.97 use their physical keys and omit touch and frontlight actions they do not have.

### Refresh policy

- Prefer full refreshes for dock frames.
- Insert a full refresh on a fixed cadence even if the image hash is unchanged, tighter on UC8279-class panels.
- Update interval is measured in minutes. Frames stay still.

## Security model (Path A)

| Surface | Exposure | Auth |
| --- | --- | --- |
| MCP streamable HTTP | Tailnet only (`tailscale serve`) | Tailnet identity; optional local token |
| CLI | Localhost or tailnet | Same as MCP |
| Frame GET | Public Funnel HTTPS on port 443 | Path token in `/d/{device_id}/{token}/frame.bmp`, constant-time compare |
| Frame GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL and that device’s pull token |

Step 0 records whether the sleep-screen download verifies certificates. Until that result is in, and whenever the recorded path is unverified, treat the token and the returned BMP as interceptable on untrusted Wi-Fi. Keep frames free of secrets. Revoke or rotate a leaked token for that device only.

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | Host stack Decision Gate, Step 0 hardware spike and branches, all 11 starter profiles, Device registry, host renderer, per-device frame store, Funnel GET on 443, SD plugin `sleep.enter` on CrossPoint stable |
| 1 | Tailnet MCP + CLI on 8443 keyed by `device_id`, device management, caller-supplied layout payloads, four sleep-snapshot layouts with `Updated HH:MM`, calibrated dither, status |
| 2 | Live dock as a `dessen` `/plugins/` app built with `dsn`; Funnel HTTPS pull; timer-wake and 4-level grayscale drawing confirmed or proposed upstream |
