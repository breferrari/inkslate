# Implementation Plan: Live Dock, described screens

**Branch**: `main` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md) | **Status**: Approved by the owner on 2026-12-21.

## Summary

Serve each widget layout as a screen description on a token-gated GET beside the frame, and build a `dessen` app that draws it with `xpui` and refreshes on a tap. This is the first increment of the live dock.

This plan does not cover the whole spec. The scope table says what it leaves for later plans.

## How this plan came about

Two throwaway apps were built before this plan existed: one that draws the host's frame, and one that draws a described screen. That order broke principle V. They are treated as spikes. Their measurements are evidence in the spec. Their code is not the implementation, they get no more features, and a task may reuse a piece of them only where it says so.

## Scope

| In this increment | Left for a later plan |
| --- | --- |
| Description format, version 1 | Signed actions, approvals, macropad pages (User Stories 3 and 4) |
| Host: write and serve the description | Local deck and key flipping (User Story 2) |
| Reader app: fetch, draw, refresh on tap, last screen kept on the card | Interval refresh and staying awake (User Story 1, scenario 2), blocked on the runtime |
| The four widget layouts: Command, Focus, Agent Feed, Now Playing without artwork | Pictures inside a described screen |
| Frame fallback when the host has only a picture | Frontlight set by the host |

This increment does not settle how a screen looks. It maps each layout onto plain stacks, rules, and badges. The design both faces should share is in [`003-one-design`](../003-one-design/spec.md).

Requirements this increment meets in part: FR-001, FR-002, FR-014, NFR-001, NFR-002, NFR-005. It closes no success criterion that needs an interval refresh.

## Technical context

**Language/Version**: Rust. Host: the existing workspace. Reader: a `no_std` `dessen` app for RV32IM, built with `dsn`.  
**Primary Dependencies**: Host: no new crates expected. Reader: `xpui`, `xpui-dessen`, `dessen`, pinned by the committed `Cargo.lock`.  
**Storage**: Host: one more file in each device's frame slot. Reader: the last description, in the app's cache folder on the SD card.  
**Testing**: Host: `cargo-nextest`. Reader: `dsn check` and `dsn test`.  
**Target Platform**: Any host the MVP runs on. Readers on a CrossPoint build that includes the `dessen` runtime at `122398b4` or newer. That is not a stable release.  
**Project Type**: Host service plus one reader app, in one repository.  
**Performance Goals**: A tap shows the new screen in under 2 seconds on an X4 Pro on home Wi-Fi, not counting the panel refresh. This is a goal. Nothing has measured it.  
**Constraints**: The app asks for at most 61,440 bytes, the ceiling of every board. A description is at most 1,024 bytes. No secret in a description.  
**Scale/Scope**: One description per registered device. Four layouts. One app binary for touch and button boards.

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
| --- | --- |
| I. E-ink physics | The app draws still screens in the reader's own inks, with one payload-age stamp. Nothing animates. The firmware controls refresh |
| II. Thin device, smart host | The host chooses the content and the components. The app lays out a description from the fixed vocabulary in [the contract](./contracts/screen-description.md), refuses an unknown version, and fetches from the host only |
| III. Remote-first | The description is one more read-only GET on the public pull listener, gated by the same per-device token, as principle III allows since 1.7.1. No write route is added. Version 1 has no action that reaches the host, so nothing needs signing yet |
| IV. Upstream hygiene | A `/plugins/` app on the `dessen` runtime. No firmware fork, so no ADR |
| V. Spec-driven | Broken once, as recorded above. From here: this plan is reviewed, then `tasks.md`, then implementation from the tasks |
| VI. Device profiles and devices | The route resolves `device_id` to a registered `Device`. The description carries no pixel size. The reader lays it out for its own drawing area |

**Gate:** Pass. Principle III named only the frame, so constitution 1.7.1 adds the screen description to what the device may pull.

## Where the app lives

The app is a folder in this repository, `apps/dock/`, outside the host Cargo workspace.

- The root `Cargo.toml` lists it under `[workspace] exclude`, so no host command builds it.
- It has its own `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, and `.cargo/config.toml`, because it builds for `riscv32im-unknown-none-elf`.
- It is licensed as the repository is, GPL-3.0-only. The licenses of `xpui`, `xpui-dessen`, and `dessen` must be checked for that before the first commit of the app.
- The decision and its reasons are in [`docs/decisions.md`](../../docs/decisions.md#where-the-reader-app-lives).

## How the checks treat the app

The four commands in `AGENTS.md` use `--workspace` or `--all`, so they skip an excluded folder. They stay as they are.

The app gets its own checks, run from `apps/dock/` before a commit that changes that folder:

```bash
cargo fmt --check
dsn check
dsn test
```

- `AGENTS.md` gains this rule in the same change that adds the folder.
- CI gains a second job that runs them, only when `apps/dock/` changes.
- `dsn` has no Windows release. On Windows it runs only from an unmerged port. The CI job therefore runs on Linux, and a Windows contributor needs that port or WSL. A probe on 2026-12-21 confirmed it (T050). On an `ubuntu-24.04` runner, the `Free-Ink/dessen-cli/actions/dessen-test@main` action, given `app: apps/probe`, built `dsn` in about 2 minutes 30 seconds and ran `dsn check`, `dsn build --test`, and `dsn test` on a template app in a subfolder. All 15 walks passed against reference screens made on Windows. Its last step, `dsn check --budget`, failed only because a new template's budget is out of date: the template asks for 30,480 bytes and its `Cargo.toml` says 22,560. `dsn report --update-budget` writes the real numbers, so T051 runs it.

## Research

| Question | Decision | Why | Considered |
| --- | --- | --- | --- |
| Format | Line-based text, one component a line, depth by leading spaces | The spike read it in about 2 KB of code with no parser library. A fixture can be written by hand | JSON: the reader has no parser. A binary form: nothing here is size-bound at 400 bytes |
| Storage on the host | Write the description to the device's frame slot when a layout is published, and remove it when an image is published | The host keeps the frame and its metadata, not the payload, so a description cannot be built on request. Every path that shows a layout, including a playlist step, already ends in one publish step | Keeping the payload and building on request: a second source of truth for what is on screen. Building from playlist state: covers playlists only |
| Where the description is built | `inkslate-render`, one function per layout | It is the crate that knows each payload's fields | `inkslate-server`: would put layout knowledge in the HTTP crate |
| Route | `GET /d/{device_id}/screen` on the pull listener | Same token, same rate limit, same Funnel path as the frame | A query on `frame.bmp`: two formats behind one address |
| Change detection | The reader compares what it fetched with what it kept, and redraws only on a difference | The runtime does not show response headers to an app, so the app cannot learn an `ETag` | `ETag` and `304`: needs the header. Hashing on the reader: more code for a 400-byte body |
| Fetch call | `net_request` into a buffer | It returns the status, so the app can tell `404` from a failure. A description fits the buffer | `fetch_to_sd`: reports failure without the status |
| One app or two | One app. It asks for the description, and shows the frame when the host answers `404` | One install. The frame path stays for pictures | Two apps. A task measures the merged app: past 61,440 bytes, the plan changes to two |
| Toolkit | `xpui` | It has every component in the vocabulary and builds a tree at run time | Raw `dessen` calls: the app would own wrapping and layout |
| Interval refresh | Not in this increment | `wait_event` has no timeout, and a pending request drops every key but Back | Long-polling: one working key |

## What is measured and what is assumed

Measured, on the spikes, in the `dsn` test runner unless a reader is named:

- The described-screen spike asks for 59,456 bytes and draws a screen in about 60,000 VM instructions. It has no frame path, no kept screen, and no `404` handling, so the real app will be larger.
- The frame spike draws a 1-bit 480×800 frame in about 0.6 million VM instructions and asks for 24 KB.
- On an X4 Pro, the frame spike fetched and drew a frame over Funnel.

Measured on the app in `apps/dock/`, in the `dsn` test runner (T073):

- It asks for 60,288 bytes of 61,440. Its code and constants are about 51 KB, so about 7 KB is left for the heap.
- A 4,096-byte description did not fit: fetching one with a screen already shown ran out of memory. The limit is therefore 1,024 bytes. The longest description the host then writes, 1,002 bytes, peaks at 5,400 bytes of heap.
- `net_request` returns the status, and the app tells `404` from a failure with it.
- An `xpui` app cannot make raw drawing calls, so the frame spike's strip drawing cannot be reused. The frame fallback uses `xpui-dessen`'s call that draws a 1-bit BMP from the card. A 2-bit frame is not drawn; the app says so, and the sleep screen still shows it.
- The fallback picture is drawn under the app's bar, so a frame at the panel's size shows its middle.

Assumed, and each needs a task that checks it:

- A described screen has never run on a reader. How it looks in the reader's fonts, and whether bold draws, are unknown.
- The time from tap to screen is unmeasured.
- The test runner checks request headers only for downloads, so no walk proves the token reaches the host on a screen request. T074 proves it on a reader.

## Data model

| Entity | Where | Fields |
| --- | --- | --- |
| Description | Host, the device's frame slot, beside the frame | Version, optional title, a tree of components |
| Component | In a description | One of: stack (direction, gap, children), card (children), text (style, words), rule, spacer, badge (label), progress (done, total), button (action, label) |
| Kept screen | Reader SD card, the app's cache folder | The last description that was read without error |
| Settings | Reader SD card, the app's folder, file `dock` | The reader's address on the host on line 1, `https://host/d/{device_id}`, and the pull token on line 2. The app adds `/screen` or `/frame.bmp` |

Rules:

- The description and the frame are written in the same publish step, so they show the same content.
- A playlist advances on the host's timer. A step publishes, so it writes or removes the description too. A request never advances a playlist.
- A device with no content, or with an image, has no description. The route answers `404`.
- A description request is recorded as a frame request is, and apart from it, so opening the app does not hide whether the current frame was pulled.

## Contracts

- [Screen description, version 1](./contracts/screen-description.md).

The frame contract in the MVP plan does not change.

## Project structure

```text
apps/dock/                                 # the reader app, outside the workspace
crates/inkslate-render/src/describe.rs     # a description of each layout
crates/inkslate-core/src/store.rs          # the description file in a frame slot
crates/inkslate-server/src/dock.rs         # written or removed when a frame is published
crates/inkslate-server/src/pull.rs         # the screen route beside the frame route
specs/002-live-dock/contracts/             # the format
```

## Validation

1. Host: the four commands in `AGENTS.md`. Each layout has a description test. The route has tests for `200`, `401`, `404`, and `429`.
2. Host by hand: set a layout, request `/d/{device_id}/screen` with the token, and read the text. Set an image and get `404`.
3. App: `dsn check` reports it within 61,440 bytes. `dsn test` passes walks for the four layouts, a refused version, a missing settings file, an absent host, and the frame fallback.
4. Reader: with the host running and Funnel on, open the app and see the current layout. Set another on the host and tap. Turn Funnel off and open the app again: the kept screen appears.
5. Reader without touch: the same in the emulator with keys, using Confirm on the focused button.

## Complexity tracking

| Item | Why it is needed | Simpler choice rejected because |
| --- | --- | --- |
| A second way to show a layout | On an X4 Pro the frame path took seconds to draw, printed gray as solid ink, and cannot mark a button | Frames only keeps all three |
| A second toolchain in the repository | The app builds for RV32IM with `dsn` | A separate repository splits the contract from one of its two sides |
