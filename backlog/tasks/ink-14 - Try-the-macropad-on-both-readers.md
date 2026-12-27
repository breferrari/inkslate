---
id: INK-14
title: Try the macropad on both readers
status: To verify
assignee: []
created_date: '2026-12-27T11:22:39Z'
updated_date: '2026-12-27T12:24:55Z'
field_updated_at:
  content: '2026-12-27T12:24:55.937Z'
labels: []
milestone: m-4
dependencies:
  - INK-1
references:
  - specs/006-macropad/spec.md
ordinal: 14000
workflow_history:
  - at: '2026-12-27T11:22:41Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T216 in specs/006-macropad/tasks.md. The macropad has run in the emulator only. Put the current build on both readers first (INK-1).

What to try: add a harmless action with `inkslate action add ... --one-tap`, show it with `inkslate macropad set`, and press it a few times over Funnel on each reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The owner has pressed a one-tap key on the X4 Pro and on the BOOX Tiles, and spec 006 says how it feels on each
- [ ] #2 Spec 006 has the time of a press over Funnel on each of them, from the tap to the key's new state
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
A study of how the client runs on the reader is under way, and its outcome may change this task. ROADMAP.md is unchanged by it.

As the task list had it before the backlog (T216): T216 On readers, with the other open checks: how a one-tap key feels, and how long a press takes over Funnel. Blocks nothing
<!-- SECTION:NOTES:END -->
