# Feature Specification: Agent Approvals

**Feature Branch**: `main`  
**Created**: 2026-12-21  
**Status**: Draft, for the owner's review. Nothing here is built.  
**Input**: The owner's choice on 2026-12-21 to make the dock something to press, starting with one page: an agent asks, and the owner answers on the reader.

## Why this spec?

[Spec 002](../002-live-dock/spec.md) describes the whole live dock: the deck, the macropad, and the signed channel a press travels on. It left that channel as open questions. [Spec 003](../003-one-design/spec.md) then settled how a screen looks and measured that a signed press fits in the app.

This spec takes one slice of spec 002 and makes it buildable: User Story 3, the approval page, with the action channel it needs. It answers spec 002's open questions 5, 6, and 9 to 13 for that slice. The macropad and the deck stay in spec 002 for later plans, and they reuse this channel.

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

### User Story 2 — A press that is not the owner's does nothing (Priority: P1)

Someone on the same Wi-Fi can see and replay traffic. Nothing they send changes what the host recorded, and nothing they change on the way to the reader gives the owner a working button.

**Independent test**: Replay a recorded press, send one with a wrong signature, send one for an action the page does not offer, and alter a page in transit. The host's record does not change, and the altered page has no enabled button.

**Acceptance scenarios**:

1. **Given** a recorded press, **When** the same request is sent again, **Then** the host rejects it and records nothing.
2. **Given** a valid action token, **When** a press arrives with a wrong signature, **Then** the host answers `403` and records nothing.
3. **Given** a valid token and signature, **When** the press names an action the active page does not offer, **Then** the host answers `403` and records nothing.
4. **Given** a page from before the current one, **When** a press names it, **Then** the host rejects it and answers with the current page.
5. **Given** a page whose tag does not verify, **When** the reader draws it, **Then** no button is enabled and the page says it could not be verified.
6. **Given** a reader with no action secret, **When** it draws a page with buttons, **Then** no button is enabled.

### User Story 3 — The reader asleep says someone is waiting (Priority: P2)

The reader sleeps while an approval is pending. Its sleep frame shows the request and `Wake the reader to answer`, with no buttons.

**Independent test**: Queue an approval, sleep the reader, and read the sleep frame.

**Acceptance scenarios**:

1. **Given** a pending approval, **When** the reader sleeps, **Then** the sleep frame is headed `WAITING` and shows the request without buttons.
2. **Given** an answered approval, **When** the reader sleeps, **Then** the sleep frame shows the decision and when it was made.

### Edge cases

- The host does not answer a press. The page MUST keep its buttons and say the press was not sent.
- The owner taps twice before the first press settles. The runtime drops input while a request is pending, so the second tap does nothing.
- A second approval is asked while one is pending. The host MUST refuse it and say one is waiting.
- The agent withdraws the request. The page MUST lose its buttons at the next fetch.
- The reader is reset or its card is rewritten. A press MUST still work without an operator step, as long as the secret is on the card.
- The action secret is rotated on the host and not yet on the card. Pages MUST draw without enabled buttons until the card is updated.
- Something else is set on the reader while an approval is pending. The approval MUST stay pending and readable by the agent, and MUST be shown again when asked for.

## Requirements

### Functional requirements

- **FR-001**: An MCP client and the CLI MUST be able to ask for an approval with: who asks, a question, one line of context, up to three facts as a name and a value, and up to three lines of change. They MUST be able to read its outcome and to withdraw it.
- **FR-002**: A device MUST hold at most one pending approval.
- **FR-003**: The host MUST describe the approval page with the screen description, in a new version that adds a button, a page identity, and a tag. The page MUST follow [the design](../../docs/ui-ux-mockup.md#agent-approvals): one card, the facts as ruled rows, `Reject` and `Approve` at the bottom with `Approve` filled.
- **FR-004**: A press MUST use `POST /d/{device_id}/action` on the pull listener, gated by a per-device action token in an `Authorization: Bearer` header. The frame and description routes MUST stay read-only.
- **FR-005**: A press MUST be signed with HMAC-SHA256 under a per-device action secret, and MUST carry the page's identity and a counter higher than any the host accepted for that device. The secret MUST NOT appear in a URL or travel over the network.
- **FR-006**: The host MUST reject a press with a bad signature or an action the active page does not offer with `403`, and a press with a stale page or counter with `409` and the current page. A rejected press MUST record nothing.
- **FR-007**: A page with buttons MUST carry a tag over its whole text under the action secret. The app MUST verify the tag before it enables any button, and MUST say so when it does not verify.
- **FR-008**: A page tag MUST NOT be acceptable as a press signature, and a press signature MUST NOT be acceptable as a page tag.
- **FR-009**: The app MUST arm `Approve` and `Reject` on a first tap and send on a second. Any other input MUST disarm.
- **FR-010**: The app MUST NOT show a decision until the host answers. While a press is in flight the corner MUST say so, and when it fails the corner MUST say it was not sent.
- **FR-011**: The action token and the action secret MUST be created, shown once, rotated, and revoked from the operator CLI only. The host MUST NOT expose them through MCP, logs, `Debug` output, or any description or frame.
- **FR-012**: The host MUST render a sleep frame for a pending approval, headed `WAITING`, and for an answered one, in the shared design, with no control.
- **FR-013**: The page MUST work with keys alone on a reader without touch: one key moves between the buttons and Confirm presses the one in focus.

### Non-functional requirements

- **NFR-001**: The app MUST stay within 61,440 bytes on every board, uncompressed.
- **NFR-002**: A press that the host accepts settles in one request and one redraw.
- **NFR-003**: A reader with no action secret, and a host with none for that reader, MUST behave as before this spec: every existing layout still draws.
- **NFR-004**: The action route MUST be rate-limited as the pull routes are.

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
- Notifying a sleeping reader. It learns of an approval when it wakes or sleeps.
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
| III. Remote-first | The one action route the constitution allows, token-gated. Presses are signed with a counter, and a page is verified before a button is enabled (FR-004 to FR-008). Tokens and secrets stay on the CLI (FR-011) |
| IV. Upstream hygiene | A `/plugins/` app. No firmware fork |
| V. Spec-driven | This spec, then its plan and tasks, then code |
| VI. Device profiles and devices | Every tool takes an optional `device_id`. The page carries no pixel size, and keys alone can answer it (FR-013) |
