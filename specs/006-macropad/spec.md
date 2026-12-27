# Feature Specification: Macropad

**Feature Branch**: `main`  
**Created**: 2026-12-22  
**Status**: Approved by the owner on 2026-12-22, with the five answers under [What the owner decided](#what-the-owner-decided). Built, and run in the emulator only; what was done is in [tasks.md](./tasks.md), and its later tasks are in [`backlog/`](../../backlog/tasks), in the milestone `006-macropad`. A throwaway build was measured and run in the emulator on 2026-12-22; see [What a throwaway build showed](#what-a-throwaway-build-showed).  
**Input**: Phase 2B of the [roadmap](../../ROADMAP.md#phase-2--live-dock-as-a-dessen-app): a page of keys on the reader that do something on the host.

## Why this spec?

[Spec 002](../002-live-dock/spec.md) describes the macropad as its User Story 4, with FR-007, and leaves open which tools declare a page (question 9). [Spec 004](../004-agent-approvals/spec.md) built the signed press it needs. This spec makes the macropad buildable, and settles what neither spec did: what a key may run, and who decides that.

## The idea

- **An action is a name the operator gives to a command on the host.** The operator adds it with the CLI: its name, its label, the command, and whether it takes one tap or two.
- **A macropad is one to six actions shown as keys.** An agent or the operator chooses which, and in what order.
- **A press runs the command and shows how it ended.** A key that is on is solid ink.

The split is the safety of it. An agent can put `Desk Lamp` on the reader, and cannot say what `Desk Lamp` runs, change what it is called, or make a two-tap key take one.

## What a key may run

- The command is a program and its arguments, as the operator typed them. No shell reads it, unless the operator names one.
- Nothing from the reader, the network, or an agent becomes part of the command. A press only names an action.
- It runs as the user who runs `inkslate serve`, with that user's rights.
- An action may have no command. Its press is only recorded, for an agent to read.

## What this does not do

- **A key does not follow the world.** Its state is the last one the host was told. If the lamp is switched at the wall, the key is wrong until the next press or until something sets its state. The app has no timer.
- **It is not fast.** A press takes one request and one redraw. It suits a lamp or a deploy, not typing.

## User scenarios and testing

### User Story 1: The owner presses a key (Priority: P1)

The reader shows six keys. The owner taps `Desk Lamp`. The lamp turns on, and the key turns solid and says `ON`.

**Independent test**: Add an action that writes to a file, press its key on the reader, and read the file and the key.

**Acceptance scenarios**:

1. **Given** a one-tap key, **When** the owner taps it, **Then** the command runs once and the key shows the state the command gave.
2. **Given** a two-tap key, **When** the owner taps it once, **Then** it says `Tap again` and nothing is sent.
3. **Given** a command that fails, **When** its key is pressed, **Then** the key says `FAILED`.
4. **Given** a command that takes longer than the host waits, **When** its key is pressed, **Then** the key says `RUNNING`, and the next ask shows how it ended.
5. **Given** a reader with keys only, **When** the owner uses Left, Right, and Confirm, **Then** every key can be reached and pressed.

### User Story 2: Nobody else can run anything (Priority: P1)

**Independent test**: Replay a press, forge one, and name an action that is not on the page. Ask over MCP for a new command. Nothing runs.

**Acceptance scenarios**:

1. **Given** a recorded press, **When** it is sent again, **Then** the command does not run a second time.
2. **Given** an action the operator added that is not on the reader's macropad, **When** a signed press names it, **Then** the host answers `403` and nothing runs.
3. **Given** an MCP client, **When** it sets a macropad with an action that does not exist, **Then** the whole set is refused and the macropad from before stays.
4. **Given** an MCP client, **When** it reads actions, **Then** it gets names, labels, and states, and never a command.

### User Story 3: An agent arranges the keys (Priority: P2)

**Independent test**: From an MCP client, set a macropad of two actions, set the state of one, and read the last press of the other.

**Acceptance scenarios**:

1. **Given** two actions, **When** a client sets a macropad with both, **Then** the reader's next ask shows them in that order.
2. **Given** a key on the reader, **When** a client sets its state to `PASS`, **Then** the next ask shows it.
3. **Given** an action without a command, **When** it is pressed, **Then** a client reads when it was pressed.

### User Story 4: The macropad lives beside the rest (Priority: P2)

**Acceptance scenarios**:

1. **Given** a macropad and a deck, **When** the owner swipes, or presses Up or Down, **Then** the page turns.
2. **Given** a macropad, **When** an approval is asked, **Then** it takes the screen at the next ask or press, as over any layout.
3. **Given** a macropad, **When** the reader sleeps, **Then** its sleep frame is the one that was there before.

### Edge cases

- The same key is pressed while its command still runs. The host MUST NOT start a second one, and answers with the page saying `RUNNING`.
- The macropad changes between drawing and pressing. The press MUST be refused with `409` and the current page.
- The host stops while a command runs. The host MUST NOT run it again, and the key says `UNKNOWN`.
- The host's answer to a press is lost. The command has run. The reader says `Not sent` today, which would be false, so a macropad's corner MUST say `No answer`.
- An action on a macropad is removed. Its key MUST leave the page.
- A reader has actions off. Setting a macropad on it MUST be refused, with how to turn them on.

## Requirements

### Functional requirements

- **FR-001**: The operator MUST be able to add, list, and remove actions with the CLI only. An action has a name of 1 to 24 characters of `a` to `z`, digits, and `-`; a label of 1 to 16 characters; an optional command; and one tap or two. Two is the default.
- **FR-002**: The host MUST NOT let MCP or the public listener add, change, or remove an action, or read a command. The file that holds actions MUST be readable by its owner only.
- **FR-003**: The CLI and MCP MUST be able to set, read, and clear a reader's macropad: one to six different actions by name. A set is checked whole and stored in one step.
- **FR-004**: The macropad MUST take the place of the layout as the reader's first page in the app. Setting a layout, an image, or a playlist MUST replace it. The sleep frame MUST stay as it was.
- **FR-005**: The host MUST run a command only for a press that passes every check of spec 004, on a page that has its action. It MUST record the press before it starts the command, so that no press runs one twice.
- **FR-006**: The host MUST start the command without a shell, with no input, and with nothing from the press in its arguments or its environment.
- **FR-007**: The host MUST wait up to 5 seconds for a command before it answers, and MUST stop one that has run for 10 minutes. It MUST NOT hold the reader's slot while it waits.
- **FR-008**: The first line of a successful command's output, when it is 1 to 8 letters or digits, becomes the key's state in capitals. With other output or none, the key keeps its state. The CLI and MCP MUST be able to set a state too. A key is solid exactly when its state is `ON`.
- **FR-009**: The app MUST send a one-tap key's press on the first tap and arm a two-tap key. A page that does not verify MUST have no key that takes a tap.
- **FR-010**: On a macropad, swipes and Up and Down MUST turn the deck's pages. Left and Right MUST move between keys.
- **FR-011**: The press counter MUST be one per reader, shared by approvals and the macropad, and MUST NOT go down when either is cleared.
- **FR-013**: A press MUST expire. A macropad's page is good for at most 10 minutes, so that a press held back on the network cannot run a command later. The app MUST NOT ask the owner to press again because of it.
- **FR-014**: One data folder MUST have at most one running host. A second one MUST refuse to start.
- **FR-015**: An action whose command runs MUST NOT be removed. An action added under a name used before MUST NOT inherit a key or a state.
- **FR-012**: The host MUST log each press with the action's name and how it ended, and MUST NOT log the command or its output.

### Non-functional requirements

- **NFR-001**: The app MUST ask for no more than 61,440 bytes, with 10 % to spare over its heap and stack peaks.
- **NFR-002**: The public listener keeps its three routes.
- **NFR-003**: A reader without a macropad MUST be served what it is today.
- **NFR-004**: An app from before this spec MUST NOT press a key. It shows its update screen for a macropad, and an approval still works on it.

## Success criteria

Each is run on real firmware in the emulator, against the real host.

- **SC-001**: A key pressed by touch on the X4 Pro and the Picco, and by keys on the X3, runs its command once and shows its state.
- **SC-002**: A replayed press, a forged one, and one for an action not on the page run nothing.
- **SC-003**: No MCP tool can create or read a command, shown by a test over the whole list of tools.
- **SC-004**: A command of 1 second, one of 8 seconds, and one that fails show their state, `RUNNING` and then their state, and `FAILED`.
- **SC-005**: With a macropad and a deck, every page and every key is reached on the X3 and the X4 Pro.
- **SC-006**: An approval asked while a macropad shows is answered, and the macropad returns.
- **SC-007**: `dsn check` passes within the limit, and every screen the app drew before still draws.

## What a throwaway build showed

A copy of the app was given a grid of keys on 2026-12-22, outside the repository. Its code is not the implementation. A small stand-in answered it, not the real host, and no command ran.

| Subject | Result |
| --- | --- |
| Memory | 60,384 of 61,440 bytes, 1,056 left. The app of today asks for 59,216 |
| Peaks on the macropad's walks | Heap 3,848 and stack 1,832, below today's 4,520 and 1,876 |
| X4 Pro | One tap pressed `Desk Lamp`, which came back solid. `Deploy Staging` asked for a second tap. A swipe disarmed it, and the next one turned the page |
| X3 | Right moved between keys and Confirm pressed one. Down and Up turned the page |
| A slow host | On X4 Pro firmware the app waited for answers that took 3, 7, 12, and 20 seconds, and drew each. This was a request for the screen, not a press |

Not run: the Picco, landscape, and a press with a slow answer.

## Out of scope

- More than one macropad per reader, icons, and key numbers.
- Webhooks. A command can call `curl`.
- Values from the reader, such as a volume or a text.
- A command that reports state by itself, on a timer.
- The transport buttons on Now Playing. They can use these actions later.
- A sleep frame for the macropad.

## Assumptions

- The host runs where the commands should run. Another machine is reached by the command itself.
- Labels of 16 characters fit a key at 480 px. The plan checks it in the emulator.
- One operator owns the host and trusts the commands they add.

## Risks

- **Whoever holds the reader can press its keys.** A lost reader can run every action on its macropad until its secret is rotated with `inkslate device actions`. An action should be something the owner accepts from anyone standing at the desk.
- **Whoever holds the card has the action secret**, and can sign a press from anywhere that reaches the public address. The same limits apply: only the actions on that reader's macropad.
- **A press can be held back for up to 10 minutes** by someone on the reader's Wi-Fi, and then delivered. It runs what the owner pressed, once.
- **An agent can set a false state**, such as `PASS`. It cannot change what a key is called or does.

## What the owner decided

On 2026-12-22, on the five questions this spec first asked:

1. **A press may run a command on the host**, one the operator added on the CLI. Presses that are only recorded would do nothing while no agent runs.
2. **Two taps unless the operator chooses one for an action.** A deploy cannot happen by a brushed finger.
3. **The macropad replaces the first page.** A page of the deck is kept on the card and its buttons are dead by rule. With a deck, the other pages are one swipe away.
4. **A tenth MCP tool, `dock_macropad`**, to set, read, and clear the keys and to set a state. The rule in `AGENTS.md` that lists the tools changes when it is built. Actions stay on the CLI.
5. **The macropad may use most of the app's remaining memory.** About 1,000 bytes are left after it. Icons and the transport buttons need the app made smaller first.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | Still keys, one redraw for a press, and no live state |
| II. Thin device, smart host | The host decides the keys, their states, and what they run. The app draws them and sends a name |
| III. Remote-first | The one action route that exists. Pages are verified, and presses are signed with a counter. Actions stay on the operator CLI |
| IV. Upstream hygiene | A `/plugins/` app. No firmware fork |
| V. Spec-driven | This spec, then its plan, then tasks, then code |
| VI. Device profiles and devices | The host lays the grid out for the reader's size and orientation. Every tool takes an optional `device_id` |
