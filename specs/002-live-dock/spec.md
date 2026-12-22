# Feature Specification: Live Dock

**Feature Branch**: `002-live-dock`  
**Created**: 2026-12-21  
**Status**: Draft. Blocked on the open questions below and on the MVP in [`001-smart-dock-mvp`](../001-smart-dock-mvp/spec.md).  
**Input**: Phase 2 of the inkslate roadmap — a live dock on the reader with a local frame deck, a declarative macropad, and a hardened action channel, while the host keeps rendering every frame.

## Why this phasing?

See [`docs/decisions.md`](../../docs/decisions.md#interactive-dock-primitives) and [`ROADMAP.md`](../../ROADMAP.md). Phases 0–1 deliver sleep snapshots on stock CrossPoint. This spec adds the device behavior that a sleep snapshot cannot give: staying on screen, flipping pages locally, and sending a press back to the host.

## Current status

[`plan.md`](./plan.md) and [`tasks.md`](./tasks.md) cover a first increment, described screens. It is built, and it drew all four layouts on a reader on 2026-12-21. How those screens look, and how the app answers a tap, is now the subject of [`003-one-design`](../003-one-design/spec.md). The action channel and Agent Approvals were built by [`004-agent-approvals`](../004-agent-approvals/spec.md), which answers open questions 5, 6, 8 to 13 for that page and amends FR-008. The deck, User Story 2, is the subject of [`005-frame-deck`](../005-frame-deck/spec.md), which answers questions 7 and 13 for it. Its host side is built and its app side is not. The rest of this spec waits on the open questions that are still unanswered. The runtime contract and its reasoning live in [`docs/architecture.md`](../../docs/architecture.md#phase-2-device-runtime--dessen-app). This spec states what the feature must do and how to tell that it does.

## Problem statement

A Phase 1 dock changes only when the reader goes to sleep, and it cannot be touched. The owner cannot flip from the daily brief to the agenda, and cannot answer an agent that is waiting for approval.

Phase 2 keeps the reader on the dock screen and adds two primitives on top of the same host renderer:

1. **Local Frame Deck.** The host pre-renders a short deck of read-only frames. The reader stores them and flips between them with no network round-trip.
2. **Declarative Macropad.** The host renders a grid of labeled, stateful keys and the action map for that page. A press goes back to the host on a separate, signed action channel. Agent Approvals is the first page.

The device app draws host frames and handles input. It does not compose layouts.

## User scenarios and testing

### User Story 1 — The dock stays on screen (Priority: P1)

The owner docks the reader and starts the dock app. The current host frame appears and stays visible. It updates when the host has a newer frame, without the owner putting the reader to sleep.

**Why this priority**: Every other Phase 2 behavior depends on an app that can fetch, verify, and draw a host frame.

**Independent test**: Start the app, change the layout from the CLI, and see the new frame on the reader without touching it.

**Acceptance scenarios**:

1. **Given** a registered device with a rendered frame, **When** the owner starts the dock app, **Then** the reader shows that frame at the panel’s native size.
2. **Given** the dock is showing a frame, **When** the host renders a newer frame, **Then** the reader shows it within the documented refresh interval.
3. **Given** the host is unreachable, **When** a refresh is due, **Then** the reader keeps the last frame and shows no error over the content.
4. **Given** the dock is running, **When** the owner uses the documented exit input, **Then** the reader returns to normal CrossPoint reading.

### User Story 2 — The owner flips a local deck (Priority: P1)

[Spec 005](../005-frame-deck/spec.md) replaces this story with requirements of its own. In it a tap and Confirm do ask the host, and only flipping sends nothing.

The owner presses a page key or swipes. The reader shows the next pre-rendered frame at once.

**Why this priority**: It gives interaction with no write channel and therefore no new attack surface.

**Independent test**: Load a five-frame deck, disconnect Wi-Fi, and flip through all five frames.

**Acceptance scenarios**:

1. **Given** a deck of pre-rendered frames on the reader, **When** the owner presses next or previous, **Then** the adjacent frame appears with no network request.
2. **Given** Wi-Fi is off, **When** the owner flips through the deck, **Then** every stored frame still appears.
3. **Given** the deck is showing its last frame, **When** the owner presses next, **Then** the deck wraps to the first frame.
4. **Given** any deck frame, **When** the owner presses any key, **Then** the reader posts nothing to the host.

### User Story 3 — The owner answers an approval (Priority: P1)

*Built by [spec 004](../004-agent-approvals/spec.md), which is the record of what it does. It differs from the scenarios below in three ways: a press takes two taps, the reader shows no change until the host has answered, and a page that is out of date is answered `409`.*

An agent asks for a decision. The reader shows the question with Approve, Diff, and Reject. The owner presses one. The key inverts at once, and the settled state follows.

**Why this priority**: Agent Approvals is the flagship page and the reason the action channel exists.

**Independent test**: Queue an approval from an MCP client, press Approve on the reader, and confirm the client receives the decision and the reader shows the settled state.

**Acceptance scenarios**:

1. **Given** a pending approval on the active page, **When** the owner presses Approve, **Then** the pressed key inverts immediately and the host records exactly one approval.
2. **Given** a recorded press, **When** the same signed request is sent again, **Then** the host rejects it and records nothing.
3. **Given** an `action_id` that is not on the device’s active page, **When** it is posted with a valid token and signature, **Then** the host answers `403` and records nothing.
4. **Given** a frame or action map whose integrity tag does not verify, **When** the reader receives it, **Then** the reader does not enable any key for that page.
5. **Given** a press was sent, **When** no host response arrives within the documented timeout, **Then** the reader restores the key and shows that the press did not settle.

### User Story 4 — The owner uses a macropad page (Priority: P2)

*Built by [spec 006](../006-macropad/spec.md), which is the record of what it does. It has one page of keys, moves between them with Left and Right, and turns the deck with Up and Down.*

The owner opens a page of six keys, such as focus timer, deploy, lamp, and next track. Each key shows its current state. A press changes that state.

**Why this priority**: It generalizes the approval page into a reusable grid, after the channel is proven.

**Independent test**: Define a page with two toggles from an MCP client, press each on the reader, and confirm both state changes arrive and both keys redraw.

**Acceptance scenarios**:

1. **Given** a declared page with six keys, **When** it is rendered for a touch reader, **Then** each key is a touch target and shows its label and state.
2. **Given** the same page on a button-only reader, **When** it is rendered, **Then** each key shows the physical key that triggers it.
3. **Given** several macropad pages, **When** the owner presses a page key, **Then** the next page appears and its action map replaces the previous one.

### Edge cases

- The reader restarts and loses its place in the press counter. The counter MUST persist on the reader, and the host MUST NOT accept a counter at or below the last one it recorded.
- The owner presses a key twice before the first press settles. The second press MUST be ignored until the first settles or times out.
- The page changes on the host while a press is in flight. The host MUST reject a press whose page no longer matches and return the current page.
- A deck frame is larger than the storage or memory the app has. The host MUST refuse to build a deck that exceeds the profile’s budget.
- The battery falls below the firmware’s network threshold. The dock MUST keep the last frame and stop refreshing.
- The panel shows ghosting after many updates. The dock MUST run a full refresh on a documented cadence.
- An observer on untrusted Wi-Fi can read a frame. Frames MUST NOT carry secrets, and the documentation MUST say that private previews belong on trusted networks.

## Requirements

### Functional requirements

- **FR-001**: The device app MUST fetch the device’s current frame from the existing Funnel frame GET and draw it at the panel’s native size.
- **FR-002**: The host MUST decide what every screen shows. It MUST render every picture and every sleep frame. The device app MAY lay out and draw a screen the host describes, from the fixed component vocabulary in [Proposal: described screens](#proposal-described-screens). It MAY draw a clock or an active countdown over a host frame. It MUST NOT fetch content from anywhere but the host.
- **FR-003**: The dock MUST refresh on a documented interval or host signal without requiring the reader to sleep.
- **FR-004**: The dock MUST provide a documented input that returns to the reader, on touch and on button-only boards.
- **FR-005**: The host MUST be able to render a deck of read-only frames for a device, and the device app MUST store that deck locally. [Spec 005](../005-frame-deck/spec.md) makes the pages described screens, which the app draws, not rendered pictures.
- **FR-006**: Deck navigation MUST work with no network connection and MUST NOT send any request.
- **FR-007**: The host MUST render a macropad page from a declared list of keys, each with an `action_id`, a label, and a state, and MUST produce the action map for that page.
- **FR-008**: Presses MUST use `POST /d/{device_id}/action`, gated by the device's pull token in an `Authorization: Bearer` header. The frame GET MUST stay read-only. *Amended on 2026-12-21 by [spec 004](../004-agent-approvals/spec.md): this first asked for a separate `action_token`. The signature of FR-009 is what authorizes a press, so the second token was dropped.*
- **FR-009**: Each press MUST be signed with HMAC-SHA256 under a per-device `action_secret` and MUST carry a strictly increasing counter. The `action_secret` MUST NOT appear in a URL and MUST NOT be sent over the network.
- **FR-010**: The host MUST reject a press with a bad signature, a reused or lower counter, or an `action_id` that is not on the device’s active page. An undeclared `action_id` MUST return `403`.
- **FR-011**: Every interactive frame and its action map MUST carry an HMAC-SHA256 tag under the `action_secret`. The device app MUST verify the tag before it enables any key on that page.
- **FR-012**: The device app MUST show a pressed key as sent at once, and MUST change its state only when the host answers.
- **FR-013**: The device app MUST show that a press did not settle when the host does not answer within the documented timeout.
- **FR-014**: Interactive pages MUST render for touch readers and for button-only readers. A button-only page MUST show which physical key triggers each action.
- **FR-015**: `action_secret` MUST be created, rotated, and revoked from the operator CLI. It MUST NOT be exposed through MCP. *Amended with FR-008: there is no `action_token`.*
- **FR-016**: An MCP client MUST be able to queue an approval, read its outcome, and declare a macropad page. The exact tools are decided in `plan.md`.
- **FR-017**: Interactive pages MUST follow the design in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md#two-faces) and [`003-one-design`](../003-one-design/spec.md): ink and paper, at most one card per page, controls low on the panel, and no transport or signing detail on the screen.
- **FR-018**: The dock MUST run a periodic full refresh on a documented cadence, with a shorter cadence on UC8279-class panels.

### Non-functional requirements

- **NFR-001**: A press settles in about 0.5–3 seconds on Wi-Fi and e-ink. The feature is for approvals, toggles, and media control. It is not for push-to-talk or rhythmic input.
- **NFR-002**: The app MUST fit the smallest supported board that the plan declares in scope. ESP32-C3 boards run apps up to 64 KB. The plan MUST state whether C3 boards get the deck only, the full macropad, or neither.
- **NFR-003**: No inkslate fork of CrossPoint for Phases 0–1. A Phase 2 firmware-fork fallback requires an ADR in `docs/adr/NNNN-<slug>.md`.
- **NFR-004**: Secrets stay out of git, out of logs, and out of frames.
- **NFR-005**: Phase 1 sleep snapshots keep working on every device while Phase 2 is in development and after it ships.

### Key entities

- **Deck**: An ordered list of read-only frames rendered for one device.
- **Page**: One interactive frame with its action map and integrity tag.
- **Action map**: The `action_id` values valid on a page, with the screen region or physical key for each.
- **Press**: One signed request with `action_id`, counter, and page identity.
- **`action_token`**: Dropped by spec 004. The pull token gates the action route.
- **`action_secret`**: Per-device signing key on the reader’s SD card and in host config. Never transmitted.

## Success criteria

- **SC-001**: On a reference reader, a layout change on the host appears on the docked reader without a sleep.
- **SC-002**: With Wi-Fi off, the owner flips through a five-frame deck and every frame appears.
- **SC-003**: An approval queued from an MCP client is answered on the reader, and the client reads the same outcome.
- **SC-004**: A replayed press, a press with a bad signature, and a press for an undeclared `action_id` are each rejected, and none changes host state.
- **SC-005**: A frame swapped in transit never shows an enabled key.
- **SC-006**: The same approval page works on one touch reader and one button-only reader.
- **SC-007**: The reader returns to normal reading from the dock with the documented input.

## Out of scope

- USB or Bluetooth keyboard emulation. Workstation keystrokes go through a separate optional tailnet helper.
- Layout composition on the device.
- A Tailnet client on the reader.
- Verified TLS on the reader.
- Audio, push-to-talk, or any input that needs sub-second response.
- How a screen looks, awake or asleep. That is [`003-one-design`](../003-one-design/spec.md).

## Assumptions

- The MVP in `001-smart-dock-mvp` is complete, so the renderer, device registry, Funnel pull, CLI, and MCP server exist.
- The preferred runtime is a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) app under `/plugins/`. Phase 2 may need a CrossPoint build newer than the Phase 0–1 baseline until that runtime ships in a stable release.
- The runtime offers HTTP requests with custom headers, SD storage, a hash primitive suitable for HMAC-SHA256, and unified input events.

## Open questions (verify before planning)

1. Does the runtime offer a timer wake or a timed event? Without one, the dock cannot refresh on an interval.
2. Can the dock stay awake, or prevent auto-sleep, while docked? What does that cost in battery on each board?
3. Can the runtime draw a 4-level gray frame, or only 1-bit? The answer decides whether interactive pages use the four-gray visual language or its 1-bit variant.
4. Has the runtime landed in a stable CrossPoint release? If not, is the fork fallback needed, and who maintains it?
5. How is `action_secret` provisioned onto the SD card, and how is it rotated without a window where presses fail? Answered by [spec 004](../004-agent-approvals/spec.md): `inkslate device actions enable` prints it once and the owner puts it on the third line of the app's settings file. Rotation has a window: buttons are off from `rotate` until the new secret is on the card, and the app says `Not verified` meanwhile.
6. Where does the press counter persist on the reader, and how does the host recover when a reader is reset? Answered by spec 004: nowhere on the reader. The host keeps it and sends it in each signed page, so a reset reader needs no recovery.
7. How many deck frames fit in each board’s storage and memory budget? Answered by [spec 005](../005-frame-deck/spec.md): eight described pages after the reader's own, 1,024 bytes each on the card, with one in memory at a time.
8. Does HMAC-SHA256 plus the HTTP client fit the 64 KB app budget on ESP32-C3 boards? Measured on 2026-12-21 in a throwaway build, not run: yes. The app with a button, a two-tap confirm, and a signed press asked for 56,240 of 61,440 bytes. The runtime has SHA-256 and a POST with a body. See [spec 003](../003-one-design/spec.md).
9. Which MCP tools carry approvals and macropad pages? The MVP fixes the MCP surface at five tools, so adding any is a constitution and `AGENTS.md` change. Answered by spec 004 for approvals: `dock_ask`, `dock_answer`, and `dock_withdraw`. The constitution names no tool list, so only `AGENTS.md` and the MVP spec changed. Answered by [spec 006](../006-macropad/spec.md) for the macropad: `dock_macropad`.
10. One `action_secret` signs both host-to-device frame tags and device-to-host presses. The plan must separate the two uses, for example with derived keys or a distinct label in each signed message, so a tag can never be replayed as a press. Answered by spec 004: a page's signed text begins `inkslate 3` and a press's begins `press 1`.
11. A frame tag has no freshness input, so an old, validly tagged approval page could be replayed. The plan must bind each page to something that expires, such as a page counter or a host nonce echoed in the press. Answered by spec 004: each page has an id the press must name, a counter the press must exceed, and an approval has a time limit. A replayed old page can be shown, and a press from it is refused.
12. How does the tag travel? A BMP cannot carry it. It needs a response header or a sidecar file, and the runtime must expose that to the app. Answered by spec 004 for described screens: the tag is the last line of the description. Pictures are still untagged, and no picture carries a button.
13. The constitution allows Phase 2 one token-gated action route. The deck, the action map, and the next-state frame also need fetching. The plan must say whether those ride on the existing frame GET or need a constitution amendment. Answered by spec 004 for approvals: the page rides on the screen route, and the answer to a press carries the next page. Answered by spec 005 for the deck: it rides on the screen route, as `?deck`.

## Runtime findings (2026-12-21)

Read from the `Free-Ink/dessen` source at release 0.2.0 (`abi/freeink.api`, `sdk/dessen_abi.h`, `docs/writing-apps.md`) and from CrossPoint PR #4559. Nothing here has been run on a reader. The ABI is still being reshaped, so each answer needs checking again before `plan.md`.

| Question | Finding |
| --- | --- |
| 1. Timer wake | **No.** `wait_event` returns only input events: confirm, back, previous, next, tap, long press, and swipes. There is no tick, timeout, or timed event. An app cannot refresh on an interval on its own. This blocks User Story 1 scenario 2 and SC-001 as written |
| 2. Staying awake | Not answered by the source read so far. `wait_event` lets the device sleep between presses. Whether a running app holds off auto-sleep is unknown |
| 3. Gray drawing | Fills, strokes, lines, and text take four colors: white, light gray, dark gray, and black. `bitmap` draws 1-bit data in one chosen color. A four-level host frame would be drawn as three 1-bit planes, one per non-white level. Whether the panel then shows true gray needs a hardware test |
| 4. Stable release | **No.** PR #4559 is open against `develop` and was last updated on 2026-12-21. CrossPoint 2.1.0 does not include the runtime. The PR publishes test firmware for each board |
| 5. Secret provisioning | A `keystore` call and file calls scoped to the app's own plugin folder exist. The provisioning and rotation flow is still to be designed |
| 6. Press counter | File read and write in the app's folder exist, so the counter can persist on the SD card. Host recovery after a reset is still to be designed |
| 7. Deck size | App memory is one fixed 64 KB block on every board. A 480×800 1-bit plane is 48 KB, so frames must be read from the SD card and drawn in strips with `fs_read_at`. The deck is then limited by card space, not memory |
| 8. HMAC and HTTP in 64 KB | `hash` offers SHA-1 and SHA-256 over one buffer, with no incremental form and no HMAC call. HMAC over a short press message fits. A tag over a whole frame does not fit in one buffer, so a frame tag needs a chunked scheme, such as a signed list of per-strip hashes. The measured cost of a request with a header is about 0.5 to 1.2 KB of code |
| 12. Tag transport | `net_request` returns the status and the body. Response headers are not exposed, so the tag must travel in a body or a sidecar file. `fetch_to_sd` streams a GET with request headers to a file, and treats `401` and `403` as denied |

Also relevant:

- `backlight(brightness, warm)` and `backlight_get` exist, so the dock can control the frontlight on boards that have one. `battery` reports the charge and power state.
- `net_request` supports `GET`, `POST`, and `PUT` with request headers over HTTPS, which covers the frame pull and the action route.
- An app runs as the home launcher or is opened from one. Input events are semantic, so one binary serves touch and button-only boards.
- A plugin can still subscribe to `sleep.enter`, so the Phase 1 sleep pull keeps working beside a dock app (NFR-005).
- The SDK has C, Rust, and Zig bindings and a desktop runner that writes a PNG of the last frame, so an app can be developed without a reader.

Questions 9, 10, 11, and 13 are design decisions for `plan.md` and do not depend on the runtime.

## Hardware findings (2026-12-21)

Measured with a prototype app, [`inkslate-dock`](https://github.com/breferrari/inkslate-dock), on an Xteink X4 Pro and in the `eink-qemu` emulator. The firmware was CrossPoint `feat/dessen-apps` at `f27e6398`, which is not a stable release. These results replace the matching rows of the runtime findings above.

| Subject | Result |
| --- | --- |
| Frame pull | Works. The app fetched the host frame over Funnel with the pull token in an `Authorization` header and drew it. The firmware must be at `122398b4` or newer: older builds take the whole request as the address and fail at once |
| Question 2, staying awake | An open, idle app does not hold off auto-sleep. The emulated reader slept after 10 minutes |
| Question 3, gray | On the X4 Pro, light gray, dark gray, and black bitmap planes all print as solid ink. A light gray card fill hid the text over it. A 1-bit frame from the host's `mono1` mode draws correctly |
| Input while fetching | The runtime drops every key and tap while a request is pending, except Back, which cancels it. Long-polling would leave the dock with one working key |
| Drawing area | The app's drawing area is smaller than the panel. A frame at the panel's size loses its right and bottom edges |
| Drawing cost | A 480×800 2-bit frame costs about 1.9 million VM instructions to draw from the card, and a 1-bit frame about 0.6 million. A pixel-at-a-time version cost 6.7 million and took about 5 seconds |
| Appearance | The firmware applies the reader's dark mode to what the app draws |
| Frontlight | `backlight_get` answers the brightness in its low byte and the warmth above it. Setting the brightness works |
| Memory | Not measured beyond this app, which needs no heap and 11 KB of stack |

### Described screens on a reader (2026-12-21)

The app in `apps/dock/` on the same X4 Pro, against the host over Funnel, with the reader in dark mode. The owner photographed each of the four layouts (T074).

| Subject | Result |
| --- | --- |
| Fetch | The app fetched `/d/{device_id}/screen` with the pull token. The host logged `200` for each request |
| Layout | Command, Focus, Agent Feed, and Now Playing all drew as described. Nothing was cut off at an edge |
| Card | The first Agent Feed item is an outlined box with readable text. As a frame it was a solid block |
| Bold | Draws, and is clearly heavier than body text |
| Type scale | Nearly flat. `title` is the same size as `body`. `small` is a little smaller. A layout cannot lean on size for its headline |
| Appearance | The firmware applied the reader's dark mode |
| Ghosting | Traces of the previous screen stayed after a redraw, clearest on Now Playing, which is mostly empty. The app never asks for a full refresh |
| Unchanged screen | A tap that finds nothing new redraws nothing, and nothing else on the panel changed that the owner noticed. It reads as a dead tap |
| Speed | The owner called a tap that brought a new screen quick. Not timed |
| Grouping | In Command, the gap between one feed's detail and the next feed's name equals the gap inside a feed, so three feeds read as six lines |

### What the owner made of them (2026-12-21)

The described screens worked and were quick, and they looked nothing like the frame layouts. The owner asked for a design made of what the reader's toolkit draws, for both the app and the sleep frame. Three things from that review bind this spec:

- The app is the face the owner reaches for, and the sleep frame is the one glanced at. The app need not be read from across the desk.
- An action must not look done before the host answers (FR-012, FR-013), and what cannot be undone takes two taps.
- The design is in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md), and its requirements are in [`003-one-design`](../003-one-design/spec.md).

## Proposal: described screens

Status: accepted in principle on 2026-12-21. Constitution 1.7.0 allows it. The vocabulary and the format are not final until a prototype answers the unknowns below.

The findings above share a cause. The dock ships finished pixels to a reader that already has fonts, inks, and a layout toolkit. A frame is 48 to 96 KB for a screen whose content is a few hundred bytes of text. It is drawn slowly inside the sandbox, it is rendered for a size the app does not have, and it cannot say which part of it is a button.

The proposal splits what the host sends by kind:

- **Interface** is sent as a description: a small tree of components. The reader lays it out and draws it with its own fonts and inks.
- **Pictures** stay frames. Artwork, photographs, and charts are rendered and dithered on the host and fill an image slot in the description, or the whole screen.

### What the description holds

A fixed, small vocabulary. A first version needs:

| Component | Carries |
| --- | --- |
| Stack | A direction, a spacing, and children |
| Text | A string and a style: title, body, small, bold |
| Rule | Nothing |
| Badge | A short label |
| Progress | Done and total |
| Image | The address of a host-rendered 1-bit picture and its size |
| Button | A label and an action id the reader sends back to the host |

The host says what is on the screen. The reader decides where the pixels go. The host does not send coordinates, because it does not have the reader's font metrics.

The four MVP layouts already reach the host as structured payloads, so each maps to a description without new input from the caller.

### What it changes

- A screen is hundreds of bytes, so a refresh is one short request.
- The reader draws for its real area, in its own appearance, at any orientation.
- A changed region can be redrawn alone.
- A button names its action, which is what User Stories 3 and 4 need. The action map and its integrity tag (FR-010, question 12) become part of the signed description, not a sidecar to a picture.

### What it costs

- Layout moves to the reader for described screens. Until constitution 1.7.0, Principle II kept all of it on the host.
- The host keeps its renderer for sleep frames and for pictures. One layout then has two looks: the host's on a sleep screen and the reader's in the dock.
- The reader has three type sizes and bold. Host typography does not carry over.
- The description is a format to version. An app must refuse a version it does not know.

### The reader side

[`xpui`](https://github.com/XPUI-Framework/xpui-framework) is the candidate. It is a Rust component toolkit for `dessen` with stacks, text, buttons, badges, lists, and 1-bit images. It can build a tree at run time (`AnyView`, `ForEach`), which a description needs. Its template app asks for 30,480 bytes, inside the 61,440 every board allows.

A first prototype interprets a line-based text description with `xpui`: stacks, a card, text in four styles, rule, spacer, badge, progress, and button. Measured in the `dsn` test runner on RV32IM, not yet on a reader:

| Measure | Result |
| --- | --- |
| Memory asked for | 59,456 bytes of the 61,440 every board allows. About 2 KB is left, so pictures and signed actions will not fit without trimming |
| Heap and stack peaks | 8,680 and 2,588 bytes |
| Drawing a screen | About 60,000 VM instructions, against 0.6 to 1.9 million for a frame |
| A description | 220 to 430 bytes, against 48 to 96 KB for a frame |

Not yet known:

- How it looks and how fast it is on a reader.
- Whether the final format stays text or becomes a compact binary form.
- Whether `xpui` can redraw one region.
- How the host turns each layout payload into a description, and where it serves it.

## Kept for later: compressed instructions

An app built for RV32IMC is smaller: the throwaway build above fell from 54,864 to 42,160 bytes. A reader runs such an app only when its firmware's VM is built with `DVM_RVC=1`, which costs the firmware 710 bytes of flash and still runs uncompressed apps. On 2026-12-21 the `feat/dessen-apps` branch of CrossPoint did not set it, and the runtime's maintainer said it is one switch.

The app does not need it and stays uncompressed. When a plan here runs short of memory, check that branch's `platformio.ini` first: if the switch is on by default, changing the app's target is the cheapest room there is. It has not run on a reader.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | Still screens, interface elements in native levels, periodic full refresh (FR-017, FR-018) |
| II. Thin device, smart host | The host decides every screen and renders every picture; the app draws a frame or a described screen, flips, and posts (FR-002) |
| III. Remote-first | Frame GET stays read-only; one token-gated action route; signed presses with a replay counter; frame and action-map integrity; secrets never in a URL (FR-008–FR-011) |
| IV. CrossPoint upstream first | Preferred runtime is an upstream `/plugins/` app; a fork needs an ADR (NFR-003) |
| V. Spec-driven delivery | This spec precedes `plan.md` and `tasks.md`; open questions are listed for hardware verification |
| VI. Device profiles and devices | Pages render per profile, for touch and button-only inputs; the plan declares the hardware tier each feature needs (FR-014, NFR-002) |
