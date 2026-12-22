# inkslate

**inkslate** is an open-source smart dock display platform for all 11 CrossPoint Reader devices, targeting the latest stable CrossPoint release forward. A `DeviceProfile` describes a hardware model. A registered `Device` is one reader, with its own `panel_variant`, optional `gray_levels`, orientation, `is_primary`, pull token, and frame slot. The Xteink X4 Pro is one reference profile; its default panel preset is SSD1677. The host stack is Rust. Phase 2 prefers a `Free-Ink/dessen` `/plugins/` app. A firmware-fork fallback is allowed only through an ADR in `docs/adr/NNNN-<slug>.md`.

The reader stays a thin display client. Layouts, dithering, playlists, CLI, and MCP control live on the host. In Phase 2 the reader may also lay out a screen the host describes from a fixed component vocabulary, and send the host a signed press of a button on it; pictures stay host-rendered. Phase 0 and Phase 1 use stock CrossPoint SD plugins, CUSTOM sleep, and a token-gated Tailscale Funnel pull.

This file is the entry point for contributors. [`README.md`](README.md) is the short project overview. Decisions, architecture, hardware, layouts, the roadmap, and the MVP specs live in the documents below.

## Required reading

Read these before specifying, planning, or implementing:

- [`README.md`](README.md) — project overview, preview, and documentation index
- [`.specify/memory/constitution.md`](.specify/memory/constitution.md) — binding principles
- [`docs/decisions.md`](docs/decisions.md) — why the phases, ports, sleep snapshots, `dessen`, TLS trade-offs, stack gate, and simulators
- [`ROADMAP.md`](ROADMAP.md) — phased delivery and milestones
- [`docs/architecture.md`](docs/architecture.md) — system design, Tailscale Funnel and serve ports, rendering, and the device model
- [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) — 11-device CrossPoint matrix, panel notes, and simulators
- [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) — the design the dock app and the sleep frame share, panel rules, and the interactive simulator
- [`docs/frame-layouts-mvp.md`](docs/frame-layouts-mvp.md) — the sleep-frame layouts the host rendered before that design, on record
- [`docs/mockup/index.html`](docs/mockup/index.html) — interactive e-ink simulator ([run it](https://html-preview.github.io/?url=https://raw.githubusercontent.com/breferrari/inkslate/refs/heads/main/docs/mockup/index.html))
- [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md) — MVP specification
- [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md) — MVP implementation plan
- [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md) — MVP task list
- [`specs/002-live-dock/spec.md`](specs/002-live-dock/spec.md) — Phase 2 live dock specification (draft)
- [`specs/002-live-dock/plan.md`](specs/002-live-dock/plan.md) — plan for its first increment, described screens
- [`specs/003-one-design/spec.md`](specs/003-one-design/spec.md) — one design for the dock app and the sleep frame
- [`specs/003-one-design/plan.md`](specs/003-one-design/plan.md) — its plan
- [`specs/003-one-design/tasks.md`](specs/003-one-design/tasks.md) — its task list
- [`specs/004-agent-approvals/spec.md`](specs/004-agent-approvals/spec.md) — Agent Approvals: buttons, signed presses, and one page that uses them
- [`specs/004-agent-approvals/plan.md`](specs/004-agent-approvals/plan.md) — its plan
- [`specs/004-agent-approvals/contracts/actions.md`](specs/004-agent-approvals/contracts/actions.md) — the screen description, version 3, and the signed press
- [`specs/004-agent-approvals/tasks.md`](specs/004-agent-approvals/tasks.md) — its task list
- [`specs/005-frame-deck/spec.md`](specs/005-frame-deck/spec.md) — the local frame deck: pages the reader flips without the network
- [`specs/005-frame-deck/plan.md`](specs/005-frame-deck/plan.md) — its plan
- [`specs/005-frame-deck/contracts/deck.md`](specs/005-frame-deck/contracts/deck.md) — what the screen route answers with a deck
- [`specs/005-frame-deck/tasks.md`](specs/005-frame-deck/tasks.md) — its task list
- [`specs/006-macropad/spec.md`](specs/006-macropad/spec.md) — the macropad: keys on the reader that run the operator's commands
- [`specs/006-macropad/plan.md`](specs/006-macropad/plan.md) — its plan
- [`specs/006-macropad/contracts/macropad.md`](specs/006-macropad/contracts/macropad.md) — the screen description, version 4, and what a press runs
- [`specs/006-macropad/tasks.md`](specs/006-macropad/tasks.md) — its task list
- [`specs/007-now-playing/spec.md`](specs/007-now-playing/spec.md) — Now Playing in the dock app, with its cover and buttons
- [`specs/007-now-playing/plan.md`](specs/007-now-playing/plan.md) — its plan
- [`specs/007-now-playing/contracts/now-playing.md`](specs/007-now-playing/contracts/now-playing.md) — the page, version 5, and its cover
- [`specs/007-now-playing/tasks.md`](specs/007-now-playing/tasks.md) — its task list

## Spec Kit workflow

This repository uses [GitHub Spec Kit](https://github.com/github/spec-kit). Follow the numbered spec directory: `specs/NNN-<slug>/spec.md`, then `plan.md`, then `tasks.md`. Implementation starts only after those files exist and the constitution check in `plan.md` passes.

Core commands:

1. `/speckit-constitution` — establish or amend project principles
2. `/speckit-specify` — create the baseline specification
3. `/speckit-plan` — create the implementation plan
4. `/speckit-tasks` — generate the actionable task list
5. `/speckit-implement` — execute the implementation
6. `/speckit-converge` — assess the codebase and append remaining work as tasks

Optional quality commands: `/speckit-clarify`, `/speckit-analyze`, `/speckit-checklist`.

Initialized Spec Kit command skills live in the skill directory created by `specify init`. Other agents can add native Spec Kit commands with:

```bash
specify integration install <key>
```

## Repo rules

These rules come from the constitution. A change that violates a principle needs an explicit constitution amendment first.

- Drive the renderer, layout engine, frame store, CLI, and MCP/HTTP APIs from a registered `Device` and its `DeviceProfile`. Tools target optional `device_id` and default to the single primary device. Do not hardcode device dimensions, panel controllers, or a single board such as 480×800 or the X4 Pro.
- Keep Phase 0 and Phase 1 working on every CrossPoint device, including ESP32-C3 readers without PSRAM. Host-side rendering is what makes that possible.
- Mark profiles `upstream-documented` until physical-device testing in Step 0. Do not treat unverified gray levels, controllers, or power-detect behavior as confirmed. Use `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. Serve a 2-bit BMP with native palette `0/85/170/255`.
- Implement the host as one Rust Cargo workspace. The crates are in [`plan.md`](specs/001-smart-dock-mvp/plan.md#host-stack).
- Keep Phase 0–1 on CrossPoint Reader latest stable release forward. Phase 2 prefers a `Free-Ink/dessen` `/plugins/` app. A firmware-fork fallback requires an ADR in `docs/adr/NNNN-<slug>.md` with Context, Decision, and Consequences. Use a newer or nightly build only for a specific upcoming feature, such as the `dessen` runtime in PR #4559 or a newly added device target.
- Keep device and token management on the operator CLI. MCP tools are `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_deck`, `dock_macropad`, `dock_status`, `dock_list_devices`, `dock_ask`, `dock_answer`, and `dock_withdraw`. The action secret is managed with `inkslate device actions`, never over MCP. Actions, and the commands they run, are managed with `inkslate action`: no tool adds, changes, or reads a command.
- The public listener has three routes per device and no others: the frame, the screen description, and `POST /d/{device_id}/action`. The deck is an answer of the screen route, `?deck`, not a fourth. A press is accepted only with a valid signature under the device's action secret.
- Publish the public frame pull with Tailscale Funnel on HTTPS 443. Publish tailnet MCP/CLI with `tailscale serve` on HTTPS 8443.
- Keep secrets (Funnel tokens, Tailscale auth keys) out of git.

## Rust standards

These apply to every crate in the workspace.

- **Crates and direction.** `inkslate-core` holds the model: profiles, devices, pull tokens, the data directory. It does no rendering and no network. `inkslate-render` draws and encodes frames. `inkslate-server` serves them. `inkslate-cli` is the operator's entry point. Dependencies point toward `core`, never away from it.
- **Modules.** One concern per module. Keep modules private and re-export the public API from the crate root.
- **Types.** Give a value with rules its own type, checked once at the boundary (`DeviceId`, `PullToken`). A secret never appears in `Debug` output or a log, and is compared in constant time.
- **Errors.** Each library crate has one `Error` enum and a `Result` alias. No `unwrap`, `expect`, or `panic!` outside tests. No `unsafe`.
- **Docs.** Every public item has a doc comment, and a fallible function has an `# Errors` section. The workspace lints enforce both.
- **Comments.** Write one only when the code cannot say it: an invariant a caller must hold, a file-format rule, a hardware fact. Do not comment on decisions, history, or what the next line does. Decisions go in [`docs/decisions.md`](docs/decisions.md) or the commit message.
- **Names.** A name is a short label. Test names are two to four words that name the behaviour.
- **Dependencies.** Declare them once in `[workspace.dependencies]`. Add one only when the code needs it, with default features off where that trims the build.
- **Tests.** Unit tests sit beside the code. Tests of the public API go in the crate's `tests/` directory. Test files use `tempfile`, never a shared path.

Before a commit, all four must pass:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace --profile ci
cargo test --workspace --doc
```

The reader app in [`apps/dock/`](apps/dock) is outside the workspace, so those four skip it. Before a commit that changes that folder, all three must pass from inside it:

```bash
cargo fmt --check
dsn check
dsn test
```

`dsn` is the [Dessen CLI](https://github.com/Free-Ink/dessen-cli). It has no Windows release. [`apps/dock/README.md`](apps/dock/README.md#tools) says how to get it, the emulator, and a firmware, and how to run the app on a reader's real firmware without a reader. Its dependencies are pinned by the committed `apps/dock/Cargo.lock`. Open every new reference screen under `apps/dock/tests/golden/` before keeping it.

Before a push, read [`README.md`](README.md) and the documents under [`docs/`](docs) against the change, and update anything it made stale.
