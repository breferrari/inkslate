---
id: INK-24
title: Shape a countdown on Focus
status: To Do
assignee: []
created_date: '2026-12-27T11:23:02Z'
updated_date: '2026-12-27T11:45:19Z'
field_updated_at:
  content: '2026-12-27T11:45:19.974Z'
labels: []
milestone: m-3
dependencies:
  - INK-18
references:
  - ROADMAP.md
  - specs/005-frame-deck/spec.md
  - specs/002-live-dock/spec.md
ordinal: 24000
workflow_history:
  - at: '2026-12-27T11:23:04Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROADMAP.md names a light countdown the reader draws over Focus. Spec 005 left it out because the runtime has no timer. The constitution allows an app to draw one in Phase 2, and not a sleep frame. About 220 bytes of the app's memory are left (spec 007).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The spec says how often the digits change, and what that does to the panel and the battery
- [ ] #2 The spec says how much of the app's memory it needs and what makes room for it
- [ ] #3 The maintainer has approved the spec and its plan, and the plan is split into tasks
<!-- AC:END -->
