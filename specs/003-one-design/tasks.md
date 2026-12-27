# Tasks: One Design, Two Faces

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/screen-description.md](./contracts/screen-description.md)  
**Prerequisites**: constitution 1.7.1, and the first increment of [spec 002](../002-live-dock/tasks.md) through T074

Checkboxes were the implementation queue. The sections were completed in order unless a task was marked `[P]` (parallelizable). Task ids continue from spec 002's list.

Story labels: `[US1]` the two faces look alike, `[US2]` nothing goes stale by itself, `[US3]` every tap is answered. Setup and closing tasks carry none.

The throwaway build that measured memory is outside this repository. No code is copied from it. What it showed is in the spec.

Before a commit, the checks in `AGENTS.md` pass: the four host commands, and from `apps/dock/` the three app commands when that folder changed. Every new reference screen under `apps/dock/tests/golden/` is opened before it is kept.

## D0 — Does it fit?

**Goal:** Know whether the design fits the app's memory before anything else is written.

- [x] T082 In `apps/dock/src/describe.rs`, read version 2 as [the contract](./contracts/screen-description.md) defines it: the version line, `band`, `v`, `h`, `card LABEL`, `text body|bold|small`, `digits`, `squares`, `pill fill|line`, `rule`, `spacer`, and the `now` line. Remove version 1: the `title` line, `text title`, `badge`, `progress`, and `button`. Refuse a first line other than `inkslate 2`, an unknown line, a second card, and `squares` with a total over 8
- [x] T083 In `apps/dock/src/screen.rs`, draw every version 2 component: a full-width band in ink with the name in paper at its left and a fixed corner text at its right; a card with a heavy outline and its label in paper on ink at the top left; digits with a colon; squares; both pill kinds. Hide the toolkit's bar title and rule, and leave off the hint line
- [x] T084 Replace the fixtures under `apps/dock/tests/fixtures/net/` with one hand-written version 2 description for each of Command, Focus, Agent Feed, and Now Playing, following the screens in `docs/ui-ux-mockup.md`. Run `dsn test`, open each new reference screen, and keep it only if it matches the design
- [x] T085 Run `dsn check --budget` and `dsn report`. Record in `specs/003-one-design/plan.md`, under "What is measured and what is assumed", what the app asks for and the heap and stack peaks. If it asks for more than 61,440 bytes, fold the four full-page problem screens into one with a short reason and measure again. If it still does not fit, stop and ask the owner what to cut. Do not remove the picture fallback without the owner's word

**Checkpoint:** The four layouts draw in the design from fixtures, and the app is inside the ceiling. If not, the owner has chosen what goes.

---

## D1 — The corner

**Goal:** Every tap changes something the owner can see, and a screen never claims a time it does not have.

- [x] T086 [US3] In `apps/dock/src/screen.rs`, give the band's corner its four states from the contract: `as of` and the time from `now`; `Asking...` while a request is out, shown before the request blocks; `No host, as of` and the last time, in ink on paper, when a request fails after an answer in this run; `Kept screen`, in ink on paper, when it fails and the screen is the kept one
- [x] T087 [US3] In `apps/dock/src/host.rs` and `apps/dock/src/screen.rs`, split the `now` line from a fetched description. Compare the rest with what is on the panel. When they match, change only the corner's time. Keep the description on the card without its `now` line
- [x] T088 [US3] Keep a failed request from replacing a screen that is on the panel: the screen stays and the corner changes (FR-007). A full-page problem screen is for a start with nothing kept, a refused token, a refused version, and a missing settings file
- [x] T089 [US3] Add walks to `apps/dock/tests/inkslate-dock.scenarios`: a tap that finds the same description with a later `now`; a tap that finds a new one; a tap with the host absent after an answer; a start from the kept screen with the host absent; a refused version; a start with keys only, refreshing with Confirm. Open each new reference screen before keeping it. Done in part: the test runner's network fixtures cannot change during a walk, so a later `now` on the same screen and a host that goes away after an answer have no walk. T100 checks both on a reader
- [x] T090 Run the app's three checks and record the new memory numbers in `specs/003-one-design/plan.md`. The stop rule of T085 applies

**Checkpoint:** `dsn test` passes. A walk shows a tap with nothing new changing the corner only.

---

## D1b — Make room

**Goal:** The same screens in far less memory, so that spec 002's signed actions can fit on every board.

Added on 2026-12-21, after a throwaway build showed that a signed press did not fit beside the app as D0 and D1 left it.

- [x] T118 In `apps/dock/src/screen.rs`, return the screen's own stack from `body` in place of the toolkit's `NavigationScreen`, with the band from edge to edge and a 16-pixel margin around what is under it
- [x] T119 In `apps/dock/src/describe.rs`, read a description straight into views, with no tree kept, finding lines and words a byte at a time. The refusals of T082 hold
- [x] T120 In `apps/dock/src/screen.rs`, draw each problem with the band, a label, its reason, and how to try again, in place of the toolkit's empty-state page and button. A problem screen's corner is empty unless the host is being asked
- [x] T121 Run the app's three checks, open every reference screen that changed, and record the memory numbers in `specs/003-one-design/plan.md`

**Checkpoint:** 16 walks pass, and the app asks for 50,816 of 61,440 bytes.

---

## D2 — The host describes the design

**Goal:** The host serves version 2 for the four layouts, with nothing in it that goes stale.

- [x] T091 [US2] In `crates/inkslate-render/src/layout/focus.rs`, add optional `starts` and `ends` to `FocusPayload`, each `HH:MM` on a 24-hour clock, checked in `validate`. A payload without them is still accepted (NFR-004). Unit tests beside the code
- [x] T092 [US1] In `crates/inkslate-render/src/describe.rs`, write version 2: the band with the layout's name, at most one card with its label, `digits` from a Focus end time, `squares` from its sessions, pills for Command's feed states, and no `title`, `badge`, `progress`, or `button`. Keep the 1,024-byte limit, the 240-byte cut, and the middle-dot rule, and replace the ellipsis character with three full stops (FR-009)
- [x] T093 [US2] In `crates/inkslate-render/src/describe.rs`, leave out every value that changes with time alone: no countdown, no elapsed time, no percentage (FR-006). The payload-age stamp is not in the description. The app's corner takes its place
- [x] T094 [P] [US1] Tests in `crates/inkslate-render/src/describe.rs` and `crates/inkslate-render/tests/`: one description per layout in version 2; Focus with and without times; a Command with no next event; a feed with one item and with none; the limit still met by a Command with three long feeds; the ellipsis replaced
- [x] T095 [US3] In `crates/inkslate-server/src/pull.rs`, add `now HH:MM` in the host's local time as the last line of a served description. It is not stored. Tests: the line is present on `200`, the stored file has none, and the body stays within 1,024 bytes
- [x] T096 [P] Update the `dock_set_layout` tool's description of the `focus` payload wherever `crates/inkslate-server` documents it, and the payload reference in `docs/`, for `starts` and `ends`
- [x] T097 Replace the fixtures of T084 with descriptions the host's tests produced, run `dsn test`, and open any reference screen that changed. Done in part: the fixtures already matched what the host writes, line for line, except one filled pill in the Command fixture. The host writes every pill as `line`, because no payload says a feed needs a look. The fixture keeps its filled pill so that a walk still draws one

**Checkpoint:** The four host commands pass. By hand: set each layout, request `/d/{device_id}/screen` with the token, and read a version 2 description that ends in `now`.

---

## D3 — On a reader, awake

**Goal:** See the design on the panel before the host's layouts are redrawn to match it.

These tasks need the owner's reader, the host running, and Funnel on. Ask before turning Funnel on, and turn it off afterwards.

- [x] T098 Build the app with `dsn build`, copy it to the reader's card, verify the copy, and eject the drive
- [x] T099 [US1] Set each of the four layouts and have the owner photograph each in light and dark mode. Record in `specs/003-one-design/spec.md`, in a dated section, what drew as designed and what did not. Done in part: dark mode only
- [x] T100 [US3] SC-003 and SC-004: five taps with nothing new, then a tap with the host stopped. Record what the corner showed, whether the rest of the panel visibly changed, and what ghosting was left. Done in part: the taps were not counted for ghosting
- [x] T101 [US2] SC-002: set a Focus layout that ends in a few minutes, leave the reader untouched past that time, and record what the screen says. In the emulator on 2026-12-22, on the X4 Pro firmware: past its end the screen still said `ENDS AT 12:33` and `as of 12:32`, and a tap changed only the time in the corner. It counts nothing down, so nothing on it became false. A reader is a later double check
- [x] T102 Sleep the reader with the host up and record whether the sleep frame was pulled on this firmware. If it was not, stop and ask the owner before D4

**Checkpoint:** The owner has seen the design on the reader and says whether anything must change before the host matches it. Changes to the design go to `docs/ui-ux-mockup.md` and the spec first.

---

## D4 — The sleep frame in the same design

**Goal:** The host's four layouts are stills of the same screens.

- [x] T103 [US1] In `crates/inkslate-render/src/layout/parts.rs`, add the shared parts, every size taken from the painter's scale and the frame's size: the band with its name and a right corner text; a card with a heavy outline and an inverted corner label; a pill in both kinds; seven-segment digits with a colon; session squares; a rule; wrapped text cut at a line limit. Ink and paper only. Done in part: the pill is drawn outlined only, since no payload asks for a filled one
- [x] T104 [P] [US1] Redraw `crates/inkslate-render/src/layout/focus.rs` with the shared parts: the task, the squares, `ENDS AT` and the digits when `ends` is given, and the next task in the card
- [x] T105 [P] [US1] Redraw `crates/inkslate-render/src/layout/command.rs`: the next event in the card, the feeds as ruled rows with pills, headed `when it slept`
- [x] T106 [P] [US1] Redraw `crates/inkslate-render/src/layout/agent_feed.rs`: the newest item in the card, the rest as ruled rows, no new-item marks
- [x] T107 [P] [US1] Redraw `crates/inkslate-render/src/layout/media.rs`: headed `LAST PLAYED`, no playing state, no elapsed time, the artwork kept when the caller sends it and dithered to the panel's levels
- [x] T108 [US2] In `crates/inkslate-render/src/layout.rs` and the parts, move the payload-age stamp into the band's corner as `as of` with the date and the time, and remove the stamp at the bottom (FR-004). A frame set without a stamp shows an empty corner
- [x] T109 [US1] Tests in `crates/inkslate-render/tests/layouts.rs`: each layout at two profile sizes and both orientations (FR-011); no pixel outside an artwork is a gray level (FR-002); a long title, task, and message wrap and are cut without running under another part; Focus without times; the 1-bit `mono1` output of each layout. Done in part: the 1-bit output is tested for three layouts, and Command only in four grays
- [x] T110 Confirm SC-006: the MVP's tests for the BMP format, the palette, rotation, the playlist, and the MCP tools pass with no change to what they assert. Where a test asserted an old layout's look, rewrite it for the new one and say so in the commit message
- [x] T111 Render each layout for the reference profile in portrait and landscape, open every image, and compare each with the simulator's sleep frame and the photographs from T099. Done in part: every layout was opened in portrait and landscape without artwork, and Now Playing with artwork in portrait only. The comparison with the reader is T112

**Checkpoint:** The four host commands pass, and every rendered frame has been looked at.

---

## D5 — On a reader, asleep

**Goal:** The owner accepts each pair as one design.

- [x] T112 [US1] SC-001: for each of the four layouts, photograph the reader awake and then asleep. Record the pairs and the owner's verdict in `specs/003-one-design/spec.md`. Done without photographs: the owner reported each pair, and the host recorded each pull
- [x] T113 Fix what the owner rejects, by the design document first and then the renderer that is off, and repeat T112 for that layout. Nothing was rejected

**Checkpoint:** Four accepted pairs.

---

## D6 — Documents

**Goal:** Every document says what is built.

- [x] T114 [P] In `docs/mockup/index.html`, make the body size the default title setting and label the large one as the test runner's. Recapture any preview under `docs/mockup/previews/` that changes, and open each. The body size was already the default, so no preview changed
- [x] T115 [P] Update `docs/ui-ux-mockup.md`: the status note says which parts both renderers now draw, and anything the reader checks changed. Mark `docs/frame-layouts-mvp.md` as a record of the earlier look
- [x] T116 [P] Update `docs/architecture.md`, `docs/decisions.md`, `ROADMAP.md`, `README.md`, `apps/dock/README.md`, and `AGENTS.md` for version 2, the band, and the redrawn sleep layouts. Mark version 1 of the contract as replaced
- [x] T117 Set the status lines of `specs/003-one-design/spec.md` and `plan.md`, tick this list, and note in `specs/002-live-dock/tasks.md` which of T075 to T077 this work answered

---

## Dependencies

- D0 blocks everything. Its stop rule is the plan's first assumption.
- D1 needs D0, and D1b needs D1. D2 needs only the contract, and may run beside D1, but T097 needs both.
- D3 needs D1 and D2.
- D4 needs the owner's word at the D3 checkpoint. T103 blocks T104 to T108, which touch different files and may run in parallel.
- D5 needs D4. D6 needs D5, except T114, which needs nothing.

## Out of this task list

A cover in the app, pictures inside a described screen, new-item marks, the event after next, signed actions, approvals, the macropad, the deck, a host typeface that matches the reader's, and a refresh mode for apps. Each needs its own plan.
