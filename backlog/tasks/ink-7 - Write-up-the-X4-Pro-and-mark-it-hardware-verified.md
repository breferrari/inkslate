---
id: INK-7
title: Write up the X4 Pro and mark it hardware-verified
status: To Do
assignee: []
created_date: '2026-12-27T11:22:23Z'
labels: []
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
From T008 in specs/001-smart-dock-mvp/tasks.md. The physical-device pass of the reference profile closes here (SC-005). A simulator run does not count for it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each open question of spec 001 has its answer for the X4 Pro, or says why it has none
- [ ] #2 docs/hardware-and-firmware.md says what was measured on the unit wherever that differs from what upstream documents
- [ ] #3 `verification_status` of the X4 Pro's profile is `hardware-verified`, and the documents that list the profiles agree
<!-- AC:END -->
