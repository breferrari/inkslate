# MVP frame layouts, as first built

The sleep-frame layouts the host rendered until 2026-12-21, from [the MVP spec](../specs/001-smart-dock-mvp/spec.md). This is a record of the earlier look. The host no longer draws Command, Focus, Agent Feed, or Now Playing this way. Image frames, the placeholder's content, the palette, and the BMP format are unchanged. The design that replaced it, for the sleep frame and the dock app alike, is in [the UI/UX mockup](ui-ux-mockup.md) and [spec 003](../specs/003-one-design/spec.md).

The interactive simulator no longer draws these layouts. The previews below were captured before it changed. The Phase 2 sections describe pages that were designed and never built.

Panel palettes, dithering, the multi-device rules, and the MCP mapping are in [the UI/UX mockup](ui-ux-mockup.md#dithering-panels). They apply to these layouts unchanged.

<a id="visual-previews"></a>

## Visual Previews

Captured from an earlier version of the simulator, in its Phase 1 snapshot mode, at panel resolution with the SSD1677 palette and warm matte paper tint.

<p>
<img src="mockup/previews/mvp/command-portrait.png" width="19%" alt="Command snapshot on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/art-alps.png" width="19%" alt="AI Art alpine ridge on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/focus-portrait.png" width="19%" alt="Focus snapshot on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/agent-feed-portrait.png" width="19%" alt="Agent Feed snapshot on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/media-snapshot.png" width="19%" alt="Now Playing snapshot on a 480×800 e-ink panel">
</p>

Left to right:

1. **Command.** The `UP NEXT` headline, three status rows, and one `MMM DD · HH:MM` stamp. No live seconds.
2. **AI Art.** Full-bleed alpine ridge with a caption.
3. **Focus.** Focus target, session count, next task, and the stamp. No live countdown.
4. **Agent Feed.** The newest card highlighted, with the payload-age stamp.
5. **Now Playing.** A `LAST PLAYED` card: album art, source, title, artist, album, and the stamp. No progress bar.

**Command, landscape snapshot**

<img src="mockup/previews/mvp/command-landscape.png" width="420" alt="Command snapshot, landscape composition">

Phase 1 landscape snapshot. The host composes this layout at the landscape size, then rotates it into the portrait sleep BMP.

**Other landscape layouts**

<p>
<img src="mockup/previews/mvp/agent-feed-landscape.png" width="32%" alt="Agent Feed snapshot, landscape">
<img src="mockup/previews/mvp/media-landscape.png" width="32%" alt="Now Playing snapshot, landscape">
<img src="mockup/previews/mvp/approval-landscape.png" width="32%" alt="Agent approval page, landscape">
</p>

Left to right: Agent Feed, Now Playing, and Agent Approvals.

**Now Playing, Phase 2 interactive preview**

<img src="mockup/previews/mvp/media-interactive.png" width="160" alt="Now Playing interactive preview with transport controls">

Phase 2 preview: the same track frame plus a transport strip. The sleep snapshot omits those controls.

**Phase 2 interactive previews**

Captured at 480×800 with the SSD1677 palette and warm matte paper tint. These are live-dock screens, not sleep snapshots.

<p>
<img src="mockup/previews/mvp/agent-approval.png" width="24%" alt="Agent approval page on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/macropad.png" width="24%" alt="Macropad key grid on a 480×800 e-ink panel">
<img src="mockup/previews/mvp/frame-deck.png" width="24%" alt="Local frame deck on a 480×800 e-ink panel">
</p>

Left to right:

1. **Agent Approvals.** A pending merge decision with Approve, Diff, and Reject.
2. **Macropad.** Six stateful keys in a 2×3 grid, page `1 / 3`.
3. **Frame Deck.** A local deck card with a tab strip and a page-key footer.

<a id="modes"></a>

## Modes

Every mode renders in portrait and landscape for the active profile. Shared chrome:

1. Status bar: the screen title and the battery. Connection state, frontlight state, and other diagnostics stay off the frame.
2. 3 px status-bar underline.
3. Mode body.
4. Bottom hint bar, driven by `inputs`, on Phase 2 live-dock frames. Phase 0–1 sleep snapshots omit interactive hints. Widget and status frames show `MMM DD · HH:MM`.

### Command

Operator glance screen.

Phase 0–1 snapshot stack: status bar → `UP NEXT` headline with its time → three status rows, each with a name, one detail line, and an inverted badge → one stamp `MMM DD · HH:MM`. The headline is the one thing to read from across the desk. The large live clock and bottom hint bar belong to a later live-dock presentation, not to the sleep snapshot. The stamp is the only time on the snapshot.

Landscape snapshot: the `UP NEXT` headline and the stamp fill the left column, and the three status rows fill the right. The status bar stays full width.

<details>
<summary>Command typography and structure</summary>

On 480×800 portrait: headline up to 54 px, its time 30 px, row names 26 px, row details 20 px, badges 18 px, labels 16 px uppercase. The 124 px clock and 22 px date are Phase 2 live overlays, not Phase 1 snapshot type. The full scale is in [Visual language](#visual-language).

</details>

### AI Art

Full-bleed dithered artwork. Procedural scenes in the simulator: alpine ridge (`Alps`), Bauhaus geometric (`Bauhaus`), topographic contours (`Topo`).

Two presentations:

- Caption strip: artwork fills the panel above a short ink caption with scene name and a one-line credit.
- Gallery: pure artwork, no caption and no freshness stamp. Status chrome may be omitted so the image reaches the edges.

Landscape uses the same full-bleed crop, recentered for the wider frame.

### Focus

Distraction-free deep-work / Pomodoro screen.

Phase 0–1 snapshot stack: status bar → label `FOCUS SESSION` → focus target as the headline → four session squares with `2 of 4` → next task → `MMM DD · HH:MM`. The block is centred vertically. The oversized live countdown and pause / done hints belong to a later live-dock presentation.

Landscape snapshot: the same block at the wider size, with the headline on one line.

<details>
<summary>Focus typography</summary>

On 480×800 portrait: label 16 px uppercase, focus target 56 px, session count 28 px, next task 22 px. The 156 px timer is a Phase 2 live overlay, not Phase 1 snapshot type.

</details>

### Now Playing

Phase 1 sleep snapshot for the last played track. A host script or agent pushes the payload on track change. The reader pulls only on `sleep.enter` and shows that frame on the next sleep.

Phase 0–1 snapshot stack: status bar `LAST PLAYED` → dithered album art → title → artist → album → source badge (`Apple Music` or `Spotify`) → `MMM DD · HH:MM`. The snapshot has no progress bar and no `PLAYING` badge.

Phase 2 interactive preview keeps the progress bar and `PLAYING` state, and adds a transport strip (`⏮`, play/pause, `⏭`, like) with physical-key or touch hints.

### Agent Approvals

Phase 2 flagship macropad page. The host renders the pending decision. The reader only shows it and posts a signed action.

Portrait stack: status bar → label naming the agent that asks → the question as the headline → check and diff rows → three actions. `Approve` is a solid ink primary. `Diff` and `Reject` are outlined. Landscape puts the question and rows on the left and the three actions on the right. Pressing a button inverts it immediately. Approve settles on `Approved · Merged`. Reject settles on `Rejected`. Reset returns to the pending card. The frame carries no text about signing; that is the action channel’s job, not the owner’s.

Button-only readers show the key number `1`, `2`, or `3` at the left of each action.

### Macropad

Phase 2 declarative key grid. The status bar names the page. Six tiles in a 2×3 grid on 480×800, or 3×2 in landscape. Each tile has a key number, a state pill, a line icon, and a 24 px label. A tile that is on takes the light gray fill and an inverted `ON` pill. `OFF`, `READY`, and `PASS` are outlined. The footer shows the page name, page dots, and `1 / 3`.

Example desk page: `Focus 25m` (timer), `Deploy Staging` (upload), `CI Status` (check), `Desk Lamp` (bulb), `In Call · DND` (barred circle), `Next Track` (skip). A press inverts the tile, then the state updates. Button-only readers keep the grid, and the footer shows page-key hints. Page keys move between macropad pages.

### Frame Deck

Phase 2A read-only deck. A top tab strip names the local frames: `Today`, `Agenda`, `Feed`, `Reading`, `Art`. The body is one host-rendered card: a label, a headline, and up to three 30 px lines separated by light rules. The footer is `◀ Prev`, `Select`, `Next ▶`. Prev and Next flip the local cards. No action is posted.

### Agent Feed

Latest MCP `dock_set_layout` cards for `agent_feed`. Each card shows a sender, a time, and a summary wrapped at 26 px.

The newest card takes the light gray fill. Older cards sit on paper, separated by a light rule. Portrait stacks three cards. Landscape gives the newest card the left half and stacks the two older cards on the right.

## Visual language

CrossPoint Lyra-inspired, high-contrast e-ink. Every interface element uses one of the four native gray levels, so flat areas stay flat on the panel.

| Token | Native level | Role |
| --- | --- | --- |
| Paper | 3 (`255`) | Page base. Never dithered |
| Ink | 0 (`0`) | Headlines, body text, strong rules, primary buttons, badges |
| Dark gray | 1 (`85`) | Secondary text: labels, detail lines, the stamp |
| Light gray | 2 (`170`) | Dividers, and at most one highlight fill per screen |
| Strong rule | 3 px ink | Status underline, footer rule, button outlines |
| Divider | 2 px light gray | Between rows |
| Status band | 48 px on 480×800 | Scale with the short side |

Type scale on a 480 px short side. Scale by `min(width, height) / 480`.

| Step | Size | Use |
| --- | --- | --- |
| Display | 108–156 px bold | Phase 2 live clock and timer |
| Headline | 48–56 px bold | The one thing each screen says |
| Title | 24–40 px bold | Row names, track title, tile labels |
| Body | 20–30 px | Details, summaries, deck lines |
| Label | 16–20 px bold uppercase | Section labels, status bar, hints |
| Floor | 15 px | State pills only |

<details>
<summary>Why these sizes</summary>

A dock is read from across a desk, not held like a book. Reading stays fluent while the x-height subtends about 0.2° or more ([Legge and Bigelow, 2011](https://legge.dl8.umn.edu/sites/legge.psych.umn.edu/files/2020-08/Legge%20Bigelow%202011%20Does%20size%20matter%20for%20reading%3F%20A%20review%20of%20findings%20from%20vision%20science%20and%20typography.pdf)). Angle in degrees is about 57.3 × size ÷ distance. On the 219 PPI reference panel with Noto Sans:

| Distance | Smallest fluent size |
| --- | --- |
| 40 cm, leaning in | about 22 px |
| 60 cm, arm’s length | about 34 px |
| 80 cm, across the desk | about 45 px |

So the headline reads from anywhere at the desk, titles read at arm’s length, and body text is for a closer look. Labels are orientation aids and never carry the message. These figures are derived, not measured on a panel; Step 0 should confirm them.

</details>

<details>
<summary>Composition rules</summary>

- One headline per screen. Everything else supports it.
- Flat levels only. Dither images, never text, fills, or the page. Dithered flats lose contrast and add texture that ghosts ([Microchip ePaper guidance](https://developerhelp.microchip.com/xwiki/bin/view/software-tools/mgs/dev-kits/epd-ug/fundamentals/)).
- Text on a light gray fill is always ink. Native level 2 is much darker on some panels, for example 125 on UC8279.
- In 1-bit mode, dark gray becomes ink, light gray dividers become ink, and the highlight fill becomes an outline.
- Fill the frame. Centre a short block vertically or let rows share the height. Do not pack content at the top.
- Nothing on the frame is written for a developer. Transport, signing, and host names stay in the docs.
- Fixed positions for repeated elements, so any ghosting stays local.
- Default type stack for host composition: Noto Sans and Ubuntu. The simulator falls back to system sans-serif so it can open offline.

</details>
