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
- [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md) — what was done for the MVP before the backlog
- [`specs/002-live-dock/spec.md`](specs/002-live-dock/spec.md) — Phase 2 live dock specification (draft)
- [`specs/002-live-dock/plan.md`](specs/002-live-dock/plan.md) — plan for its first increment, described screens
- [`specs/003-one-design/spec.md`](specs/003-one-design/spec.md) — one design for the dock app and the sleep frame
- [`specs/003-one-design/plan.md`](specs/003-one-design/plan.md) — its plan
- [`specs/003-one-design/tasks.md`](specs/003-one-design/tasks.md) — what was done for it before the backlog
- [`specs/004-agent-approvals/spec.md`](specs/004-agent-approvals/spec.md) — Agent Approvals: buttons, signed presses, and one page that uses them
- [`specs/004-agent-approvals/plan.md`](specs/004-agent-approvals/plan.md) — its plan
- [`specs/004-agent-approvals/contracts/actions.md`](specs/004-agent-approvals/contracts/actions.md) — the screen description, version 3, and the signed press
- [`specs/004-agent-approvals/tasks.md`](specs/004-agent-approvals/tasks.md) — what was done for it before the backlog
- [`specs/005-frame-deck/spec.md`](specs/005-frame-deck/spec.md) — the local frame deck: pages the reader flips without the network
- [`specs/005-frame-deck/plan.md`](specs/005-frame-deck/plan.md) — its plan
- [`specs/005-frame-deck/contracts/deck.md`](specs/005-frame-deck/contracts/deck.md) — what the screen route answers with a deck
- [`specs/005-frame-deck/tasks.md`](specs/005-frame-deck/tasks.md) — what was done for it before the backlog
- [`specs/006-macropad/spec.md`](specs/006-macropad/spec.md) — the macropad: keys on the reader that run the operator's commands
- [`specs/006-macropad/plan.md`](specs/006-macropad/plan.md) — its plan
- [`specs/006-macropad/contracts/macropad.md`](specs/006-macropad/contracts/macropad.md) — the screen description, version 4, and what a press runs
- [`specs/006-macropad/tasks.md`](specs/006-macropad/tasks.md) — what was done for it before the backlog
- [`specs/007-now-playing/spec.md`](specs/007-now-playing/spec.md) — Now Playing in the dock app, with its cover and buttons
- [`specs/007-now-playing/plan.md`](specs/007-now-playing/plan.md) — its plan
- [`specs/007-now-playing/contracts/now-playing.md`](specs/007-now-playing/contracts/now-playing.md) — the page, version 5, and its cover
- [`specs/007-now-playing/tasks.md`](specs/007-now-playing/tasks.md) — what was done for it before the backlog

## Who decides

- **The maintainer** is [@breferrari](https://github.com/breferrari). The specs call them the owner. They decide scope, releases, and the constitution, approve specs and plans, and merge. Offer ideas, don't schedule them.
- **You** are whoever is contributing, or the agent working for them. An agent asks the person it works for before it starts a task or publishes in their name. Running `/next-task` is that asking: the claim is pushed first, so others see it, and nothing is built before the yes to the plan. Only the maintainer's own yes counts as the maintainer's.

## Tasks

Tasks live only in [`backlog/`](backlog/tasks), with their order and state. No other document holds the state of a task. The backlog also holds the open [questions](#questions), the [decisions](#decisions), a [milestone](#milestones) for each feature, and each feature's [plan of tasks](#the-plan-of-tasks). The roadmap describes the phases and points at task ids. The `tasks.md` of specs 001 to 007 is the record of what was done before the backlog. A change in behaviour edits the spec of that feature in the same pull request. GitHub issues are for people [without write access](#how-work-moves); each becomes a task that links back.

**No work without a task.** What somebody asks for becomes a task in `backlog/` before it is started, with acceptance criteria, and nobody has to ask for the task. There are two exceptions: a small fix of a bug that was just reported, and a small fix from a fork. There the pull request is the record. The board is where people see what is going on, so work without a task cannot be seen.

**A small fix** is a fix of a bug or of wording that changes nothing a spec describes. It needs no spec and no plan. It has a task, unless it fixes a bug that was just reported: then make a branch from `origin/main`, fix it, and open the pull request, without `/next-task`. From a fork, the pull request itself is the entry, and whoever merges it creates no task for it.

**What a status says.** A task is In Progress while somebody builds it. It goes to To verify in the pull request that brings the last of what can be built, when the next move is the maintainer's: every open criterion is something they can try right now, or the writing down of what that try showed, and the task says what to try. Whoever records the result ticks those and sets it Done. It is Done when every criterion is met. For taking work, a dependency counts as met when it is Done or in To verify on `origin/main`. The ready list goes by Done alone, so [`/next-task`](.claude/skills/next-task/SKILL.md) lists what can be taken with a command of its own. A task with the label `waits` waits for something else, such as a reader nobody has or a result that is not there yet. Its description starts with `Waits for`. Nobody takes it while it has the label, unless somebody names it, and whoever brings what it waits for takes the label off.

**How a task reaches `main`.** Work that has no task yet starts with one: the worktree comes from `origin/main`, the task is created and claimed there, and it reaches `main` with that work's pull request. A task made for later, such as a request or an accepted finding, goes on the branch of the work at hand and reaches `main` with that pull request. Only when there is no such work does it get a pull request of its own, with nothing but the tasks. That branch is named `tasks-` and a few words, with the feature's name where there is one, such as `tasks-008-agenda-gaps` or `tasks-answer-timer`. A branch `ink-N` always means that somebody has that task.

**Several at once.** Agents work side by side, each in its own worktree and branch, and none has to know what the others do.

- The tool gives the next free id, and it sees every worktree of this clone and every pushed branch. Push what you created before you build on it, with one push for all of it. Two agents can get [the same id](#the-same-id-twice) only in separate clones that both have not pushed.
- Only the branch that holds a task edits it, answers to its questions included. A task no branch holds is edited on the branch of the work at hand, or on a `tasks-` branch of its own. If a pushed branch changed it, the tool refuses the edit here and names that branch: make the edit there. If neither was pushed, git reports a conflict in the task's file, and the second keeps both changes, but only one of each line in the header, because the tool does not find a task with a doubled one. Look at it with `tools/backlog task view` before you commit.

**A task is kept true as part of the work.** Whoever works on a task MUST do this:

- The task moves to In Progress in the commit that starts it.
- Each criterion is ticked in the commit that meets it.
- The pull request that finishes the task sets its end state before it is merged.
- A pull request is not ready while a task it touches says something else than the work.

**The emulator and the readers.** A pass on a reader's real firmware in the emulator meets a criterion about how the app behaves. What only a panel or a hand can show stays open for the maintainer, and holds up nothing else.

## How work moves

This repository uses [GitHub Spec Kit](https://github.com/github/spec-kit) for its steps, and [Backlog.md](https://github.com/MrLesk/Backlog.md) to hold the tasks those steps make.

1. **Shape:** `/speckit-specify`, then `/speckit-clarify` if something is open, then `/speckit-plan`, in the numbered spec directory: `specs/NNN-<slug>/spec.md`, then `plan.md`. What is open goes on the feature's "Shape" task as a question, and what the plan decides goes to `backlog/decisions/`. The maintainer approves the spec, then the plan. After the plan, wait for that approval.
2. **Split:** `/speckit-tasks` turns the plan into tasks in the backlog, in the feature's milestone, after the maintainer's yes to the list. Then `/speckit-analyze` reports what does not fit, before the first task is taken. Each finding the maintainer accepts becomes a task. The others create nothing. The "Shape" task is Done once the feature's tasks exist. The spec, the plan, and the tasks reach `main` in the pull request of that "Shape" task, before any of the feature's build tasks is taken.
3. **Build:** `/speckit-implement` goes through all the tasks of the feature, phase by phase. `/next-task` takes the one next ready task to a pull request. Every pull request is against `main`, and one task is one pull request. The only exception is a test that fails until another task is built: it shares that task's pull request, so `main` stays working. Implementation starts only after spec, plan, and tasks exist and the constitution check in `plan.md` passes.
4. **Merge:** the maintainer merges. An agent never merges without their yes for that pull request.
5. **Clean up:** `/next-task` starts with `tools/clean-up`, which removes the worktree and local branch of each merged task. `--dry-run` only shows. What it leaves for you to decide, never force.
6. **Look back:** when each of a feature's tasks is Done, or in To verify, or has the label `waits`, `/speckit-converge` compares the code with the spec. What is missing becomes new tasks after the maintainer's yes.

A [small fix](#tasks) skips steps 1 and 2.

**With write access,** the task is the entry: create it, and open no issue. **Without write access,** open an issue for anything larger than a [small fix](#tasks). It becomes a task that links back. Then work from a fork. Open a draft pull request when you take a task, so others see it is taken.

`/speckit-constitution` establishes or amends the project principles. Optional quality command: `/speckit-checklist`. It runs after the plan, because its script needs one, and before `/speckit-tasks`. It offers a task for what a checklist leaves open, in the same way.

The skills are in `.claude/skills`, and `.agents/skills` is a link to it. Other agents can add native Spec Kit commands with:

```bash
specify integration install <key>
```

The steps are Spec Kit's own, changed where they read or write tasks, questions, decisions, and milestones. So are single lines of the plan and checklist templates. The changed tasks template is in `.specify/templates/overrides`. Installing or updating Spec Kit may put the stock steps back: compare them with ours, take what is new, and keep the backlog in them.

Run the steps where the maintainer can answer. `/speckit-tasks` waits for a yes, and the full cycle in `.specify/workflows` goes from it to `/speckit-implement` without waiting for one.

That cycle cannot run through in one go here. `/speckit-implement` stops until the pull request of the "Shape" task is merged, because the feature's spec and tasks are not on `main` before that. Run `/speckit-implement` again after the merge.

## Commands

```bash
tools/backlog task list --ready --plain   # tasks with no open dependency
tools/backlog task view ink-N --plain     # one task in full
tools/backlog board                       # the board; `tools/backlog browser` opens it as a page
tools/clean-up --dry-run                  # which merged worktrees and branches would go
node tools/clean-up.test.mjs              # after a change to tools/clean-up
```

Use `tools/backlog` to change tasks, not an editor. It runs a pinned Backlog.md through `npx`, so it needs Node and installs nothing. `tools/backlog instructions` explains it. The checks before a commit are under [Rust standards](#rust-standards).

### The same id twice

A doubled task shows when the push of the claim is rejected because the branch name is taken, or after a fetch, when `tools/backlog task list` says "Conflicting task IDs across branches". A doubled document or decision shows only in `tools/backlog doc list` and `tools/backlog decision list`.

For one task that began with a title, start again, as step 3 of [`/next-task`](.claude/skills/next-task/SKILL.md) says. For a feature that is shaped already, give its tasks new ids. If one side is merged, the other does it. If neither is, whoever notices does it, and pushes at once so that the other sees it. Do it before you bring `main` in. It touches no file of the other branch:

```bash
git fetch
tools/backlog config set checkActiveBranches false   # the tool now sees this checkout alone
tools/backlog task demote ink-N                      # each task you made; the answer names its draft
tools/backlog doc archive doc-N                      # a document you made, if its id is double
tools/backlog doc delete doc-N
tools/backlog decision archive decision-N            # and a decision
tools/backlog decision delete decision-N
tools/backlog config set checkActiveBranches true
tools/backlog draft promote draft-N                  # each of them, in the same order: it gets a free id
```

A task keeps its text and state, and the dependencies between your tasks follow. Create the document and the decision again with the new task ids in their text, link them with `--add-doc` and `--add-decision`, and change the old ids in the spec's files too. If the branch has an old id in its name, rename it with `git branch -m`. Do not use `tools/backlog doctor --fix` for this: it goes by file name, and may renumber the task that is on `main`.

If both sides are merged, `task list` fails for everyone. On a branch from `main`, delete the backlog files of the side that keeps its ids, do the same steps for the other side, bring the deleted files back with `git restore`, and open a pull request.

### The tasks of one feature

A task belongs to the feature whose [milestone](#milestones) it is in. A further `--ref` to another spec is context. To see what is built and what is open, list the milestone, once as it is and once with `--completed`:

```bash
tools/backlog task list -m "NNN-name" --plain
```

To read everything that touches a spec, list the tasks that refer to it. `--search` does not look at references, so use this, in the same two ways:

```bash
tools/backlog task list --json | node -e 'for (const t of JSON.parse(require("fs").readFileSync(0)).tasks) if (t.references.some(r => r.includes("specs/NNN-name/"))) console.log(t.id, t.status, t.title)'
```

Both lists also read other branches. `tools/backlog task view ink-N --plain` shows one task in full, with its labels, dependencies, and criteria. For specs 001 to 007, `tasks.md` also has what was done before the backlog. A task that begins with "Shape" is not one to build: leave it out when you build. While one is open in a milestone, that feature is not complete.

### The plan of tasks

What a feature's tasks have in common is one document in the backlog, named "Plan of tasks: NNN-name". It has the goal, the independent test, and the checkpoint of each phase, the dependencies, the parallel examples, and the implementation strategy. It names the tasks by id and never says their state. `/speckit-tasks` writes it once, and the "Shape" task and every task the feature has then link to it. No other step edits it. A task added later links to it too, and says in its own description what the document would have said: its purpose, and the checkpoint or test it is checked against.

```bash
tools/backlog doc list --search "Plan of tasks: NNN-name" --plain   # its id
tools/backlog doc view doc-N --plain
```

For specs 001 to 007, the old `tasks.md` is the plan of tasks, and no document is created. A task added to them says its own purpose and checkpoint, like any task added later.

### Name the feature

Spec Kit's scripts read the current feature from `SPECIFY_FEATURE_DIRECTORY`, or from `.specify/feature.json`, which git ignores. A new worktree does not have that file, and an old one may name another feature. So name the feature in front of every call, as its directory:

```bash
SPECIFY_FEATURE_DIRECTORY=specs/NNN-name .specify/scripts/bash/check-prerequisites.sh --json
```

Take it from what the user named. If they named none, take it from the `--ref` of the task to its spec. If the task refers to several specs, it is the one its milestone is named after. If there is still no answer, ask.

`/speckit-specify` is the exception: it always starts a new numbered directory. The `--ref` of a "Shape" task to an earlier spec is context to read, never the directory to write. After `/speckit-specify`, the "Shape" task gains a `--ref` to the new spec and the milestone of the new feature, and the later steps take the name from there. Do not export the variable: `/speckit-specify` would take it as the directory of a new spec.

### Questions

A question that holds up work is on a task as a question, also when the spec has it in its text. The spec keeps its text, and the backlog holds what is open. An unverified hardware fact is not such a question: it stays in the spec's open questions, and becomes a criterion of a task to verify.

```bash
tools/backlog task ask ink-N "Which one? (FR-003)"
tools/backlog task list --needs-feedback --plain      # what waits for an answer
tools/backlog task answer ink-N 1 "The first one"     # 1 is the number of the question
```

It goes on the task it blocks. If that task does not exist yet, it goes on the feature's "Shape" task, the one that ends when the feature's tasks exist. If the feature has none, create it:

```bash
tools/backlog task create "Shape ..." -m "NNN-name" --ref specs/NNN-name/spec.md \
  --ac "The maintainer approved spec.md" --ac "The maintainer approved plan.md" \
  --ac "The plan is split into tasks"
```

Before the feature has a directory, leave out `-m` and `--ref specs/NNN-name/spec.md`: `/speckit-specify` adds both. `/speckit-plan` ticks the first criterion. `/speckit-tasks` ticks the other two and sets the task Done.

An open question does not take a task off the ready list: pass over a task that has one.

### Decisions

A decision made while shaping or building is recorded in `backlog/decisions/`: a choice of a plan, a ruling the maintainer gives in answer to a question, or a choice between alternatives that a task had to make. It names the spec or the task it came from. New decisions go there, and the earlier ones are in [`docs/decisions.md`](docs/decisions.md). That file is not moved or rewritten into the backlog, and it is still corrected when a fact in it goes stale. A decision here may link an ADR in `docs/adr/`, and does not replace it.

A ruling that answers a question on a task:

```bash
tools/backlog task promote-answer ink-N 1 --title "Use the first one"
tools/backlog decision edit decision-N -s accepted \
  --context "From specs/NNN-name/spec.md, INK-N. Why it came up" --alternatives "The second one: ..."
```

Any other decision:

```bash
tools/backlog decision create "Use the first one" -s proposed \
  --context "From specs/NNN-name/plan.md. Why it came up" --decision "..." \
  --alternatives "..." --consequences "..."
tools/backlog decision accept decision-N              # after the maintainer's yes
tools/backlog decision reject decision-N              # after their no: it stays, as rejected
tools/backlog decision supersede decision-M --with decision-N   # N replaces the earlier M
tools/backlog decision list --plain
```

An answer that only states a fact, such as a measurement, is not a decision.

### Milestones

A feature is a milestone in the backlog, named like its directory in `specs/`. A feature gets its milestone with its first task. Each task that is part of the feature is in it, so the board groups them: its "Shape" task, its build tasks, and what `/speckit-analyze`, `/speckit-checklist`, and `/speckit-converge` add. A task without a spec has none.

- A task from `/speckit-converge` goes into the feature's milestone also when that opens a completed milestone again. A gap means the feature is not complete.
- New work that only refers to an earlier spec gets the `--ref`, and no milestone of that feature. A "Shape" task for such work gets its own when `/speckit-specify` has made the new directory.

```bash
tools/backlog task edit ink-N -m "NNN-name"           # `task create` takes -m too
tools/backlog milestone list --show-completed
```

The name on the tasks is the whole milestone, so nobody has to add it first, and features shaped on parallel branches never meet. Do not run `tools/backlog milestone add`: it counts the milestones in its own checkout, so two branches get the same id, and after the merge the tasks of both features are in one milestone. The files in `backlog/milestones/` are from before this rule. A phase of the roadmap is made of features, so it is not a milestone of its own: the roadmap holds the phases, and the backlog has one milestone for each feature. The `phase-N` label of a task is a step inside one feature.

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
- **Comments.** Write one only when the code cannot say it: an invariant a caller must hold, a file-format rule, a hardware fact. Do not comment on decisions, history, or what the next line does. Decisions go in [`backlog/decisions/`](#decisions). The commit message says why the change was made.
- **Names.** A name is a short label. Test names are two to four words that name the behaviour.
- **Dependencies.** Declare them once in `[workspace.dependencies]`. Add one only when the code needs it, with default features off where that trims the build.
- **Tests.** Unit tests sit beside the code. Tests of the public API go in the crate's `tests/` directory. Test files use `tempfile`, never a shared path.

Before a commit that changes code, all four must pass:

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

Before the pull request, read [`README.md`](README.md) and the documents under [`docs/`](docs) against the change, and update anything it made stale.
