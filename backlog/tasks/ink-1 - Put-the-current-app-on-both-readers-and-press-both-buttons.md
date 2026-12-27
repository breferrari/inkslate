---
id: INK-1
title: Put the current app on both readers and press both buttons
status: To verify
assignee: []
created_date: '2026-12-27T11:22:09Z'
updated_date: '2026-12-27T11:45:18Z'
field_updated_at:
  content: '2026-12-27T11:45:18.321Z'
labels: []
milestone: m-2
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

As the task list had it before the backlog (T162): T162 Copy the current build to the owner's X4 Pro: its card holds the build of `b16489e`, where a disabled button is a square outline. The Tiles' card holds an older one too, from before the buttons of `T161`. Then tap both buttons on both readers, and look at the dotted grey outline on both panels: a dither may print as a solid line
<!-- SECTION:NOTES:END -->
