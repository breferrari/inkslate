# Feature Specification: Now Playing, with its cover and buttons

**Feature Branch**: `main`  
**Created**: 2026-12-22  
**Status**: Approved by the owner on 2026-12-22, with the two answers under [What the owner decided](#what-the-owner-decided). Built, and run in the emulator only; what was done is in [tasks.md](./tasks.md), and its later tasks are in [`backlog/`](../../backlog/tasks), in the milestone `007-now-playing`. A throwaway build was measured and run in the emulator; see [What a throwaway build showed](#what-a-throwaway-build-showed).  
**Input**: The [Now Playing design](../../docs/ui-ux-mockup.md#now-playing): a cover, and `Prev`, `Pause` or `Play`, and `Next`.

## Why this spec?

The sleep frame already draws the cover. The app draws Now Playing as text only. [Spec 003](../003-one-design/spec.md) left the cover out, and [spec 006](../006-macropad/spec.md) left the buttons out and built what they need.

## The idea

- **The buttons are actions of spec 006.** The operator adds `prev`, `toggle`, and `next` once, each with the command for their player. A Now Playing page names up to three of them, and they show under the track as keys.
- **The cover is a small picture the host makes** for the panel. The page names it, and the app downloads it only when it changes.
- **The host still calls no player.** A script or an agent sends the track when it changes, as today. The command of a key does the rest.

## What a press does

1. The owner taps `Next`. The host runs the action's command once, by every rule of spec 006.
2. The command changes the track, and can send the new one with `inkslate set-layout media` before it ends.
3. If it ends within 5 seconds, the host's answer to the press is the page with the new track, and the app then gets its cover.

A command that does not send the track leaves the page as it was, until something else sends it.

## User scenarios and testing

### User Story 1: The owner changes the track (Priority: P1)

**Independent test**: With a script in place of a player, press each key on the reader and compare the page with the script's track.

**Acceptance scenarios**:

1. **Given** a page with three keys, **When** the owner taps `Next`, **Then** the command runs once and the page shows the next track.
2. **Given** a reader with keys only, **When** the owner uses Left, Right, and Confirm, **Then** every key can be pressed.
3. **Given** a page that has been up for an hour, **When** the owner taps a key, **Then** it works on the first tap.
4. **Given** a payload that names an action the operator did not add, **When** it is set, **Then** it is refused whole and the page from before stays.

### User Story 2: The owner sees the cover (Priority: P1)

**Acceptance scenarios**:

1. **Given** a payload with artwork, **When** the reader asks, **Then** the app shows the cover over the track, and the sleep frame shows it too.
2. **Given** the same track, **When** it is paused, **Then** the cover is not downloaded again.
3. **Given** a payload without artwork, **When** the reader asks, **Then** the page is the text of today, with keys if it names any.
4. **Given** a cover that did not arrive, **When** the page is drawn, **Then** the text and the keys are there and work, and no cover of another track is.

### Edge cases

- The track changes by itself while the old one is on the panel. A press of `Next` skips the track that plays now, as a key on a keyboard would.
- An approval is asked over Now Playing. It takes the screen, and Now Playing returns after it.
- A page of the deck is Now Playing. It stays text only: a deck's buttons are dead by rule, and its pages are text.
- A reader has actions off. A payload that names keys MUST be refused, with how to turn them on.

## Requirements

### Functional requirements

- **FR-001**: The `media` payload MUST take an optional `keys`: one to three different actions by name. The CLI and `dock_set_layout` take it as they take the payload today. No tool is added.
- **FR-002**: A press of these keys MUST follow every rule of spec 006: once, expiring, one tap or two as the operator chose, and never a command from an agent.
- **FR-003**: The host MUST make the cover from the payload's artwork: square, 1-bit, dithered, and of a size that leaves room for the text and keys on that reader.
- **FR-004**: The host MUST serve the cover on the frame route, as `frame.bmp?cover`, behind the same token. There is no fourth route.
- **FR-005**: The page MUST name its cover with a value that changes exactly when the picture does. The app MUST ask for the cover only when that value changes or the card has none.
- **FR-006**: The app MUST NOT show the cover of another track. If a download fails it draws none, and asks for it again at the next ask.
- **FR-007**: A page with a cover MUST have a new description version, so that an app from before this spec shows its update screen. A page without one keeps its version of today.
- **FR-008**: The label of a key is the operator's, so the middle one reads `Play / Pause`. With the spaces it breaks between its words on a narrow key. The `PLAYING` or `PAUSED` pill says which it is.
- **FR-009**: The docs MUST have a working example for one player on macOS and one on Linux.

### Non-functional requirements

- **NFR-001**: The app MUST ask for no more than 61,440 bytes, with 10 % to spare over its heap and stack peaks.
- **NFR-002**: Every screen the app draws today MUST still draw the same.
- **NFR-003**: Pages without a cover or keys MUST be served as they are today.

## Success criteria

Each is run on real firmware in the emulator, against the real host.

- **SC-001**: Each of the three keys changes the page, by touch on the X4 Pro and the Picco and by keys on the X3, and its command ran once.
- **SC-002**: The cover changes with the track, and pausing does not download it again.
- **SC-003**: With the cover refused by the host, the keys work and no old cover shows.
- **SC-004**: An app from before this spec shows its update screen for a page with a cover, and still answers an approval.
- **SC-005**: `dsn check` passes within the limit.

## What a throwaway build showed

A copy of the app was given the cover on 2026-12-22, outside the repository. A stand-in answered it, not the real host.

| Subject | Result |
| --- | --- |
| Keys under a text page | The app of today draws and presses them, with no change |
| Memory, the cover added plainly | 62,272 bytes, 832 over the limit |
| Memory, with one drawing routine in place of three | 61,216 of 61,440 bytes. The app of today asks for 61,264, so the cover makes it no larger |
| Peaks, on the walks of today | Heap 4,528 of 5,120 and stack 1,960 of 2,304. No walk has a cover yet |
| The screens of today | 110 walks, none failed |
| X4 Pro firmware | `Pause` and `Next` were pressed. The page changed each time, and the cover was downloaded once for each track, not for the pause |

Not run: the X3, the Picco, a failed download, and landscape.

## Out of scope

- An elapsed bar, a volume, or a like. The app has no timer.
- A daemon that watches a player.
- Pictures on any other page.
- Icons on the keys.

## Risks

- **Whoever holds the reader can press these keys**, as in spec 006. For a player that is a small thing.
- **The page's tag does not cover the picture.** It comes over the same HTTPS address as the frame, which has no tag either. Someone who could change it could show a wrong cover, and nothing more.
- **Little memory is left**, about 220 bytes. The next feature of the app has to make room first.

## What the owner decided

On 2026-12-22, on the two questions this spec first asked:

1. **The keys come with each payload.** A script that sends the track sends the names too, and there is nothing else to set or to clear.
2. **The middle key has one fixed label, `Play/Pause`.** In the design it changes between `Pause` and `Play`. That would let a payload rename a key, which spec 006 forbids for safety.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | A still page and a dithered picture. No progress and no timer |
| II. Thin device, smart host | The host makes and sizes the picture. The app downloads and draws it |
| III. Remote-first | The three routes that exist, the same token, and signed presses |
| IV. Upstream hygiene | A `/plugins/` app. No firmware fork |
| V. Spec-driven | This spec, then its plan, then tasks, then code |
| VI. Device profiles and devices | The cover's size comes from the reader's own size and orientation |
