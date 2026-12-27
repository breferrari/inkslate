---
id: INK-5
title: Observe the charge signal of the X4 Pro
status: To verify
assignee: []
created_date: '2026-12-27T11:22:18Z'
updated_date: '2026-12-27T11:45:15Z'
field_updated_at:
  content: '2026-12-27T11:45:15.198Z'
labels: []
milestone: m-0
dependencies: []
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/hardware-and-firmware.md
  - profiles/xteink-x4-pro.json
ordinal: 5000
workflow_history:
  - at: '2026-12-27T11:22:20Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T004 in specs/001-smart-dock-mvp/tasks.md. The profile says `power_detect: stat`, GPIO21, and lists it under `needs_confirmation`. Charge termination at 100% may read as unplugged. This must be known before anything on the reader depends on it.

What to try: look at what the reader says about charging while it charges, when it is full and still plugged in, and after it is unplugged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/hardware-and-firmware.md says what the X4 Pro reports while charging, at full charge, and after unplugging
- [ ] #2 `power_detect` leaves `needs_confirmation` in the X4 Pro's profile, or the document says why it stays
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the task list had it before the backlog (T004): T004 If the profile has `power_detect`, observe charge behavior while charging, at full charge, and after unplug
<!-- SECTION:NOTES:END -->
