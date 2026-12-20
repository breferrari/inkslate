# Architecture

inkslate splits into a smart host and a thin CrossPoint reader. The host renders frames for a registered `Device`, using that unit’s `DeviceProfile` and `panel_variant`, and exposes control. The reader fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

Phase 0 and Phase 1 run on CrossPoint Reader (latest stable release forward). SD-card plugins, CUSTOM sleep, the on-device HTTP server, and grayscale BMP display are stable features. Newer or nightly builds appear only when a specific upcoming feature requires them.

## DeviceProfile and Device

`DeviceProfile` describes a hardware model. `Device` describes one registered reader. The renderer, layout engine, frame store, CLI, and MCP/HTTP APIs resolve a `device_id` to that unit, then use its profile for geometry and its `panel_variant` for the dither palette. They do not hardcode `480×800` or the X4 Pro.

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
| `mcu`, `has_psram` | Hardware tier for Phase 2 native Tailnet |
| `width`, `height`, `orientations` | Raster size for each supported orientation |
| `panel_controllers` | Controllers this model may probe, for example `ssd1677`, `uc8179`, `uc8279` |
| `inputs` | Touch, buttons-only, tilt, named keys |
| `has_frontlight`, `has_rtc` | Optional overlays and toggles |
| `power_detect` | `vbus`, `stat`, `pmic`, or `none` |
| `verification_status` | `hardware-verified` or `upstream-documented` |

X4 Pro supports `SSD1677` / `UC8179` / `UC8279`. The default reference preset is `SSD1677`. The controller on a given unit is stored on `Device.panel_variant`, not frozen on the model profile.

### Device

| Field | Role |
| --- | --- |
| `device_id` | Stable id for one registered reader |
| `profile_id` | Hardware model this unit belongs to |
| `panel_variant` | Controller probed on this unit, for example `ssd1677`, `uc8179`, or `uc8279` |
| `orientation` | Dock orientation used when rendering this unit’s frame |
| `pull_token` | Per-device Funnel secret; maps the pull to this `Device` |
| frame slot | This unit’s latest BMP and metadata |

Two readers of the same model are two `Device` records. Each pull token returns only that unit’s frame.

Layouts reflow to the profile size, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices omit touch targets. Missing frontlight or RTC omits those controls.

Phase 0–1 frames are sleep-screen snapshots. They show a stamp such as `Updated 14:32`. They do not tick a clock or present an interactive hint bar. Phase 2 adds timer wake or `DockActivity` for live clocks, Pomodoro countdowns, and interactive hints.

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
| Device registry | Registered units, `panel_variant`, orientation, pull token, and frame slot |
| Layout engine | Compose `Command`, `AI Art`, `Focus`, `Agent Feed` at the profile size |
| Dither pipeline | Resize, grayscale, `panel_variant` palette, ordered or Floyd–Steinberg, BMP encode |
| Frame store | Per-device BMP plus metadata (device id, profile id, layout, orientation, timestamps, hash) |
| CLI | Local and tailnet operator commands mirroring MCP tools |
| MCP server | Streamable HTTP on the tailnet for agent control |
| Funnel endpoint | Token-gated read-only GET of one device’s latest frame |
| SD plugin | Device-side fetch at `sleep.enter` |

## Capability tiers

```mermaid
flowchart TD
  All["Phase 0 and 1: every CrossPoint device"]
  C3["ESP32-C3: Funnel pull only"]
  PSRAM["PSRAM boards: Funnel pull, optional native Tailnet later"]
  Overlays["RTC, frontlight, power_detect: optional Phase 2 extras"]

  All --> C3
  All --> PSRAM
  All --> Overlays
```

Phase 0–1 work on C3, S3, and C61 boards because the host renders the frame. Phase 2 native Tailnet needs PSRAM. Overlays appear only when the profile has the hardware.

## Remote-access paths

Two paths can deliver a frame to a device that is not on the home LAN. Path A is the default for Phase 0 and Phase 1. Path B is an optional Phase 2 firmware project on PSRAM boards.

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
- Stock CrossPoint’s outbound HTTPS plugin does not verify TLS certificates. An active on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull endpoint is therefore strictly read-only, scoped to a single device’s latest frame, and revocable per device. Avoid displaying sensitive secrets on untrusted networks until verified TLS or native Tailnet lands in Phase 2.
- Available on every CrossPoint device, including ESP32-C3 readers without PSRAM.

**Host commands (illustrative):**

```bash
tailscale serve --bg --https=443 http://127.0.0.1:8787    # MCP/CLI, tailnet only
tailscale funnel --bg --https=8443 http://127.0.0.1:8788  # BMP pull, public, separate port
```

Private MCP/CLI and the public BMP pull use two distinct HTTPS ports and two distinct local listeners. `serve` stays on `443` and points only at the MCP/CLI process on `127.0.0.1:8787`. `funnel` uses `8443` and points only at the BMP-only listener on `127.0.0.1:8788`. Sharing one HTTPS port, or pointing Funnel at the MCP listener, would let a public request reach control endpoints if a path mount were wrong. Separate ports and separate processes keep Funnel from routing to MCP even by misconfiguration.

The invariant is: control plane private on `serve:443`, frame pull public and read-only on `funnel:8443`.

### Path B — Native Tailnet on PSRAM boards (optional, Phase 2)

```mermaid
sequenceDiagram
  participant Client as "Operator or agent"
  participant Host as "Host on the tailnet"
  participant Device as "PSRAM reader firmware"

  Client->>Host: "MCP or CLI"
  Device->>Host: "Join tailnet via WireGuard or DERP"
  Device->>Host: "Private GET current frame"
  Host-->>Device: "Profile-sized BMP"
```

```mermaid
flowchart LR
  subgraph tailnet ["Tailnet"]
    Host["Host renderer"]
    Device["PSRAM board with TailTiny or MicroLink"]
    Device -->|"private GET"| Host
  end
  CLI["CLI or MCP"] --> Host
```

Uses an embedded WireGuard/DERP client (TailTiny or MicroLink) on boards with PSRAM, building on the TailTiny transport explored in [junr03/crosspoint-reader#4725](https://github.com/crosspoint-reader/crosspoint-reader/pull/4725) (closed upstream under SCOPE). S3 boards with 8 MB PSRAM are the primary candidates. OnePage (2 MB PSRAM) needs a measurement. ESP32-C3 X3/X4 stay on Path A.

**Properties:**

- Zero public endpoints.
- Requires a maintained GPL-3.0 firmware fork.
- Budget to measure on device: about 500 KB flash, about 4.5 KB static RAM, plus PSRAM for the tunnel.
- Device must store and rotate a Tailscale auth key.
- Reader upgrades become fork rebases.

### Path comparison

| Topic | Path A: Funnel pull | Path B: Native Tailnet |
| --- | --- | --- |
| Firmware | Stock CrossPoint Reader (latest stable forward) | Fork required |
| Public endpoint | One token-gated HTTPS GET | None |
| Works on any Wi-Fi | Yes | Yes, after the device joins the tailnet |
| Device identity | Funnel token in plugin config | Tailscale node key on device |
| Hardware tier | Every CrossPoint device | PSRAM boards |
| Host complexity | `serve` + `funnel` | `serve` only |
| Maintenance | Host + SD plugin | Host + fork rebases + key management |
| Phase | 0–1 default | 2 optional |

Path A ships first. Path B is justified only if Funnel exposure is unacceptable and the Phase 2 firmware budget is accepted.

## Rendering and dithering pipeline

```mermaid
flowchart TD
  Src["HTML, SVG, image, or generative art"]
  Profile["Registered Device and profile"]
  Raster["Rasterize to profile width x height"]
  Gray["Convert to grayscale"]
  Mode{"Output mode"}
  Pal["Quantize to profile gray_levels"]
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
- Default mode is calibrated grayscale with dithering. Use `gray_levels` for the device’s `panel_variant`.
- 1-bit fast mode is optional, intended for high-contrast text (`Command`, `Focus`).
- Encode uncompressed BMP. Keep the file under the 1 MB plugin download cap. Size scales with pixel count; a 480×800 8-bit BMP is about 384 KB plus headers and fits. Larger panels such as EEGO A4 still need a size check against the 1 MB cap.
- Keep a content hash so identical frames can skip unnecessary panel refreshes once an always-on path exists. Phase 0 still downloads on each `sleep.enter`; the firmware replaces `/sleep.bmp` only after a complete transfer.

TRMNL BYOS is a useful contract analogy: the device wakes, requests a display image, and draws a BMP. inkslate differs in three ways: the CrossPoint pull is a plugin sleep download rather than a TRMNL firmware client; frames use the active profile’s size and calibrated palette; control stays on Tailscale MCP/CLI.

## Dock UX and hardware mapping

### Layouts

| Layout | Purpose | Typical cadence |
| --- | --- | --- |
| `Command` | Operator status: host health, last render, playlist position, short notices | On change, or every sleep |
| `AI Art` | Full-bleed generative or curated e-ink artwork | Hours, or on request |
| `Focus` | Single large metric or current task, high contrast | Tens of minutes |
| `Agent Feed` | Short list of recent agent or job events, large type | On new events, bounded rate |

All four layouts render for every supported orientation of the active profile. Lyra metrics (header band, 3 px underline, row heights, 6 px radius, Noto Sans / Ubuntu) scale to the panel.

### Orientation

The physical dock may hold the reader in portrait or landscape. Hardware verification records the intended dock orientation on the registered `Device`. The host stores `orientation` in that device’s frame metadata and rasterizes to the matching pixel size from `DeviceProfile.orientations`. Sleep-image presentation is confirmed on device before a new orientation is declared done.

### Inputs (always-on dock, Phase 2)

Until a dock activity exists, Phase 0–1 frames appear as the sleep image. The Phase 2 map comes from `inputs`:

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
| Frame GET | Public Funnel HTTPS on port 8443 | Per-device query or header token, constant-time compare |
| Frame GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL and that device’s pull token |

Because the plugin does not verify TLS certificates, treat the token and the returned BMP as interceptable on untrusted Wi-Fi. Keep frames free of secrets. Revoke a leaked token for that device only.

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | Step 0 hardware spike, DeviceProfile and Device registry, host renderer, per-device frame store, Funnel GET, SD plugin `sleep.enter` on CrossPoint stable |
| 1 | Tailnet MCP + CLI keyed by `device_id`, four sleep-snapshot layouts, calibrated dither, status |
| 2 | Live dock path with timer wake or `DockActivity`; optional native Tailnet on PSRAM boards (Path B) |
