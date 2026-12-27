---
id: INK-17
title: Run the dock app on a C3 reader
status: To Do
assignee: []
created_date: '2026-12-27T11:22:46Z'
updated_date: '2026-12-27T11:45:16Z'
field_updated_at:
  content: '2026-12-27T11:45:16.883Z'
labels: []
milestone: m-1
dependencies: []
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
ordinal: 17000
workflow_history:
  - at: '2026-12-27T11:22:48Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a real Xteink X3 or X4. An exit criterion of Phase 2: the app runs on a CrossPoint build with dessen, on at least one C3 board and one S3 board with PSRAM. The S3 half is done on the X4 Pro. On C3, the app has run on X3 firmware in the emulator only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The app opens and draws the host's screen on a real ESP32-C3 reader
- [ ] #2 Every page and button is reached with that reader's keys
- [ ] #3 ROADMAP.md names the reader and the firmware
<!-- AC:END -->
