# Architecture

inkslate splits into a smart host and a thin X4 Pro client. The host renders frames and exposes control. The device fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

## Components

```
┌─────────────────────────────────────────────────────────────────────────┐
│ Host (always on, on the tailnet)                                        │
│                                                                         │
│  CLI ──┐                                                                │
│        ├──► control plane ──► layout engine ──► dither/BMP ──► frame    │
│  MCP ──┘         │                                              store   │
│                  │                                                      │
│         tailscale serve (private)          tailscale funnel (public)    │
│         MCP + CLI                          GET /frame.bmp?token=…       │
└─────────────────────────────────────────────────────────────────────────┘
                                      │
                                      │ HTTPS pull (Phase 0–1)
                                      ▼
┌─────────────────────────────────────────────────────────────────────────┐
│ X4 Pro · Crosspoint Nightly                                             │
│  SD plugin sleep.enter → download /sleep.bmp → CUSTOM sleep screen       │
│  Reader remains the primary firmware role                               │
└─────────────────────────────────────────────────────────────────────────┘
```

| Component | Responsibility |
| --- | --- |
| Layout engine | Compose `Command`, `AI Art`, `Focus`, `Agent Feed` in portrait or landscape |
| Dither pipeline | Resize, grayscale, panel palette, ordered or Floyd–Steinberg, BMP encode |
| Frame store | Latest BMP plus metadata (layout, orientation, timestamps, content hash) |
| CLI | Local and tailnet operator commands mirroring MCP tools |
| MCP server | Streamable HTTP on the tailnet for agent control |
| Funnel endpoint | Token-gated read-only GET of the current frame |
| SD plugin | Device-side fetch at `sleep.enter` |

## Remote-access paths

Two paths can deliver a frame to a device that is not on the home LAN. Path A is the default for Phase 0 and Phase 1. Path B is an optional Phase 2 firmware project.

### Path A — Private Tailnet MCP + Tailscale Funnel pull (default)

```
  Operator / agent                 Host                         Tailscale                 X4 Pro
        │                           │                               │                       │
        │  MCP/CLI                  │                               │                       │
        │  (tailnet only)           │                               │                       │
        ├──────────────────────────►│  render + store frame         │                       │
        │                           │                               │                       │
        │                           │  tailscale serve              │                       │
        │                           │  (MCP bind, private)          │                       │
        │                           │                               │                       │
        │                           │  tailscale funnel             │                       │
        │                           │  HTTPS GET /d/<token>/sleep.bmp                       │
        │                           ├──────────────────────────────►│                       │
        │                           │                               │   sleep.enter GET     │
        │                           │                               │◄──────────────────────┤
        │                           │                               ├──────────────────────►│
        │                           │                               │   480x800 BMP         │
        │                           │                               │                       │
        │                           │                               │   write /sleep.bmp    │
```

```mermaid
flowchart LR
  subgraph tailnet [Private tailnet]
    CLI[CLI]
    MCP[MCP streamable HTTP]
    Host[Host renderer]
    CLI --> Host
    MCP --> Host
  end

  Host --> Store[Frame store]
  Store --> Funnel[tailscale funnel HTTPS]
  Funnel -->|token GET| Device[X4 Pro SD plugin]
  Device --> Sleep["/sleep.bmp"]
```

**Properties:**

- Works on any Wi-Fi that can reach the public Funnel hostname.
- Zero firmware changes.
- MCP and CLI never leave the tailnet.
- One public read-only URL, gated by a bearer token.
- Device TLS does not verify the Funnel certificate chain (no CA bundle). Token secrecy and HTTPS encryption are the controls. Rotate the token if the URL leaks.

**Host commands (illustrative):**

```bash
tailscale serve --bg --https=443 http://127.0.0.1:8787   # MCP, tailnet only
tailscale funnel --bg --https=443 http://127.0.0.1:8788  # frame pull, public
```

Exact serve/funnel split (ports, path mounts) is fixed in the Phase 1 plan. The invariant is: control plane private, frame pull public and read-only.

### Path B — Native Tailnet on ESP32-S3 (optional, Phase 2)

```
  Operator / agent          Host (tailnet)              X4 Pro firmware fork
        │                        │                              │
        │  MCP/CLI               │                              │
        ├───────────────────────►│                              │
        │                        │   WireGuard / DERP           │
        │                        │◄─────────────────────────────┤
        │                        │   private GET current frame  │
        │                        ├─────────────────────────────►│
        │                        │                              │
        │                        │   no public Funnel           │
```

```mermaid
flowchart LR
  subgraph tailnet [Tailnet]
    Host[Host renderer]
    Device[X4 Pro TailTiny or MicroLink]
    Device -->|private GET| Host
  end
  CLI[CLI / MCP] --> Host
```

Uses an embedded WireGuard/DERP client (TailTiny or MicroLink) on the X4 Pro’s 8 MB PSRAM, building on the TailTiny transport explored in [junr03/crosspoint-reader#4725](https://github.com/crosspoint-reader/crosspoint-reader/pull/4725) (closed upstream under SCOPE).

**Properties:**

- Zero public endpoints.
- Requires a maintained GPL-3.0 firmware fork.
- Budget to measure on device: about 500 KB flash, about 4.5 KB static RAM, plus PSRAM for the tunnel.
- Device must store and rotate a Tailscale auth key.
- Reader upgrades become fork rebases.

### Path comparison

| Topic | Path A: Funnel pull | Path B: Native Tailnet |
| --- | --- | --- |
| Firmware | Stock Crosspoint Nightly | Fork required |
| Public endpoint | One token-gated HTTPS GET | None |
| Works on any Wi-Fi | Yes | Yes, after the device joins the tailnet |
| Device identity | Funnel token in plugin config | Tailscale node key on device |
| Host complexity | `serve` + `funnel` | `serve` only |
| Maintenance | Host + SD plugin | Host + fork rebases + key management |
| Phase | 0–1 default | 2 optional |

Path A ships first. Path B is justified only if Funnel exposure is unacceptable and the Phase 2 firmware budget is accepted.

## Rendering and dithering pipeline

```
  layout source                 raster                  panel prep                 device
 ──────────────               ────────                 ──────────                 ──────
  HTML template ─┐
  SVG artwork   ─┼─► 480x800 or 800x480 RGB ─► grayscale ─► 4-level quantize
  photo / PNG   ─┤                              │              │
  generative    ─┘                              │              ├─ ordered dither
                                                │              └─ Floyd–Steinberg
                                                │
                                                ├─ palette from controller:
                                                │    SSD1677  0/89/204/255
                                                │    UC8279   0/43/125/255
                                                │    UC8179   0/60/179/255
                                                │    default  0/85/170/255
                                                │
                                                └─ optional 1-bit threshold (fast mode)
                                                         │
                                                         ▼
                                              uncompressed BMP ≤ 1 MB
                                                         │
                                                         ▼
                                              Funnel GET → /sleep.bmp
```

```mermaid
flowchart TD
  Src[HTML / SVG / image / generative art] --> Raster[Rasterize to 480x800 or 800x480]
  Raster --> Gray[Convert to grayscale]
  Gray --> Mode{Output mode}
  Mode -->|default| Pal[Quantize to panel 4-level palette]
  Pal --> Dither[Ordered or Floyd-Steinberg]
  Mode -->|fast| OneBit[1-bit threshold]
  Dither --> BMP[Uncompressed BMP]
  OneBit --> BMP
  BMP --> Serve[Frame store + Funnel]
```

**Pipeline rules:**

- Compose at the target orientation. Portrait is 480×800. Landscape is 800×480.
- Default mode is 4-level grayscale with dithering. Use the palette for the unit’s controller.
- 1-bit fast mode is optional, intended for high-contrast text (`Command`, `Focus`).
- Encode uncompressed BMP. Keep the file under the 1 MB plugin download cap. A 480×800 8-bit BMP is about 384 KB plus headers and fits.
- Keep a content hash so identical frames can skip unnecessary panel refreshes once an always-on path exists. Phase 0 still downloads on each `sleep.enter`; the firmware replaces `/sleep.bmp` only after a complete transfer.

TRMNL BYOS is a useful contract analogy: the device wakes, requests a display image, and draws a BMP. inkslate differs in three ways: the X4 Pro pull is a plugin sleep download rather than a TRMNL firmware client; frames are 480×800 4-level calibrated grayscale; control stays on Tailscale MCP/CLI.

## Dock UX and hardware mapping

### Layouts

| Layout | Purpose | Typical cadence |
| --- | --- | --- |
| `Command` | Operator status: host health, last render, playlist position, short notices | On change, or every sleep |
| `AI Art` | Full-bleed generative or curated e-ink artwork | Hours, or on request |
| `Focus` | Single large metric or current task, high contrast | Tens of minutes |
| `Agent Feed` | Short list of recent agent or job events, large type | On new events, bounded rate |

All four layouts render in portrait (480×800) and landscape (800×480). Lyra metrics (84 px header, 3 px underline, 40/60 px rows, 6 px radius, Noto Sans / Ubuntu) are the visual reference.

### Orientation

The physical dock may hold the reader in portrait or landscape. Hardware verification records the intended dock orientation. The host stores `orientation` in frame metadata and rasterizes to the matching pixel size. Sleep-image presentation on the panel is confirmed on device before landscape is declared done.

### Buttons (always-on dock, Phase 2)

Until a dock activity exists, Phase 0–1 frames appear as the sleep image. Button mapping below is the target once the device can stay awake in dock mode:

| Input | Action |
| --- | --- |
| Side Page L / R (GPIO0 / GPIO7) | Previous / next frame |
| Long-press front Home pad | Return to reader |
| Double-click Power (GPIO3) | Toggle frontlight |
| Short Home tap | Ignored in dock mode (accidental-trigger guard) |

### Refresh policy

- Prefer full refreshes for dock frames.
- Insert a full refresh on a fixed cadence even if the image hash is unchanged, tighter on UC8279.
- Never animate. Minimum useful update interval is minutes.

## Security model (Path A)

| Surface | Exposure | Auth |
| --- | --- | --- |
| MCP streamable HTTP | Tailnet only (`tailscale serve`) | Tailnet identity; optional local token |
| CLI | Localhost or tailnet | Same as MCP |
| Frame GET | Public Funnel HTTPS | Query or header token, constant-time compare |
| Frame GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL and token |

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | Host renderer, frame store, Funnel GET, SD plugin `sleep.enter` |
| 1 | Tailnet MCP + CLI, four layouts, both orientations, calibrated dither, status |
| 2 | Always-on display path; optional native Tailnet (Path B) |
