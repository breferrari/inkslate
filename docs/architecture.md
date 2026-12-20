# Architecture

inkslate splits into a smart host and a thin CrossPoint reader. The host renders frames for the active `DeviceProfile` and exposes control. The device fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

Phase 0 and Phase 1 run on CrossPoint Reader (latest stable release forward). SD-card plugins, CUSTOM sleep, the on-device HTTP server, and grayscale BMP display are stable features. Newer or nightly builds appear only when a specific upcoming feature requires them.

## DeviceProfile

The renderer, layout engine, frame store, CLI, and MCP/HTTP APIs take a `DeviceProfile`. They do not hardcode `480×800` or the X4 Pro.

```mermaid
flowchart LR
  Profile["DeviceProfile"]
  Layout["Layout engine"]
  Dither["Dither and BMP"]
  API["CLI and MCP"]
  Pull["Funnel frame GET"]

  Profile --> Layout
  Profile --> Dither
  Profile --> API
  Profile --> Pull
```

| Field | Role |
| --- | --- |
| `id`, `name` | Stable slug and display name |
| `mcu`, `has_psram` | Hardware tier for Phase 2 native Tailnet |
| `width`, `height`, `orientations` | Raster size for the active orientation |
| `panel_controller`, `gray_levels` | Dither palette |
| `inputs` | Touch, buttons-only, tilt, named keys |
| `has_frontlight`, `has_rtc` | Optional overlays and toggles |
| `power_detect` | `vbus`, `stat`, `pmic`, or `none` |

Layouts reflow to the profile size, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices omit touch targets. Missing frontlight or RTC omits those controls.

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
| DeviceProfile registry | Board geometry, palette, inputs, and capability flags |
| Layout engine | Compose `Command`, `AI Art`, `Focus`, `Agent Feed` at the profile size |
| Dither pipeline | Resize, grayscale, profile palette, ordered or Floyd–Steinberg, BMP encode |
| Frame store | Latest BMP plus metadata (profile id, layout, orientation, timestamps, hash) |
| CLI | Local and tailnet operator commands mirroring MCP tools |
| MCP server | Streamable HTTP on the tailnet for agent control |
| Funnel endpoint | Token-gated read-only GET of the current frame |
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
- One public read-only URL, gated by a bearer token.
- Device TLS does not verify the Funnel certificate chain (no CA bundle). Token secrecy and HTTPS encryption are the controls. Rotate the token if the URL leaks.
- Available on every CrossPoint device, including ESP32-C3 readers without PSRAM.

**Host commands (illustrative):**

```bash
tailscale serve --bg --https=443 http://127.0.0.1:8787   # MCP, tailnet only
tailscale funnel --bg --https=443 http://127.0.0.1:8788  # frame pull, public
```

Exact serve/funnel split (ports, path mounts) is fixed in the Phase 1 plan. The invariant is: control plane private, frame pull public and read-only.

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
  Profile["Active DeviceProfile"]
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

- Compose at the active profile’s orientation and pixel size.
- Default mode is calibrated grayscale with dithering. Use `gray_levels` from the profile.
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

The physical dock may hold the reader in portrait or landscape. Hardware verification records the intended dock orientation per profile. The host stores `orientation` in frame metadata and rasterizes to the matching pixel size from `DeviceProfile.orientations`. Sleep-image presentation is confirmed on device before a new orientation is declared done.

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
| Frame GET | Public Funnel HTTPS | Query or header token, constant-time compare |
| Frame GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL, token, and profile id |

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | DeviceProfile, host renderer, frame store, Funnel GET, SD plugin `sleep.enter` on CrossPoint stable |
| 1 | Tailnet MCP + CLI, four responsive layouts, calibrated dither, status |
| 2 | Always-on display path; optional native Tailnet on PSRAM boards (Path B) |
