---
id: INK-15
title: Look at a cover on each panel
status: To verify
assignee: []
created_date: '2026-12-27T11:22:41Z'
updated_date: '2026-12-27T12:00:06Z'
field_updated_at:
  content: '2026-12-27T12:00:06.006Z'
labels: []
milestone: m-5
dependencies:
  - INK-1
references:
  - specs/007-now-playing/spec.md
ordinal: 15000
workflow_history:
  - at: '2026-12-27T11:22:43Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T235 in specs/007-now-playing/tasks.md. The cover is 1-bit and dithered, and has been seen in the emulator only. Put the current build on the readers first (INK-1).

What to try: send a track with artwork, for example with a script of `examples/now-playing/`, and open the app on the X4 Pro and on the BOOX Tiles.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 007 says how a cover looks on the X4 Pro and on the BOOX Tiles
- [ ] #2 If a cover is not good enough on a panel, there is a task for it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T235): T235 On readers, with the other open checks: how a cover looks on each panel. Blocks nothing
<!-- SECTION:NOTES:END -->
