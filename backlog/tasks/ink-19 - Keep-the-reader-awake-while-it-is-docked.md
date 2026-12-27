---
id: INK-19
title: Keep the reader awake while it is docked
status: To Do
assignee: []
created_date: '2026-12-27T11:22:50Z'
updated_date: '2026-12-27T11:45:16Z'
field_updated_at:
  content: '2026-12-27T11:45:16.995Z'
labels: []
milestone: m-1
dependencies:
  - INK-18
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
  - docs/decisions.md
ordinal: 19000
workflow_history:
  - at: '2026-12-27T11:22:52Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Open Phase 2 item 3 in ROADMAP.md. An open, idle app does not hold off auto-sleep: the emulated X4 Pro slept after 10 minutes. The dock needs a way to stay awake, or a periodic wake. Which of the two is possible depends on the timer of INK-18.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 002 says what an app can do against auto-sleep on the current runtime, or that it can do nothing
- [ ] #2 docs/decisions.md says which way the dock takes, and why
- [ ] #3 On X4 Pro firmware in the emulator, a docked reader still shows the dock after its auto-sleep time has passed
<!-- AC:END -->
