# Tasks: Live Dock, described screens

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/screen-description.md](./contracts/screen-description.md)  
**Prerequisites**: constitution 1.7.1, the MVP task list complete enough to render and serve a frame

Checkboxes were the implementation queue. The sections were completed in order unless a task was marked `[P]` (parallelizable). Task ids continue from the MVP list.

Every task in this list serves User Story 1 of the spec, so the `[US1]` label marks the tasks that build it and is left off setup and closing tasks.

The two spikes are outside this repository. A task says so when it may reuse a piece of one. No other spike code is copied.

## S0 — Before any code

**Goal:** Clear what could stop the app from living in this repository.

- [x] T049 Read the licences of `xpui`, `xpui-dessen`, `xpui-chrome`, and `dessen` at the commits the app will pin, and record in `docs/decisions.md`, under "Where the reader app lives", whether a GPL-3.0-only app may link each. Stop and ask the owner if one may not
- [x] T050 Confirm that `dsn` installs and runs `dsn check` and `dsn test` on a Linux CI runner, using a throwaway branch or a local Linux container. Record the install command and the time it takes in `specs/002-live-dock/plan.md`, under "How the checks treat the app". If it does not run, stop and ask the owner

**Checkpoint:** Both answers are written down. Neither blocks.

---

## S1 — The app's folder and its checks

**Goal:** An empty app that builds, is skipped by the host's checks, and has its own.

- [x] T051 Add `apps/dock/` with `Cargo.toml` (package `inkslate-dock`, `license = "GPL-3.0-only"`, `publish = false`, dependencies pinned by the committed `Cargo.lock`: a `rev` on `xpui` alone builds two copies of it, because `xpui-dessen` asks for its `main` branch), `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, `app.json`, and a `src/main.rs` that shows one line of text. Start from `dsn new`, not from a spike, and run `dsn report --update-budget` so the budget matches the build
- [x] T052 Add `exclude = ["apps/dock"]` to `[workspace]` in the root `Cargo.toml`, and confirm the four commands in `AGENTS.md` pass and do not build the app
- [x] T053 Add `apps/dock/build/`, `apps/dock/target/`, and `apps/dock/.cargo/local.toml` to `.gitignore`
- [x] T054 Add the app's checks to `AGENTS.md`: from `apps/dock/`, `cargo fmt --check`, `dsn check`, and `dsn test`, before a commit that changes that folder. Say that `dsn` has no Windows release
- [x] T055 Add `.github/workflows/dock.yml`, which runs the three app checks on Linux when `apps/dock/**` changes, with the `dessen-test` action from T050 and `locked: "true"`. It is its own workflow because a path filter applies to a whole workflow

**Checkpoint:** A commit that touches only `apps/dock/` runs the app job. A commit that touches only `crates/` does not.

---

## S2 — Host: write the description

**Goal:** Every published layout has a description in its frame slot. Every published image has none.

- [x] T056 [P] [US1] Add `crates/inkslate-render/src/describe.rs` with the component tree and its text form, as [the contract](./contracts/screen-description.md) defines them: version line, optional title, one component a line, depth by leading spaces. Re-export the public items from the crate root. Unit tests beside the code for the text form of each component and for nesting
- [x] T057 [US1] In `describe.rs`, enforce the host rules of the contract: a line break inside a payload string becomes a space, and a description over 1,024 bytes drops whole items from the end of its list, then cuts its texts shorter. A test for each rule
- [x] T058 [P] [US1] In `describe.rs`, describe the Focus layout from `FocusPayload` and the stamp. A test compares the text with an expected description
- [x] T059 [P] [US1] The same for the Command layout from `CommandPayload`
- [x] T060 [P] [US1] The same for the Agent Feed layout from `AgentFeedPayload`
- [x] T061 [P] [US1] The same for the Now Playing layout from `MediaPayload`, without artwork
- [x] T062 [US1] In `crates/inkslate-core/src/store.rs`, add writing, reading, and removing the description file in a device's frame slot, with atomic writes as the frame has. Done with the slot-file calls the playlist already uses, which have those tests, so no code was added
- [x] T063 [US1] In `crates/inkslate-server/src/dock.rs`, write the description in the publish step when the content is a layout, and remove it when the content is an image. Tests in `crates/inkslate-server/tests/`: set a layout and read the file; set an image and find it gone; a playlist step from a layout to an image removes it, and back writes it

**Checkpoint:** `inkslate set-layout focus --payload …` leaves a description beside the frame. `inkslate set-image …` leaves none.

---

## S3 — Host: serve the description

**Goal:** A reader with the token can fetch the description. Nothing else changes on the public listener.

- [x] T064 [US1] In `crates/inkslate-server/src/pull.rs`, add `GET` and `HEAD` on `/d/{device_id}/screen`, with the same token check and rate limit as the frame route, answering as the contract's response table says. A request is recorded as the device's last pull
- [x] T065 [US1] Tests in `crates/inkslate-server/tests/`: `200` with the text and its headers; `401` for no token, a wrong token, and an unknown device, with identical responses; `404` for a right token with an image set and with nothing set; `429` past the limit; any other path on the listener still `404`
- [x] T066 [US1] Confirm the request log line for the new route holds no token and no query string, with a test or by reading the guard

**Checkpoint:** The host by-hand step of the plan's validation passes.

---

## S4 — The app

**Goal:** The app shows the host's described screen, refreshes on a tap, and starts from the kept screen.

- [x] T067 [US1] In `apps/dock/src/describe.rs`, read a description into a component tree and refuse an unknown version or an unknown line, as the contract's reader rules say. The line reader of the `inkslate-screen` spike may be reused. Host-side unit tests are not possible in this folder, so the walks in T072 cover it
- [x] T068 [US1] In `apps/dock/src/host.rs`, read the `dock` settings file and fetch `/d/{device_id}/screen` with `net_request` into a buffer, returning the status and the body. This answers the plan's assumption that `net_request` works for it
- [x] T069 [US1] In `apps/dock/src/screen.rs`, build the `xpui` view of a component tree and the screens for each failure: no settings, token refused, host not reached, update needed. Wording follows the reader: "Tap" on a touch board, "Press Confirm" otherwise. The view builder of the `inkslate-screen` spike may be reused
- [x] T070 [US1] Keep the last good description in the app's cache folder. On start, draw it at once, then fetch. Redraw only when the fetched text differs from the kept one
- [x] T071 [US1] On `404`, fetch `/d/{device_id}/frame.bmp` to the card and draw it. Done with `xpui-dessen`'s 1-bit picture call, because an `xpui` app cannot make the spike's raw drawing calls. A 2-bit frame shows a message that names the sleep screen (owner's decision, 2026-12-21)
- [x] T072 [US1] Add `apps/dock/tests/` walks and fixtures for: each of the four layouts, using descriptions the host tests in S2 produced; a refused version; an unknown line; no settings; an absent host; a refused token; the kept screen with the host absent; the frame fallback. Open every golden before it is kept
- [x] T073 [US1] Measure the merged app with `dsn report` and `dsn test --peaks`, set the heap and stack from the peaks, and write the budget into `apps/dock/Cargo.toml`. If it asks for more than 61,440 bytes, stop and bring the one-app-or-two decision back to the owner. It stopped: a 4,096-byte description did not fit. The owner lowered the limit to 1,024 bytes on 2026-12-21, and the app asks for 60,288

**Checkpoint:** The three app checks pass. The app fits every board, or the owner has decided otherwise.

---

## S5 — On a reader

**Goal:** Replace each assumption in the plan with a measurement.

- [x] T074 [US1] Install the app on the X4 Pro. With the host running and Funnel on, open it for each of the four layouts and photograph each screen. Record in `spec.md`, under "Hardware findings", how each reads and whether bold draws
- T075 is now `INK-3`. It read: T075 [US1] Time five taps from tap to drawn screen on home Wi-Fi and record the times against the plan's 2-second goal
- [x] T076 [US1] Turn Funnel off and open the app: the kept screen appears. Set an image on the host, turn Funnel on, and tap: the frame appears. In the emulator on 2026-12-22, on the X4 Pro firmware, with the host stopped and started in place of Funnel: the kept screen came up and said `Kept screen`, and a tap after the host was back drew the 1-bit picture. Closed on the emulator; a reader is a later double check
- [x] T077 [P] [US1] Run the app in the emulator with keys only and confirm Confirm on the focused button refreshes. The page has no refresh button now: on the X3 firmware on 2026-12-22, Confirm on a layout asked the host again and drew the new one

**Checkpoint:** The plan's "Assumed" list is empty or each item has a recorded answer.

---

## S6 — Closing

- [x] T078 [P] Update `docs/architecture.md` with the screen route and the description file, and link the contract. Done: "Described screens" in that file
- [x] T079 [P] Update `README.md`, `ROADMAP.md`, and `docs/hardware-and-firmware.md` where this increment made them stale. Done with the later increments
- [x] T080 Add a setup section for the app to `README.md` or `docs/`: building it, the files on the card, and the `dock` settings file, with a placeholder token. Done: `apps/dock/README.md` has the settings, the tools, and the install
- T081 is now `INK-16`. It read: T081 Ask the owner whether to archive the `inkslate-dock` spike repository now that `apps/dock/` exists. Do not archive it without the answer

## Dependencies

- S0 before S1. S1 before S4.
- S2 before S3. S2 and S3 do not depend on S1 and may run beside it.
- T056 before T057 to T061. T062 before T063. T063 before T064.
- S3 and S4 before S5.
- T072 needs the descriptions from T058 to T061.

## Out of this task list

Signed actions, approvals, macropad pages, the local deck, interval refresh, staying awake, pictures inside a described screen, and a host-set frontlight. Each needs its own plan.

How the screens look, the band that answers a tap, and the sleep frame in the same design are in [`003-one-design`](../003-one-design/spec.md), which is planned and built in part. Its reader check on 2026-12-21 answered some of T075 to T077: a tap took three to four seconds from tap to answer, read from a video and not timed tap by tap, which is over the plan's 2-second goal (T075); with the host stopped the app kept its screen and said so (the first half of T076). The image half of T076 has run in the emulator only.
