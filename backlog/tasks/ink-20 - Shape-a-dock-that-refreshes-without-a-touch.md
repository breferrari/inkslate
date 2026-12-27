---
id: INK-20
title: Shape a dock that refreshes without a touch
status: To Do
assignee: []
created_date: '2026-12-27T11:22:53Z'
updated_date: '2026-12-27T12:00:33Z'
field_updated_at:
  content: '2026-12-27T12:00:33.299Z'
labels: []
milestone: m-1
dependencies:
  - INK-18
  - INK-19
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
ordinal: 20000
workflow_history:
  - at: '2026-12-27T11:22:54Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Spec 002 asks for it in User Story 1, FR-003, and SC-001, and it is what makes the dock live. Its tasks say it needs a plan of its own. ROADMAP.md does not let Phase 2 close with only a proposal upstream. The reader sleeps by itself after a while, so the shape also covers how the dock stays: a docked reader must still show the dock after its auto-sleep time has passed. INK-19 decides which way that goes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The spec says how often the reader asks the host, and what that costs in battery
- [ ] #2 It says what the reader shows when a refresh is due and the host does not answer
- [ ] #3 The maintainer approved spec.md
- [ ] #4 The maintainer approved plan.md
- [ ] #5 The plan is split into tasks
<!-- AC:END -->
