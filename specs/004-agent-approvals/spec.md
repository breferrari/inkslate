# Feature Specification: Agent Approvals

**Feature Branch**: `main`  
**Created**: 2026-12-21  
**Status**: Built on the host and in the app, and run end to end in the emulator on 2026-12-21. SC-001 passed on an X4 Pro the same day: the owner approved one request and rejected another, and the host read both. The sleep frame and a rotated secret passed in the emulator. On a BOOX Tiles, `Approve` worked and `Reject` took no tap. SC-006 passed on the X3 firmware in the emulator on 2026-12-22. What was done is in [tasks.md](./tasks.md), and what is open is in [`backlog/`](../../backlog/tasks), in the milestone `004-agent-approvals`.  
**Input**: The owner's choice on 2026-12-21 to make the dock something to press, starting with one page: an agent asks, and the owner answers on the reader.

## Why this spec?

[Spec 002](../002-live-dock/spec.md) describes the whole live dock: the deck, the macropad, and the signed channel a press travels on. It left that channel as open questions. [Spec 003](../003-one-design/spec.md) then settled how a screen looks and measured that a signed press fits in the app.

This spec takes one slice of spec 002 and makes it buildable: User Story 3, the approval page, with the action channel it needs. It answers spec 002's open questions 5, 6, and 9 to 13 for that slice. The macropad and the deck stay in spec 002 for later plans, and they reuse this channel.

## What this does not do

The reader cannot learn by itself that an approval is waiting. The app has no timer, so it asks the host only when it is opened or tapped, and a sleeping reader does not pull again. An approval is answered when the owner next looks at the dock. It does not interrupt. So every approval has a time limit, and an agent must be ready for the answer `expired`.

## User scenarios and testing

### User Story 1 — An agent asks and the owner answers (Priority: P1)

An agent on the tailnet asks for a decision. The reader's dock app shows who asks, the question, and a few facts, with `Reject` and `Approve` at the bottom. The owner taps `Approve` twice. The page says `APPROVED` and when, and the agent reads the same answer.

**Independent test**: Queue an approval from an MCP client, approve it on the reader, and read the outcome from the client.

**Acceptance scenarios**:

1. **Given** a pending approval, **When** the owner opens the app, **Then** the page shows the request and both buttons.
2. **Given** the page, **When** the owner taps `Approve` once, **Then** the button asks for a second tap and nothing is sent.
3. **Given** an armed `Approve`, **When** the owner taps it again, **Then** the corner says the press is being sent, and the page changes only when the host answers.
4. **Given** the host recorded the answer, **When** it replies, **Then** the page says `APPROVED` or `REJECTED`, what was decided, and when, with no buttons.
5. **Given** an answered approval, **When** the agent asks for its outcome, **Then** it reads the same decision and time.
6. **Given** an armed button, **When** the owner taps anywhere else, **Then** the button returns to rest and nothing is sent.
7. **Given** a pending approval whose time limit has passed, **When** the agent asks for its outcome, **Then** it reads `expired`, and the reader shows what it showed before the approval at its next fetch.

### User Story 2 — A press that is not the owner's does nothing (Priority: P1)

Someone on the same Wi-Fi can see and replay traffic. Nothing they send changes what the host recorded, and nothing they change on the way to the reader gives the owner a working button.

**Independent test**: Replay a recorded press, send one with a wrong signature, send one for an action the page does not offer, and alter a page in transit. The host's record does not change, and the altered page has no enabled button.

**Acceptance scenarios**:

1. **Given** a recorded press, **When** the same request is sent again, **Then** the host rejects it and records nothing.
2. **Given** the reader's token, **When** a press arrives with a wrong signature, **Then** the host answers `403` and records nothing.
3. **Given** a valid token and signature, **When** the press names an action the active page does not offer, **Then** the host answers `403` and records nothing.
4. **Given** a page from before the current one, **When** a press names it, **Then** the host rejects it and answers with the current page.
5. **Given** a page whose tag does not verify, **When** the reader draws it, **Then** no button is enabled and the corner says it could not be verified, whether or not the page has buttons.
6. **Given** a reader with no action secret, **When** it draws a page with buttons, **Then** no button is enabled.

### User Story 3 — The reader asleep says someone is waiting (Priority: P2)

The reader sleeps while an approval is pending. Its sleep frame shows the request and `Wake the reader to answer`, with no buttons. Once the approval is answered, withdrawn, or expired, the sleep frame is the layout underneath again.

**Independent test**: Queue an approval, sleep the reader, and read the sleep frame.

**Acceptance scenarios**:

1. **Given** a pending approval, **When** the reader sleeps, **Then** the sleep frame is headed `WAITING` and shows the request without buttons.
2. **Given** an approval that is no longer pending, **When** the reader sleeps, **Then** the sleep frame is the one for the layout or image last set.

### Edge cases

- The host does not answer a press. The page MUST keep its buttons and say the press was not sent.
- The owner taps twice before the first press settles. The runtime drops input while a request is pending, so the second tap does nothing.
- A second approval is asked while one is pending. The host MUST refuse it and say one is waiting.
- The agent withdraws the request. The page MUST lose its buttons at the next fetch.
- The reader is reset or its card is rewritten. A press MUST still work without an operator step, as long as the secret is on the card.
- The action secret is rotated on the host and not yet on the card. Pages MUST draw without enabled buttons until the card is updated.
- A layout, an image, or a playlist step is set while an approval is pending. It MUST be accepted and kept, the approval MUST stay on the screen and the sleep frame, and what was set MUST show once the approval is no longer pending.
- A press arrives after the time limit. The host MUST refuse it and answer with the current page.
- An agent reads an outcome after another agent asked on the same reader. The host MUST refuse the earlier id, and MUST NOT give it the later approval's outcome.
- A press and a withdrawal, or two presses, arrive together. Exactly one MUST be recorded, and each caller MUST be told what was recorded.
- The host's record of an approval is damaged. The frame and the screen MUST still be served, as if none were pending, and a new approval MUST be accepted.
- An approval is asked on a reader whose actions are off. The host MUST refuse it and say how to turn them on, since nobody could answer.
- Actions are turned off while an approval is pending. The page MUST be served without buttons and say they are off.

## Requirements

### Functional requirements

- **FR-001**: An MCP client and the CLI MUST be able to ask for an approval with: who asks, a question, one line of context, up to three facts as a name and a value, up to three lines of change, and a time limit. In characters, the asker holds at most 24, the question 80, the context 96, a fact's name 16 and its value 32, and a line of change 48. They MUST be able to read its outcome, which is pending, approved, rejected, withdrawn, or expired, and to withdraw it. Over MCP, reading and withdrawing MUST name the approval by its id.
- **FR-002**: A device MUST hold at most one pending approval. While it is pending it MUST take the screen and the sleep frame, over whatever layout, image, or playlist is set. Setting those MUST still work, and MUST show again once the approval is answered, withdrawn, or expired. The page that shows the decision is the answer to the press.
- **FR-003**: The host MUST describe the approval page with the screen description, in a new version that adds a button, a page identity, and a tag. The page MUST follow [the design](../../docs/ui-ux-mockup.md#agent-approvals): one card, the facts as ruled rows, `Reject` and `Approve` at the bottom with `Approve` filled.
- **FR-004**: A press MUST use `POST /d/{device_id}/action` on the pull listener, gated by the device's pull token in an `Authorization: Bearer` header. The signature of FR-005 is what authorizes a press, so no second token is added. The frame and description routes MUST stay read-only.
- **FR-005**: A press MUST be signed with HMAC-SHA256 under a per-device action secret, and MUST carry the page's identity and a counter one higher than the last the host accepted for that device. The secret MUST NOT appear in a URL or travel over the network.
- **FR-006**: The host MUST reject a press with a bad signature or an action the active page does not offer with `403`, and a press with a stale page or counter, or for an approval that is no longer pending, with `409` and the current page. A rejected press MUST record nothing.
- **FR-007**: Every page served to a reader that has an action secret MUST carry a tag over its whole text under that secret, with buttons or without. An app that holds a secret MUST verify the tag, MUST NOT enable a button on a page that does not verify, and MUST say so in the corner.
- **FR-008**: A page tag MUST NOT be acceptable as a press signature, and a press signature MUST NOT be acceptable as a page tag.
- **FR-009**: The app MUST arm `Approve` and `Reject` on a first tap and send on a second. Any other input MUST disarm.
- **FR-010**: The app MUST NOT show a decision until the host answers. While a press is in flight the corner MUST say so, and when it fails the corner MUST say it was not sent.
- **FR-011**: The action secret MUST be created, shown once, rotated, and revoked from the operator CLI only. The host MUST NOT expose it through MCP, logs, `Debug` output, or any description or frame.
- **FR-012**: The host MUST render a sleep frame for a pending approval, headed `WAITING`, in the shared design, with no control.
- **FR-013**: The page MUST work with keys alone on a reader without touch: one key moves between the buttons and Confirm presses the one in focus.

### Non-functional requirements

- **NFR-001**: The app MUST stay within 61,440 bytes on every board, uncompressed.
- **NFR-002**: A press that the host accepts settles in one request and one redraw.
- **NFR-003**: A reader with no action secret, and a host with none for that reader, MUST behave as before this spec: every existing layout still draws.
- **NFR-004**: The action route MUST be rate-limited as the pull routes are.
- **NFR-005**: An approval's time limit MUST default to 15 minutes and MUST NOT exceed 24 hours.

## Success criteria

- **SC-001**: An approval queued from an MCP client is answered on the reader, and the client reads the same outcome.
- **SC-002**: A replayed press, a press with a bad signature, a press for an action not on the page, and a press for an earlier page are each rejected, and none changes the host's record.
- **SC-003**: A page altered in transit shows no enabled button.
- **SC-004**: The app with this feature asks for no more than 61,440 bytes, and `dsn check --budget` passes.
- **SC-005**: Every screen the app drew before this feature still draws.
- **SC-006**: The page is answered with keys alone in the emulator on a button-only board.

## Out of scope

- The macropad and its tiles, the frame deck, and pictures in a page. They stay in spec 002.
- A `Diff` button or a second screen. The change is shown on the page.
- More than one pending approval per device, and a history of approvals on the reader.
- Telling the owner that an approval is waiting. See [What this does not do](#what-this-does-not-do).
- A sleep frame for a decided approval.
- Verified TLS, and hiding what a page says from an observer. A page MUST NOT carry a secret.

## Assumptions

- The reader runs a firmware with the dessen runtime, as spec 003's app does.
- The operator can put a file on the reader's card, as the `dock` settings file already requires.
- One operator owns the host and the reader. There are no user accounts.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | Still pages, ink and paper, no animation. A press changes the corner first and the page once |
| II. Thin device, smart host | The host decides the page, its buttons, and its state. The app draws it, arms a button, and posts a press |
| III. Remote-first | The one action route the constitution allows, gated by the pull token. Presses are signed with a counter, and a page is verified before a button is enabled (FR-004 to FR-008). The secret stays on the CLI (FR-011) |
| IV. Upstream hygiene | A `/plugins/` app. No firmware fork |
| V. Spec-driven | This spec, then its plan and tasks, then code |
| VI. Device profiles and devices | Every tool takes an optional `device_id`. The page carries no pixel size, and keys alone can answer it (FR-013) |
