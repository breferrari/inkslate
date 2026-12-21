# Implementation Plan: One Design, Two Faces

**Branch**: `main` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md) | **Status**: Approved by the owner on 2026-12-21. Sections D0 to D4 of [tasks.md](./tasks.md) are built. The owner accepted the four pairs on a reader the same day.

## Summary

Draw the four layouts the host already has in one design on both faces. The app gets a second version of the screen description that carries the design's elements, and a band that answers every tap. The host redraws its four sleep layouts with the same elements, in ink and paper, with a dated band.

The work is ordered by risk. The app's memory is the tightest limit, so the app is built and measured first. The host's layouts change last, after the app has shown on a reader what the design really looks like.

## Scope

| In this plan | Left out |
| --- | --- |
| Screen description, version 2 | A cover on Now Playing in the app, and pictures inside a described screen |
| The app: band, card with a corner label, digits, session squares, pills, the corner's states | Marks on new feed items |
| The host: descriptions in version 2, and the time of each answer | The event after next on Command |
| The host: the four sleep layouts in the design | Signed actions, approvals, macropad, deck ([spec 002](../002-live-dock/spec.md)) |
| `focus` payload: start and end times | A refresh mode for apps, which the runtime does not offer |
| Simulator and documents brought in line with what is built | A typeface on the host that matches the reader's |

Requirements covered: FR-001 to FR-011, NFR-001 to NFR-004. FR-012 binds spec 002's later screens and needs no work here.

## Technical context

**Language/Version**: Rust. Host: the existing workspace. Reader: the `no_std` `dessen` app in `apps/dock/`, built with `dsn`.  
**Primary Dependencies**: None added on either side.  
**Storage**: Unchanged. The description stays one file in the device's frame slot. The app keeps the last description on the card.  
**Testing**: Host: `cargo-nextest`. Reader: `dsn check` and `dsn test`, with every new reference screen opened before it is kept.  
**Target Platform**: Unchanged from [spec 002's plan](../002-live-dock/plan.md).  
**Project Type**: Host service plus one reader app, in one repository.  
**Performance Goals**: None new. A tap that finds nothing new changes the corner and nothing else.  
**Constraints**: The app asks for at most 61,440 bytes. A description is at most 1,024 bytes. The reader has one type size for words and no grays. Every frame an app draws is a fast refresh.  
**Scale/Scope**: Four layouts, two faces, one description version.

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
| --- | --- |
| I. E-ink physics | Still screens. Interface elements are ink and paper, two of the four native levels. Pictures keep the panel's grays and are the only dithered areas. The sleep frame keeps one payload-age stamp, now in the band. Nothing counts down |
| II. Thin device, smart host | The host chooses the content and the components. The app lays out a description from a fixed vocabulary and refuses a version it does not read |
| III. Remote-first | No new route. The description stays a read-only GET under the device's pull token. Version 2 has no action that reaches the host |
| IV. Upstream hygiene | A `/plugins/` app on the upstream runtime. The firmware facts this plan relies on are read from its source and named in the spec |
| V. Spec-driven | Spec, then this plan, then `tasks.md`, then implementation. One throwaway build measured memory before this plan. It lives outside the repository and gets no features |
| VI. Device profiles and devices | Every size on the host comes from the profile and its orientation. The description carries no pixel size |

**Gate:** Pass. No amendment is needed.

## Decisions

Each answers an open question in the spec, or a choice the spec left to the plan.

| Question | Decision | Why |
| --- | --- | --- |
| Where does `as of` get its time? | The host adds the time to each answer. The app shows it and leaves it out when it compares two answers | The reader's clock can be unset. The host's time is the one the owner trusts |
| What does a kept screen say before the host has answered? | `Kept screen` in the corner, with no time | The kept time could be from another day, and a bare time would read as today |
| Does the app still read version 1? | No. The host writes version 2 only, and the app reads version 2 only | Two parsers do not fit. An older app already refuses with its update screen |
| What leaves the app to make room? | Nothing the owner would miss. The toolkit's navigation screen, its empty-state page, and the tree between a description and its views are gone. The picture fallback stays | See [the measurements](./spec.md#measured-in-a-throwaway-build-2026-12-21) |
| Keys only: how to refresh? | Confirm refreshes, as today. No screen in this plan has a control | The question returns with spec 002's controls |
| Grays in the sleep frame? | Only inside pictures | The spec says so |
| Artwork on the sleep frame of Now Playing? | Kept when the caller sends it, placed as the design shows. The app shows none in this pass | The host already draws it. Taking it away would lose something built |
| The host's typeface? | Stays Noto Sans, at sizes set from the reader's line heights | The reader uses Ubuntu. Shipping that font on the host is a new asset under its own licence, and is left to the owner |
| Which face does a reader sleep to? | Unchanged: whatever was set last | A default is a product choice, and nothing here needs it |

## Research

| Topic | Finding | Source |
| --- | --- | --- |
| Title face | The firmware binds an app's title slot to the body font | Spec, Before the plan |
| Refresh | Always fast for an app, no count toward a full one, no mode in the app's call | Spec, Before the plan |
| Memory | The design's elements cost about 3 KB of code. With the progress bar gone the app asked for 61,216 bytes, 224 under the ceiling. Not yet in that number: the corner's states, a full-width band, the card's label | Spec, Measured in a throwaway build |
| Toolkit bar | A screen can hide the toolkit's title and rule. Its hint line is separate and is left off | The throwaway build |
| Reader clock | The runtime has a wall clock that reports when it is unset | `dessen` SDK, `dsn_clock` |
| Reader fonts | Ubuntu regular and bold, at 10 and 12 points | CrossPoint `lib/EpdFont/builtinFonts/` |

## What is measured and what is assumed

Measured: the list above, and the app itself after section D0 of the tasks (2026-12-21):

| What | Number |
| --- | --- |
| The app asks for | 60,784 of 61,440 bytes, 656 spare |
| Code | 49,160 bytes |
| Heap peak | 5,352 of 6,144 bytes, on the longest description |
| Stack peak | 2,132 of 2,568 bytes |

That build reads version 2 only and draws every component, with a full-width band and the card's corner label. Nothing was cut beyond version 1's unused components: the problem screens and the picture fallback are still there. The corner's states are not in it yet.

After section D1, with the corner's four states and the two-step refresh: the app asks for 60,256 bytes, 1,184 spare, with code at 48,848 bytes. The corner first cost 2,300 bytes and put the app over the ceiling. A search for a string inside a string and the standard number parser were most of it, and a byte scan and a four-digit parser took their place. Heap and stack peaks did not move.

After section D1b, which rebuilt the app around three changes: the app asks for 50,816 bytes, 10,624 spare, with code at 39,828 bytes and a heap peak of 4,360 bytes.

- The screen is no longer wrapped in the toolkit's navigation screen. A single screen that is never pushed uses none of its bar, and the wrapper cost about 4,400 bytes. The band now runs from edge to edge. Leaving the app is the Back key or the system's edge swipe, which the toolkit's input layer handles with or without the wrapper.
- A description is read straight into views. There is no tree in between, and lines are found a byte at a time.
- A problem is drawn with the same parts as any screen, in place of the toolkit's empty-state page and its button.

A throwaway build of this structure with a button, a two-tap confirm, and a signed press asked for 56,240 bytes. The same build with compressed instructions asked for 42,160, but a reader refuses such an app unless its firmware is built with `DVM_RVC=1`, which the `feat/dessen-apps` branch of CrossPoint did not set on 2026-12-21. The app stays uncompressed.

Also seen in the test runner: the toolkit keeps the room of its bar above the band when the bar's title and rule are hidden, because the Back button and the network sign live there. A text longer than the panel runs off the bottom, so the host must keep to the line limits of the design.

Assumed, each with the task that will check it:

- The whole design fits in 61,440 bytes after the first two cuts. The first app task builds every element and reports memory before anything else is written.
- A fast refresh of a screen where only the corner changed leaves the rest visibly alone. The toolkit redraws the whole frame into memory, so this depends on the panel. Checked on a reader.
- The sleep pull works on the firmware that runs the app. Checked on a reader before the host's layouts change.
- A description of each layout in version 2 fits in 1,024 bytes as often as version 1 did. Checked by the host's tests.

If the first assumption fails, work stops and the owner chooses what to cut.

## Data model

| Entity | Change |
| --- | --- |
| Description | Version line `inkslate 2`. The components are in [the contract](./contracts/screen-description.md) |
| Answer time | A last line the host adds when it serves a description. It is not stored with the description |
| `focus` payload | Two optional fields, `starts` and `ends`, each `HH:MM` on a 24-hour clock. A payload without them still renders, without digits |
| Kept screen | The last description read without error, stored without its answer time |
| Sleep frame | Unchanged as a file: the 2-bit or 1-bit BMP of the MVP. Its content is the design, without controls, with `as of` and the date and time the payload was set |

Rules:

- The description and the frame are still written in one publish step.
- The answer time is in the host's local time, like the stamp.
- The app treats two answers as the same when they differ only in the answer time.

## Contracts

- [Screen description, version 2](./contracts/screen-description.md). It replaces [version 1](../002-live-dock/contracts/screen-description.md), which stays on record.

The frame contract in the MVP plan does not change.

## Project structure

```text
apps/dock/src/describe.rs                  # reads version 2
apps/dock/src/screen.rs                    # the band and its corner, the design's elements
apps/dock/tests/                           # walks and reference screens for the new look
crates/inkslate-render/src/describe.rs     # writes version 2
crates/inkslate-render/src/layout/parts.rs # band, card, pill, digits, squares, shared by the four layouts
crates/inkslate-render/src/layout/*.rs     # command, focus, agent_feed, media in the design
crates/inkslate-server/src/pull.rs         # adds the answer time to a description
specs/003-one-design/contracts/            # the format
docs/                                      # what is built, kept true
```

## Order of work

1. **Contract and app skeleton.** Version 2 in the app with every element, drawn from fixtures. Report memory. Stop here if it does not fit.
2. **The corner.** `Asking...`, `as of`, `No host, as of`, and `Kept screen`. Walks for a refresh with nothing new and for an absent host.
3. **Host descriptions.** Version 2 for the four layouts, the answer time on the route, the `focus` times.
4. **Reader check.** The four layouts on an X4 Pro, awake. The sleep pull on the same firmware. Photographs for the owner.
5. **Host sleep layouts.** The four layouts redrawn with the shared parts, compared with the photographs from step 4 and the simulator.
6. **Reader check, asleep.** Each layout awake and asleep, side by side, for the owner to accept.
7. **Documents.** The design document says what is built. The simulator's title setting defaults to the body size. The previews under `docs/mockup/previews/` are checked against the host's frames. `docs/frame-layouts-mvp.md` becomes a record of the earlier look.

## Validation

1. Host: the four commands in `AGENTS.md`. Each layout has a version 2 description test and a frame test at more than one profile size and both orientations. A `focus` payload without times still renders. No interface pixel of a frame is a gray level, outside a picture.
2. App: `cargo fmt --check`, `dsn check` within 61,440 bytes, and `dsn test` with walks for the four layouts, a refresh that finds nothing new, an absent host, a kept screen at start, and a refused version. Each reference screen is opened before it is kept.
3. Reader, awake: SC-002, SC-003, and SC-004 by hand on an X4 Pro, in light and dark mode.
4. Reader, asleep: SC-001. The owner accepts each pair.
5. Regression: SC-006. The MVP's tests for format, palette, rotation, playlist, and tools pass unchanged.

## Complexity tracking

| Item | Why it is needed | Simpler choice rejected because |
| --- | --- | --- |
| A second description version | The design needs components version 1 lacks | Stretching version 1's stacks and badges cannot draw a band, digits, or a labelled card |
| The answer time added per request | The corner must say when the host answered | The reader's clock may be unset, and response headers are not given to an app |
