---
id: INK-28
title: Shape the clock, the battery, and the frontlight in the app
status: To Do
assignee: []
created_date: '2026-12-27T11:23:11Z'
updated_date: '2026-12-27T11:45:17Z'
field_updated_at:
  content: '2026-12-27T11:45:17.165Z'
labels: []
milestone: m-1
dependencies: []
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
ordinal: 28000
workflow_history:
  - at: '2026-12-27T11:23:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The capability tiers in ROADMAP.md list a clock and battery overlay and a frontlight toggle in the app, on profiles that have the hardware. The runtime has `clock`, `battery`, and `backlight` calls. A clock that moves by itself also needs the timer of INK-18. About 220 bytes of the app's memory are left (spec 007).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The spec says which of the three the app gets, and what a reader without the hardware shows
- [ ] #2 The spec says how much of the app's memory it needs and what makes room for it
- [ ] #3 The maintainer has approved the spec and its plan, and the plan is split into tasks
<!-- AC:END -->
