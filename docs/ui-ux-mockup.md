# UI/UX mockup

Agent-readable design specification for the inkslate dock. GitHub shows these PNG previews directly. [Run the interactive simulator](https://html-preview.github.io/?url=https://raw.githubusercontent.com/breferrari/inkslate/refs/heads/main/docs/mockup/index.html) to try every mode.

**Quick nav:** [Two faces](#two-faces) · [Visual Previews](#visual-previews) · [Modes](#modes) · [Visual language](#visual-language) · [Dithering & Panels](#dithering-panels) · [Multi-Device Rules](#multi-device-rules) · [MCP Mapping](#mcp-mapping) · [Interactive Simulator](#interactive-simulator)

Related documents: [architecture](architecture.md), [decisions](decisions.md), [hardware and firmware](hardware-and-firmware.md), [MVP spec](../specs/001-smart-dock-mvp/spec.md), [live dock spec](../specs/002-live-dock/spec.md), [one design spec](../specs/003-one-design/spec.md), [MVP frame layouts](frame-layouts-mvp.md).

> **Status, 2026-12-22.** This document and the simulator show one design for both faces of the dock. Both renderers draw its four layouts: Command, Focus, Agent Feed, and Now Playing. The app in [`apps/dock/`](../apps/dock) draws them from the host's description, and the host renders the same screens as sleep frames. The app was checked on an X4 Pro in dark mode. The owner then compared each layout awake and asleep on that reader and accepted all four. Agent Approvals is built on both sides by [spec 004](../specs/004-agent-approvals/spec.md), and the owner approved and rejected requests with it on an X4 Pro on 2026-12-21. The cover and the transport buttons of Now Playing are built by [spec 007](../specs/007-now-playing/spec.md), and have run in the emulator only. Not built on either side: new-item marks. Macropad is built on both sides by [spec 006](../specs/006-macropad/spec.md), and has run in the emulator only. Frame Deck is built on both sides in a plainer form, by [spec 005](../specs/005-frame-deck/spec.md), and has run in the emulator only. A pill is drawn outlined only, because no payload says a feed needs a look. Command is built without the digits and the `THEN` line shown below: its card is labelled `NEXT` and holds the event in words. Its requirements are in [spec 003](../specs/003-one-design/spec.md). The look it replaced is in [MVP frame layouts](frame-layouts-mvp.md).

<a id="two-faces"></a>

## Two faces

One design, two renderers.

| Face | Drawn by | When | Read from | Can it change by itself |
| --- | --- | --- | --- | --- |
| Dock app | The reader, with its own toolkit | While the reader is awake | Arm's length, and touched | No. It redraws only when it is touched |
| Sleep frame | The host, as a BMP | While the reader sleeps | Across the desk | No. It changes only when the reader sleeps again |

The reader cannot keep itself awake: an idle app sleeps after ten minutes. So the sleep frame is what a docked reader shows most of the day, and the app is what it shows while someone is using it. Both use the same layout, so falling asleep looks like the screen settling, not like a different product.

The design uses only what the reader's toolkit draws, because the app is the stricter of the two renderers: three fixed faces that do not scale with the panel, ink and paper, shapes, pictures dithered to 1 bit, and seven-segment digits at any size. The host can draw all of that too.

Rules both faces share:

- **Nothing goes stale by itself.** Neither face has a timer. Focus shows when the session ends, not a countdown. Now Playing shows a track, not an elapsed bar.
- **Every screen says how old it is.** The right corner of the band reads `as of 13:42`. It never shows a bare time, which would read as a clock.
- **Each screen answers one question.** See [Modes](#modes).
- **No character the reader's face may lack.** No middle dot and no ellipsis character.

Rules for the dock app:

- **Every tap is answered in one place.** A tap away from a control asks the host again. The corner turns to `Asking...`, then to the new time, whether or not the screen changed. When the host does not answer, the screen stays and the corner inverts to `No host, as of 13:42`.
- **An action does not pretend to have worked.** A pressed control reads `Sent...` until the host answers, and changes nothing if it does not. The reader drops input while a request is out.
- **What cannot be undone takes two taps.** Approve turns into `Tap again to approve`. A tap anywhere else cancels.
- **Controls sit low and large.** Buttons are 88 px tall at the bottom of the panel, where a thumb lands and a docked reader does not tip. The main one is filled.
- **Readers with keys only** get a second outline on the focused control and one line that names the keys.

Rules for the sleep frame. It may stand for hours or days:

- **It is dated.** The corner reads `as of Dec 21, 13:42`.
- **It claims nothing is happening now.** Now Playing becomes `LAST PLAYED`. Agent Feed has no new-item marks. Command's feed list is headed `when it slept`.
- **It has no controls.** A waiting approval becomes `WAITING`, with `Wake the reader to answer`.
- **Macropad has nothing to say asleep,** so the sleep frame stays what it was before the keys were set.
- **A picture is the one frame that is never wrong.** It is the default face for a long sleep.

<a id="visual-previews"></a>

## Visual Previews

Captured from the simulator at panel resolution with the SSD1677 palette and warm matte paper tint.

**Sleep frames**

<p>
<img src="mockup/previews/command-portrait.png" width="19%" alt="Command sleep frame on a 480×800 e-ink panel">
<img src="mockup/previews/art-alps.png" width="19%" alt="AI Art alpine ridge on a 480×800 e-ink panel">
<img src="mockup/previews/focus-portrait.png" width="19%" alt="Focus sleep frame on a 480×800 e-ink panel">
<img src="mockup/previews/agent-feed-portrait.png" width="19%" alt="Agent Feed sleep frame on a 480×800 e-ink panel">
<img src="mockup/previews/media-snapshot.png" width="19%" alt="Last Played sleep frame on a 480×800 e-ink panel">
</p>

Left to right: Command, AI Art, Focus, Agent Feed, and Now Playing as `LAST PLAYED`. Each carries the dated corner, except the picture.

**Dock app**

<p>
<img src="mockup/previews/dock-command.png" width="13.5%" alt="Command in the dock app">
<img src="mockup/previews/dock-focus.png" width="13.5%" alt="Focus in the dock app">
<img src="mockup/previews/dock-agent-feed.png" width="13.5%" alt="Agent Feed in the dock app, with new-item marks">
<img src="mockup/previews/media-interactive.png" width="13.5%" alt="Now Playing in the dock app, with transport buttons">
<img src="mockup/previews/agent-approval.png" width="13.5%" alt="Agent approval page in the dock app">
<img src="mockup/previews/macropad.png" width="13.5%" alt="Macropad key grid in the dock app">
<img src="mockup/previews/frame-deck.png" width="13.5%" alt="Frame deck in the dock app">
</p>

Left to right: Command, Focus, Agent Feed with its new-item marks, Now Playing with transport buttons, Agent Approvals, Macropad, and Frame Deck. Agent Approvals is built. Macropad is built by [spec 006](../specs/006-macropad/spec.md). The transport buttons are built by [spec 007](../specs/007-now-playing/spec.md). Frame Deck is [spec 005](../specs/005-frame-deck/spec.md), built in a plainer form.

**Landscape**

<p>
<img src="mockup/previews/command-landscape.png" width="24%" alt="Command sleep frame, landscape">
<img src="mockup/previews/agent-feed-landscape.png" width="24%" alt="Agent Feed sleep frame, landscape">
<img src="mockup/previews/media-landscape.png" width="24%" alt="Last Played sleep frame, landscape">
<img src="mockup/previews/approval-landscape.png" width="24%" alt="Agent approval page in the dock app, landscape">
</p>

Left to right: Command, Agent Feed, and Now Playing as sleep frames, then Agent Approvals in the dock app.

<a id="modes"></a>

## Modes

Every mode draws in portrait and landscape for the active profile. Shared structure:

1. **Band.** 44 px of ink across the top: the mode's name in bold paper on the left, the age of the screen on the right.
2. **Body.** A 20 px margin. At most one outlined card, with its label set into the corner.
3. **Controls,** in the dock app only, at the bottom.

### Command

*What is next, and does anything need me?*

An `UP NEXT` card holds the next event's time in digits, its name in bold, and its length. A `THEN` line under it names the event after. Below, `FEEDS` lists each feed as one row: a bold name, a small detail, and a pill. The header's right side sums them up: `All quiet`, or `2 need a look`.

Landscape puts the card on the left and the feeds on the right.

### AI Art

A host picture, edge to edge. Procedural scenes in the simulator: alpine ridge (`Alps`), Bauhaus geometric (`Bauhaus`), topographic contours (`Topo`).

Two presentations:

- Caption strip: the picture fills the panel above a 40 px strip with its name.
- Gallery: the picture alone.

The dock app draws it dithered to 1 bit. The sleep frame uses the panel's gray levels.

### Focus

*What am I doing, and until when?*

Top: the task in bold, with four session squares. A filled square is done, a square with a paper centre is the current one, an outline is still to come. Middle: `ENDS AT` and the end time in digits as wide as the panel allows, with the start time small on the right. Bottom: `NEXT` and the task after this one.

The end time stays true for as long as the screen stands. A countdown or a percentage would not.

### Now Playing

*What is playing?*

The cover, a small host picture, then the track in bold, the artist, and the album with the source. The dock app adds a `PLAYING` or `PAUSED` pill and three buttons: `Prev`, `Pause` or `Play`, and `Next`. There is no elapsed bar.

The sleep frame is `LAST PLAYED`: the cover and the three lines, no pill, no buttons.

Landscape puts the cover on the left.

As built, it differs from the capture in three ways. The buttons are the Macropad's keys: actions the operator added, up to three, which the payload names. The middle one always reads `Play / Pause`, and the pill says which it is. The source is on a line of its own above the track. A page without artwork has no cover, and one without keys has no buttons.

### Agent Approvals

*One question, what it touches, and the answer under a thumb.*

A card names who asks and when, with the question in bold and one line of context. Three facts follow as ruled rows: branch, checks, and files changed. `CHANGE` shows the file and the lines removed and added, so the decision needs no second screen. `Reject` and `Approve` sit at the bottom, with `Approve` filled and twice as wide.

Approving takes two taps. After an answer the screen says `APPROVED` or `REJECTED`, what was decided, and when the host took it.

The sleep frame is `WAITING`: the same request, with `Wake the reader to answer` in place of the buttons.

As built, it differs from the capture in four ways. A request carries at most three facts and three change lines, with no file name row. The buttons are capsules that share the row equally, not with `Approve` twice as wide. The button in focus has a ring around it, and an armed one reads `Tap again`. The answered screen says `Approved at 19:16` under the question, and is shown once: the next refresh returns to the layout underneath. On a page that fails its check, and on a reader without a secret, the buttons are disabled: the same capsule in a dotted grey outline, with no fill. The owner asked for the shape to stay and something else to say disabled.

### Macropad

Six tiles in a 2×3 grid on 480×800, or 3×2 in landscape. Each has a bold label. A tile that is on is solid ink, the clearest state an e-ink panel can show. A tile shows a word only when it has a state worth one: `ON`, `OFF`, `PASS`, `QUEUED`. A key that only fires shows none.

A pressed tile reads `Sending...` until the host answers. A tile that takes two taps reads `Tap again` after the first. The keys are 160 px high, so a full grid ends above the bottom of a tall panel.

Example desk page: `Focus 25m`, `Deploy Staging`, `CI Status`, `Desk Lamp`, `In Call, DND`, `Next Track`.

The tiles are plain because the app has almost no memory to spare. Key numbers and icons are a trade against that memory, not a decision against them.

### Frame Deck

One page of a deck in a card: its label in the corner, `1 of 5` opposite, a bold title, and up to three ruled lines. `Prev` and `Next` sit at the bottom with page dots between them. The sleep frame keeps the card and the dots.

[Spec 005](../specs/005-frame-deck/spec.md) builds something plainer. A page is one of the layouts, with its name and place in the band, such as `CI 2/4`, and the date its content was set in the corner. There is no `Prev`, no `Next`, and no row of dots: keys and swipes up and down flip. The deck does not change the sleep frame.

### Agent Feed

*What happened since I last looked?*

The newest message sits in the card, with its sender as the corner label and its time opposite. Older messages are ruled rows: bold sender, time, and a summary of up to three lines.

The dock app keeps the last screen it showed, so it marks what was not there with a dot and says `2 new since 21:20`. The sleep frame has no marks: the host cannot know what was seen.

<a id="visual-language"></a>

## Visual language

High-contrast e-ink, built from what the reader's toolkit draws.

| Element | Drawn as | Role |
| --- | --- | --- |
| Paper | White | Page base |
| Ink | Black | Text, rules, the band, filled controls |
| Band | 44 px of ink, text in paper | Names the screen and its age |
| Card | 3 px outline, label inverted in the corner | The one highlighted block on a screen |
| Rule | 1 px ink | Between rows |
| Pill | 26 px capsule | Filled means look at this. Outlined means fine |
| Digits | Seven-segment, from filled rectangles | The number a screen is about |
| Button | 88 px tall capsule | Filled for the main action, outlined otherwise |
| Picture | Host-rendered, dithered | Art and covers only |

There are no gray fills in the interface. A dither behind text ghosts on the panel and reads badly in the reader's dark mode.

Type. The faces belong to the reader's firmware and do not scale with the panel:

| Face | Size in the simulator | Use |
| --- | --- | --- |
| Small | 15 px | Labels, details, the corner of the band |
| Body | 21 px | Text. Bold for names and anything that leads a row |
| Title | 21 px or 38 px | A screen's main line of text |

An X4 Pro drew the title face at body size on 2026-12-21. The `dsn` test runner draws it large. The design reads well either way, and the simulator's `Title face` switch shows both. The simulator's typeface is a stand-in for the reader's.

Hierarchy therefore comes from the inverted band, digits, bold, the card, and position. It does not come from type size.

<details>
<summary>Composition rules</summary>

- One card per screen. Everything else supports it.
- Left-align to the 20 px margin. Digits too: a leading 1 is pulled back to it.
- Repeated elements keep fixed positions, so any ghosting stays local.
- Text never sits on a dither.
- In the reader's dark mode the firmware inverts the interface. Pictures are not inverted.
- Nothing on the screen is written for a developer. Transport, signing, and host names stay in the docs.

</details>

<a id="dithering-panels"></a>

## Dithering & Panels

This section is about the sleep frame, which the host serves as a BMP. The dock app draws ink and paper only, and its pictures are 1-bit BMPs the host dithered.

Images use `BAYER_4X4` ordered dithering in the simulator, quantized to `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. Text, rules, and fills skip dithering and map straight to the native level. The served BMP uses native levels `0/85/170/255` either way.

```text
BAYER_4X4 = [
  [ 0,  8,  2, 10],
  [12,  4, 14,  6],
  [ 3, 11,  1,  9],
  [15,  7, 13,  5]
]
```

Per-panel gray levels are listed once, in [hardware and firmware](hardware-and-firmware.md#gray-levels). The optional `1-bit fast` path uses `[0, 255]` for `Command` and `Focus`.

Unmeasured boards stay on even spacing. Do not reuse one board’s levels as a silent default for another controller.

Frontlight preview (`paperTint`) is a host-side viewing aid only:

| Tint | Preview |
| --- | --- |
| `off` | Neutral paper `#e8e6de` |
| `warm` | Warmer paper, slightly amber |
| `cool` | Cooler paper, slightly blue-gray |

Frames carry no frontlight indicator.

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

| Profile | Dock app input |
| --- | --- |
| Touch (`inputs` includes touch) | Tap a control to act. Tap anywhere else to ask the host again |
| Buttons-only | The focused control carries a second outline. One line names the keys |

Missing RTC omits the large clock source label and falls back to host time. Missing battery/`power_detect` omits the battery glyph.

<a id="mcp-mapping"></a>

## MCP Mapping

| Tool | Modes | Role |
| --- | --- | --- |
| `dock_set_layout` | `Command`, `Focus`, `Agent Feed`, `Now Playing` | Persist a caller-supplied layout payload, dither, and store that device’s BMP |
| `dock_set_image` | `AI Art` and raw images | Accept `file_path` or `image_base64`, plus presentation, caption, title, and `show_stamp` in one call. `show_stamp` defaults to false |
| `dock_playlist` | Layout modes, plus stored images | Ordered rotation for that device. A host scheduler tick renders the next item into the frame slot |
| `dock_deck` | `Command`, `Focus`, `Agent Feed`, `Now Playing` | Read, replace, or clear the one to eight pages that follow the reader's screen in the app |
| `dock_macropad` | `Macropad` | Read, replace, or clear a reader's one to six keys, and set what actions say. It cannot add an action or read its command |
| `dock_status` | All | Report device id, profile id, layout, orientation, panel variant, hash, last render, last device pull, and the number of deck pages |
| `dock_list_devices` | All | Read-only device list. No pull tokens |

Every tool takes an optional `device_id` and defaults to the primary registered device. Unknown ids are rejected. Callers do not need to know `profile_id` or the panel chip. Tools do not assume X4 Pro geometry. Device add, list, set-primary, remove, and token rotation are CLI-only. Layout content and images come from the caller. The daemon does not fetch or generate external sources. A reader frame GET does not advance the playlist.

<a id="interactive-simulator"></a>

## Interactive Simulator

[`docs/mockup/index.html`](mockup/index.html) is a zero-dependency HTML/CSS/JS page. [Run it in your browser](https://html-preview.github.io/?url=https://raw.githubusercontent.com/breferrari/inkslate/refs/heads/main/docs/mockup/index.html), or clone the repo and open the file locally. GitHub’s repository viewer shows only the HTML source.

<details>
<summary>Simulator controls</summary>

- Device profile and resolution: 480×800 standard CrossPoint, 552×768 EEGO A4
- Orientation: Portrait / Landscape
- Mode tabs: Command, AI Art, Focus, Agent Feed, Now Playing, Agent Approvals, Macropad, Frame Deck
- Drawn by: Dock app or Sleep frame
- Title face: at body size, or large
- Reader dark mode, and Host away, for the dock app
- In the dock app a pressed control reads `Sent...`, then updates. A tap anywhere else asks the host again
- Art scene: Alps, Bauhaus, Topo
- Panel: SSD1677, UC8279, UC8179, 1-Bit Fast
- Ink and paper for the interface, and Canvas 2D `BAYER_4X4` ordered dithering for pictures
- `paperTint`: warm / cool / off
- Input mode: Touch vs Buttons-only
- Simulated e-ink full-refresh flash

</details>

Demo content is generic open-source operations data (`inkslate-host`, `ci-runner`, `release-watch`).

Preview captures accept query parameters such as `?capture=1&renderer=host&mode=command&orientation=portrait&panel=SSD1677&tint=warm`. `renderer` is `dock` or `host`. `title=large`, `dark=1`, `away=1`, `armed=1`, and `pending=<control>` set the dock app's states.
