---
id: INK-31
title: Amend the fallback rule now that dessen is merged
status: To Do
assignee: []
created_date: '2026-12-27T14:43:43Z'
labels: []
dependencies: []
references:
  - .specify/memory/constitution.md
  - docs/research/2026-12-27-x4pro-dual-boot.md
type: docs
ordinal: 31000
workflow_history:
  - at: '2026-12-27T14:43:45Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Principle IV of the constitution allows a firmware-fork fallback if dessen stalls, its CrossPoint integration remains unmerged, or it cannot expose the syscalls the live dock needs. CrossPoint merged the integration into develop on 2026-12-25, so the second condition can no longer occur. docs/decisions.md, ROADMAP.md and docs/architecture.md repeat it as 'PR #4559 remains unmerged'. Changing a principle is an amendment: the maintainer decides it, with a version bump and a line in the amendment log. The sources are in docs/research/2026-12-27-x4pro-dual-boot.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer said what the condition becomes
- [ ] #2 Principle IV of .specify/memory/constitution.md says it, with a new version and a line in the amendment log
- [ ] #3 docs/decisions.md, ROADMAP.md and docs/architecture.md say the same as the constitution
<!-- AC:END -->
