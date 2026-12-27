---
id: INK-12
title: Compare the deck's request with the screen's in the emulator
status: To Do
assignee: []
created_date: '2026-12-27T11:22:34Z'
updated_date: '2026-12-27T11:23:38Z'
field_updated_at:
  content: '2026-12-27T11:23:38.906Z'
labels: []
dependencies: []
references:
  - specs/005-frame-deck/spec.md
  - specs/005-frame-deck/plan.md
ordinal: 12000
workflow_history:
  - at: '2026-12-27T11:22:36Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T169 in specs/005-frame-deck/tasks.md. On 2026-12-22, in the emulator, the deck's request took about 80 ms on the X4 Pro and the X3 and 50 ms on the Picco. The screen's own was not timed, so the plan's assumption that the second request is short beside the first is unproven. INK-13 times both over Funnel.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both requests are timed in one run in the emulator, against a host on the same machine, on the X4 Pro firmware
- [ ] #2 The plan of spec 005 has both times, and its assumption about the second request says what was measured
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.
<!-- SECTION:NOTES:END -->
