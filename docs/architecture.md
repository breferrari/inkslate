# Architecture

inkslate splits into a smart host and a thin CrossPoint reader. The host renders frames for a registered `Device`, using that unit’s `DeviceProfile` and `panel_variant`, and exposes control. The reader fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [decisions](decisions.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

Phase 0 and Phase 1 run on CrossPoint Reader (latest stable release forward). SD-card plugins, CUSTOM sleep, the on-device HTTP server, and grayscale BMP display are stable features. Phase 2 needs a CrossPoint build that includes [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen). Until [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) lands in a stable release, that build may be newer than the Phase 0–1 baseline.

## Step 0 checks

Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, and CUSTOM sleep reads `/sleep.bmp` first. The fetched image appears on that same sleep. Step 0 confirms that on hardware, uses the SDK palette table for the probed controller, measures a per-unit override from the gray chart with `gray_levels.py` when needed, tests that a 2-bit BMP takes the sleep-screen fast path, and confirms the plugin pull over Tailscale Funnel HTTPS 443. The host implementation is one Rust binary.

CrossPoint 2.1.0 draws `/sleep.bmp` directly only when the BMP is the exact sleep-screen size and has a native palette: 1-bit, 2-bit, or indexed with every entry within ±21 of `0/85/170/255`. The host serves a 2-bit BMP, or an indexed BMP with palette `0/85/170/255`. `Device.gray_levels` stays a host-side perceptual model used while dithering. Setup sets **Sleep Screen Cover Filter** to **None**.

Each profile records `sleep_screen_size`. The host rotates 90° only when `Device.orientation` differs from that size. `landscape-cw` and `landscape-ccw` choose the rotation direction. Step 0 checks that path on natively landscape boards such as Sticky, Picco, and Waveshare.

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
| `width`, `height`, `orientations` | Logical raster size for each supported orientation |
| `sleep_screen_size` | Exact `width` and `height` the sleep screen draws; the renderer does not guess this |
| `panel_controllers` | Controllers this model may probe, for example `ssd1677`, `uc8179`, `uc8279` |
| `default_panel_variant` | Controller assumed for a new `Device` until the unit is probed |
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
| `gray_levels` | Optional host-side perceptual levels used while dithering; otherwise the table keyed by `profile_id` and `panel_variant`. Not written into the BMP palette |
| `orientation` | `portrait`, `landscape-cw`, or `landscape-ccw` |
| `is_primary` | True for exactly one registered device; the default tool target |
| `pull_token` | Per-device Funnel secret; maps the read-only frame pull to this `Device` |
| `action_token` | Phase 2 bearer token that gates the action POST; separate from `pull_token` |
| `action_secret` | Phase 2 HMAC key for presses and interactive frames; stored on the SD card and never sent over the network |
| frame slot | This unit’s latest BMP and metadata |

Two readers of the same model are two `Device` records. Each pull token returns only that unit’s frame. Exactly one registered device has `is_primary: true`.

Device management is CLI-only: `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, and `inkslate device rotate-token`. Removing the primary device requires naming a new primary. MCP may list devices read-only through `dock_list_devices` and does not return pull tokens.

Layouts reflow to the profile size, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices omit touch targets. Missing frontlight or RTC omits those controls.

Phase 0–1 frames are sleep-screen snapshots. Widget and status frames show one stamp, `MMM DD · HH:MM`, from `data_updated_at` in the host timezone. Snapshot `Command` shows that stamp once. Snapshot `Focus` shows the focus target and session summary plus that stamp. Snapshot `Now Playing` is a `LAST PLAYED` card: album art, title, artist, album, source, and that stamp. The reader pulls only on `sleep.enter`, so the snapshot shows the track from the last sleep. Progress and transport controls belong to the Phase 2 interactive view. `AI Art` gallery frames and default raw-image frames omit the stamp. They do not tick a clock, run a live countdown, or present an interactive hint bar. Full layout composition and rendering always stay on the host. Phase 2 prefers a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. In Phase 2 the device app may draw only lightweight live tick overlays, such as clock digits or an active countdown, on top of the host-rendered frame. Live clocks and Pomodoro countdowns depend on timer-wake, and on whether the dock can stay awake or prevent auto-sleep while docked.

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
| Layout state | Caller-supplied structured payloads from `dock_set_layout` or the CLI, persisted locally; the daemon does not fetch or generate external sources |
| Layout engine | Compose snapshot `Command`, `AI Art`, `Focus`, `Agent Feed`, and `Now Playing` at the profile size. Widget and status frames stamp `MMM DD · HH:MM` from `data_updated_at` |
| Dither pipeline | Resize, grayscale, dither with `Device.gray_levels` or the `panel_variant` perceptual table, encode a 2-bit BMP with native levels `0/85/170/255`, rotate only when orientation differs from `sleep_screen_size` |
| Frame store | Per-device BMP plus metadata (device id, profile id, layout, orientation, timestamps, hash) |
| CLI | Local and tailnet operator commands, including CLI-only device and token management |
| MCP server | Streamable HTTP on the tailnet for `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices` |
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
- Plugin downloads use `src/util/PluginHttp.cpp`, which calls `setInsecure()` because no CA bundle ships. Phase 1 relies on unverified HTTPS plus a high-entropy bearer token. An on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull endpoint stays strictly read-only, scoped to a single device’s latest frame, and revocable per device. A frame GET does not advance a playlist. Frames stay free of secrets.
- Available on every CrossPoint device, including ESP32-C3 readers without PSRAM.

**Host commands (illustrative):**

```bash
tailscale funnel --bg --https=443 http://127.0.0.1:8788   # BMP pull, public, HTTPS 443
tailscale serve --bg --https=8443 http://127.0.0.1:8787   # MCP/CLI, tailnet only
```

Private MCP/CLI and the public BMP pull use two distinct HTTPS ports and two distinct local listeners. `funnel` stays on `443` and points only at the BMP-only listener on `127.0.0.1:8788`, so guest and corporate Wi-Fi networks that allow only outbound 443 can still reach the reader pull. `serve` uses `8443` and points only at the MCP/CLI process on `127.0.0.1:8787`. Sharing one HTTPS port, or pointing Funnel at the MCP listener, would let a public request reach control endpoints if a path mount were wrong. Separate ports and separate processes keep Funnel from routing to MCP even by misconfiguration.

The invariant is: frame pull public and read-only on `funnel:443`, control plane private on `serve:8443`. The frame URL is `/d/{device_id}/frame.bmp`, and the pull token travels in an `Authorization: Bearer` header.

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

Phase 2 keeps full layout rendering on the host and adds two device primitives.

**Phase 2A, Local Frame Deck.** The host pre-renders a small deck of read-only frames and the `dessen` app stores them locally. Page keys or taps flip Today, Agenda detail, Agent and CI feed, Reading Queue, Ambient Art, and Focus without a network round-trip. Focus may draw a light countdown overlay on the host frame. The deck never posts an action.

**Phase 2B, Declarative Macropad.** The host renders a grid of labeled, stateful keys and returns the action map for the active page. Touch readers use 2×3 or 3×4 targets. Button-only readers use a soft-key label row, and page keys change macropad pages. Agent Approvals is the flagship page. The same grid covers media transport, task triage, home or lab toggles, meeting quick replies, and habit check-ins.

**Action channel.** `GET /d/{device_id}/frame.bmp` stays read-only. Actions use `POST /d/{device_id}/action` with a distinct per-device `action_token` in the `Authorization` header. The body carries `action_id`, a strictly increasing counter, and device context. The device signs the request with HMAC-SHA256 using the per-device `action_secret`, which is distinct from both tokens and never transmitted. The host rejects a reused counter, a bad signature, or an `action_id` that is not on the device’s active page. An undeclared id returns `403`. The app inverts the pressed tile at once, then replaces it with the host’s next state frame.

Every interactive frame and its action map carry an HMAC-SHA256 tag under the same `action_secret`. The app verifies the tag before it draws the page or enables a key, so an on-path attacker cannot show one prompt while the host is asking about another. A frame that fails the check is not shown as interactive.

Latency on Wi-Fi and e-ink is about 0.5–3 seconds: suitable for approvals, deploys, toggles, and media, and unsuitable for push-to-talk or rhythmic input. `dessen` does not expose USB or Bluetooth HID keyboard mode. Workstation keystrokes go through a tiny optional tailnet helper. Frame integrity prevents substitution. It does not prevent reading, so personal calendar and message previews are best kept on trusted networks.

Open items:

1. Confirm whether `dessen` exposes a periodic timer-wake or timed-event syscall. Current `abi/freeink.api` has `wait_event`, `time`, and `clock`. If a periodic wake is missing, propose it upstream in `abi/freeink.api`.
2. Confirm whether `dessen` and XPUI can draw 4-level grayscale frames, or whether the Phase 2 app must stay on the reader’s current draw path and bitmap formats.
3. Confirm whether the dock can stay awake, or prevent auto-sleep, while the reader is docked, or whether it must use a periodic timer wake.

Phase 2 cannot close without a working live dock. An upstream proposal is a milestone, not a substitute. If `dessen` stalls, PR #4559 remains unmerged, or the runtime cannot expose the required syscalls, a firmware-fork fallback may be chosen only through an ADR in `docs/adr/NNNN-<slug>.md` with Context, Decision, and Consequences. Phase 2 may add HMAC-SHA256 verification of the frame payload with a shared secret. Verified TLS is not assumed.

### Path comparison

| Topic | Phase 0–1 Path A | Phase 2 `dessen` app |
| --- | --- | --- |
| Firmware | Stock CrossPoint Reader (latest stable forward) | CrossPoint build that includes `dessen`; no inkslate fork |
| Device runtime | SD plugin `sleep.enter` | `/plugins/` `.bin` |
| Public endpoint | One token-gated HTTPS GET | Same Funnel GET, plus a separate signed action POST |
| Works on any Wi-Fi | Yes | Yes |
| Device identity | Funnel pull token in plugin config | Pull token for frames; distinct `action_token` for presses |
| Hardware tier | Every CrossPoint device | C3 within 64 KB; S3 + PSRAM may run larger apps |
| Host complexity | `serve` + `funnel` | `serve` + `funnel` |
| Phase | 0–1 default | 2 live dock |

Path A ships first. Phase 2 reuses that pull path from inside the `dessen` app.

## Rendering and dithering pipeline

```mermaid
flowchart TD
  Src["Layout payload or caller-supplied image"]
  Profile["Registered Device and profile"]
  Raster["Rasterize to profile width x height"]
  Gray["Convert to grayscale"]
  Mode{"Output mode"}
  Pal["Dither with perceptual gray_levels, encode native 0/85/170/255"]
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
- Default mode is calibrated grayscale with dithering. Use `Device.gray_levels` when set; otherwise use the perceptual table keyed by `profile_id` and `panel_variant`. Encode the result as a 2-bit BMP, or an indexed BMP with palette `0/85/170/255`, at the exact sleep-screen size.
- Compose at the logical orientation size. Rotate 90° into `sleep_screen_size` only when the chosen orientation differs from that size, using `landscape-cw` or `landscape-ccw`.
- 1-bit fast mode is optional, intended for high-contrast text (`Command`, `Focus`).
- Encode an uncompressed 2-bit BMP. Keep the file under the 1 MB plugin download cap. A 480×800 2-bit BMP is about 96 KB plus headers. Larger panels such as EEGO A4 still need a size check against the 1 MB cap.
- Keep a content hash so identical frames can skip unnecessary panel refreshes once an always-on path exists. Phase 0 still downloads on each `sleep.enter`; the firmware replaces `/sleep.bmp` only after a complete transfer.

TRMNL BYOS is a useful contract analogy: the device wakes, requests a display image, and draws a BMP. inkslate differs in three ways: the CrossPoint pull is a plugin sleep download rather than a TRMNL firmware client; frames use the active profile’s size and calibrated palette; control stays on Tailscale MCP/CLI.

## Dock UX and hardware mapping

### Layouts

| Layout | Purpose | Typical cadence |
| --- | --- | --- |
| `Command` | Snapshot: host health, playlist position, short notices, and one `MMM DD · HH:MM` stamp from payload age. Not a live clock | On change, or every sleep |
| `AI Art` | Full-bleed caller-supplied artwork. Gallery presentation omits the stamp | Hours, or on request |
| `Focus` | Snapshot: focus target and session summary, `MMM DD · HH:MM`. Not a live countdown | Tens of minutes |
| `Agent Feed` | Short list of recent agent or job events, large type, `MMM DD · HH:MM` | On new events, bounded rate |
| `Now Playing` | Snapshot `LAST PLAYED`: dithered album art, title, artist, album, source badge, `MMM DD · HH:MM`. No progress bar | Host renders on track change; the reader shows it on the next sleep |

All five layouts render for every supported orientation of the active profile. Lyra metrics (header band, 3 px underline, row heights, 6 px radius, Noto Sans / Ubuntu) scale to the panel.

### Orientation

The physical dock may hold the reader in portrait or landscape. `Device.orientation` is `portrait`, `landscape-cw`, or `landscape-ccw`. The host composes at that logical size and rotates into `sleep_screen_size` only when the two sizes differ. Sleep-image presentation is confirmed on device before a new orientation is declared done.

### Inputs (always-on dock, Phase 2)

Until the Phase 2 `dessen` dock app exists, Phase 0–1 frames appear as the sleep image. The Phase 2 map comes from `inputs`, delivered as `dessen` taps, long presses, swipes, and physical keys:

| Profile inputs | Action |
| --- | --- |
| Page or side keys | Previous / next frame on the local deck; previous / next macropad page |
| Documented escape key or long-press | Return to reader |
| Frontlight control, if `has_frontlight` | Toggle frontlight |
| Touch, if present | Tap targets on the active macropad or approval page; buttons remain sufficient |
| Physical keys on a macropad page | Soft-key labels map the visible keys to the declared `action_id` values |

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
| Frame GET | Public Funnel HTTPS on port 443 | Bearer token in the `Authorization` header on `/d/{device_id}/frame.bmp`, constant-time compare |
| Frame GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL and that device’s pull token |

Phase 1 relies on unverified HTTPS plus a high-entropy bearer token. Treat the token and the returned BMP as interceptable on untrusted Wi-Fi. Keep frames free of secrets. Revoke or rotate a leaked token for that device only, from the operator CLI.

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | Rust Cargo workspace, three Step 0 hardware checks, all 11 starter profiles, Device registry, host renderer, per-device frame store, Funnel GET on 443, SD plugin `sleep.enter` on CrossPoint stable |
| 1 | Tailnet MCP + CLI on 8443 keyed by `device_id`, CLI-only device management, caller-supplied layout payloads, five sleep-snapshot layouts with `MMM DD · HH:MM` where the stamp applies, calibrated dither, status |
| 2 | Live dock, preferably a `dessen` `/plugins/` app; Funnel HTTPS pull; timer-wake, stay-awake, and 4-level grayscale drawing confirmed; phase closes only with a working live dock |
