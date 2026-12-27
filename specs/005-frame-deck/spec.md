# Feature Specification: Local Frame Deck

**Feature Branch**: `main`  
**Created**: 2026-12-22  
**Status**: Approved by the owner on 2026-12-22, with the five answers under [What the owner decided](#what-the-owner-decided). Built on the host and in the app, and SC-001 to SC-008 passed the same day. One exception stands: a name of seven or eight of the widest letters, such as `WWWWWWWW`, cuts the time in the corner on a 480 px panel when the host is away (FR-012). The owner kept the limit of 8. What was done is in [tasks.md](./tasks.md), and what is open is in [`backlog/`](../../backlog/tasks), in the milestone `005-frame-deck`. A throwaway build was measured and run in the emulator on 2026-12-22; see [What a throwaway build showed](#what-a-throwaway-build-showed).  
**Input**: Phase 2A of the [roadmap](../../ROADMAP.md#phase-2--live-dock-as-a-dessen-app): a small read-only deck the reader flips with no network round trip.

## Why this spec?

[Spec 002](../002-live-dock/spec.md) describes the deck as its User Story 2, with FR-005 and FR-006, and leaves open how many pages fit (question 7) and how they are fetched (question 13). This spec makes that slice buildable and answers both.

The dock app shows one screen today. To see another, the owner has to set it on the host and then touch the reader. A deck puts a few more screens one key away.

## The smallest useful deck

- **Page 1 is the screen the reader shows today.** Whatever layout, image, or playlist step is set stays the first page and the sleep frame.
- **Up to eight more pages follow it.** Each is one of the four layouts the app already draws: Command, Focus, Agent Feed, or Now Playing. Each may carry a name of its own, such as `TODAY` or `CI`.
- **The reader keeps them on its card** and flips between them without asking the host.

The older documents call the pages pre-rendered frames. Here they are [described screens](../004-agent-approvals/contracts/actions.md), as everything else in the app is. A frame is 48 KB or more, draws slowly in the sandbox, and is made for a size the app does not have. A described page is at most 1,024 bytes.

## What this does not do

- **The deck does not update by itself.** The app has no timer. New pages arrive when the app asks the host: when it is opened, tapped, or Confirm is pressed.
- **Flipping does not discover an approval.** Flipping asks nothing, so an approval that arrives meanwhile shows at the next ask. [Spec 004](../004-agent-approvals/spec.md#what-this-does-not-do) already has this limit.
- **There is no countdown on Focus.** The roadmap mentions one. It needs the timer the runtime does not have.

## User scenarios and testing

### User Story 1: The owner flips through the deck (Priority: P1)

The owner opens the dock and sees the current screen, headed `COMMAND 1/4`. They press Next, and `CI 2/4` appears. They go on to the last page, and one more press brings back the first.

**Independent test**: Set a deck of three pages, open the app, and flip through all of them and around. The host's log shows no request after the ones made on opening.

**Acceptance scenarios**:

1. **Given** a deck on the card, **When** the owner presses Next or swipes up, **Then** the next page appears and nothing is sent.
2. **Given** a deck on the card, **When** the owner presses Previous or swipes down, **Then** the page before appears and nothing is sent.
3. **Given** the last page, **When** the owner goes to the next, **Then** the first page appears. Going back from the first page brings the last.
4. **Given** any page, **When** it is drawn, **Then** the band says which page it is and of how many.
5. **Given** any page of the deck, **When** the owner taps it or presses Confirm, **Then** the first page shows, the corner says `Asking...`, and the app asks the host for the screen and the deck.
6. **Given** any page of the deck, **When** the owner presses Back, **Then** the app closes as it does today.

### User Story 2: The deck works with the host away (Priority: P1)

The host is off, or there is no Wi-Fi. The deck still flips, and each page says how old it is.

**Independent test**: Load a deck, take the network away, start the app again, and flip through every page.

**Acceptance scenarios**:

1. **Given** a deck on the card and no network, **When** the app has given up on the host, **Then** every page can be reached.
2. **Given** the host did not answer, **When** any page is shown, **Then** its corner reads `No host,` with a date and a time, whole.
3. **Given** a download that stops half way, **When** the owner flips, **Then** the deck from before is still whole.

### User Story 3: A waiting approval takes the screen (Priority: P1)

An approval is waiting when the owner asks the host. It appears whichever page they were on, and keys act on its buttons, not on the deck.

**Independent test**: Queue an approval while the reader shows page 3, press Confirm, and answer it with keys alone.

**Acceptance scenarios**:

1. **Given** page 3 on the panel and a pending approval, **When** the owner asks the host, **Then** the approval is shown.
2. **Given** an approval with live buttons, **When** the owner presses Next or Previous, **Then** the focus moves between its buttons and no page turns.
3. **Given** an approval with live buttons, **When** the owner swipes, **Then** no page turns, and an armed button is let go.
4. **Given** the approval is answered, **When** its decision is on the panel, **Then** the deck flips again.

### User Story 4: An agent or the owner sets the deck (Priority: P1)

An agent sends an ordered list of pages in one call. A bad page refuses the whole call, and the deck from before stays.

**Independent test**: Set a deck from the CLI and from an MCP client, read it back, replace it, and clear it.

**Acceptance scenarios**:

1. **Given** a list of one to eight pages, **When** it is set, **Then** it replaces the deck in one step.
2. **Given** a list with an unknown layout, a bad payload, or more than eight pages, **When** it is set, **Then** it is refused with the reason and nothing changes.
3. **Given** a deck, **When** it is cleared, **Then** after its next ask the reader has only the first page, with no count in its band.

### Edge cases

- The deck changes while the reader is away. The reader MUST show the pages it has, each with its own date, until its next ask.
- A layout is set while a deck exists. It MUST become the first page. The deck MUST stay.
- The first page is an image. It MUST be drawn as today, without a band, and the deck MUST flip from it.
- A page on the card is damaged or of a version the app does not read. The app MUST pass over it.
- A page's tag does not verify. The app MUST draw it and say `Not verified`, as it does for any page.
- Someone on the path puts an old approval page in the deck. Its buttons MUST be dead.
- The host has no deck, or an approval is pending on a reader whose actions are off. The reader MUST work as before this spec.
- The page on the panel is the kept copy of an approval from an earlier run. Its buttons are dead, so the deck MUST flip.
- The deck cannot be downloaded although the screen was. The screen MUST show, and the deck from before MUST stay.

## Requirements

### Functional requirements

- **FR-001**: A device MUST be able to hold one deck: an ordered list of one to eight pages, each a layout payload of `command`, `focus`, `agent_feed`, or `media`, with an optional name of at most 8 characters. Without one, the page is named after its layout.
- **FR-002**: The operator CLI and an MCP client MUST be able to set, read, and clear a deck. Setting MUST check every page and MUST replace the deck in one step or not at all.
- **FR-003**: The deck MUST follow the screen the reader shows today, which stays the first page. Setting or clearing a deck MUST NOT change the layout, the image, the playlist, the approval, or the sleep frame.
- **FR-004**: The host MUST write each deck page as a screen description, version 3, of at most 1,024 bytes with its tag. A deck page MUST NOT hold a button, a page identity, or a counter.
- **FR-005**: The app MUST fetch the deck with a `GET` on the existing screen route, behind the pull token. No route and no method is added. The deck MUST NOT send anything to the host beyond that request.
- **FR-006**: The app MUST ask for the deck only right after the host has answered a request for the screen, and MUST NOT ask while it shows live buttons. It MUST keep the deck on the card, and MUST replace it only with a complete download.
- **FR-007**: Turning a page MUST NOT send a request, connect to Wi-Fi, or write to the card.
- **FR-008**: With keys, Next and Previous MUST turn the page. With touch, a swipe up MUST show the next page and a swipe down the one before. A swipe right MUST be left alone: the firmware takes it as Back.
- **FR-009**: A tap on a page, and Confirm, MUST return to the first page and ask the host.
- **FR-010**: While the page on the panel has live buttons, no key and no swipe MUST turn the page. Whatever the host answers to an ask MUST be shown, whichever page was on the panel before.
- **FR-011**: While a deck is set, the band of the first page and of every deck page MUST end in its place and the number of pages, such as `2/4`. The host writes it. An approval carries none, whether it is pending or decided.
- **FR-012**: Each deck page MUST carry the date and time its content was last set, in the host's local time, and the corner MUST show it. While a deck is set, the first page MUST carry a date with its answer time, unless it is an approval, and the app MUST keep that with the page, so a page kept from an earlier run says how old it is. A time without a date MUST NOT be shown as the age of a page from an earlier run. When the host is away, a dated corner MUST read `No host, Dec 21, 13:42`, and MUST NOT be cut on a 480 px panel.
- **FR-013**: The app MUST check the tag of each deck page when it holds an action secret, and MUST NOT enable a button on a deck page whatever the page says.

### Non-functional requirements

- **NFR-001**: The app MUST ask for at most 61,440 bytes, uncompressed, and MUST run on every board the app runs on today, ESP32-C3 included.
- **NFR-002**: The app MUST hold at most two pages in memory, the first and the one shown, and its heap peak MUST NOT rise above what the longest description needs today by more than 256 bytes.
- **NFR-003**: A page MUST be on the panel within one second of the key or the swipe, in the emulator's own time.
- **NFR-004**: An app from before this spec MUST keep working with a host that has a deck.
- **NFR-005**: Pages stay readable on the card, and on the network as every screen does. A page MUST NOT carry a secret.

## Success criteria

Each is proved on real CrossPoint firmware in the emulator, against a local host. A physical reader is a later, batched double check and does not hold up a task.

- **SC-001**: On the X3 firmware with keys alone, and on the X4 Pro firmware with swipes alone, every page of a four-page deck is reached in both directions, around both ends. The host's log holds no request between the first flip and the last.
- **SC-002**: With no Wi-Fi and a deck on the card, the app restarts and every page is reached. Each screenshot shows `No host,` with a whole date and time, the first page included, on the X4 Pro firmware as well as the X3's.
- **SC-003**: With an approval queued while page 3 is on the panel, Confirm brings it up, Next moves between its buttons, and it is answered with keys alone. The host records one answer.
- **SC-004**: A deck set with one bad page is refused, and the reader's next ask still brings the deck from before.
- **SC-005**: A deck page altered in transit says `Not verified`, and an approval page put in the deck has no button that takes a tap.
- **SC-006**: A host stopped in the middle of the deck's download leaves the old deck whole.
- **SC-007**: `dsn check` passes at no more than 61,440 bytes, and every screen the app drew before still draws.
- **SC-008**: The app of the release before draws its screen and answers an approval against a host with a deck.

What only a reader can show, for the later batch: how far a finger must move for a swipe, how much the last page ghosts through after several flips, and the time a deck adds to an ask over Funnel.

## What a throwaway build showed

A copy of the app was given a deck on 2026-12-22, outside the repository. Its code is not the implementation. It ran in the `dsn` test runner, and in the emulator with X4 Pro and X3 firmware against a small stand-in for the host.

| Subject | Result |
| --- | --- |
| Memory | 61,232 of 61,440 bytes, 208 spare, with the heap and the stack cut to about 10 % over their peaks. The [plan](./plan.md#memory) has the numbers |
| Keys, X3 | Next and Previous turned pages. Confirm returned to the first page |
| Swipes, X4 Pro | Up and down turned pages. Left turned one too. **Right left the app**, because the firmware takes it as Back |
| Requests | Two on opening and two on each ask. None while flipping |
| Speed | A page was on the panel 0.3 to 0.5 seconds after the input, in the emulator's time |
| No Wi-Fi, X3 | Every page was reached, and each said how old it was, the first one too. After opening, about 20 seconds passed before the app gave up on Wi-Fi, and the runtime drops input meanwhile. The app does this today; the deck only makes it more noticeable |
| The corner | On the X4 Pro firmware, `No host, as of Dec 21, 13:42` was cut before the time beside `AGENT FEED 2/4`. `No host, Dec 28, 20:48` fits beside it, with a few pixels to spare. That is why a dated corner is shorter and names are at most 8 characters |

Not run: a real host's deck, an approval beside a deck on firmware, a host that stops during the download, landscape, and the Picco.

## Out of scope

- Pictures as deck pages, new layouts such as an agenda or a reading list, and pages longer than one screen. The page format leaves room for the first two.
- Drill-down from a page to its details, as the roadmap sketches. A detail can be the next page.
- `Prev` and `Next` buttons and page dots, which [the mockup](../../docs/ui-ux-mockup.md#frame-deck) shows. The band's `2/4` stands in for the dots.
- Setting one page of a deck without the others.
- A deck in the sleep frame. The playlist already rotates that.
- A full refresh on a cadence. The runtime gives an app no way to ask for one.
- Ghosting measurements, and the macropad.

## Assumptions

Unverified, and each is a check in the plan:

- A swipe down is never taken by the firmware as a system gesture. One in the middle of the panel was not, on the X4 Pro firmware. One from the top edge was not tried.
- `1/4` in the band is enough for an owner to try a swipe.
- Existing layouts are worth flipping between before an agenda layout exists.
- A second request on each ask does not make the dock feel slower over Funnel.

Taken as given: the app and the host of spec 004, a firmware with the dessen runtime, and a card with room for 8 KB.

## What the owner decided

On 2026-12-22, on the five questions this spec first asked:

1. **Described pages first, no pictures.** An art page would have to be a 1-bit picture of its own, with its own download. An image can still be the first page.
2. **Swipes and keys only, without `Prev` and `Next` on the screen.** Buttons would take 88 px from every page, and memory that is not there now. They can come later if the swipe is not found.
3. **A tap returns to the first page.** It does not refresh the page in place. An approval then always has one place to appear, at the cost of one more flip.
4. **A ninth MCP tool, `dock_deck`.** The list of tools in `AGENTS.md` changes with it.
5. **The app's last room goes to the deck.** It leaves about 200 bytes, so the macropad needs the app made smaller first. The host side is built first.

## Constitution alignment

| Principle | How this spec complies |
| --- | --- |
| I. E-ink physics | Still pages, one redraw for each flip, no countdown. Each page is dated |
| II. Thin device, smart host | The host writes every page, its place, and its date. The app keeps and draws them |
| III. Remote-first | Read-only, on the screen route, behind the pull token. No route is added and the constitution is not amended. Pages are tagged, and never have a live button |
| IV. Upstream hygiene | A `/plugins/` app. No firmware fork |
| V. Spec-driven | This spec, then its plan, then tasks, then code |
| VI. Device profiles and devices | Every tool takes an optional `device_id`. A page carries no pixel size. Keys alone and touch alone both reach every page |
