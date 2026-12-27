---
id: INK-2
title: Find out why Reject takes no tap on the BOOX Tiles
status: To verify
assignee: []
created_date: '2026-12-27T11:22:11Z'
updated_date: '2026-12-27T12:00:05Z'
field_updated_at:
  content: '2026-12-27T12:00:05.200Z'
labels: []
milestone: m-2
dependencies:
  - INK-1
references:
  - specs/004-agent-approvals/spec.md
ordinal: 2000
workflow_history:
  - at: '2026-12-27T11:22:13Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T160 in specs/004-agent-approvals/tasks.md. On a BOOX Tiles (profile `boox-picco`), `Approve` took its two taps and the host recorded it. A tap on `Reject`, the bottom-left button, did nothing the owner could see. `Reject` worked on the X4 Pro the same night. It may be where the panel reports that corner, a corner the firmware keeps, or the app.

Known: on 2026-12-22, with the Picco firmware in the emulator, two taps on the middle of `Reject` were recorded by the host with the build of `c8ca8c4`, so neither the app nor that firmware blocks it. In that build no tap below y=779 or left of x=19 reached the button, and each asked the host again. A low tap is one explanation, not a proven one. The buttons are 88 px tall since T161.

What to try: put the current build on the Tiles first (INK-1). Ask an approval, tap the middle of `Reject` once, and note what happens: nothing, `Asking...` in the corner, or `Tap again`. Then tap it a second time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The task says what one tap on `Reject` does on the BOOX Tiles with the current build
- [ ] #2 Two taps on `Reject` are recorded by the host as a rejection, or the cause is named with its evidence: the panel, the firmware, or the app
- [ ] #3 The status line of spec 004 and the table in ROADMAP.md say how it ended
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T160): T160 [US1] On a BOOX Tiles (profile `boox-picco`), `Approve` takes its two taps and the host records it, and a tap on `Reject`, the bottom-left button, does nothing the owner could see. `Reject` worked on the X4 Pro the same night. Find which it is: where the panel reports that corner, a corner the firmware keeps, or the app. Start by asking what one tap on `Reject` does: nothing, `Asking...` in the corner, or `Tap again` that then fails. On 2026-12-22, with the Picco firmware in the emulator, two taps on the middle of `Reject` were recorded by the host with the build of `c8ca8c4`, so neither the app nor that firmware blocks it. In that build no tap below y=779 or left of x=19 reached the button, and each asked the host again. A low tap is therefore one explanation, not a proven one. Try the build of `T161` on the Tiles
<!-- SECTION:NOTES:END -->
