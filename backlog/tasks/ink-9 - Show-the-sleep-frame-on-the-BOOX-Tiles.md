---
id: INK-9
title: Show the sleep frame on the BOOX Tiles
status: To verify
assignee: []
created_date: '2026-12-27T11:22:27Z'
updated_date: '2026-12-27T11:45:15Z'
field_updated_at:
  content: '2026-12-27T11:45:15.434Z'
labels: []
milestone: m-0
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the task list had it before the backlog (T000b): T000b Use the SDK palette table for the probed controller as the default dithering model. When a unit needs its own levels, show the four-band gray chart, photograph it, and run `tools/gray-levels/gray_levels.py` from the `Free-Ink/freeink-sdk` repository, then store the result as `Device.gray_levels`. Sleep with a 2-bit BMP whose palette is `0/85/170/255` at `sleep_screen_size`. Confirm the fast path draws it without a `/.crosspoint/` sleep cache. Set **Sleep Screen Cover Filter** to **None**. When a Sticky, Picco, or Waveshare unit is available, confirm rotation is applied only when orientation differs from `sleep_screen_size` **Result (2026-12-21, X4 Pro, UC8279):** partly done. A 480×800 2-bit BMP with palette `0/85/170/255` drew directly: `/sleep.bmp` was byte-identical to the served file and no `sleep_<hash>.bmp` conversion appeared in `/.crosspoint/`. The four bands were flat and distinct. Gray values are not measured yet; that needs a straight-on photo and `gray_levels.py`. The Rust encoder is tied to this result by a golden-file test: its output is byte-identical to the file format the reader drew. **Status (2026-12-21):** the X4 Pro was measured from a phone photo at about `0/100/220/255` and stored as its `Device.gray_levels`. The measurement was not made with `gray_levels.py` and needs repeating in even light.
<!-- SECTION:NOTES:END -->
