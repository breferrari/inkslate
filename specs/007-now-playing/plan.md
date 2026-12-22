# Implementation Plan: Now Playing, with its cover and buttons

**Branch**: `now-playing` | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md) | **Status**: Follows the spec the owner approved on 2026-12-22. The work and its state are in [tasks.md](./tasks.md).

## Summary

A `media` payload may name up to three actions. The host stores their names with the page and serves them as keys with their labels and states of the moment. From the artwork it makes a second, small, 1-bit picture. The app gains one component that draws it.

## Decisions

| Subject | Decision | Why |
|---|---|---|
| Where the keys are kept | As a line `keys NAME...` at the end of the stored description, taken off when it is served | One file is replaced in one step. A page and its keys cannot come apart while a reader asks |
| Labels, taps, states | Read when the page is served | The macropad's way. A stored label could go stale |
| The page's identity | Derived from the stored text and the window | Nothing more to store. Sending the same track again does not expire a press |
| Which keys take a press | An approval's, else the macropad's, else the page's | The order in which they are shown |
| Keys and a playlist | An entry may have them. They are checked when the playlist is set, and an action removed later only loses its key | A step has nobody to tell of an error |
| The cover's identity | In the file, at the BMP's reserved bytes | The app needs no second record, and no order of writes can make the two disagree |
| The cover's size | From the reader's size, with room for the text and the keys, a multiple of 8, at most 480 | The host knows the panel. The app draws what it gets |
| Room in the app | One drawing routine for digits, squares, and pictures | The toolkit's canvas is copied for each use. Three copies cost about 1,000 bytes more than one |
| `Play/Pause` | One label, and the pill for the state | The owner's decision |

## Memory

The throwaway build: 61,216 bytes of 61,440, with heap 4,528 and stack 1,960 at their peaks. If the finished app does not fit, the check that a failed page asks for no cover goes first, for the tag already warns. Then stop and ask the owner.

## What is assumed

| Assumption | Check |
|---|---|
| dessen reads a BMP whose reserved bytes are not zero | A walk with a cover |
| The room kept for text is enough with a two-line title | The emulator, on X4 Pro, Picco, and X3 |
| A command that sends the next track ends within 5 seconds | The emulator, with a script in place of a player |

## Constitution check

Passes. No new route, tool, crate, or dependency. Commands stay on the operator CLI. Sizes come from the device's profile. The table is in the [spec](./spec.md#constitution-alignment).
