---
id: INK-18
title: Ask dessen for a timer an app can wait on
status: To Do
assignee: []
created_date: '2026-12-27T11:22:48Z'
updated_date: '2026-12-27T11:45:16Z'
field_updated_at:
  content: '2026-12-27T11:45:16.940Z'
labels: []
milestone: m-1
dependencies: []
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
  - docs/decisions.md
ordinal: 18000
workflow_history:
  - at: '2026-12-27T11:22:50Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Open Phase 2 item 1 in ROADMAP.md. The dock cannot refresh by itself: in dessen 0.2.0 `wait_event` returns only input, and there is no tick, timeout, or timed event. ROADMAP.md asks for a proposal in `abi/freeink.api` upstream if that is still so. A proposal is posted in the maintainer's name, so it needs their yes first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 002 says whether the current `abi/freeink.api` has a timer or a timed event, with the commit that was read
- [ ] #2 If it has none, a proposal the maintainer approved is open upstream, and ROADMAP.md links to it
<!-- AC:END -->
