---
id: INK-4
title: Measure the grays of the X4 Pro in even light
status: To verify
assignee: []
created_date: '2026-12-27T11:22:16Z'
updated_date: '2026-12-27T11:45:15Z'
field_updated_at:
  content: '2026-12-27T11:45:15.137Z'
labels: []
milestone: m-0
dependencies: []
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/hardware-and-firmware.md
ordinal: 4000
workflow_history:
  - at: '2026-12-27T11:22:18Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T000b in specs/001-smart-dock-mvp/tasks.md. Done on 2026-12-21, on the X4 Pro with a UC8279: a 480x800 2-bit BMP with the palette `0/85/170/255` drew directly, `/sleep.bmp` was byte-identical to the served file, and `/.crosspoint/` held no `sleep_<hash>.bmp`. The four bands were flat and distinct. A golden-file test ties the encoder to that file format.

Open: the unit's `Device.gray_levels`, about `0/100/220/255`, come from a phone photo under warm light, good to about 15 either way, and not from `gray_levels.py`. The other open part, rotation on another reader, is INK-9.

What to try: `inkslate set-chart`, sleep the reader, photograph the four bands straight on in even light, and run `tools/gray-levels/gray_levels.py` from the `Free-Ink/freeink-sdk` repository on the photo.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The four grays of the X4 Pro are measured with `gray_levels.py` from a straight-on photo in even light
- [ ] #2 They are stored with `inkslate device set-gray-levels`
- [ ] #3 docs/hardware-and-firmware.md has the values and how they were measured, in place of the rough ones
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the task list had it before the backlog (T000b): T000b Use the SDK palette table for the probed controller as the default dithering model. When a unit needs its own levels, show the four-band gray chart, photograph it, and run `tools/gray-levels/gray_levels.py` from the `Free-Ink/freeink-sdk` repository, then store the result as `Device.gray_levels`. Sleep with a 2-bit BMP whose palette is `0/85/170/255` at `sleep_screen_size`. Confirm the fast path draws it without a `/.crosspoint/` sleep cache. Set **Sleep Screen Cover Filter** to **None**. When a Sticky, Picco, or Waveshare unit is available, confirm rotation is applied only when orientation differs from `sleep_screen_size` **Result (2026-12-21, X4 Pro, UC8279):** partly done. A 480×800 2-bit BMP with palette `0/85/170/255` drew directly: `/sleep.bmp` was byte-identical to the served file and no `sleep_<hash>.bmp` conversion appeared in `/.crosspoint/`. The four bands were flat and distinct. Gray values are not measured yet; that needs a straight-on photo and `gray_levels.py`. The Rust encoder is tied to this result by a golden-file test: its output is byte-identical to the file format the reader drew. **Status (2026-12-21):** the X4 Pro was measured from a phone photo at about `0/100/220/255` and stored as its `Device.gray_levels`. The measurement was not made with `gray_levels.py` and needs repeating in even light.
<!-- SECTION:NOTES:END -->
