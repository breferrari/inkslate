---
id: INK-21
title: Ask dessen for a full refresh an app can call
status: To Do
assignee: []
created_date: '2026-12-27T11:22:55Z'
updated_date: '2026-12-27T11:45:17Z'
field_updated_at:
  content: '2026-12-27T11:45:17.110Z'
labels: []
milestone: m-1
dependencies: []
references:
  - ROADMAP.md
  - specs/002-live-dock/spec.md
  - specs/003-one-design/spec.md
ordinal: 21000
workflow_history:
  - at: '2026-12-27T11:22:57Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROADMAP.md makes a periodic full refresh part of the dock's policy, and spec 002 asks for it in FR-018, with a shorter cadence on UC8279-class panels. Every frame an app draws is shown with the fast refresh, and the app's one refresh call takes no mode (spec 003). On the X4 Pro, traces of the previous screen stayed after a redraw. A request is posted in the maintainer's name, so it needs their yes first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Spec 003 says whether the current `abi/freeink.api` lets an app ask for a full refresh, with the commit that was read
- [ ] #2 If it does not, a request the maintainer approved is open upstream, and ROADMAP.md links to it
- [ ] #3 If it does, there is a task to build the cadence of FR-018
<!-- AC:END -->
