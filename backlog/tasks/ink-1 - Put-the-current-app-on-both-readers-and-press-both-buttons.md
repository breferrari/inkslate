---
id: INK-1
title: Put the current app on both readers and press both buttons
status: To verify
assignee: []
created_date: '2026-12-27T11:22:09Z'
updated_date: '2026-12-27T11:23:35Z'
field_updated_at:
  content: '2026-12-27T11:23:35.778Z'
labels: []
dependencies: []
references:
  - specs/004-agent-approvals/spec.md
  - apps/dock/README.md
ordinal: 1000
workflow_history:
  - at: '2026-12-27T11:22:11Z'
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From T162 in specs/004-agent-approvals/tasks.md. The X4 Pro's card holds the build of `b16489e`, where a disabled button is a square outline. The BOOX Tiles' card holds an older one, from before the 88 px buttons of T161. The other checks on a reader need the current build too, so this one comes first.

What to try: from `apps/dock/`, run `dsn install --board <board> --no-home` for each reader, and check that the `dock` settings file is still on the card. Ask an approval with `inkslate approval ask` and tap both buttons. Look at the outline while the button reads `Sending...`: both buttons are drawn disabled then.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card of the X4 Pro and the card of the BOOX Tiles hold the app built from the current `main`
- [ ] #2 On the X4 Pro, one approval and one rejection are each recorded by the host
- [ ] #3 On the BOOX Tiles, both buttons were tapped, and spec 004 says what each did
- [ ] #4 Spec 004 says, for each panel, whether the dotted grey outline of a disabled button prints as dots or as a solid line
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
May be overtaken: whether the client on the reader stays a guest app, becomes a firmware of its own, or the reader dual boots is not decided. Until it is, this check stands.
<!-- SECTION:NOTES:END -->
