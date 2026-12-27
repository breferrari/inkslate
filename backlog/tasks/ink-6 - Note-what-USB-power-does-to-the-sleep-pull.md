---
id: INK-6
title: Note what USB power does to the sleep pull
status: To verify
assignee: []
created_date: '2026-12-27T11:22:20Z'
updated_date: '2026-12-27T11:45:15Z'
field_updated_at:
  content: '2026-12-27T11:45:15.256Z'
labels: []
milestone: m-0
dependencies: []
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/hardware-and-firmware.md
ordinal: 6000
workflow_history:
  - at: '2026-12-27T11:22:22Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T007 in specs/001-smart-dock-mvp/tasks.md. On UC8179, UC8279, and UC8279C, CrossPoint calls `refreshVcom()` when USB is connected, which adds about 9 seconds. This is read from its source. The X4 Pro probes as UC8279, and nobody wrote down whether it was on USB power in the pulls seen so far.

What to try: put the X4 Pro to sleep once on USB power and once on battery, and time both until the new frame is drawn.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/hardware-and-firmware.md has the time from sleep to drawn frame on this unit, on USB power and on battery
- [ ] #2 It says whether the extra 9 seconds were seen
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T007): T007 Record whether this M0 unit was on USB power during the sleep pull. If the panel is UC8179, UC8279, or UC8279C, note the extra ~9 s `refreshVcom()` delay. SSD1677, SSD2677, and SSD1683 do not add that delay
<!-- SECTION:NOTES:END -->
