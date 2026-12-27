---
id: INK-8
title: Call each MCP tool from another tailnet device
status: To verify
assignee: []
created_date: '2026-12-27T11:22:25Z'
updated_date: '2026-12-27T11:45:15Z'
field_updated_at:
  content: '2026-12-27T11:45:15.376Z'
labels: []
milestone: m-0
dependencies: []
references:
  - specs/001-smart-dock-mvp/spec.md
  - docs/architecture.md
ordinal: 8000
workflow_history:
  - at: '2026-12-27T11:22:27Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T037 in specs/001-smart-dock-mvp/tasks.md. On 2026-12-21 the five tools of that day were called from an MCP client on the host itself, and the reader showed the frames they set. No other tailnet device has called them.

What to try: publish the MCP listener with `tailscale serve` on HTTPS 8443, connect an MCP client on another device of the tailnet, and call every tool the server lists.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every tool the server lists was called from a tailnet device that is not the host
- [ ] #2 After each tool that changes something, `inkslate status` on the host shows the change
- [ ] #3 The same address is not reachable through the public Funnel name
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
As the task list had it before the backlog (T037): T037 Invoke each MCP tool from a tailnet client and confirm the frame store changes as specified **Status:** all five tools were called from an MCP client on the host on 2026-12-21, and the reader then showed the frames they set. A second tailnet device has not called them yet.
<!-- SECTION:NOTES:END -->
