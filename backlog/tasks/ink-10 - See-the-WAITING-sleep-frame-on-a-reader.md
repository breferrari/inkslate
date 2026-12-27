---
id: INK-10
title: See the WAITING sleep frame on a reader
status: To verify
assignee: []
created_date: '2026-12-27T11:22:30Z'
updated_date: '2026-12-27T12:24:32Z'
field_updated_at:
  content: '2026-12-27T12:24:32.809Z'
labels: []
milestone: m-2
dependencies:
  - INK-9
references:
  - ROADMAP.md
  - specs/004-agent-approvals/spec.md
ordinal: 10000
workflow_history:
  - at: '2026-12-27T11:22:31Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROADMAP.md says the `WAITING` sleep frame was seen in the emulator only on the X4 Pro and not tried on the BOOX Tiles. Spec 004, User Story 3.

What to try: ask an approval with `inkslate approval ask`, put the reader to sleep, and read the frame. Answer or withdraw the approval, and put it to sleep again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With an approval pending, the X4 Pro sleeps with a frame headed `WAITING` that shows the request and no buttons
- [ ] #2 Once it is no longer pending, the next sleep shows the layout or image that was set
- [ ] #3 The same was seen on the BOOX Tiles
- [ ] #4 The table in ROADMAP.md says so
<!-- AC:END -->
