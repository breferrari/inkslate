---
id: INK-28
title: Shape the clock, the battery, and the frontlight in the app
status: To Do
assignee: []
created_date: '2026-12-27T11:23:11Z'
updated_date: '2026-12-27T12:00:59Z'
field_updated_at:
  content: '2026-12-27T12:00:59.725Z'
labels: []
dependencies: []
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
  - specs/007-now-playing/plan.md
ordinal: 28000
workflow_history:
  - at: '2026-12-27T11:23:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The capability tiers in ROADMAP.md list a clock and battery overlay and a frontlight toggle in the app, on profiles that have the hardware. The runtime has `clock`, `battery`, and `backlight` calls. A clock that moves by itself also needs the timer of INK-18. Little of the app's memory is left: the plan of spec 007 has the number.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The spec says which of the three the app gets, and what a reader without the hardware shows
- [ ] #2 The spec says how much of the app's memory it needs and what makes room for it
- [ ] #3 The maintainer approved spec.md
- [ ] #4 The maintainer approved plan.md
- [ ] #5 The plan is split into tasks
<!-- AC:END -->
