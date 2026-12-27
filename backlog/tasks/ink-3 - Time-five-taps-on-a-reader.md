---
id: INK-3
title: Time five taps on a reader
status: To verify
assignee: []
created_date: '2026-12-27T11:22:14Z'
updated_date: '2026-12-27T11:45:16Z'
field_updated_at:
  content: '2026-12-27T11:45:16.768Z'
labels: []
milestone: m-1
dependencies: []
references:
  - specs/002-live-dock/spec.md
  - specs/002-live-dock/plan.md
ordinal: 3000
workflow_history:
  - at: '2026-12-27T11:22:16Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T075 in specs/002-live-dock/tasks.md. The plan's goal is 2 seconds from tap to drawn screen. A video of 2026-12-21 showed three to four seconds from tap to answer, not timed tap by tap.

What to try: on home Wi-Fi, film five taps that each bring a new screen, and read the time from the tap to the drawn screen from the video.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Five times from tap to drawn screen on home Wi-Fi are in spec 002, under "Hardware findings", with the reader and the build
- [ ] #2 The spec compares them with the plan's goal of 2 seconds
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.

As the task list had it before the backlog (T075): T075 [US1] Time five taps from tap to drawn screen on home Wi-Fi and record the times against the plan's 2-second goal
<!-- SECTION:NOTES:END -->
