---
id: INK-13
title: Try the deck on a reader
status: To verify
assignee: []
created_date: '2026-12-27T11:22:36Z'
updated_date: '2026-12-27T12:00:05Z'
field_updated_at:
  content: '2026-12-27T12:00:05.547Z'
labels: []
milestone: m-3
dependencies:
  - INK-1
references:
  - specs/005-frame-deck/spec.md
ordinal: 13000
workflow_history:
  - at: '2026-12-27T11:22:38Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T192 in specs/005-frame-deck/tasks.md. The deck has run in the emulator only. This is what only a panel and a hand can show. Put the current build on the reader first (INK-1).

What to try: set a deck of four pages with `inkslate deck set`, open the app, and flip with swipes and with the page keys.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 005 says how far a finger must move for a swipe
- [ ] #2 It says whether `1/4` in the band was enough to make the owner try one
- [ ] #3 It says how much of a page shows through after several flips
- [ ] #4 It has the time of an ask over Funnel with a deck and without one
- [ ] #5 It was tried on two readers, one with touch and one with page keys, such as the BOOX Tiles and the X4 Pro, and spec 005 names both
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T192): T192 On a touch reader and on one with keys: how far a finger must move for a swipe, whether `1/4` is enough to make the owner try one, how much a page ghosts through after several flips, and how long an ask takes over Funnel with a deck and without
<!-- SECTION:NOTES:END -->
