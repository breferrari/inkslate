# Tasks: Macropad

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/macropad.md](./contracts/macropad.md)  
**Status**: Built, and run in the emulator on 2026-12-22. T216 waits for readers and blocks nothing.

Task ids continue from [spec 005](../005-frame-deck/tasks.md), whose last is T194. `[P]` marks a task that touches other files than its neighbours. `[US1]` to `[US4]` name the user story a task serves. A pass on real CrossPoint firmware in the emulator closes a task.

## M1: Actions on the host

- [x] T195 [US2] In `crates/inkslate-core`, add the action: name, label, taps, and command, each with its rule, and the file that holds them, owner-only and changed under a lock. `Debug` shows no command (FR-001, FR-002)
- [x] T196 [US1] In `crates/inkslate-core`, add states and last presses, kept apart from the actions (FR-008)
- [x] T197 [US2] In `crates/inkslate-cli`, add `inkslate action add`, `list`, `remove`, and `state`. Tests run the binary

## M2: The macropad on the host

- [x] T198 [US1] In `crates/inkslate-render/src/describe.rs`, describe a macropad: version 4, `key`, and rows for each orientation. A test with six of the longest keys under 1,024 bytes
- [x] T199 [US3] In `crates/inkslate-server/src/dock/macropad.rs`, set, read, and clear it whole. A layout, an image, and a playlist replace it, a playlist's step does not, and a removed action leaves it (FR-003, FR-004)
- [x] T200 [US4] Serve it as the first page, under an approval, with a deck's place and date. A reader without one is served the bytes of today (NFR-003)
- [x] T201 [US2] Keep one press counter for each reader, and take over the number of an older record (FR-011)
- [x] T202 [US1] Run a press by the contract: at most once, 5 seconds, 10 minutes, bounded output, no lock while waiting, `UNKNOWN` after a restart, and a log line without the command. Tests for a replay, a forged press, an action off the page, two presses at once, a slow command, one that fails, one that cannot start, and one that prints without end (FR-005 to FR-008, FR-012, SC-002)
- [x] T203 [US3] Add `inkslate macropad` and `dock_macropad`, and the tool to the list in `AGENTS.md`. A test over every tool's schema and answer finds no command (SC-003)

## M3: The app

Needs only the contract.

- [x] T204 [US1] In `apps/dock/src/describe.rs`, read versions 3 and 4 and draw `key`, live and dead
- [x] T205 [US1] Send on one tap or arm for two. Say `No answer` when a macropad's press gets none (FR-009)
- [x] T206 [US4] Turn pages with swipes and Up and Down, move with Left and Right, ask for the deck beside a macropad, and ask the host with Up and Down when there is no deck (FR-010)
- [x] T207 Walks for one and six keys, both orientations, every state, a forged page, no answer, keys alone, and a deck. Set the budget, and record the numbers in the plan (NFR-001, SC-007). On 2026-12-22: 110 walks for the whole app, none failed. The numbers are in the plan

## M4: The loop, in the emulator

- [x] T208 [US1] SC-001: by touch on the X4 Pro and the Picco, by keys on the X3, with a command that writes a file. On 2026-12-22, in the emulator: done on all three. Each press ran its command once, a double tap on a one-tap key included
- [x] T209 [US1] SC-004, and a command of 4 seconds for the wait the plan assumes. On 2026-12-22, in the emulator: a command of 4 seconds came back in its answer. One of 60 showed `RUNNING`, then its state at the next ask
- [x] T210 [US4] SC-005 and SC-006. On 2026-12-22, in the emulator: done
- [x] T211 [US2] A press whose answer is lost, pressed again: the command ran once. On 2026-12-22, in the emulator: the key said `No answer`, the second press got the state, and the command had run once
- [x] T212 [US1] The widest labels at 480 px and at 800x480. On 2026-12-22: 16 of the letter W wrap inside a key at 480 px in the emulator. 800x480 is covered by a walk only, for the firmware used keeps the app upright
- [x] T213 [US1] An app from before this spec shows its update screen, and answers an approval (NFR-004). On 2026-12-22, in the emulator: done on the X4 Pro

## M5: What the security review found

- [x] T217 [US2] Let a macropad's page expire, and take only the next counter (FR-013). On 2026-12-22: also run against the host program, with a press held back for 610 seconds
- [x] T218 [US2] Send a press once more in the app when its page only expired. On 2026-12-22, in the emulator: on the X4 Pro, the Picco, and the X3, the first press got `409`, the second `200`, and the command ran once
- [x] T219 [US2] One host for each data folder (FR-014)
- [x] T220 [US2] Refuse to remove a running action, and clear what an old one left before a name is used again (FR-015)
- [x] T221 [US2] Sync the folder after a file is replaced, create the data folder for its owner only, and take no reserved state from a command

## M6: To close

- [x] T214 [US2] A security review of M1 and M2, and its findings fixed. On 2026-12-22: eight findings, fixed as M5, and the attacks repeated against the host program with none getting through
- [x] T215 Update `README.md`, `ROADMAP.md`, the documents under `docs/`, spec 002's User Story 4, and `apps/dock/README.md`
- T216 is now `INK-14`. It read: T216 On readers, with the other open checks: how a one-tap key feels, and how long a press takes over Funnel. Blocks nothing

## Dependencies

M1 before M2. M3 beside both. M4 after M2 and M3. T214 before `main`.
