---
id: INK-30
title: Record the X4 Pro firmware research and correct what it made stale
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T14:40:32Z'
updated_date: '2026-12-27T14:40:39Z'
field_updated_at:
  status: '2026-12-27T14:40:39.990Z'
  content: '2026-12-27T14:40:39.990Z'
labels: []
dependencies: []
type: docs
ordinal: 30000
workflow_history:
  - at: '2026-12-27T14:40:34Z'
    status: In Progress
  - at: '2026-12-27T14:40:39Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Research of 2026-12-27 on the flash layout of the X4 Pro, dual boot, the Free-Ink SDK and the memory limits of dessen showed four statements in the documents to be stale or without a number. The research is kept as a dated note, and the documents are corrected against it. No spec changes, and no code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/research/2026-12-27-x4pro-dual-boot.md is dated, cites a source for each claim, and is in the README's Documentation table
- [x] #2 ROADMAP.md, docs/decisions.md, docs/architecture.md and docs/hardware-and-firmware.md say dessen is merged into CrossPoint's develop branch and in no stable release
- [x] #3 The same four documents give the memory an app may ask for as numbers
- [x] #4 apps/dock/README.md names a source of firmware that exists
- [x] #5 README.md gives the size of the dock app as dsn report gives it
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The note is docs/research/2026-12-27-x4pro-dual-boot.md, and five of its citations were followed to their sources. Checked on GitHub on 2026-12-27: CrossPoint PR 4559 is merged into develop, release 2.1.0 has no dessen, the branch feat/dessen-apps is gone, and run 52085450197 on develop publishes firmware-x4pro.bin. dsn report gives 61,168 B of 61,440. Left as written: the fallback rule that names an unmerged PR 4559, which the constitution carries too, and the dated spec files.
<!-- SECTION:FINAL_SUMMARY:END -->
