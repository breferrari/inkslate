# UI/UX mockup

Agent-readable design specification for inkslate dock frames. GitHub shows these PNG previews directly. The interactive simulator is [`docs/mockup/index.html`](mockup/index.html) and opens from `file://` or any static server.

**Quick nav:** [Modes](#modes) · [Visual Previews](#visual-previews) · [Dithering & Panels](#dithering-panels) · [Multi-Device Rules](#multi-device-rules) · [MCP Mapping](#mcp-mapping) · [Interactive Simulator](#interactive-simulator)

Related documents: [architecture](architecture.md), [decisions](decisions.md), [hardware and firmware](hardware-and-firmware.md), [MVP spec](../specs/001-smart-dock-mvp/spec.md).

Layouts are composed on the host at the registered device’s profile size, then dithered with that unit’s perceptual gray levels. The served BMP uses the native palette. The device displays a finished BMP. Frames stay still.

Phases 0–1 render sleep-screen snapshots. Stock CrossPoint stable shows the latest frame on the same sleep that fetched it. Widget and status frames stamp `MMM DD · HH:MM`, for example `Dec 20 · 14:32`, from payload age `data_updated_at`. Snapshot `Command` shows that stamp once, not a live clock and not a second last-rendered time. Snapshot `Focus` shows the focus target and session summary plus that stamp, not a live Pomodoro countdown. Snapshot `Now Playing` is a `LAST PLAYED` card with the track plus that stamp. The reader pulls only on `sleep.enter`, so the panel shows the track from its last sleep. Gallery image frames omit the stamp. Those snapshots do not present an interactive button hint bar. Phase 2 prefers a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) `/plugins/` app. Live clocks and countdowns wait on the Phase 2 timer-wake, stay-awake, and grayscale checks.

The simulator can preview the live layout language, including a clock and a countdown. Phase 0–1 device delivery is snapshot mode: stamp `MMM DD · HH:MM`, no live seconds, and no live countdown. Use the simulator’s **Phase 1 snapshot** toggle to preview that delivery.

<a id="visual-previews"></a>

## Visual Previews

Captured from the simulator in Phase 1 snapshot mode at panel resolution with the SSD1677 palette and warm matte paper tint.

| Command | AI Art | Focus | Agent Feed | Now Playing |
| --- | --- | --- | --- | --- |
| <img src="mockup/previews/command-portrait.png" width="140" alt="Command snapshot, 480×800 portrait"> | <img src="mockup/previews/art-alps.png" width="140" alt="AI Art alpine ridge, 480×800 portrait"> | <img src="mockup/previews/focus-portrait.png" width="140" alt="Focus snapshot, 480×800 portrait"> | <img src="mockup/previews/agent-feed-portrait.png" width="140" alt="Agent Feed snapshot, 480×800 portrait"> | <img src="mockup/previews/media-snapshot.png" width="140" alt="Now Playing snapshot, 480×800 portrait"> |
| Phase 1 snapshot: `UP NEXT`, status feeds, and one `MMM DD · HH:MM` stamp. No live seconds | Full-bleed alpine ridge with caption | Phase 1 snapshot: focus target, session summary, and `MMM DD · HH:MM`. No live countdown | Newest push card highlighted, with the payload-age stamp | Phase 1 snapshot: `LAST PLAYED`, album art, title, artist, album, source badge, and `MMM DD · HH:MM`. No progress bar |

**Command, landscape snapshot**

<img src="mockup/previews/command-landscape.png" width="420" alt="Command snapshot, landscape composition">

Phase 1 landscape snapshot. The host composes this layout at the landscape size, then rotates it into the portrait sleep BMP.

**Now Playing, Phase 2 interactive preview**

<img src="mockup/previews/media-interactive.png" width="160" alt="Now Playing interactive preview with transport controls">

Phase 2 preview: the same track frame plus a transport strip. The sleep snapshot omits those controls.

**Phase 2 interactive previews**

Captured at 480×800 with the SSD1677 palette and warm matte paper tint. These are live-dock screens, not sleep snapshots.

| Agent Approvals | Macropad | Frame Deck |
| --- | --- | --- |
| <img src="mockup/previews/agent-approval.png" width="160" alt="Agent approval card, 480×800 portrait"> | <img src="mockup/previews/macropad.png" width="160" alt="Macropad key grid, 480×800 portrait"> | <img src="mockup/previews/frame-deck.png" width="160" alt="Local frame deck, 480×800 portrait"> |
| Pending merge decision with Approve, Diff, and Reject | 2×3 stateful keys, page `1 / 3` | Local deck card with tab strip and page-key footer |

<a id="modes"></a>

## Modes

Every mode renders in portrait and landscape for the active profile. Shared chrome:

1. Status bar: mode or product title, Tailnet/connection indicator, optional frontlight glyph, battery glyph.
2. 3 px status-bar underline.
3. Mode body.
4. Bottom hint bar, driven by `inputs`, on Phase 2 live-dock frames. Phase 0–1 sleep snapshots omit interactive hints. Widget and status frames show `MMM DD · HH:MM`.

### Command

Operator glance screen.

Phase 0–1 snapshot stack: status bar → `UP NEXT` highlighted card → `STATUS & FEEDS` three-row list → one stamp `MMM DD · HH:MM`. The large live clock and bottom hint bar belong to a later live-dock presentation, not to the sleep snapshot. The stamp is the only time on the snapshot.

Landscape snapshot: `UP NEXT` and the three feed rows occupy the frame. The status bar stays full width. The snapshot ends with one `MMM DD · HH:MM` stamp.

<details>
<summary>Command typography and structure</summary>

Typography scale on 480×800 portrait: status 16–18 px, card title 14 px uppercase, card body 20–22 px, feed rows 18 px, badges 12–13 px. Scale by `min(width, height) / 480`. The 72–88 px clock and 18–20 px date are Phase 2 live overlays, not Phase 1 snapshot type.

</details>

### AI Art

Full-bleed dithered artwork. Procedural scenes in the simulator: alpine ridge (`Alps`), Bauhaus geometric (`Bauhaus`), topographic contours (`Topo`).

Two presentations:

- Caption strip: artwork fills the panel above a short ink caption with scene name and a one-line credit.
- Gallery: pure artwork, no caption and no freshness stamp. Status chrome may be omitted so the image reaches the edges.

Landscape uses the same full-bleed crop, recentered for the wider frame.

### Focus

Distraction-free deep-work / Pomodoro screen.

Phase 0–1 snapshot stack: status bar → session summary `FOCUS SESSION 2 / 4` → focus target / current task title → progress summary → `MMM DD · HH:MM`. The oversized live countdown and pause / done hints belong to a later live-dock presentation.

Landscape snapshot: session summary and focus target on the left, task title and progress summary on the right, with `MMM DD · HH:MM`.

<details>
<summary>Focus typography</summary>

On 480×800 portrait: session label 16 px uppercase, task 24–28 px, hints 16 px. The 96–120 px timer is a Phase 2 live overlay, not Phase 1 snapshot type.

</details>

### Now Playing

Phase 1 sleep snapshot for the last played track. A host script or agent pushes the payload on track change. The reader pulls only on `sleep.enter` and shows that frame on the next sleep.

Phase 0–1 snapshot stack: status bar `LAST PLAYED` → dithered album art → title → artist → album → source badge (`Apple Music` or `Spotify`) → `MMM DD · HH:MM`. The snapshot has no progress bar and no `PLAYING` badge.

Phase 2 interactive preview keeps the progress bar and `PLAYING` state, and adds a transport strip (`⏮`, play/pause, `⏭`, like) with physical-key or touch hints.

### Agent Approvals

Phase 2 flagship macropad page. The host renders the pending decision. The reader only shows it and posts a signed action.

Portrait stack: status bar → eyebrow `AGENT APPROVAL · XCREW` → title → check and diff metadata → three tactile actions. `[1] Approve` is a solid ink primary. `[2] Diff` and `[3] Reject` are outlined. A quiet footer notes that the press is signed. Pressing a tile inverts it immediately. Approve settles on `Approved · Merged`. Reject settles on `Rejected`. Reset returns to the pending card.

Button-only readers show the same three actions as soft-key labels `1 Approve`, `2 Diff`, `3 Reject`.

### Macropad

Phase 2 declarative key grid. Header: `MACROPAD · DESK DECK`, page `1 / 3`, and a small context pill. Six tiles in a 2×3 grid on 480×800. Each tile has a keycap badge, a short label, and a state pill. `ON` is an inverted ink pill. `OFF`, `READY`, and `PASS` are outlined.

Example desk page: `Focus 25m`, `Deploy Staging`, `CI Status`, `Desk Lamp`, `In Call · DND`, `Next Track`. A press inverts the tile, then the state updates. Button-only readers keep the grid and add a soft-key hint so the physical keys stay first-class. Page keys move between macropad pages.

### Frame Deck

Phase 2A read-only deck. A top tab strip names the local frames: `Today`, `Agenda`, `Feed`, `Reading`, `Art`. The body is one host-rendered card, such as a daily brief or an agent and build feed. The footer is `◀ Prev`, `Select`, `Next ▶`. Prev and Next flip the local cards. No action is posted.

### Agent Feed

Latest MCP `dock_set_layout` cards for `agent_feed`. Each card shows a sender label, timestamp, and two-line summary.

Newest card is highlighted with a light gray fill and a 2.5 px border. Older cards use paper fill and a 1.5 px border. Portrait stacks three cards. Landscape uses a two-column card grid when width allows, otherwise the same stack with shorter cards.

## Visual language

CrossPoint Lyra-inspired, high-contrast e-ink:

| Token | Value | Role |
| --- | --- | --- |
| Paper | `#e8e6de` | Matte page base |
| Ink | `#1a1c1a` | Charcoal text, rules, and card borders |
| Mid fill | `#c8c6be` | Highlighted card fill after dither |
| Border | 1.5–3 px | Crisp rectangular rules |
| Status underline | 3 px | Full-width rule under the status bar |
| Corner radius | 6 px | Lyra card corners; keep the stroke hard |
| Header band | ~84 px on 480×800 | Scale with panel height |

<details>
<summary>Composition rules</summary>

- Prefer bold rectangular cards and solid fills.
- Keep type large enough to survive a full refresh.
- Scale Lyra metrics (header band, 3 px underline, row heights, 6 px radius) to the active profile. Do not treat 480×800 as universal.
- Soft drop-shadows, hairline gray-on-gray, and subtle gradients muddy 2-bit panels. Use ink, paper, and one mid fill.
- Default type stack for host composition: Noto Sans and Ubuntu. The simulator falls back to system sans-serif so it can open offline.

</details>

<a id="dithering-panels"></a>

## Dithering & Panels

UI and text frames use `BAYER_4X4` ordered dithering, quantized to `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. The served BMP still uses native levels `0/85/170/255`. Art may use the same ordered path in the simulator so every mode can be previewed on one pipeline.

```text
BAYER_4X4 = [
  [ 0,  8,  2, 10],
  [12,  4, 14,  6],
  [ 3, 11,  1,  9],
  [15,  7, 13,  5]
]
```

| Palette | Gray levels | Notes |
| --- | --- | --- |
| `SSD1677` on X4 Pro | `[0, 89, 204, 255]` | SDK measured table. Other SSD1677 boards use even spacing |
| `UC8179` on X4 Pro and X4 Classic | `[0, 60, 179, 255]` | Darker than SSD1677 |
| `UC8279` on X4 Pro and X4 Classic | `[0, 43, 125, 255]` | Darker mid-tones. Schedule periodic full refresh for ghosting mitigation |
| `UC8279C` on EEGO A4 | `[0, 87, 168, 255]` | SDK measured table |
| `SSD2677` on Onyx Picco | `[0, 92, 199, 255]` | SDK measured table, panel SE0400NQW47 |
| `1-bit fast` | `[0, 255]` | Optional high-contrast path for `Command` and `Focus` |

Defaults come from the Free-Ink SDK table. A per-unit override comes from photographing the four-band gray chart and running `gray_levels.py`. Unmeasured boards stay on even spacing until that measurement. Do not reuse one board’s levels as a silent default for another controller.

Frontlight preview (`paperTint`) is a host-side viewing aid only:

| Tint | Preview |
| --- | --- |
| `off` | Neutral paper `#e8e6de` |
| `warm` | Warmer paper, slightly amber |
| `cool` | Cooler paper, slightly blue-gray |

Omit frontlight indicators on profiles with `has_frontlight: false`.

<a id="multi-device-rules"></a>

## Multi-Device Rules

Compose to the active orientation size from `DeviceProfile.orientations`.

| Family | Portrait | Landscape | Example profiles |
| --- | --- | --- | --- |
| Standard CrossPoint 4.3" / 3.97" | 480×800 | 800×480 | Xteink X4, X4 Pro, X4C, Sticky, Paper Mono, Picco, Waveshare 3.97, OnePage |
| EEGO Reader A4 | 552×768 | 768×552 | `eego-a4` |
| Xteink X3 | 528×792 | 792×528 | `xteink-x3` |

The simulator switches between the standard 480×800 family and EEGO A4. The renderer must also accept 528×792 without hardcoded layout constants.

Hardware-adaptive chrome:

| Profile | Hint bar | Frontlight |
| --- | --- | --- |
| Touch (`inputs` includes touch) | Optional tap targets; buttons remain sufficient | Show warm/cool/off only if `has_frontlight` |
| Buttons-only | `◀ PREV`, `MODE`, `NEXT ▶` | Omit frontlight indicators |

Missing RTC omits the large clock source label and falls back to host time. Missing battery/`power_detect` omits the battery glyph.

<a id="mcp-mapping"></a>

## MCP Mapping

| Tool | Modes | Role |
| --- | --- | --- |
| `dock_set_layout` | `Command`, `Focus`, `Agent Feed`, `Now Playing` | Persist a caller-supplied layout payload, dither, and store that device’s BMP |
| `dock_set_image` | `AI Art` and raw images | Accept `file_path` or `image_base64`, plus presentation, caption, title, and `show_stamp` in one call. `show_stamp` defaults to false |
| `dock_playlist` | Layout modes, plus stored images | Ordered rotation for that device. A host scheduler tick renders the next item into the frame slot |
| `dock_status` | All | Report device id, profile id, layout, orientation, panel variant, hash, last render, last device pull |
| `dock_list_devices` | All | Read-only device list. No pull tokens |

Every tool takes an optional `device_id` and defaults to the primary registered device. Unknown ids are rejected. Callers do not need to know `profile_id` or the panel chip. Tools do not assume X4 Pro geometry. Device add, list, set-primary, remove, and token rotation are CLI-only. Layout content and images come from the caller. The daemon does not fetch or generate external sources. A reader frame GET does not advance the playlist.

<a id="interactive-simulator"></a>

## Interactive Simulator

[`docs/mockup/index.html`](mockup/index.html) is a zero-dependency HTML/CSS/JS page. GitHub’s repository viewer shows the HTML source; clone the repo or open the file locally to run it.

<details>
<summary>Simulator controls</summary>

- Device profile and resolution: 480×800 standard CrossPoint, 552×768 EEGO A4
- Orientation: Portrait / Landscape
- Mode tabs: Command, AI Art, Focus, Agent Feed, Now Playing, Agent Approvals, Macropad, Frame Deck
- Approval, macropad, and frame-deck screens invert the pressed tile, then update state. Frame-deck Prev and Next flip local cards
- Phase 1 snapshot toggle: stamp `MMM DD · HH:MM`, no live seconds or countdown
- Art scene: Alps, Bauhaus, Topo
- Panel: SSD1677, UC8279, UC8179, 1-Bit Fast
- Real Canvas 2D `BAYER_4X4` ordered dithering
- `paperTint`: warm / cool / off
- Input mode: Touch vs Buttons-only
- Simulated e-ink full-refresh flash

</details>

Demo content is generic open-source operations data (`inkslate-host`, `ci-runner`, `release-watch`).

Preview captures accept query parameters such as `?capture=1&mode=command&orientation=portrait&panel=SSD1677&tint=warm`.
