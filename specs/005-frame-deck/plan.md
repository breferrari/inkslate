# Implementation Plan: Local Frame Deck

**Branch**: `main` | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md) | **Status**: Approved by the owner on 2026-12-22, with the recommendation on each of the spec's five questions. What was done is in [tasks.md](./tasks.md), and what is open is in [`backlog/`](../../backlog/tasks).

## Summary

The host keeps an ordered list of up to eight layout payloads for a device and serves them as one file on the screen route. The app downloads that file to its card after each answer from the host, and reads one page of it at a time when a key or a swipe asks for one. The description format does not change.

## Scope

| In this plan | Left for later plans |
|---|---|
| A deck of up to eight described pages after the current screen | Pictures as pages, and an agenda or reading layout |
| `GET /d/{device_id}/screen?deck` | Setting one page alone |
| Flipping by keys and by vertical swipes | `Prev` and `Next` on the screen, page dots |
| `2/4` in the band, and a date on every page | A countdown, a refresh cadence |
| `inkslate deck` and `dock_deck` | The macropad |

## Decisions

| Subject | Decision | Why |
|---|---|---|
| How the deck travels | As one file, from the screen route with the query `deck` | One request, and the app's download call streams it to the card whole or not at all, so it takes no heap for the body. One request for each page would be up to eight round trips and could leave half of one deck and half of another |
| A fourth route? | No. The path, the method, the token, and the rate limit are the screen route's. What changes is that this route can answer with several descriptions. The contract and `docs/architecture.md` must say so | The constitution lets the device pull screen descriptions from the read-only endpoint. A new path would need the owner to widen the rule of three routes |
| The file's form | Each page takes 1,024 bytes: the description, then line feeds to fill. The page the band calls 2 is at byte 0, and 3 is at 1,024 | The app finds a page by multiplying. No index and no parser |
| No deck | `200` with the body `none` and a line feed. The app finds no page in it | The runtime turns an empty body and a `404` into the same error as an absent host, and the old file would stay |
| Description version | Stays 3 | No component is new. An app from before this spec never asks for the deck. An app that asks a host from before it gets the current screen again as a second page, so the host is updated first |
| How the app learns of a new deck | It does not. It downloads the deck after every answer with no live button | At most 8 KB. A line that names the deck would need version 4, refused by every app in use. It is the fallback if a check shows the second request is slow |
| When the answer is drawn | After the download, with one redraw | A redraw between the two would flash the panel twice. The price is that a stalled download holds back a screen that has already arrived. An approval with live buttons is never held back |
| What memory holds | The first page and the page shown | The first page keeps its time and its trust, and what the last answer is compared with |
| Order | A ring. A page that does not read is passed over | One loop covers the end, the start, and damage |
| Asking | A tap or Confirm drops the deck page, returns to the first page, and asks | Whatever the host has, an approval included, has one place to appear |
| An approval | When buttons are live, keys and swipes do what they do today | The test the app already has for Confirm |
| Swipes | Up and left are next, down is previous, right is not used | Right is Back in the firmware, seen in the emulator. Left alone would have no opposite, so only up and down are documented |
| Place and name | The host writes `band CI 2/4`. On the first page it adds the place when it serves the page | Nothing to build in the app. The stored description stays as it is. With a deck, Now Playing's first page is headed `PLAYING`, because the longer name leaves no room for the corner |
| Age of a deck page | `now Dec 21, 13:42`: the time the caller last sent that page | The app already prints what follows `now`. The time of the download would make old content look new |
| Age of the first page | While a deck is set, its answer time has the date too. The app keeps that line with the page when it has a date. It writes the card only when the page changed, as today, so the time kept is when the reader first saw that content | Today a kept first page says `Kept screen` and no age. Without a date, yesterday's `13:42` would read as today's |
| The corner, host away | `No host, ` and the date when there is one, and `No host, as of ` before a bare time, as today | The longer form is cut at 480 px |
| Tags | Each page has its own, over its own text, place and date included | A page can be checked alone, and cannot be moved to another place unseen |
| Buttons in a deck page | The host writes none. The app draws any as dead, whatever the tag says | An old approval page has a tag that verifies |
| Storage on the host | `deck.json` in the device's slot: the payloads and the time they were sent, which is one time because a deck is set whole. A change holds the slot's lock. Descriptions are made when served | The playlist's pattern. A new secret needs no rewrite |
| A first page near 1,024 bytes | The place and the date take 12 bytes more than the bare time. When they do not fit, the longest text on the page is cut to make room and ends in `...` | The stored description was fitted without a deck. Reserving the room always would change what a reader without a deck is served |
| A cover | A page's cover is checked with the rest of its payload, and not kept | The app draws no cover |
| Approvals | Served as today, with a bare time and no place | An approval is fitted to the limit with its question whole, and is not one of the pages |
| Status | `dock_status` reports how many pages follow the first. A deck request is not recorded as a screen pull | The two answer different questions |

## The deck's payload

For the CLI's file and the tool alike:

```json
{
  "pages": [
    { "name": "CI", "layout": "agent_feed", "payload": { "items": [] } },
    { "name": "Today", "layout": "command", "payload": {} }
  ]
}
```

Each page has the shape of a playlist's layout entry, with an optional name. The payloads are left empty here.

`inkslate deck set <file>`, `inkslate deck show`, and `inkslate deck clear`. `dock_deck` takes the same `pages`; an empty list clears, and no list reads. `AGENTS.md` names the MCP tools, so that rule changes with it.

## Memory

Measured on 2026-12-22 in a throwaway copy of the app, with `dsn report` and `dsn test --peaks`. The app's own walks still passed in it. The copy did everything FR-006 to FR-010, FR-012, and FR-013 ask of the app.

| | Today | With the deck | With a date on the first page, and the shorter corner |
|---|---|---|---|
| Asks for | 59,488 | 60,960 | 61,232 |
| Spare, of 61,440 | 1,952 | 480 | 208 |
| Heap set aside | 5,120 | 4,976 | 4,976 |
| Heap peak, two pages of 1,024 bytes | 4,488 | 4,520 | 4,520 |
| Stack set aside | 2,304 | 2,128 | 2,128 |
| Stack peak | 1,860 | 1,924 | 1,924 |

- **The deck adds about 1,800 bytes of code and constants, and the dates 272.** With the heap and the stack left as they are, the app would ask for about 61,550 and not fit. The plan depends on cutting both to 10 % over their peaks, the least `dsn check` accepts.
- **The heap peak hardly moves.** It is reached while a long first page is replaced, and the deck page has been dropped by then. A deck page on the panel needs 4,024 at most.
- **Today's peak is higher than recorded.** The longest description in the app's walks is 738 bytes and gives 4,208. A page of 1,024 bytes, which the contract allows, takes today's app to 4,488. The walks need such a page.
- **Two mistakes to avoid.** The first copy reached all 2,304 bytes of stack, because the compiler put the download and the page turn into the caller's frame. Both must stay out of line. Copying the page to add its date took the heap to 4,864 and ran a smaller heap out of memory. The date must be put back into the page's own buffer.
- **208 bytes is thin.** The copy is a sketch, and the finished app may be larger or smaller.

**As built on 2026-12-22:** the app asks for 59,216 bytes, and 2,224 are left. The app was made 2,720 bytes smaller first, so the heap and the stack keep their 5,120 and 2,304, over peaks of 4,520 and 1,876. Nothing below had to be cut.

If it does not fit, things leave in this order:

1. The first page's kept date: about 240 bytes. A kept first page then says `Kept screen`, as today, and the owner is told that FR-012 is not met for it.
2. The full-page problem screens fold into one with a short reason. Its size has not been measured.
3. Then stop, and ask the owner. The tag check on deck pages and the approval's hold on the screen are not for cutting.

A smaller app from other work would widen the margin. Nothing here counts on it.

## What is measured and what is assumed

Measured: the memory above, and the rows in [the spec](./spec.md#what-a-throwaway-build-showed).

Read in the runtime's documentation, not run: a download that fails or is stopped keeps the file that was there.

Assumed, and each is checked before the app is built:

| Assumption | Check |
|---|---|
| A real host's pages work on firmware | The emulator, with X4 Pro and X3 firmware |
| The old deck survives a host that stops half way | The emulator, with a host that sends half the file |
| A swipe down from near the top edge is not a system gesture | The emulator, on the X4 Pro and the Picco |
| The second request is short beside the first | Its time in the emulator against a local host. Over Funnel it waits for the later reader session |
| The band fits everywhere it must | The host cannot measure the reader's font, so the emulator checks it at 480 px with the widest 8-letter name and `9/9`, and a walk checks `800x480`. If it does not fit, names get shorter |

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
|---|---|
| I. E-ink physics | Still pages, one redraw a flip. Every page has a date. The app cannot ask for a full refresh, as before |
| II. Thin device, smart host | The host chooses, writes, orders, and dates the pages. The app draws a vocabulary it already has |
| III. Remote-first | The deck is a set of screen descriptions, pulled from the read-only endpoint the principle names. Three routes stay three. No action is added, and no deck page has a live button. The CLI keeps device and secret management |
| IV. Upstream hygiene | A `/plugins/` app. No fork |
| V. Spec-driven | This plan follows its spec. The owner approved both before the tasks were written |
| VI. Device profiles and devices | Each tool takes an optional `device_id`. Hardware tier: none beyond today's app. No PSRAM, clock, touch, or frontlight is needed, and the app budget is the C3's |

**Gate:** Pass, with no exception and no amendment. If the owner prefers a path of its own for the deck, the three-route rule in `AGENTS.md` and `docs/architecture.md` changes, and principle III is amended first to name it.

## Order of work

1. **Checks.** The assumptions above, in a throwaway build, before any app task. Stop and report if one fails. The host's steps do not wait for them.
2. **The contract.** The deck answer of the screen route, in `contracts/deck.md`.
3. **The model and the CLI.** `deck.json`, its checks, set, show, and clear.
4. **The route.** The deck, the place and the date on the first page, and tags.
5. **The tool.** `dock_deck`, and the number of pages in `dock_status`.
6. **The app.** Download, flip, date, and the new sizes of the heap and the stack.
7. **The emulator.** The success criteria, on X4 Pro, Picco, and X3 firmware.
8. **Documents.** Spec 002's User Story 2, FR-005, and questions 7 and 13; the roadmap; architecture; decisions; the mockup, which shows buttons and dots; and both READMEs.

Steps 3 to 5 do not touch the app, and step 6 needs only the contract.

## Validation

1. Host: the four checks in `AGENTS.md`. Tests for a refused page, one-step replacement, the 1,024-byte page with its tag, `none`, a token that is missing or wrong, the first page's place and date, and an approval served without a place.
2. App: `cargo fmt --check`, `dsn check`, and `dsn test`, with walks for each scenario in the spec that the runner can stage. Each new reference screen is opened before it is kept.
3. Emulator: SC-001 to SC-006 and SC-008, with the host's log beside the screenshots.
4. Reader: later, in one session with other open checks.
