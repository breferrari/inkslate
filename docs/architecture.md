# Architecture

inkslate splits into a smart host and a thin CrossPoint reader. The host renders frames for a registered `Device`, using that unit’s `DeviceProfile` and `panel_variant`, and exposes control. The reader fetches a BMP and shows it.

See also: [constitution](../.specify/memory/constitution.md), [decisions](decisions.md), [hardware and firmware](hardware-and-firmware.md), [roadmap](../ROADMAP.md).

Phase 0 and Phase 1 run on CrossPoint Reader (latest stable release forward). SD-card plugins, CUSTOM sleep, the on-device HTTP server, and grayscale BMP display are stable features. Phase 2 needs a CrossPoint build that includes [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen). Until [PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) lands in a stable release, that build may be newer than the Phase 0–1 baseline.

## Step 0 checks

Step 0 confirms three things on hardware before renderer work: same-sleep display, the 2-bit fast path, and the Funnel pull. The checks are `T000a`–`T000c` in [`tasks.md`](../specs/001-smart-dock-mvp/tasks.md#step-0--hardware-spike).

The served frame is a native-palette BMP at the exact sleep-screen size. Why that format, and how gray levels are modelled, is in [decisions](decisions.md#gray-levels-and-cover-filter).

Each profile records `sleep_screen_size`. The host rotates 90° only when `Device.orientation` differs from that size. `landscape-cw` and `landscape-ccw` choose the rotation direction.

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
| `mcu`, `has_psram` | Hardware tier for the Phase 2 `dessen` app budget: C3 apps up to 64 KB; on S3 + PSRAM an app that declares `requires` `psram` may ask for up to 4 MB |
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
| `pull_token` | Per-device Funnel secret; maps the frame pull, and the action POST, to this `Device` |
| `action_secret` | Optional. HMAC key for presses and for the tag on served pages; stored on the SD card and in the devices file, never sent over the network. A reader without one has no buttons |
| frame slot | This unit’s latest BMP and metadata |

Two readers of the same model are two `Device` records. Each pull token returns only that unit’s frame.

Device management is CLI-only: `inkslate device add`, `inkslate device list`, `inkslate device set-primary`, `inkslate device remove`, `inkslate device rotate-token`, and `inkslate device actions enable|rotate|disable`. Removing the primary device requires naming a new primary. MCP may list devices read-only through `dock_list_devices` and does not return pull tokens.

Layouts reflow to the profile size, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices omit touch targets. Missing frontlight or RTC omits those controls.

Phase 0–1 frames are sleep-screen snapshots with one payload-age stamp and no live clock, countdown, or hint bar. The per-layout snapshot rules are in [the layout spec](frame-layouts-mvp.md#modes), and the binding requirement is FR-014 in the [spec](../specs/001-smart-dock-mvp/spec.md). Full layout composition and rendering always stay on the host. Phase 2 prefers a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. In Phase 2 the device app may draw only lightweight live tick overlays, such as clock digits or an active countdown, on top of the host-rendered frame. Live clocks and Pomodoro countdowns depend on timer-wake, and on whether the dock can stay awake or prevent auto-sleep while docked.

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
| Dither pipeline | Turn a photo the way its Exif data says, resize, grayscale, dither with `Device.gray_levels` or the `panel_variant` perceptual table, encode a 2-bit BMP with native levels `0/85/170/255`, rotate only when orientation differs from `sleep_screen_size` |
| Frame store | Per-device BMP plus metadata (device id, profile id, layout, orientation, timestamps, hash) |
| CLI | Local and tailnet operator commands, including CLI-only device and token management |
| MCP server | Streamable HTTP on the tailnet for `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_deck`, `dock_macropad`, `dock_status`, `dock_list_devices`, and for approvals `dock_ask`, `dock_answer`, and `dock_withdraw` |
| Funnel endpoint | Token-gated GET of one device’s latest frame and its description, and one signed POST for a button press |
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

Phase 0–1 work on C3, S3, and C61 boards because the host renders the frame. Phase 2 keeps Funnel pull and runs a `dessen` app: C3 apps stay within 64 KB, and on S3 boards with PSRAM an app that declares `requires` `psram` may ask for up to 4 MB. Overlays appear only when the profile has the hardware and the runtime exposes the control.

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
- One public listener per deployment, gated by a per-device bearer token. Its frame and description routes are read-only. Its one other route takes a signed button press, described under [Phase 2](#phase-2-device-runtime--dessen-app).
- The pull is unverified HTTPS plus a bearer token. The limits and mitigations are in [the TLS trade-off](decisions.md#tls-trade-off). A frame GET does not advance a playlist.
- Available on every CrossPoint device, including ESP32-C3 readers without PSRAM.

Private MCP/CLI and the public BMP pull use two distinct HTTPS ports and two distinct local listeners: Funnel on `443` for the BMP-only listener, `serve` on `8443` for MCP/CLI. The commands are in the [plan](../specs/001-smart-dock-mvp/plan.md#private-host-bind), and the reasons are in [decisions](decisions.md#why-funnel-is-on-https-443).

The invariant is: frame pull public and read-only on `funnel:443`, control plane private on `serve:8443`. Nothing on the public listener changes what a reader shows or reads a secret, and the one thing it can change is the answer to an approval the control plane asked for. The frame URL is `/d/{device_id}/frame.bmp`, and the pull token travels in an `Authorization: Bearer` header. The same listener serves `/d/{device_id}/screen`, the [description](../specs/003-one-design/contracts/screen-description.md) of the current layout, behind the same token. It is also read-only.

### Phase 2 device runtime — `dessen` app

[`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) runs sandboxed RISC-V apps from `/plugins/` on CrossPoint Reader. CrossPoint merged the integration into its `develop` branch on 2026-12-25 ([PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559)). No stable release includes it yet: 2.1.0 does not. The runtime is pre-release v0.2.0. The Phase 2 dock is one such app, built with [`dsn`](https://github.com/Free-Ink/dessen-cli) and [XPUI](https://github.com/XPUI-Framework/xpui-framework), C, or Rust. [`Free-Ink/dessen-apps`](https://github.com/Free-Ink/dessen-apps) holds XPUI reference apps.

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

Phase 2 keeps picture rendering on the host and adds a described screen and two device primitives.

**Two faces, one design.** The reader shows the host's sleep frame while it sleeps and the dock app while it is awake. Neither changes by itself: the app has no timer, and a sleep frame changes only when the reader sleeps again. [Spec 003](../specs/003-one-design/spec.md) sets one design for both, made only of what the app can draw, and [the UI/UX mockup](ui-ux-mockup.md#two-faces) shows it. Both renderers draw its four layouts. A sleep frame carries the date and time its payload was set in the band's corner, and the app's corner says when the host last answered.

**Described screens.** When a layout is published, the host also writes its description to the device's frame slot, as `screen.txt` beside `frame.bmp`. Publishing an image removes it. A publish removes the last description before it writes the frame, so one that is cut short leaves no description from before: the app then shows the frame. The description is a short text tree of components from a fixed vocabulary, [version 2 of the contract](../specs/003-one-design/contracts/screen-description.md) with what [version 3](../specs/004-agent-approvals/contracts/actions.md) adds. It holds nothing that changes with time alone. When it serves one, the host adds the time it answered and, for a reader that has an action secret, a tag over the whole text. The reader app in [`apps/dock/`](../apps/dock) fetches it, lays it out with its own fonts, and falls back to the frame when the host answers `404`. This is the first Phase 2 increment, planned in [`specs/002-live-dock/plan.md`](../specs/002-live-dock/plan.md). The host side and the app are built, and ran together on an X4 Pro on 2026-12-21.

**Changes at the same time.** The CLI, the MCP listener, the scheduler, and a press can all change one reader. Each change holds that reader's lock file, `{device_id}.slot.lock` in the data directory, while it writes the slot. A change to the devices file holds `devices.lock`. The locks work between processes, and the system lets go of them when a process ends. A pull takes no lock, so it never waits for one: each file is replaced in one step, so a pull reads a whole file. The frame and its metadata are two files, and the metadata holds the hash of its frame. A pull that finds another frame's metadata leaves out the `x-inkslate-rendered-at` header. `dock_status` and `dock_playlist` take the lock to read, so they never see a change half made. If the host stopped between the two files, `dock_status` leaves the frame out and says so under `problems`, until content is next set.

**Phase 2A, Local Frame Deck.** Built, by [spec 005](../specs/005-frame-deck/spec.md) and [its contract](../specs/005-frame-deck/contracts/deck.md), and run in the emulator on 2026-12-22. A deck is one to eight described screens that follow the reader's own. The host keeps their payloads in `deck.json` in the frame slot, set whole with `inkslate deck set` or `dock_deck`. `GET /d/{device_id}/screen?deck` answers with every page at once, each filled to 1,024 bytes, so the app can save the answer to its card and read one page at a time. Each page carries its place, the date its content was set, and its own tag. While a deck is set, the reader's own screen carries `1/N` and a dated answer time. A reader without a deck is served what it was before. The deck never posts an action, and does not change the sleep frame.

**Phase 2B, Declarative Macropad.** Built, by [spec 006](../specs/006-macropad/spec.md) and [its contract](../specs/006-macropad/contracts/macropad.md), and run in the emulator on 2026-12-22. An action is a name the operator gives to a label, a command, and one tap or two, with `inkslate action add`. Actions live in `actions.json`, which only its owner can read, and no MCP tool and no public route can change one or read its command. A macropad is one to six action names in a reader's slot, set with `inkslate macropad` or `dock_macropad`, and served as the reader's first page in place of the layout.

A press of a key takes the action channel below. The host stores the press's counter and marks the action `RUNNING` before it starts the command, so nothing runs a command twice for one press, a restart included. It starts the program with its stored arguments, without a shell and with nothing from the press. It answers after 5 seconds at most, and stops the program after 10 minutes. The page's identity changes every 5 minutes, so a press that was held back on the network is refused after 10, and the app renews one that expired on a page it showed for long. One folder takes one running host, held by `serve.lock`.

**Now Playing in the app.** Built, by [spec 007](../specs/007-now-playing/spec.md) and [its contract](../specs/007-now-playing/contracts/now-playing.md), and run in the emulator on 2026-12-22. A `media` payload may name one to three actions in `keys`, which the page shows and takes presses for as a macropad does. An approval comes before a macropad, and a macropad before the page's keys. With artwork, the host also writes `cover.bmp` beside the description, sized for the reader, and serves it as `frame.bmp?cover`. The page names the cover by four characters that are also in the file's header. The app asks for a cover only when the one on its card has others, and draws it only when they match.

**Action channel.** Built, by [spec 004](../specs/004-agent-approvals/spec.md) and [its contract](../specs/004-agent-approvals/contracts/actions.md). `GET /d/{device_id}/frame.bmp` and `/screen` stay read-only. A press goes to `POST /d/{device_id}/action`, behind the same pull token. Its body names the page the button was on, the button's action, and a counter one higher than the page's. The reader signs it with HMAC-SHA256 under its `action_secret`, which is made on the operator CLI, lives on the card and in the host's devices file, and never travels. The host checks the token, the body's shape, the signature, the page, the counter, the time limit, and the action, in that order. A wrong signature or an action the page does not offer is `403`. A page that is no longer the reader's, or a counter that is not the next one, is `409` with the current page. The counter is kept on the host and travels in the signed page, so a reader that was reset needs no repair.

There is no second token. The signature is what authorizes a press, so the pull token only gates the route.

The host puts an HMAC-SHA256 tag under the same secret on every description it serves to a reader that has one, with buttons or without. The app verifies it before it enables a button, so someone on the network path cannot show one question while the host is asking another, or show a decision the host never made. A page that fails is drawn with its buttons dead and says so. A page's signed text begins `inkslate 3` and a press's begins `press 1`, so neither signature can stand for the other.

**Agent Approvals.** The one page that uses the channel so far. An agent asks with `dock_ask`, or the operator with `inkslate approval ask`. The host keeps one approval per device, in `approval.json` in the frame slot, with the `WAITING` sleep frame beside it. While it is pending it is served in place of the description and the frame, over whatever layout, image, or playlist is set. Those are still accepted and show again once it is answered, withdrawn, or past its time limit, which is 15 minutes unless the caller says otherwise. An agent reads or withdraws its approval by the id `dock_ask` gave it, so it cannot take another agent's answer for its own. `dock_status` says only whether one is pending. The host keeps only the last approval, and an earlier id is refused. A record that cannot be read is logged and set aside: the reader gets what is underneath, and the next approval replaces it. Nothing runs to expire it: the host compares the time when the approval is read, served, or pressed. The reader is not told that one is waiting, because the app has no timer. The owner sees it on opening or tapping the app, or on the sleep frame.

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
| Public endpoint | One token-gated HTTPS GET | The frame and description GETs, plus one signed action POST |
| Works on any Wi-Fi | Yes | Yes |
| Device identity | Funnel pull token in plugin config | The pull token for every route; an `action_secret` that signs presses and never travels |
| Hardware tier | Every CrossPoint device | C3 within 64 KB; up to 4 MB on S3 + PSRAM for an app that declares `requires` `psram` |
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
  Dither["Flat levels for text and fills, dither for images"]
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
- Default mode is calibrated grayscale. Text, rules, and fills map straight to the four native levels; only images are dithered. Use `Device.gray_levels` when set; otherwise use the perceptual table keyed by `profile_id` and `panel_variant`. Encode the result as a 2-bit BMP, or an indexed BMP with palette `0/85/170/255`, at the exact sleep-screen size.
- Compose at the logical orientation size. Rotate 90° into `sleep_screen_size` only when the chosen orientation differs from that size, using `landscape-cw` or `landscape-ccw`.
- 1-bit fast mode is optional, intended for high-contrast text (`Command`, `Focus`).
- Encode an uncompressed 2-bit BMP. Keep the file under the 1 MB plugin download cap. A 480×800 2-bit BMP is about 96 KB plus headers. Larger panels such as EEGO A4 still need a size check against the 1 MB cap.
- Keep a content hash so identical frames can skip unnecessary panel refreshes once an always-on path exists. Phase 0 still downloads on each `sleep.enter`; the firmware replaces `/sleep.bmp` only after a complete transfer.

TRMNL BYOS is a useful contract analogy: the device wakes, requests a display image, and draws a BMP. inkslate differs in three ways: the CrossPoint pull is a plugin sleep download rather than a TRMNL firmware client; frames use the active profile’s size and calibrated palette; control stays on Tailscale MCP/CLI.

## Dock UX and hardware mapping

### Layouts

| Layout | Purpose | Typical cadence |
| --- | --- | --- |
| `Command` | Snapshot: the next event in a card, then feeds as ruled rows with a pill each. The band's corner carries `as of MMM DD · HH:MM` from payload age. Not a live clock | On change, or every sleep |
| `AI Art` | Full-bleed caller-supplied artwork. Gallery presentation omits the stamp | Hours, or on request |
| `Focus` | Snapshot: the task, session squares, the time the session ends in large digits when the payload gives it, and the next task in a card. Not a live countdown | Tens of minutes |
| `Agent Feed` | The newest agent or job event in a card, older ones as ruled rows | On new events, bounded rate |
| `Now Playing` | Snapshot `LAST PLAYED`: dithered album art, source, title, artist, album. No progress bar | Host renders on track change; the reader shows it on the next sleep |

All five layouts render for every supported orientation of the active profile. Every measure scales with the panel's short side, and landscape splits a layout into two columns. The host sets text in Noto Sans. The app uses the reader's own Ubuntu faces.

### Orientation

The physical dock may hold the reader in portrait or landscape. `Device.orientation` is `portrait`, `landscape-cw`, or `landscape-ccw`. The host composes at that logical size and rotates into `sleep_screen_size` only when the two sizes differ. Sleep-image presentation is confirmed on device before a new orientation is declared done.

### Inputs (always-on dock, Phase 2)

Until the Phase 2 `dessen` dock app exists, Phase 0–1 frames appear as the sleep image. The Phase 2 map comes from `inputs`, delivered as `dessen` taps, long presses, swipes, and physical keys:

| Profile inputs | Action |
| --- | --- |
| Up, Down, and side keys | Previous / next page of the local deck |
| Left, Right, and Confirm on a macropad | Move between its keys, and press one |
| Documented escape key or long-press | Return to reader |
| Frontlight control, if `has_frontlight` | Toggle frontlight |
| Touch, if present | Tap targets on the macropad or approval page; buttons remain sufficient |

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
| Screen GET | The same listener and port | The same bearer token on `/d/{device_id}/screen`, and on the same route with `?deck`, which answers `none` without a deck. `404` only after the token passes |
| Frame and screen GET methods | `GET` / `HEAD` only | Reject `POST`, `PUT`, `DELETE` |
| Plugin config | SD card `config.json` | Holds Funnel base URL and that device’s pull token |

Treat the token and the returned BMP as interceptable on untrusted Wi-Fi; see [the TLS trade-off](decisions.md#tls-trade-off). Revoke or rotate a leaked token for that device only, from the operator CLI.

Funnel responses for a bad or missing token return 401 with an empty body. The plugin keeps the previous `/sleep.bmp` when the download fails.

## Phase mapping

| Phase | Architecture slice |
| --- | --- |
| 0 | Rust Cargo workspace, three Step 0 hardware checks, all 11 starter profiles, Device registry, host renderer, per-device frame store, Funnel GET on 443, SD plugin `sleep.enter` on CrossPoint stable |
| 1 | Tailnet MCP + CLI on 8443 keyed by `device_id`, CLI-only device management, caller-supplied layout payloads, five sleep-snapshot layouts with `MMM DD · HH:MM` where the stamp applies, calibrated dither, status |
| 2 | Live dock, preferably a `dessen` `/plugins/` app; Funnel HTTPS pull; timer-wake, stay-awake, and 4-level grayscale drawing confirmed; phase closes only with a working live dock |
