---
id: INK-29
title: Look at the design in light mode, and count the ghosting of five taps
status: To verify
assignee: []
created_date: '2026-12-27T12:24:56Z'
labels: []
milestone: 003-one-design
dependencies:
  - INK-1
references:
  - specs/003-one-design/spec.md
ordinal: 29000
workflow_history:
  - at: '2026-12-27T12:24:58Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the last line of "On the reader (2026-12-21)" in specs/003-one-design/spec.md, and the open halves of T099 and T100 in specs/003-one-design/tasks.md. Dark mode was seen on the X4 Pro, and the corner and the still panel of SC-003 were checked. Put the current build on the reader first (INK-1).

What to try: in light mode, set each of the four layouts and look at each on the X4 Pro. Then tap five times in a row with nothing new on the host, and look at what is left of earlier screens.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 003 says what drew as designed in light mode, for each of the four layouts, and what did not
- [ ] #2 Spec 003 says what ghosting was left after five taps in a row
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the spec had it: Not checked: light mode, and five taps in a row counted for ghosting.

As the task list had it: T099 [US1] Set each of the four layouts and have the owner photograph each in light and dark mode. Record in `specs/003-one-design/spec.md`, in a dated section, what drew as designed and what did not. Done in part: dark mode only

T100 [US3] SC-003 and SC-004: five taps with nothing new, then a tap with the host stopped. Record what the corner showed, whether the rest of the panel visibly changed, and what ghosting was left. Done in part: the taps were not counted for ghosting
<!-- SECTION:NOTES:END -->
