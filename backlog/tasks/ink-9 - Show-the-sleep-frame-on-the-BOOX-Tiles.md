---
id: INK-9
title: Show the sleep frame on the BOOX Tiles
status: To verify
assignee: []
created_date: '2026-12-27T11:22:27Z'
labels: []
dependencies: []
references:
  - ROADMAP.md
  - specs/001-smart-dock-mvp/spec.md
  - plugins/inkslate/README.md
ordinal: 9000
workflow_history:
  - at: '2026-12-27T11:22:29Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROADMAP.md lists the sleep frame on the BOOX Tiles as not tried. It is also the open half of T000b in specs/001-smart-dock-mvp/tasks.md: the Tiles' panel is 800x480 by nature, and rotation must happen only when the orientation differs from `sleep_screen_size`.

What to try: set the plugin up on the Tiles by plugins/inkslate/README.md, set a layout, and put the reader to sleep.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Tiles pull the frame over Funnel and show it on that same sleep
- [ ] #2 The frame fills the panel and reads upright in the orientation the reader is registered with
- [ ] #3 ROADMAP.md and docs/hardware-and-firmware.md say what was seen, with the firmware version
<!-- AC:END -->
