# Tasks: Now Playing, with its cover and buttons

Tasks now live in [`backlog/`](../../backlog/tasks). This file is the record of what was done before.

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/now-playing.md](./contracts/now-playing.md)  
**Status**: Built, and run in the emulator on 2026-12-22. T235 waits for readers and blocks nothing.

Numbers continue from [spec 006](../006-macropad/tasks.md).

## M1: The host

- [x] T222 [US1] In `crates/inkslate-render`, `keys` in the media payload, and the page with keys: its version, its cut texts, and room for the keys and the mark
- [x] T223 [US2] In `crates/inkslate-render`, the cover: its size for a reader, its pixels, its identity in the file, and `picture` in the page
- [x] T224 [US1] In `crates/inkslate-server`, check the keys, store them with the page, serve them, and take their presses. A removed action loses its key and does not get it back
- [x] T225 [US2] In `crates/inkslate-server`, store the cover with the page and serve `frame.bmp?cover`
- [x] T226 [US1] `keys` in the schema of `dock_set_layout` and in the CLI's help

## M2: The app

- [x] T227 One drawing routine for digits, squares, and pictures. No screen changes (NFR-002)
- [x] T228 [US2] Read version 5, draw `picture`, and ask for the cover by its identity
- [x] T229 [US2] Walks: a cover, no cover on the card, another track's cover on the card, a refused download, keys on a page, and a page that fails its check

## M3: The loop, in the emulator, against the real host

- [x] T230 [US1] SC-001 on the X4 Pro, the Picco, and the X3. Run with a script in place of a player: each key ran its command once and changed the page
- [x] T231 [US2] SC-002 and SC-003. The cover came once for each track and not for a pause. With the cover's file gone from the host the page showed without one and `Play / Pause` worked. That another track's cover is not drawn is checked by walks, not on firmware
- [x] T232 SC-004, with the app of spec 006. It showed `Update Needed`, then an approval, which was approved

## M4: To close

- [x] T233 [US1] An example for one player on macOS and one on Linux (FR-009), in [`examples/now-playing/`](../../examples/now-playing/README.md). Both ran against stand-ins for the players. Neither has run against a real one
- [x] T234 The documents: `README.md`, `ROADMAP.md`, `docs/`, spec 001's payload, and `apps/dock/README.md`
- T235 is now `INK-15`. It read: T235 On readers, with the other open checks: how a cover looks on each panel. Blocks nothing

## Dependencies

M1 beside M2. M3 after both.
