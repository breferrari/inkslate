# Feature Specification: One Design, Two Faces

**Feature Branch**: `003-one-design`  
**Created**: 2026-12-21  
**Status**: Draft. The owner asked for this design on 2026-12-21 and reviewed it in the simulator. There is no `plan.md` or `tasks.md` yet, and nothing here is built.  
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
4. **Given** a picture set with `dock_set_image`, **When** either face shows it, **Then** it fills the panel, and the sleep frame uses the panel's gray levels.

### User Story 2 — Nothing on the screen goes stale by itself (Priority: P1)

The owner glances at the dock an hour after it last changed. Everything it says is still true, and it says when it was last checked.

**Why this priority**: A dock that shows a wrong time or a finished countdown is worse than an empty one.

**Independent test**: Set a `focus` layout with an end time. Leave the reader untouched until after that time. Read the screen.

**Acceptance scenarios**:

1. **Given** a `focus` payload with an end time, **When** either face shows it, **Then** it shows the end time, and no countdown and no percentage.
2. **Given** any screen, **When** it is shown, **Then** the corner of the band reads `as of` and a time, and never a bare time.
3. **Given** a `media` payload, **When** the app shows it, **Then** it shows the track and whether it is playing, and no elapsed time.

### User Story 3 — Every tap is answered (Priority: P1)

The owner taps the app to refresh. Something visible changes every time, whether or not the host has anything new.

**Why this priority**: On 2026-12-21 two taps that found nothing new looked like a dead screen.

**Independent test**: Tap the app twice with no change on the host, then once with the host stopped.

**Acceptance scenarios**:

1. **Given** the app showing a screen, **When** the owner taps away from a control, **Then** the corner reads `Asking...` until the host answers.
2. **Given** the host has nothing new, **When** it answers, **Then** the corner shows the new time and the rest of the screen is not redrawn.
3. **Given** the host does not answer, **When** the request fails, **Then** the screen stays and the corner reads `No host, as of` and the last time, inverted.

### User Story 4 — The app marks what is new (Priority: P2)

The owner opens Agent Feed. The messages that were not there the last time the app showed the feed carry a mark.

**Why this priority**: It is what the feed is for, and it costs app memory that is not yet measured.

**Independent test**: Show a feed, add an item on the host, refresh.

**Acceptance scenarios**:

1. **Given** a feed the app has shown, **When** a refresh brings a new item, **Then** that item carries a dot and the screen says how many are new and since when.
2. **Given** a sleep frame of the feed, **When** it is rendered, **Then** it carries no marks.

### Edge cases

- A title, a task, or a message longer than its space wraps to its limit of lines and is cut. It never runs under another element.
- A feed with one item shows the card and no rows. A feed with none says so in the card.
- A `command` payload with no next event shows the feeds from the top.
- A reader whose firmware draws the title face at body size, and one that draws it large, both show a readable screen.
- A reader in dark mode shows the interface inverted. Pictures are not inverted.
- A layout whose app screen has only controls, such as a macropad page, has no sleep version. The reader sleeps to a picture.
- A reader with keys only can refresh from a screen that also has controls.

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
- **FR-010**: A `focus` payload MUST be able to carry the session's start and end times. A `command` payload MUST be able to carry the event after the next one. A `media` payload MUST be able to carry a cover picture.
- **FR-011**: The host MUST serve a cover as a picture of its own, at the size the screen draws it: 1-bit for the app, and inside the frame for the sleep face.
- **FR-012**: The app SHOULD mark feed items it has not shown before, and say how many and since when.
- **FR-013**: Every screen MUST reflow for portrait and landscape and for each profile's size. It MUST NOT assume 480×800.
- **FR-014**: The screens for approvals, a macropad page, and a deck MUST follow this design when [spec 002](../002-live-dock/spec.md) builds them. This spec does not build them.

### Non-functional requirements

- **NFR-001**: The app MUST stay within the 61,440 bytes every board allows. If the design does not fit, the plan MUST say what is cut, and the owner decides.
- **NFR-002**: The screen-description contract MUST change by a new version line. An app that reads `inkslate 1` MUST still refuse what it does not know.
- **NFR-003**: The change to the host's layouts MUST keep every MVP requirement that is not about how a layout looks: the BMP format, the palette, rotation, the playlist, and the MCP tools.
- **NFR-004**: Any change to a layout payload MUST be additive. A payload the MVP accepts MUST still render.

### Key entities

- **Design**: the structure and rules in `docs/ui-ux-mockup.md`. Both renderers implement it.
- **Sleep frame**: the host's BMP of a screen, without controls, with a dated corner.
- **Screen description**: what the host sends the app. A new version carries what this design needs: the band, a labelled card, digits, session squares, pill kinds, and pictures.
- **Cover**: a small host-rendered picture that belongs to a `media` payload.

## Success criteria

- **SC-001**: On a reference reader, each of the four layouts is photographed awake and asleep, and the owner accepts the pair as one design.
- **SC-002**: A `focus` screen left past its end time shows nothing false.
- **SC-003**: Five taps with no change on the host each change the corner, and nothing else.
- **SC-004**: With the host stopped, a tap leaves the screen in place and the corner says the host did not answer.
- **SC-005**: The app's memory report is within the ceiling of every board.
- **SC-006**: Every MVP test that is not about a layout's look still passes.

## Out of scope

- Signed actions, approvals, the macropad, and the deck. They stay in [spec 002](../002-live-dock/spec.md). The simulator shows their screens so the design is whole.
- Refresh on an interval. The runtime has no timer.
- Keeping the reader awake.
- A typeface of our own on the reader.
- Grays in the app.

## Assumptions

- The first increment of spec 002 is built: the host writes and serves a description, and the app draws it.
- The reader's toolkit can draw what the simulator shows. Its source has filled and outlined shapes, text in paper on ink, seven-segment digits, and a 1-bit picture drawn from the card. None of the dock design has been built with it.

## Open questions (answer before planning)

1. **Does the design fit the app's memory?** The app asks for 60,288 of 61,440 bytes today. The band, the card, digits, and squares add code. Measure a build before anything else.
2. **Can the app replace the toolkit's own title bar with the band?** The toolkit lets a screen hide the bar's title and rule and cover the whole panel. This is untried.
3. **Where does the app get the time for `as of`?** From the reader's clock, or from a time the host adds to each answer. A time from the host makes every answer differ, so the app must compare the rest.
4. **How does a reader with keys only refresh from a screen that has controls?** One answer is a focus stop on the corner of the band.
5. **When does the app ask for a full refresh?** Redraws left ghosting on 2026-12-21. A full refresh when the layout changes is the least it needs.
6. **Is the title face meant to be large on an X4 Pro?** The test runner draws it large and the reader drew it at body size. Ask the runtime's maintainer.
7. **Does the sleep frame keep grays anywhere but pictures?** This spec says no.
8. **Does the sleep pull still work on the firmware that runs the app?** It was last tested on stock firmware.
9. **Which face does a reader sleep to by default?** A picture is never wrong. The current layout is more useful for the first hour.

## Constitution alignment

| Principle | How this spec holds it |
| --- | --- |
| I. E-ink physics | Still, high-contrast screens. No animation and no live clock. Interface elements stay in native levels: ink and paper are two of the four. Pictures are still dithered. The sleep frame keeps its stamp, now in the band. |
| II. Thin device, smart host | The host still decides every screen and renders every picture and every sleep frame. The app lays out what the host describes. |
| III. Remote-first networking | A cover is served read-only under the device's pull token, like the frame and the description. The plan names the route. |
| IV. Upstream CrossPoint hygiene | The app stays a `/plugins/` app on the upstream runtime. Open questions 2, 5, 6, and 8 are checked on a reader before they are relied on. |
| V. Spec-driven development | This spec comes before `plan.md` and `tasks.md`. The open questions are listed for the plan. |
| VI. Device profiles and registered devices | Every screen reflows from the profile's size and inputs. The sleep path stays on every device. |
