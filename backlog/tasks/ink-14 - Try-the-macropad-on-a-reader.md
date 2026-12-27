---
id: INK-14
title: Try the macropad on a reader
status: To verify
assignee: []
created_date: '2026-12-27T11:22:39Z'
updated_date: '2026-12-27T12:00:05Z'
field_updated_at:
  content: '2026-12-27T12:00:05.771Z'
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
From T216 in specs/006-macropad/tasks.md. The macropad has run in the emulator only. Put the current build on the reader first (INK-1).

What to try: add a harmless action with `inkslate action add ... --one-tap`, show it with `inkslate macropad set`, and press it a few times over Funnel.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The owner has pressed a one-tap key, and spec 006 says how it feels
- [ ] #2 Spec 006 has the time of a press over Funnel, from the tap to the key's new state
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T216): T216 On readers, with the other open checks: how a one-tap key feels, and how long a press takes over Funnel. Blocks nothing
<!-- SECTION:NOTES:END -->
