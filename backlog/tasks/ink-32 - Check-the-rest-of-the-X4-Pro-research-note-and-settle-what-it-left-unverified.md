---
id: INK-32
title: Check the rest of the X4 Pro research note and settle what it left unverified
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T14:54:18Z'
updated_date: '2026-12-27T15:10:37Z'
field_updated_at:
  status: '2026-12-27T15:10:37.490Z'
  assignee: '2026-12-27T14:54:31.679Z'
  content: '2026-12-27T15:10:37.490Z'
labels: []
dependencies: []
references:
  - docs/research/2026-12-27-x4pro-dual-boot.md
type: docs
ordinal: 32000
workflow_history:
  - at: '2026-12-27T14:54:20Z'
    status: To Do
  - at: '2026-12-27T14:54:31Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T15:10:37Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/research/2026-12-27-x4pro-dual-boot.md says that five of its citations were followed and the rest were not, and lists points it could not verify. Some of those can be settled from sources, without a reader: whether stock CrossPoint confirms itself under the rollback bootloader, what a PlatformIO upload writes, whether eenk and MicroSlate switch on an X4 Pro, what the USB lock is, and whether Inkwell can be traced. What only a reader can show stays in the note's part 7f.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every quotation in the note is found in the source it names, or is corrected or marked
- [x] #2 Each point under Unverified is settled with a source, or says what was tried and why it stays open
- [x] #3 The note's section of checks says what was checked and on which day
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Fetch each cited file at its pinned commit and check that every quotation in the note is in it. 2. Go through the points under Unverified and settle from sources the ones a reader is not needed for. 3. Correct the note, move what is settled into Evidence, and say what was checked.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A script checked every quotation of the note against its source at the pinned commit: 125 are there, 3 were corrected, and those from the readme.club guide and Xteink's pages could not be checked. The points under Unverified that need no reader are in docs/research/2026-12-27-x4pro-dual-boot-followup.md, four of whose citations were followed. Settled: stock CrossPoint confirms itself through the Arduino core, a PlatformIO upload replaces bootloader and partition table, the X4 Pro nightly has dessen, and eenk runs beside an unpatched CrossPoint. Still open and said so: Inkwell, which eFuse the USB lock burns, and whether MicroSlate's and eenk's switch was run on an X4 Pro.
<!-- SECTION:FINAL_SUMMARY:END -->
