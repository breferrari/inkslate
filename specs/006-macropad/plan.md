# Implementation Plan: Macropad

**Branch**: `main` | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md) | **Status**: Follows the spec the owner approved on 2026-12-22. What was done is in [tasks.md](./tasks.md), and what is open is in [`backlog/`](../../backlog/tasks).

## Summary

The host keeps the operator's actions and one state for each. A macropad is a list of action names in a reader's slot, served as the first page with live keys. The press of spec 004 names an action, and the host runs its command and answers with the page.

## Decisions

| Subject | Decision | Why |
|---|---|---|
| Actions | `actions.json` in the data directory, readable by its owner only, changed under a lock of its own | It decides what runs. The devices file has the same protection |
| States and presses | `action-states.json`, apart from the actions | An agent may change a state. It must have no path to the file that holds commands |
| One state per action | Shared by all readers | A lamp is on or off, whichever reader shows it. It also stops two readers from starting one command twice |
| The macropad | `macropad.json` in the reader's slot: the page's identity and the names | The deck's pattern. Labels, taps, and states are read when it is served |
| What replaces it | `set_layout`, `set_image`, `set_chart`, and `set_playlist` remove it. A playlist's own step does not | A step is not the owner's choice of a new screen. A playlist that was running goes on under the macropad as the sleep frame |
| The counter | One file in the slot. The first read takes the number an older `approval.json` holds | Two counters would let a press for one page be sent again for the other |
| Running a command | `std::process::Command` with the stored arguments, no input, and a pipe for its output. A thread waits for it | No shell, and no new dependency |
| Its environment | The host's own, and nothing added | A value from the press is what the spec forbids |
| Its output | The host reads at most 256 bytes for the state and drops the rest without keeping it | A command that prints without end must not fill memory or block on a full pipe |
| Stopping it | The host ends the program it started. A program that one started may go on | Ending a whole group needs `unsafe` code or a new dependency. The CLI's help says so |
| Order of a press | Take the slot, check, store the counter, mark the action `RUNNING`, let the slot go, start, wait up to 5 seconds, answer | At most once, whatever fails after it. A slow command holds up nothing else |
| Locks | The slot first, then the states. Never the other way | One order cannot deadlock |
| A host that stopped | At its start, `inkslate serve` turns each `RUNNING` into `UNKNOWN` | It cannot know how the command ended. It must not run it again |
| Description version | 4, on a macropad only | Version 3 for the rest keeps apps in use working |
| Key height | Fixed in the app, the same in both orientations, and low enough for two rows at 480 px of height | A flexible frame cost about 1,800 bytes in the throwaway build, together with a text search |
| Keys and pages on button readers | Left and Right move the focus, Up and Down turn pages | Seen to work on X3 firmware |

## Memory

The finished app asks for 61,264 bytes of 61,440, which leaves 176. Its heap peaks at 4,528 of the 5,120 reserved, and its stack at 1,896 of 2,304. The next thing the app gains has to take room from something: the two reserves could give about 330 bytes and still keep 10 % over their peaks.

Before that, measured in the throwaway copy: 60,384 bytes of 61,440, with a macropad's heap peak at 3,848 and its stack at 1,832. The copy read one version, had no `No answer`, and did not ask with Up and Down when there is no deck.

If the finished app does not fit, things leave in this order: the state in small type under the label becomes part of the label's line; then a wrapped label becomes a cut one; then stop and ask the owner.

## What is assumed

| Assumption | Check |
|---|---|
| A press waits 5 seconds for its answer on firmware | The emulator, with a command of 4 seconds. Requests for the screen waited 20 |
| Labels of 16 characters fit a key at 480 px | The emulator, with the widest letters, and a walk at 800x480 |
| Two rows fit in landscape | A walk at 800x480 |
| The Picco behaves as the X4 Pro | The emulator |

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
|---|---|
| I. E-ink physics | Still keys, one redraw a press, and a time on the page |
| II. Thin device, smart host | The host picks the keys, the rows, and the states, and runs the commands. The app draws one new component and refuses versions it does not know |
| III. Remote-first | The one action route, with its signature, counter, and page check. The public listener gains no write but the press that exists. Actions and the secret stay on the CLI |
| IV. Upstream hygiene | A `/plugins/` app. No fork |
| V. Spec-driven | This plan follows its approved spec |
| VI. Device profiles and devices | Rows follow the reader's orientation. Every tool takes an optional `device_id`. Hardware tier: none beyond today's app |

**Gate:** Pass, with no exception and no amendment.

## Validation

1. Host: the four checks in `AGENTS.md`. Commands in tests are small programs that are on every platform the CI runs.
2. App: `cargo fmt --check`, `dsn check`, `dsn test`. Each new reference screen is opened before it is kept.
3. Emulator: SC-001, SC-002, and SC-004 to SC-006, with the host's log and what the commands wrote.
4. A security review of the host's side before it reaches `main`.
