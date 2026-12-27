---
id: INK-32
title: Check the rest of the X4 Pro research note and settle what it left unverified
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T14:54:18Z'
updated_date: '2026-12-27T14:54:31Z'
field_updated_at:
  status: '2026-12-27T14:54:31.679Z'
  assignee: '2026-12-27T14:54:31.679Z'
  content: '2026-12-27T14:54:31.679Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/research/2026-12-27-x4pro-dual-boot.md says that five of its citations were followed and the rest were not, and lists points it could not verify. Some of those can be settled from sources, without a reader: whether stock CrossPoint confirms itself under the rollback bootloader, what a PlatformIO upload writes, whether eenk and MicroSlate switch on an X4 Pro, what the USB lock is, and whether Inkwell can be traced. What only a reader can show stays in the note's part 7f.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every quotation in the note is found in the source it names, or is corrected or marked
- [ ] #2 Each point under Unverified is settled with a source, or says what was tried and why it stays open
- [ ] #3 The note's section of checks says what was checked and on which day
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Fetch each cited file at its pinned commit and check that every quotation in the note is in it. 2. Go through the points under Unverified and settle from sources the ones a reader is not needed for. 3. Correct the note, move what is settled into Evidence, and say what was checked.
<!-- SECTION:PLAN:END -->
