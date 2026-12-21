# Feature Specification: Live Dock

**Feature Branch**: `002-live-dock`  
**Created**: 2026-12-21  
**Status**: Draft. Blocked on the open questions below and on the MVP in [`001-smart-dock-mvp`](../001-smart-dock-mvp/spec.md).  
**Input**: Phase 2 of the inkslate roadmap — a live dock on the reader with a local frame deck, a declarative macropad, and a hardened action channel, while the host keeps rendering every frame.

## Why this phasing?

See [`docs/decisions.md`](../../docs/decisions.md#interactive-dock-primitives) and [`ROADMAP.md`](../../ROADMAP.md). Phases 0–1 deliver sleep snapshots on stock CrossPoint. This spec adds the device behavior that a sleep snapshot cannot give: staying on screen, flipping pages locally, and sending a press back to the host.

## Current status

This is a specification only. `plan.md` and `tasks.md` are not written, and they should not be until the open questions are answered on hardware and the runtime decision is made. The runtime contract and its reasoning live in [`docs/architecture.md`](../../docs/architecture.md#phase-2-device-runtime--dessen-app). This spec states what the feature must do and how to tell that it does.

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

The owner presses a page key or swipes. The reader shows the next pre-rendered frame at once.

**Why this priority**: It gives interaction with no write channel and therefore no new attack surface.

**Independent test**: Load a five-frame deck, disconnect Wi-Fi, and flip through all five frames.

**Acceptance scenarios**:

1. **Given** a deck of pre-rendered frames on the reader, **When** the owner presses next or previous, **Then** the adjacent frame appears with no network request.
2. **Given** Wi-Fi is off, **When** the owner flips through the deck, **Then** every stored frame still appears.
3. **Given** the deck is showing its last frame, **When** the owner presses next, **Then** the deck wraps to the first frame.
4. **Given** any deck frame, **When** the owner presses any key, **Then** the reader posts nothing to the host.

### User Story 3 — The owner answers an approval (Priority: P1)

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
- **FR-002**: The host MUST keep composing and rendering every frame. The device app MUST NOT compose or re-render a layout. It MAY draw a clock or an active countdown over a host frame.
- **FR-003**: The dock MUST refresh on a documented interval or host signal without requiring the reader to sleep.
- **FR-004**: The dock MUST provide a documented input that returns to the reader, on touch and on button-only boards.
- **FR-005**: The host MUST be able to render a deck of read-only frames for a device, and the device app MUST store that deck locally.
- **FR-006**: Deck navigation MUST work with no network connection and MUST NOT send any request.
- **FR-007**: The host MUST render a macropad page from a declared list of keys, each with an `action_id`, a label, and a state, and MUST produce the action map for that page.
- **FR-008**: Presses MUST use `POST /d/{device_id}/action`, gated by a per-device `action_token` in an `Authorization: Bearer` header. The frame GET MUST stay read-only.
- **FR-009**: Each press MUST be signed with HMAC-SHA256 under a per-device `action_secret` and MUST carry a strictly increasing counter. The `action_secret` MUST NOT appear in a URL and MUST NOT be sent over the network.
- **FR-010**: The host MUST reject a press with a bad signature, a reused or lower counter, or an `action_id` that is not on the device’s active page. An undeclared `action_id` MUST return `403`.
- **FR-011**: Every interactive frame and its action map MUST carry an HMAC-SHA256 tag under the `action_secret`. The device app MUST verify the tag before it enables any key on that page.
- **FR-012**: The device app MUST invert a pressed key immediately, then draw the host’s next state frame when it arrives.
- **FR-013**: The device app MUST show that a press did not settle when the host does not answer within the documented timeout.
- **FR-014**: Interactive pages MUST render for touch readers and for button-only readers. A button-only page MUST show which physical key triggers each action.
- **FR-015**: `action_token` and `action_secret` MUST be created, rotated, and revoked from the operator CLI. They MUST NOT be exposed through MCP.
- **FR-016**: An MCP client MUST be able to queue an approval, read its outcome, and declare a macropad page. The exact tools are decided in `plan.md`.
- **FR-017**: Interactive pages MUST follow the visual language in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md#visual-language): flat native gray levels for interface elements, one headline per page, and no transport or signing text on the frame.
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
- **`action_token`**: Per-device bearer token that gates the action route.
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
- New snapshot layouts. Those belong to the MVP renderer.

## Assumptions

- The MVP in `001-smart-dock-mvp` is complete, so the renderer, device registry, Funnel pull, CLI, and MCP server exist.
- The preferred runtime is a [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) app under `/plugins/`. Phase 2 may need a CrossPoint build newer than the Phase 0–1 baseline until that runtime ships in a stable release.
- The runtime offers HTTP requests with custom headers, SD storage, a hash primitive suitable for HMAC-SHA256, and unified input events.

## Open questions (verify before planning)

1. Does the runtime offer a timer wake or a timed event? Without one, the dock cannot refresh on an interval.
2. Can the dock stay awake, or prevent auto-sleep, while docked? What does that cost in battery on each board?
3. Can the runtime draw a 4-level gray frame, or only 1-bit? The answer decides whether interactive pages use the four-gray visual language or its 1-bit variant.
4. Has the runtime landed in a stable CrossPoint release? If not, is the fork fallback needed, and who maintains it?
5. How is `action_secret` provisioned onto the SD card, and how is it rotated without a window where presses fail?
6. Where does the press counter persist on the reader, and how does the host recover when a reader is reset?
7. How many deck frames fit in each board’s storage and memory budget?
8. Does HMAC-SHA256 plus the HTTP client fit the 64 KB app budget on ESP32-C3 boards?
9. Which MCP tools carry approvals and macropad pages? The MVP fixes the MCP surface at five tools, so adding any is a constitution and `AGENTS.md` change.
10. One `action_secret` signs both host-to-device frame tags and device-to-host presses. The plan must separate the two uses, for example with derived keys or a distinct label in each signed message, so a tag can never be replayed as a press.
11. A frame tag has no freshness input, so an old, validly tagged approval page could be replayed. The plan must bind each page to something that expires, such as a page counter or a host nonce echoed in the press.
12. How does the tag travel? A BMP cannot carry it. It needs a response header or a sidecar file, and the runtime must expose that to the app.
13. The constitution allows Phase 2 one token-gated action route. The deck, the action map, and the next-state frame also need fetching. The plan must say whether those ride on the existing frame GET or need a constitution amendment.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | Still frames, flat native gray levels, periodic full refresh (FR-017, FR-018) |
| II. Thin device, smart host | The host renders every frame; the app only draws, flips, and posts (FR-002) |
| III. Remote-first | Frame GET stays read-only; one token-gated action route; signed presses with a replay counter; frame and action-map integrity; secrets never in a URL (FR-008–FR-011) |
| IV. CrossPoint upstream first | Preferred runtime is an upstream `/plugins/` app; a fork needs an ADR (NFR-003) |
| V. Spec-driven delivery | This spec precedes `plan.md` and `tasks.md`; open questions are listed for hardware verification |
| VI. Device profiles and devices | Pages render per profile, for touch and button-only inputs; the plan declares the hardware tier each feature needs (FR-014, NFR-002) |
