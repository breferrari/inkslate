# Tasks: Now Playing, with its cover and buttons

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [contracts/now-playing.md](./contracts/now-playing.md)  
**Status**: Open.

Numbers continue from [spec 006](../006-macropad/tasks.md).

## M1: The host

- [ ] T222 [US1] In `crates/inkslate-render`, `keys` in the media payload, and the page with keys: its version, its cut texts, and room for the keys and the mark
- [ ] T223 [US2] In `crates/inkslate-render`, the cover: its size for a reader, its pixels, its identity in the file, and `picture` in the page
- [ ] T224 [US1] In `crates/inkslate-server`, check the keys, store them with the page, serve them, and take their presses. A removed action loses its key and does not get it back
- [ ] T225 [US2] In `crates/inkslate-server`, store the cover with the page and serve `frame.bmp?cover`
- [ ] T226 [US1] `keys` in the schema of `dock_set_layout` and in the CLI's help

## M2: The app

- [ ] T227 One drawing routine for digits, squares, and pictures. No screen changes (NFR-002)
- [ ] T228 [US2] Read version 5, draw `picture`, and ask for the cover by its identity
- [ ] T229 [US2] Walks: a cover, no cover on the card, another track's cover on the card, a refused download, keys on a page, and a page that fails its check

## M3: The loop, in the emulator, against the real host

- [ ] T230 [US1] SC-001 on the X4 Pro, the Picco, and the X3
- [ ] T231 [US2] SC-002 and SC-003
- [ ] T232 SC-004, with the app of spec 006

## M4: To close

- [ ] T233 [US1] An example for one player on macOS and one on Linux (FR-009)
- [ ] T234 The documents: `README.md`, `ROADMAP.md`, `docs/`, spec 001's payload, and `apps/dock/README.md`
- [ ] T235 On readers, with the other open checks: how a cover looks on each panel. Blocks nothing

## Dependencies

M1 beside M2. M3 after both.
