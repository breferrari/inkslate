---
id: INK-11
title: Check the gray sleep images on a real Xteink X4
status: To Do
assignee: []
created_date: '2026-12-27T11:22:32Z'
updated_date: '2026-12-27T12:24:30Z'
field_updated_at:
  content: '2026-12-27T11:45:15.490Z'
  labels: '2026-12-27T12:24:30.776Z'
labels:
  - waits
milestone: m-0
dependencies: []
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/hardware-and-firmware.md
ordinal: 11000
workflow_history:
  - at: '2026-12-27T11:22:34Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a real Xteink X4. From T031a in specs/001-smart-dock-mvp/tasks.md. In `eink-qemu` on 2026-12-22 the X3 passed: pull, layout, and four grays. The X4 passed for size, layout, BMP format, and a pull with Wi-Fi already up. Its 4-gray sleep images show inverted there, one that inkslate did not make included, and so do the Picco's, which has the same controller. `mono1` is right. It looks like a fault of the emulator, not proven.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A real X4 has shown the four-band chart, and the task says whether the grays are in the right order
- [ ] #2 docs/hardware-and-firmware.md says whether the inversion is the emulator's own
- [ ] #3 Neither the X3 nor the X4 is marked `hardware-verified` from an emulator run
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T031a): T031a Check C3 rendering, layout, and BMP compatibility in `crosspoint-reader/crosspoint-simulator` or `serialx/eink-qemu`. Verify Wi-Fi pull on real hardware, or in QEMU only if host networking is enabled. Do not mark the C3 profile `hardware-verified` from a simulator run alone **Status:** X3 passes in `eink-qemu` on 2026-12-22: pull, layout, and four grays. X4 passes for size, layout, BMP format, and a pull with Wi-Fi already up. Its 4-gray sleep images show inverted there, one that inkslate did not make included, and so do the Picco's, which has the same controller. `mono1` is right. It looks like an emulator fault, not proven, and needs a real X4. Both profiles stay `upstream-documented`.
<!-- SECTION:NOTES:END -->
