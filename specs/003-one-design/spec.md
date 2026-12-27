# Feature Specification: One Design, Two Faces

**Feature Branch**: `003-one-design`  
**Created**: 2026-12-21  
**Status**: Built in part. The owner asked for this design on 2026-12-21 and reviewed it in the simulator. The app and the host both draw its four layouts, and the app was checked [on the reader](#on-the-reader-2026-12-21). The owner accepted [the four pairs](#the-pairs-2026-12-21) on the reader the same day. What was built is in [`tasks.md`](./tasks.md), and its later tasks are in [`backlog/`](../../backlog/tasks), in the milestone `003-one-design`.  
**Input**: The described screens of [`002-live-dock`](../002-live-dock/spec.md) drew correctly on a reader and looked nothing like the frame layouts of [`001-smart-dock-mvp`](../001-smart-dock-mvp/spec.md). The owner wants one look for the dock, awake and asleep.

## Why this spec?

The dock has two faces, and each has its own renderer.

- **The sleep frame** is a BMP the host renders. The reader shows it while it sleeps. It is what the MVP built.
- **The dock app** runs on the reader while it is awake and draws a screen the host describes. It is the first increment of spec 002.

On 2026-12-21 both ran on an Xteink X4 Pro. They showed the same content in two unrelated styles. The app cannot match the frame layouts: it has three fixed faces, no grays, and about 1 KB of memory to spare. The host can match the app, because it can draw anything the app can.

So this spec defines one design, made only of what the app can draw, and asks both renderers to draw it. The design is in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md), and the simulator in [`docs/mockup/index.html`](../../docs/mockup/index.html) shows every screen. The layouts the host draws today are recorded in [`docs/frame-layouts-mvp.md`](../../docs/frame-layouts-mvp.md).

## What the two faces are for

Neither face changes by itself. The app has no timer and redraws only when it is touched. A sleep frame changes only when the reader sleeps again. The reader cannot keep itself awake: an idle app sleeps after ten minutes.

| Face | Shown | Read from | Its job |
| --- | --- | --- | --- |
| Sleep frame | While the reader sleeps, for hours or days | Across the desk | Say something that stays true, and say how old it is |
| Dock app | While someone is using the reader | Arm's length, and touched | Show the latest, and take an answer |

## User scenarios and testing

### User Story 1 — The sleep frame and the app look alike (Priority: P1)

The owner sets a layout. The reader's app shows it. The reader sleeps, and the sleep frame shows the same screen in the same design, without controls.

**Why this priority**: It is the reason for this spec.

**Independent test**: Set each of `command`, `focus`, `agent_feed`, and `media` on the host. Photograph the reader awake and asleep. Compare them.

**Acceptance scenarios**:

1. **Given** a layout set on the host, **When** the app shows it and the reader then sleeps, **Then** the band, the card, the rows, and their positions are the same on both faces.
2. **Given** a sleep frame, **When** it is read a day later, **Then** its corner shows the date and time it was made, and nothing on it reads as happening now.
3. **Given** a `media` payload, **When** the sleep frame is rendered, **Then** it is headed `LAST PLAYED` and shows no playing state.

### User Story 2 — Nothing on the screen goes stale by itself (Priority: P1)

The owner glances at the dock an hour after it last changed. Everything it says is still true, and it says when it was last checked.

**Why this priority**: A dock that shows a wrong time or a finished countdown is worse than an empty one.

**Independent test**: Set a `focus` layout with an end time. Leave the reader untouched until after that time. Read the screen.

**Acceptance scenarios**:

1. **Given** a `focus` payload with an end time, **When** either face shows it, **Then** it shows the end time, and no countdown and no percentage.
2. **Given** any screen, **When** it is shown, **Then** the corner of the band reads `as of` and a time, and never a bare time.
3. **Given** a `media` payload, **When** the app shows it, **Then** it shows the track, and no elapsed time.

### User Story 3 — Every tap is answered (Priority: P1)

The owner taps the app to refresh. Something visible changes every time, whether or not the host has anything new.

**Why this priority**: On 2026-12-21 two taps that found nothing new looked like a dead screen.

**Independent test**: Tap the app twice with no change on the host, then once with the host stopped.

**Acceptance scenarios**:

1. **Given** the app showing a screen, **When** the owner taps away from a control, **Then** the corner reads `Asking...` until the host answers.
2. **Given** the host has nothing new, **When** it answers, **Then** the corner shows the new time and the rest of the screen is not redrawn.
3. **Given** the host does not answer, **When** the request fails, **Then** the screen stays and the corner reads `No host, as of` and the last time, inverted.

### Edge cases

- A title, a task, or a message longer than its space wraps to its limit of lines and is cut. It never runs under another element.
- A feed with one item shows the card and no rows. A feed with none says so in the card.
- A `command` payload with no next event shows the feeds from the top.
- The title face is the body face on a reader. No screen relies on a larger one.
- A reader in dark mode shows the interface inverted. Pictures are not inverted.

## Requirements

### Functional requirements

- **FR-001**: Both faces MUST follow the structure and rules in [`docs/ui-ux-mockup.md`](../../docs/ui-ux-mockup.md): the band, at most one card, ruled rows, pills, and digits.
- **FR-002**: The design MUST use only what the app can draw: the reader's three faces, ink and paper, shapes, seven-segment digits, and pictures the host dithered. The interface MUST NOT use a dithered or gray fill.
- **FR-003**: The host MUST render the sleep frame for `command`, `focus`, `agent_feed`, and `media` in this design, at the profile's size and orientation, as the 2-bit BMP the MVP already serves.
- **FR-004**: A sleep frame MUST show when its payload was set, as a date and a time, in the band. It MUST NOT show a control, a new-item mark, or a state that reads as live.
- **FR-005**: The app MUST draw `command`, `focus`, `agent_feed`, and `media` in this design from what the host describes.
- **FR-006**: Neither face MUST show a value that changes with time alone. A `focus` screen MUST show when the session ends. A `media` screen MUST NOT show elapsed time.
- **FR-007**: The app MUST show in the band when the host last answered, as `as of` and a time. It MUST show that it is asking while a request is out, and that the host did not answer when it fails. A failed request MUST leave the screen in place.
- **FR-008**: A refresh that finds nothing new MUST change only the corner of the band.
- **FR-009**: The host MUST NOT send, and the app MUST NOT draw, a character the reader's interface face lacks. The middle dot and the ellipsis character are two.
- **FR-010**: A `focus` payload MUST be able to carry the session's start and end times.
- **FR-011**: Every screen MUST reflow for portrait and landscape and for each profile's size. It MUST NOT assume 480×800.
- **FR-012**: The screens for approvals, a macropad page, and a deck MUST follow this design when [spec 002](../002-live-dock/spec.md) builds them. This spec does not build them.

### Non-functional requirements

- **NFR-001**: The app MUST stay within the 61,440 bytes every board allows. If the design does not fit, the plan MUST say what is cut, and the owner decides.
- **NFR-002**: The screen-description contract MUST change by a new version line. An app that reads `inkslate 1` MUST still refuse what it does not know.
- **NFR-003**: The change to the host's layouts MUST keep every MVP requirement that is not about how a layout looks: the BMP format, the palette, rotation, the playlist, and the MCP tools.
- **NFR-004**: Any change to a layout payload MUST be additive. A payload the MVP accepts MUST still render.

### Key entities

- **Design**: the structure and rules in `docs/ui-ux-mockup.md`. Both renderers implement it.
- **Sleep frame**: the host's BMP of a screen, without controls, with a dated corner.
- **Screen description**: what the host sends the app. A new version carries what this design needs: the band, a labelled card, digits, session squares, and pill kinds.

## Success criteria

- **SC-001**: On a reference reader, each of the four layouts is photographed awake and asleep, and the owner accepts the pair as one design.
- **SC-002**: A `focus` screen left past its end time shows nothing false.
- **SC-003**: Five taps with no change on the host each change the corner, and nothing else.
- **SC-004**: With the host stopped, a tap leaves the screen in place and the corner says the host did not answer.
- **SC-005**: The app's memory report is within the ceiling of every board.
- **SC-006**: Every MVP test that is not about a layout's look still passes.

## Scope and order

This spec is one tight pass: the four layouts the host already has, in one design on both faces, with the band that answers a tap and an end time on Focus. Signed actions in [spec 002](../002-live-dock/spec.md) come straight after, so every interactive screen is built in this design from its first day.

Out of this pass, each a later one:

- A cover picture on Now Playing, and pictures inside any described screen. The simulator shows the cover. This pass draws Now Playing without it.
- A mark on feed items the app has not shown before.
- The event after next on Command.
- Signed actions, approvals, the macropad, and the deck. The simulator shows their screens so the design is whole. The macropad's plain tiles are what fits the app's memory today, not a final look: key numbers and icons wait for room.

Out of scope altogether:

- Refresh on an interval. The runtime has no timer.
- Keeping the reader awake.
- A typeface of our own on the reader.
- Grays in the app.

## Assumptions

- The first increment of spec 002 is built: the host writes and serves a description, and the app draws it.
- The reader's toolkit can draw what the simulator shows. Its source has filled and outlined shapes, text in paper on ink, seven-segment digits, and a 1-bit picture drawn from the card. None of the dock design has been built with it.

<a id="before-the-plan"></a>

## Before the plan

Three things could change the design, so they are settled before the host's layouts are redrawn to match the app. Two are answered from the firmware's source: CrossPoint Reader, branch `feat/dessen-apps`, commit `6560ee1` of 2026-12-20. The reader's own build may differ from that commit.

| Check | Answer | From |
| --- | --- | --- |
| The title face on an X4 Pro | It is the body face, on purpose. The firmware binds an app's title slot to the same 12-point interface font as its body slot, so that titles cover the scripts the interface font covers. The test runner's large title is the runner's, not the reader's. The design must not rely on a larger title | `src/components/UiScale.h`, `uiScaleSpec` |
| Ghosting after a redraw | Every frame an app draws is shown with the fast refresh, and the firmware keeps no count toward a full one. An app cannot ask for a full refresh: its one refresh call takes no mode. On a touch reader the owner can clear the panel with the refresh tile in the control panel, and sleeping the reader redraws it in full | `src/activities/plugins/DessenAppActivity.cpp`, `showFrame`; `lib/GfxRenderer/GfxRenderer.h` |
| The sleep pull on the firmware that runs the app | The source keeps it: the same branch delivers `sleep.enter` to SD plugins that subscribe to it. Not yet seen on a reader. Sleep the reader with the host up and look | `src/util/PluginEvents.cpp`, `src/main.cpp` |

What follows for the design:

- **One type size for words.** Hierarchy comes from the band, the digits, bold, and the card, as the design already does. The simulator's large title setting shows the test runner, not a reader.
- **Change as few pixels as a refresh allows.** A refresh that finds nothing new redraws only the corner (FR-008). The design keeps large ink areas in the same place from screen to screen, so a fast refresh leaves less behind.
- **A full refresh is the owner's or the runtime's to give.** Asking the maintainer for a refresh mode in the app's call is worth doing. The design does not wait for it.

## Measured in a throwaway build (2026-12-21)

A copy of the app outside this repository, with the design's elements added through the toolkit's own widgets. It is a measurement, not a start on the feature.

| Build | Asks | Against 61,440 |
| --- | --- | --- |
| The app as built | 60,288 | 1,152 spare |
| Plus the band, a corner label, a filled pill, digits, session squares, and the toolkit's bar hidden | 63,440 | 2,000 over |
| The same without the progress bar, which the design does not use | 61,216 | 224 spare |
| The same without drawing pictures either | 59,824 | 1,616 spare |

What it shows:

- **The elements draw.** In the test runner the band is ink with paper text, the digits and squares draw, and the toolkit's own title and rule are gone. The band was only as wide as its text, and the toolkit's hint line was still there.
- **The design costs about 3 KB of code,** and the app had 1 KB to spare. It fits only by taking out what the design does not use.
- **What is not measured yet:** the corner's three states, a full-width band, and a card with its label in the corner. Each adds code. The plan must budget them and say what goes if they do not fit. Candidates: the full-page problem screens, the generic stack vocabulary of version 1, and the picture fallback.
- **Heap** peaked at 3,632 bytes on the walks as they stand, below the 5,400 of the longest version 1 description.

## Signed presses, measured in a throwaway build (2026-12-21)

A copy of the app after tasks T082 to T090, outside this repository, with what [spec 002](../002-live-dock/spec.md) needs for one signed press added: a button component, a two-tap confirm, a press counter kept on the card, HMAC-SHA256 over the runtime's own SHA-256 call, and a POST. No host route exists for it, so it was built and sized, not run.

| Build | Asks | Against 61,440 |
| --- | --- | --- |
| The app with the design and the corner | 60,256 | 1,184 spare |
| Plus signed presses | 64,192 | 2,752 over |
| The same without the picture fallback | 61,920 | 480 over |
| For scale: the earlier app that drew with the runtime's own calls and no toolkit | 24,288 | 37,152 spare |

What it shows:

- **Signed presses do not fit beside the toolkit.** They cost about 3.9 KB. Cutting the picture fallback does not make room, and the deck and the macropad would come on top.
- **The runtime is not the limit.** It has SHA-256, a POST with a body, and a place for keys. The toolkit's share of the app's memory is.
- **The design does not depend on the toolkit.** One type size, no grays, and fast refreshes are the firmware's limits. A band, a card, digits, squares, and pills are rectangles and text, which the runtime's own calls draw.

That was the app as tasks T082 to T090 left it. Section D1b of the tasks then rebuilt it on the same toolkit in 50,816 bytes, and a throwaway build of that structure with a signed press asked for 56,240. So the toolkit stays, and signed presses fit on every board. The numbers are in [the plan](./plan.md#what-is-measured-and-what-is-assumed).

## On the reader (2026-12-21)

Checked on an Xteink X4 Pro running the `feat/dessen-apps` firmware, in dark mode, with the app of tasks T118 to T121 and the host of tasks T091 to T097. The owner sent a video and three photographs.

| Check | Result |
|---|---|
| The four layouts | Focus, Command, Agent Feed, and Now Playing each drew as its reference screen does: the band from edge to edge, the labelled card, the squares, the large digits, the pills, and the rules |
| The corner | `Asking...` while the host is asked, for three to four seconds, then `as of HH:MM` |
| A tap with nothing new (SC-003) | Only the corner changed. The owner saw no flicker in the rest of the panel |
| A tap with the host stopped (SC-004) | The screen stayed and the corner said `No host`. A tap after the host came back returned it to `as of HH:MM` |
| The sleep pull on this firmware | Works. The host recorded the pull of a frame set a minute earlier, and the reader showed it. With the host stopped, the reader showed the frame it had saved before |
| Ghosting | The app's first frame showed the plugin list faintly behind it for about a second. One photograph, three screens after Focus, shows a faint patch where the large digits had been |

Not checked: light mode, and five taps in a row counted for ghosting. A Focus screen left untouched past its end time (SC-002) passed in the emulator on 2026-12-22.

## The pairs (2026-12-21)

SC-001, on the same reader. For each layout the owner opened the app, then put the reader to sleep, and the host recorded the pull of that layout's frame each time. The owner reported each pair without photographs.

| Layout | Awake | Asleep | Verdict |
|---|---|---|---|
| Focus | The app's screen | The redrawn frame, pulled 17:42 UTC | "same" |
| Command | The app's screen | The redrawn frame, with `WHEN IT SLEPT` over the feeds, pulled 17:43 UTC | Seen on both, accepted |
| Agent Feed | The app's screen | The redrawn frame, pulled 17:44 UTC | "works too, both live and sleep" |
| Now Playing | Text only | `LAST PLAYED` with a dithered test picture over the text | "nice" |

The sleep frames were 2-bit BMPs of 96,070 bytes. The owner noticed that they load fast. Why was not measured.

## Open questions

1. **What is cut if the design does not fit?** See the measurements above. The owner decides.
2. **Where does the app get the time for `as of`?** From the reader's clock, or from a time the host adds to each answer. A time from the host makes every answer differ, so the app must compare the rest.
3. **How does a reader with keys only refresh from a screen that has controls?** One answer is a focus stop on the corner of the band. It matters when spec 002 adds controls.
4. **Does the sleep frame keep grays anywhere but pictures?** This spec says no.
5. **Which face does a reader sleep to by default?** A picture is never wrong. The current layout is more useful for the first hour.

## Constitution alignment

| Principle | How this spec holds it |
| --- | --- |
| I. E-ink physics | Still, high-contrast screens. No animation and no live clock. Interface elements stay in native levels: ink and paper are two of the four. Pictures are still dithered. The sleep frame keeps its stamp, now in the band. |
| II. Thin device, smart host | The host still decides every screen and renders every picture and every sleep frame. The app lays out what the host describes. |
| III. Remote-first networking | No new route. The description and the frame stay read-only under the device's pull token. |
| IV. Upstream CrossPoint hygiene | The app stays a `/plugins/` app on the upstream runtime. The firmware facts under Before the plan are read from its source, and the sleep pull is checked on a reader before it is relied on. |
| V. Spec-driven development | This spec comes before `plan.md` and `tasks.md`. The open questions are listed for the plan. |
| VI. Device profiles and registered devices | Every screen reflows from the profile's size and inputs. The sleep path stays on every device. |
