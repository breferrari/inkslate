# Tasks: Local Frame Deck

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/deck.md](./contracts/deck.md)  
**Status**: The owner approved the spec and the plan on 2026-12-22. Built, and run on real firmware in the emulator the same day. The comparison in T169 is now `INK-12`, and T192 on readers is now `INK-13`.

Task ids continue from [spec 004](../004-agent-approvals/tasks.md), whose last is T165. `[P]` marks a task that touches other files than its neighbours and can run beside them. `[US1]` to `[US4]` name the user story a task serves.

Host tasks end with the four host commands of `AGENTS.md`. App tasks end with the app's three, and every new reference screen is opened before it is kept.

A pass on real CrossPoint firmware in the emulator closes a task. What only a panel can show is in B7, and nothing waits for it.

---

## B0 — Checks before the app

**Goal:** Each assumption in the plan is a measurement or a stop.

Throwaway work on a copy of the app, outside this repository. Its results go into `specs/005-frame-deck/plan.md`. The host's sections B1 to B3 do not wait for it. No task of B5 starts before it is done.

- [x] T166 [US1] Run the copy with X4 Pro and X3 firmware in the emulator against the host of B2, with a deck of four pages. Every page draws, and its tag verifies. On 2026-12-22, in the emulator: on the finished app, X4 Pro and X3 firmware, every page drew and verified
- [x] T167 [US2] Stop a host half way through the deck's body, in the emulator. The deck from before is whole after it. On 2026-12-22, in the emulator: the deck from before was whole after it. The firmware repeats a cut download about 20 times in two seconds, which takes a third of the host's default limit of 60 requests a minute
- [x] T168 [US1] Swipe down from the top edge, from near it, and in the middle, on the X4 Pro and the Picco firmware. Record which of them the firmware keeps for itself. On 2026-12-22, in the emulator: on both boards a swipe that starts in the top 100 px opens the firmware's control panel. One from 150 px down turns the page
- T169 is now `INK-12`. It read: T169 [US1] Measure how long the deck's request takes beside the screen's, in the emulator against a host on this machine. If it is longer than the screen's own, say so before B5. On 2026-12-22, in the emulator: the deck's request took about 80 ms on the X4 Pro and the X3, and 50 ms on the Picco. The screen's own was not timed on the reader, so the two are not compared. T192 times both over Funnel
- [x] T170 [US2] Look at the band at 480 px with the widest name of eight letters, `9/9`, and `No host, Dec 28, 20:48`, on X4 Pro firmware, and at 800x480. If the corner is cut, shorten the limit on names in the contract and the host. On 2026-12-22, in the emulator: at 480 px, seven or eight of the widest letters, such as `WWWWWWWW`, cut the time from `No host, Dec 28, 20:48`. Six fit, and so do `CALENDAR`, `HOMEWORK`, and `SHOPPING`. The owner kept the limit of 8 and accepted the exception
- [x] T171 Size the copy again on the app as it then is, with two full pages of 1,024 bytes. Record what it asks for and both peaks. Replaced by T186: the finished app was sized, not a copy

**Checkpoint:** The plan's table of assumptions is rewritten as measured, and the owner is told of anything that failed.

---

## B1 — The deck on the host

**Goal:** A deck is checked, kept, read back, and cleared.

- [x] T172 [US4] In `crates/inkslate-render/src/describe.rs`, describe a deck page: a name or the layout's, its place, and room for a dated time and a tag within 1,024 bytes. Add the first page's place to a stored description, cutting its longest text when it must. Tests for each layout's name, the limit with the longest payloads, and a first page that fits with nothing to spare (FR-004, FR-011)
- [x] T173 [US4] In `crates/inkslate-server/src/dock/deck.rs`, add the deck: one to eight pages with an optional name of its own type, checked whole and stored in one step as `deck.json` under the slot's lock. Read and clear it. A damaged record is set aside, and a new deck or a clear replaces it. Tests: a bad page refuses the set and the deck from before stays, the frame, the playlist, and an approval are untouched, and removing the reader removes its deck (FR-001 to FR-003, SC-004)
- [x] T174 [US4] In `crates/inkslate-cli`, add `inkslate deck set`, `show`, and `clear`, and the number of pages in `inkslate status`. Tests run the binary

**Checkpoint:** `inkslate deck set`, `show`, and `clear` work on a scratch data directory.

---

## B2 — The deck on the screen route

**Goal:** A reader with the token gets the deck, and one without a deck sees no change.

- [x] T175 [US1] In `crates/inkslate-server/src/pull.rs`, answer `GET /d/{device_id}/screen?deck` by the contract: pages of exactly 1,024 bytes, each with its place, its date, and its tag, or `none`. Tests for each row of the contract's table, `HEAD`, another query, and a pending approval (FR-005)
- [x] T176 [US2] While a deck is set, serve the first page with its place and a dated time, tagged. An approval keeps its own form. Tests for both (FR-011, FR-012)
- [x] T177 Test that a reader without a deck, before one is set and after it is cleared, is served the bytes of the stored description, the bare time, and the tag, and nothing else. Compare every route's answers between a host built before this spec and this one, over one data directory. Six states of one directory, 216 requests of the pull listener, none differed.

**Checkpoint:** `curl` against `inkslate serve` shows a deck of four pages.

---

## B3 — The tool

**Goal:** An agent can set the deck.

- [x] T178 [US4] In `crates/inkslate-server/src/mcp/`, add `dock_deck`, and the number of deck pages to `dock_status`. The list of tools in `AGENTS.md` changes in the same commit. Tests of set, read, clear, and a refused page over MCP (FR-002)

**Checkpoint:** An MCP client sets a deck and reads it back.

---

## B4 — The app of today against a host with a deck

- [x] T179 Run the app as it is, on real firmware in the emulator, against a host with a deck: it draws its screen, and an approval is answered (NFR-004, SC-008). Run on X4 Pro firmware on 2026-12-22: `PLAYING 1/4` with a dated corner, an approval pressed and read back on the host, and the first page again on the next tap.

---

## B5 — The app

**Goal:** The reader flips.

Waits for B0, and for the app to be free of other work.

- [x] T180 In `apps/dock/tests/`, add a walk with a description of exactly 1,024 bytes, asked for twice. The longest today is 738 bytes, and hides 280 bytes of heap. Set the heap's budget by it
- [x] T181 [US1] In `apps/dock/src/host.rs`, download the deck to the card and read one page of it. Keep both out of line, so their buffers are not in the caller's stack
- [x] T182 [US1] In `apps/dock/src/screen.rs`, turn pages with keys and with swipes up and down, in a ring, passing over a page that does not read. A tap and Confirm return to the first page and ask. A swipe right is not used (FR-007 to FR-009). A swipe left also turns to the next page, as the plan says
- [x] T183 [US3] Turn no page while a button is live, and ask for no deck then. A deck page's buttons are dead. Walks: a question under Next and under a swipe, and an approval page put in the deck (FR-010, FR-013)
- [x] T184 [US2] Show a deck page's date in the corner, keep the first page's `now` line with it when it has a date, and write `No host,` before a date. Put the line back into the page's own buffer: a copy took the heap past its limit (FR-012)
- [x] T185 Walks for a page whose tag fails, a deck without a network, both ends of the ring, a full page in both places, landscape, and keys alone. Open every new reference screen. The app has 67 walks
- [x] T186 Set the heap and the stack to at least 10 % over their peaks, update the budget, and record the numbers in the plan. If the app asks for more than 61,440 bytes, cut in the plan's order. 59,216 bytes asked for, with peaks of 4,520 for the heap and 1,876 for the stack

**Checkpoint:** The app's three commands pass within 61,440 bytes.

---

## B6 — The loop, in the emulator

**Goal:** Every success criterion is proved on real firmware against the real host.

- [x] T187 [US1] SC-001: every page both ways and around both ends, with keys on the X3 and with swipes on the X4 Pro and the Picco. Keep the host's log beside the screenshots. On 2026-12-22, in the emulator: done, with no request while pages turned
- [x] T188 [US2] SC-002: the app restarted with no Wi-Fi and a deck on the card, on the X3 and the X4 Pro. On 2026-12-22, in the emulator: done, and on the Picco too
- [x] T189 [US3] SC-003: an approval asked while page 3 is on the panel, brought up with Confirm, and answered with keys alone. On 2026-12-22, in the emulator: done on the X3. The host recorded one answer
- [x] T190 [US2] SC-005 and SC-006: a page altered on the way, an approval page in the deck, and a host stopped half way. On 2026-12-22, in the emulator: the altered page said `Not verified`, the approval page took no press, and the old deck stayed
- [x] T191 [US4] SC-004: a deck with a bad page refused, and the deck from before still served to the reader's next ask. On 2026-12-22, in the emulator: done

---

## B7 — One later session on readers

Blocks nothing. To run with the other open reader checks.

- T192 is now `INK-13`. It read: T192 On a touch reader and on one with keys: how far a finger must move for a swipe, whether `1/4` is enough to make the owner try one, how much a page ghosts through after several flips, and how long an ask takes over Funnel with a deck and without

---

## B8 — Documents

- [x] T193 [P] With the host side: `AGENTS.md`, `README.md`, `docs/architecture.md`, `docs/decisions.md`, `docs/ui-ux-mockup.md`, `ROADMAP.md`, the MVP spec's list of tools, and spec 002's User Story 2, FR-005, and questions 7 and 13. Each says what is built and that the app does not flip yet
- [x] T194 With the app: the same documents and `apps/dock/README.md`, for the finished deck. Set the status lines of this spec and plan

---

## Dependencies

- B1 before B2 and B3. B2 before B4 and before B0's T166, T167, and T169.
- B0 before B5. B5 before B6.
- B7 any time after B6. B8 follows what it describes.

## Out of this task list

Pictures as pages, new layouts, `Prev` and `Next` on the screen, setting one page alone, and the macropad.
