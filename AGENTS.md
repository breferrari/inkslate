# inkslate

**inkslate** is an open-source smart dock display platform for all 11 CrossPoint Reader devices, targeting the latest stable CrossPoint release forward. A `DeviceProfile` describes a hardware model. A registered `Device` is one reader, with its own `panel_variant`, optional `gray_levels`, orientation, `is_primary`, pull token, and frame slot. The Xteink X4 Pro is one reference profile; its default panel preset is SSD1677. Phase 2 is a `Free-Ink/dessen` `/plugins/` app, not a CrossPoint firmware fork.

The reader stays a thin display client. Layouts, dithering, playlists, CLI, and MCP control live on the host. Phase 0 and Phase 1 use stock CrossPoint SD plugins, CUSTOM sleep, and a token-gated Tailscale Funnel pull.

This file is the agent entry point for coding agents that read `AGENTS.md`.

## Required reading

Read these before specifying, planning, or implementing:

- [`.specify/memory/constitution.md`](.specify/memory/constitution.md) — binding principles
- [`ROADMAP.md`](ROADMAP.md) — phased delivery
- [`docs/architecture.md`](docs/architecture.md) — DeviceProfile, remote paths, rendering
- [`docs/hardware-and-firmware.md`](docs/hardware-and-firmware.md) — device matrix and firmware surfaces
- [`docs/ui-ux-mockup.md`](docs/ui-ux-mockup.md) — dock visual language, four modes, dither palettes
- [`docs/mockup/index.html`](docs/mockup/index.html) — interactive e-ink simulator
- [`specs/001-smart-dock-mvp/spec.md`](specs/001-smart-dock-mvp/spec.md)
- [`specs/001-smart-dock-mvp/plan.md`](specs/001-smart-dock-mvp/plan.md)
- [`specs/001-smart-dock-mvp/tasks.md`](specs/001-smart-dock-mvp/tasks.md)

## Spec Kit workflow

This repository uses [GitHub Spec Kit](https://github.com/github/spec-kit). Follow the numbered spec directory: `specs/NNN-<slug>/spec.md`, then `plan.md`, then `tasks.md`. Implementation starts only after those files exist and the constitution check in `plan.md` passes.

Core commands:

1. `/speckit-constitution` — establish or amend project principles
2. `/speckit-specify` — create the baseline specification
3. `/speckit-plan` — create the implementation plan
4. `/speckit-tasks` — generate the actionable task list
5. `/speckit-implement` — execute the implementation
6. `/speckit-converge` — assess the codebase and append remaining work as tasks

Optional quality commands: `/speckit-clarify`, `/speckit-analyze`, `/speckit-checklist`.

Initialized Spec Kit command skills live in the skill directory created by `specify init`. Other agents can add native Spec Kit commands with:

```bash
specify integration install <key>
```

## Repo rules

These rules come from the constitution. A change that violates a principle needs an explicit constitution amendment first.

- Drive the renderer, layout engine, frame store, CLI, and MCP/HTTP APIs from a registered `Device` and its `DeviceProfile`. Tools target optional `device_id` and default to the single primary device. Do not hardcode device dimensions, panel controllers, or a single board such as 480×800 or the X4 Pro.
- Keep Phase 0 and Phase 1 working on every CrossPoint device, including ESP32-C3 readers without PSRAM. Host-side rendering is what makes that possible.
- Mark profiles `upstream-documented` until physical-device testing in Step 0. Do not treat unverified gray levels, controllers, or power-detect behavior as confirmed. Use `Device.gray_levels` when set, otherwise the palette keyed by `panel_variant`.
- Keep Phase 0–1 on CrossPoint Reader latest stable release forward. Phase 2 is a `Free-Ink/dessen` `/plugins/` app. Use a newer or nightly build only for a specific upcoming feature, such as the `dessen` runtime in PR #4559 or a newly added device target.
- Publish the public frame pull with Tailscale Funnel on HTTPS 443. Publish tailnet MCP/CLI with `tailscale serve` on HTTPS 8443.
- Keep secrets (Funnel tokens, Tailscale auth keys) out of git.
