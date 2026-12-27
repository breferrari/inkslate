---
id: INK-7
title: Write up the X4 Pro and mark it hardware-verified
status: To Do
assignee: []
created_date: '2026-12-27T11:22:23Z'
updated_date: '2026-12-27T12:24:30Z'
field_updated_at:
  content: '2026-12-27T12:02:58.898Z'
  labels: '2026-12-27T12:24:30.144Z'
labels:
  - waits
milestone: m-0
dependencies:
  - INK-4
  - INK-5
  - INK-6
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/hardware-and-firmware.md
  - profiles/xteink-x4-pro.json
ordinal: 7000
workflow_history:
  - at: '2026-12-27T11:22:25Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for the results of INK-4, INK-5, and INK-6: they are Done, not only in To verify. From T008 in specs/001-smart-dock-mvp/tasks.md. The physical-device pass of the reference profile closes here (SC-005). A simulator run does not count for it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each open question of spec 001 has its answer for the X4 Pro, or says why it has none
- [ ] #2 docs/hardware-and-firmware.md says what was measured on the unit wherever that differs from what upstream documents
- [ ] #3 `verification_status` of the X4 Pro's profile is `hardware-verified`, and the documents that list the profiles agree
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the task list had it before the backlog (T008): T008 Write Step 0 and M0 notes into `specs/001-smart-dock-mvp/` or `docs/hardware-and-firmware.md` where facts changed. Mark the tested profile `hardware-verified` only after this physical-device pass
<!-- SECTION:NOTES:END -->
