# Tasks: Agent Approvals

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/actions.md](./contracts/actions.md)  
**Status**: The owner approved the plan on 2026-12-21.

Task ids continue from [spec 003](../003-one-design/tasks.md), whose last is T121. `[P]` marks a task that touches other files than its neighbours and can run beside them. `[US1]` to `[US3]` name the user story a task serves.

Host tasks end with the four host commands of `AGENTS.md`. App tasks end with the app's three, and every new reference screen is opened before it is kept.

---

## A0 — Checks before building

**Goal:** Each assumption in the plan is a measurement or a stop.

Throwaway work, outside this repository. Its results go into `specs/004-agent-approvals/plan.md`.

- [x] T122 Size a build of the app with tag verification beside the signed press, the two-tap buttons, and version 3's lines. Record the bytes asked for and the heap peak on the longest page. Stop if it is over 61,440. Done in part: 55,136 bytes with verification in the throwaway build. The heap peak was not measured
- [x] T123 Confirm the runtime's `hash` call accepts a 1,024-byte description with an HMAC block before it, from the runtime's source and one run in the `dsn` test runner. Done from the source. Not run
- [x] T124 Find what the runtime does when a request gets no answer: how long it waits and what it returns. Read the firmware source, then time it in the emulator with the host stopped. Done from the source: 60 seconds a socket step. Not timed in the emulator
- [x] T125 In the emulator on a board without touch, confirm Up and Down move the focus between two buttons and Confirm presses one. This needs a firmware build for that board. If none can be had, say so and leave SC-006 open. Done on 2026-12-22 on the X3 firmware in the emulator: Down and Up moved the focus, Confirm pressed `Approve` twice, and the host recorded it. In the test runner as a board with keys alone, Next and Confirm reach both buttons and the press goes out (walk `approval-keys`)
- [x] T126 Find whether a `dsn test` fixture can answer a POST. If not, record that presses are covered by T152 alone. Yes
- [x] T127 Run the app in the emulator against the host on this machine, with a settings file on the emulated card. Record the address that works and whether the app's HTTPS-only rule allows it. If it does not, say what T152 uses instead. Yes, over plain http to 10.0.2.2

**Checkpoint:** The plan's "assumed" list is rewritten as measured, and the owner is told of anything that failed.

---

## A1 — The secret and the approval

**Goal:** The host can hold an action secret and one approval per device.

- [x] T128 In `crates/inkslate-core/src/token.rs`, or a module beside it, add `ActionSecret`: 32 bytes from the system's randomness, written as 64 hex digits, checked at the boundary, and silent in `Debug`. Unit tests beside the code
- [x] T129 In `crates/inkslate-core/src/device.rs`, give a `Device` an optional action secret, absent in every existing devices file, which must still load (NFR-003). Tests with a file written before this change
- [x] T130 [P] In `crates/inkslate-core`, add the `Approval` model: an id, who asks, the question, the context, up to three facts, up to three change lines, a time limit of 15 minutes by default and 24 hours at most, and a state of pending, approved, rejected, withdrawn, or expired with its time. Limits are checked once, in its constructor. A pending approval past its limit reads as expired, with no timer (FR-001, NFR-005)
- [x] T131 In `crates/inkslate-cli`, add `inkslate device actions enable`, `rotate`, and `disable`. `enable` and `rotate` print the secret once, with the line to add to the `dock` file. Nothing else prints it (FR-011). Tests of the public API in `tests/`

**Checkpoint:** `inkslate device actions enable desk` prints the secret once, and `inkslate device list` shows only that actions are on.

---

## A2 — The page

**Goal:** A pending approval has a description with a tag, and a sleep frame.

- [x] T132 [US1] In `crates/inkslate-render/src/describe.rs`, write version 3: `page`, `count`, and `button`, by [the contract](./contracts/actions.md). Every version 2 test passes with only its version line changed
- [x] T133 [US1] Describe an approval in `crates/inkslate-render`: the band `APPROVAL`, the card with who asks, the question in bold, and the context, the facts as ruled rows, the change lines, and `Reject` and `Approve` in one row with `Approve` filled. A decided approval has the band `APPROVED` or `REJECTED`, what was decided, when, and no buttons. An approval that is withdrawn or expired has no page: the reader gets what is underneath. Tests for each state and for the 1,024-byte limit with the tag's room kept
- [x] T134 [US2] In `crates/inkslate-server`, compute the tag when any description is served to a device with an action secret: HMAC-SHA256 over the body with its `now` line. This covers the four layouts too (FR-007). A device without a secret is served every page without `page`, `count`, `tag`, or buttons, and the four layouts keep fitting 1,024 bytes with the tag. Add the HMAC dependency once, in `[workspace.dependencies]`. The dependency is `hmac`
- [x] T135 [P] [US3] In `crates/inkslate-render/src/layout/`, draw the `WAITING` sleep frame with the shared parts: the request, and `Wake the reader to answer` where the buttons would be. Tests at two sizes and both orientations, and no control on it (FR-012)
- [x] T136 Render the `WAITING` frame for the reference profile in portrait and landscape and open both. Opened at 480×800 and 800×480

**Checkpoint:** The four host commands pass, and the sleep frame has been looked at.

---

## A3 — The action route

**Goal:** A signed press changes an approval once, and nothing else changes it.

- [x] T137 [US1] In `crates/inkslate-server/src/pull.rs`, add `POST /d/{device_id}/action`: the pull token, the body, the signature, the page, the counter, the approval's time limit, and the action, in that order, by the contract's table of responses. An accepted press settles the approval, stores the counter, and answers with the decided page
- [x] T138 [US2] Tests in `crates/inkslate-server/tests/`: `200` once; the same request again is `409` and records nothing; a wrong signature, a malformed body, and an action not on the page are each `403`; an earlier page is `409` with the current page; a press after the time limit is `409`; a reader with no secret is `401`; no token and a wrong token are `401` with the same body; the rate limit answers `429`; a GET on the route is not found (SC-002). A body over 512 bytes is `413`
- [x] T139 [US2] A test that a page's tag sent as a press's `mac`, and a press's `mac` set as a page's tag, are both refused (FR-008)
- [x] T140 Confirm no log line, error, or `Debug` output in the route holds a token, a secret, or a signature, with a test that captures them. Done in part: `Debug` output, errors, and what the tools and `status` return are tested. The route's log line holds the path and the status only, and is not captured by a test

**Checkpoint:** SC-002 holds in the host's tests.

---

## A4 — The tools

**Goal:** An agent can ask, read the answer, and withdraw.

- [x] T141 [US1] In `crates/inkslate-server/src/dock.rs`, add ask, outcome, and withdraw. Asking while one is pending is refused. While one is pending, the screen route serves its page and the frame route its `WAITING` frame, and a layout, an image, or a playlist step is stored underneath as usual. When it is answered, withdrawn, or expired, both routes serve what is underneath again (FR-002). Tests: a layout set while pending shows after the answer, a playlist keeps stepping, and an expired approval gives way with no call from anyone. Asking on a reader with actions off is refused too. Expiry is tested with a one-second limit
- [x] T142 [US1] In `crates/inkslate-server/src/mcp/`, add `dock_ask`, `dock_answer`, and `dock_withdraw`, each with an optional `device_id`. None returns a token or a secret. Tests beside the existing tool tests
- [x] T143 [P] In `crates/inkslate-cli`, add `inkslate approval ask`, `status`, and `withdraw`
- [x] T144 Update the MCP tool list in `AGENTS.md` and in `specs/001-smart-dock-mvp/spec.md` to eight tools, and say in the commit message that this plan decided it

**Checkpoint:** An approval asked over MCP reads back as pending, and a press in a host test turns it to approved.

---

## A5 — The app

**Goal:** The app verifies a page, presses, and says what happened.

- [x] T145 [US2] In `apps/dock/src/host.rs`, read the optional third line of the settings file, and add HMAC-SHA256 over the runtime's `hash` call. A file with two lines works as before. Reuse from the throwaway build of T122 is allowed here
- [x] T146 [US2] In `apps/dock/src/describe.rs`, read version 3. An app with a secret verifies the tag of every page before building views, with buttons or without. On a missing or wrong tag it draws the page with buttons outlined and inert, and the corner says `Not verified`. An app without a secret ignores the tag and enables nothing (FR-007). A button on a page without its `page` and `count` lines is drawn inert, not refused
- [x] T147 [US1] In `apps/dock/src/screen.rs`, add the two-tap button: the first tap arms and relabels it, a second sends, any other input disarms (FR-009). Up and Down move the focus and Confirm presses, by what T125 found. In the test runner with keys alone, Next moves the focus and Confirm taps. Any tap or key but the second tap disarms
- [x] T148 [US1] In `apps/dock/src/host.rs` and `screen.rs`, post the press and draw the answer: `Sending...` in the corner, then the page from a `200` or a `409`, or `Not sent` with the buttons kept (FR-010)
- [x] T149 Rewrite the fixtures under `apps/dock/tests/fixtures/` to version 3, and add a pending page, a decided page, a page with a wrong tag, and a settings file with a test secret that exists nowhere else. The pages and their tags were served by a real host on this machine, with a secret used nowhere else
- [x] T150 Add walks to `apps/dock/tests/inkslate-dock.scenarios`: the pending page; one tap arms; a tap elsewhere disarms; the wrong tag shows no enabled button and `Not verified`; a layout with a wrong tag says `Not verified` too; no secret shows no enabled button; and, if T126 allows, two taps reach the decided page and a failed press says `Not sent`. Eleven walks, the press and the failed press among them
- [x] T151 Run the app's three checks, open every reference screen that is new or changed, update the budget, and record the memory numbers in `specs/004-agent-approvals/plan.md`. 58,272 bytes. A page whose seventieth byte from the end was a `t` lost its last lines: the Command reference screen caught it, and it is fixed

**Checkpoint:** SC-003, SC-004, and SC-005 hold in the test runner.

---

## A6 — The whole loop

**Goal:** An approval asked by an agent is answered on a reader.

- [x] T152 [US1] In the emulator against the host on this machine: ask over MCP, tap twice, read the outcome. Then replay the recorded press and confirm the host refuses it. Keep the screenshots outside the repository and record the result in the spec. Done on the X4 Pro firmware in the emulator: the page, one tap, `Tap again`, a second tap, `APPROVED`, and the host read approved. The same press sent again, and one with the next counter, were each answered 409
- [x] T153 [US1] On the owner's reader, with the host and the Funnel up by the owner's leave: enable actions, put the line on the card, ask, approve, and read the outcome (SC-001). Then ask again and reject. Done on an X4 Pro on 2026-12-21, on firmware `2.1.0-dev-feat/dessen-apps-2b33b8f8`: one request approved, one rejected, a third approved, each read on the host. One second tap on `Approve` was taken as a tap on the background and sent nothing; it did not recur on a slower tap. After the first press the owner did not notice `Sending...` in the corner, so the pressed button now says it and both buttons are drawn disabled until the host answers
- [x] T154 [US3] Sleep the reader with an approval pending, and again once it is decided. Record that the first sleep frame was `WAITING` and the second the layout underneath. Then ask with a one-minute limit, leave it, and record that the agent read `expired` and the reader showed the layout again. In the emulator on 2026-12-21, with the sleep plugin on the card: the sleep with a request pending pulled the `WAITING` frame, and the sleep after the answer pulled the layout. On 2026-12-22, also in the emulator, a request with a one-minute limit was left alone: the host read `Expired`, and the next tap drew the layout again. Closed on the emulator; a reader is a later double check
- [x] T155 [US2] Rotate the secret on the host without updating the card, and record that the page drew with no enabled button. In the emulator on 2026-12-22, on the X4 Pro firmware: the page said `Not verified`, both buttons were drawn disabled, two taps on `Approve` sent no press, and the approval stayed pending. Closed on the emulator; a reader is a later double check

**Checkpoint:** The owner has answered an approval on the reader and seen the agent read it.

---

## A8 — Found on readers

Found on 2026-12-21, after the list above was written.

The owner's rule from 2026-12-22: a pass on the reader's firmware in the emulator closes a task, and readers are checked together later. `T160` and `T162` wait for that session, because they are about the panel itself. They block nothing.

- T160 is now `INK-2`. It read: T160 [US1] On a BOOX Tiles (profile `boox-picco`), `Approve` takes its two taps and the host records it, and a tap on `Reject`, the bottom-left button, does nothing the owner could see. `Reject` worked on the X4 Pro the same night. Find which it is: where the panel reports that corner, a corner the firmware keeps, or the app. Start by asking what one tap on `Reject` does: nothing, `Asking...` in the corner, or `Tap again` that then fails. On 2026-12-22, with the Picco firmware in the emulator, two taps on the middle of `Reject` were recorded by the host with the build of `c8ca8c4`, so neither the app nor that firmware blocks it. In that build no tap below y=779 or left of x=19 reached the button, and each asked the host again. A low tap is therefore one explanation, not a proven one. Try the build of `T161` on the Tiles
- [x] T161 [US1] On the X4 Pro one second tap on `Approve` was taken as a tap on the background. The buttons are the toolkit's capsules, about 50 px tall at the bottom edge. Done on 2026-12-22: each is 88 px tall and takes half the row, 218 px on a 480 px panel. The app asks for 59,488 bytes, 64 fewer than before, with 1,952 left. In the emulator, taps near the corners of both buttons were taken on the Picco and X4 Pro firmware. The last 16 to 20 px of the panel still take no press. Not yet tried on a reader, see `T162`
- T162 is now `INK-1`. It read: T162 Copy the current build to the owner's X4 Pro: its card holds the build of `b16489e`, where a disabled button is a square outline. The Tiles' card holds an older one too, from before the buttons of `T161`. Then tap both buttons on both readers, and look at the dotted grey outline on both panels: a dither may print as a solid line

Found in a review of the host on 2026-12-21:

- [x] T163 [US1] Hold a lock for each change to a reader's slot and to the devices file, and give every staging file its own name. Before this, a press and a withdrawal at the same moment could each be told they had won, or damage `approval.json`
- [x] T164 [US1] Take the approval's id in `dock_answer` and `dock_withdraw`, and refuse another approval's id. Before this, an agent could read a later approval's `approved` as its own
- [x] T165 [US3] Serve the frame and the screen when `approval.json` cannot be read, and let the next approval replace it. Before this, both routes answered `500` until the file was deleted by hand

---

## A7 — Documents

- [x] T156 [P] Update `docs/architecture.md`, `docs/decisions.md`, and `ROADMAP.md` for the action route, the tag, and the approval. Mark version 2 of the contract as replaced
- [x] T157 [P] Update `README.md`, `apps/dock/README.md`, and `docs/ui-ux-mockup.md`: what is built, the new line of the settings file with a placeholder value, how to enable actions, and that the reader is not told when an approval is waiting
- [x] T158 In `specs/002-live-dock/spec.md`, mark open questions 5, 6, and 9 to 13 as answered here, amend FR-008 and the `action_token` entity to say the pull token gates the route, and mark User Story 3 as built by this spec
- [x] T159 Set the status lines of this spec and plan, and tick this list

---

## Dependencies

- A0 before everything. A1 before A2, A3, and A4.
- A2 before A3. A3 before A4's checkpoint.
- A5 needs A0 and the contract only, and may run beside A3 and A4. T149 needs T133's descriptions.
- A6 needs A4 and A5. A7 last.

## Out of this task list

The macropad, the frame deck, pictures in a page, a queue or history of approvals, and waking a sleeping reader. Each needs its own plan.
