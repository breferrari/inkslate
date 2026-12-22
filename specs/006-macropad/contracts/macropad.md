# Contract: the macropad

The host in `crates/` and the app in `apps/dock/` both build this. It adds one component and one description version to [the page and press of spec 004](../../004-agent-approvals/contracts/actions.md). It adds no route.

## Screen description, version 4

Version 4 is version 3 with one more component. The host writes `inkslate 4` on a macropad only, and `inkslate 3` on everything else. The app reads both. An app from before this contract shows its update screen for a macropad, and still answers an approval.

| Line | Meaning |
|---|---|
| `key STYLE ACTION TAPS STATE LABEL` | A key. `STYLE` is `fill` or `line`. `ACTION` is 1 to 24 characters of `a` to `z`, digits, and `-`. `TAPS` is `1` or `2`. `STATE` is 1 to 8 capital letters or digits, or `-` for none. `LABEL` is the rest of the line, at most 16 characters |

```text
inkslate 4
band MACROPAD
page 9f2c41d07a3be518
count 41
h 12
 key line focus 2 - Focus 25m
 key line deploy 2 - Deploy Staging
h 12
 key line ci 2 PASS CI Status
 key fill lamp 1 ON Desk Lamp
now 13:42
tag 5b0e...
```

Rules:

- A macropad has one to six keys, in rows of two on a portrait reader and three on a landscape one. A row that is not full ends in `spacer` components. It has no `button`, and a page with a `button` has no `key`.
- `STYLE` is `fill` exactly when `STATE` is `ON`.
- `page` is new each time the keys are set, when a key leaves because its action was removed, and every 5 minutes. A new state does not change it. See [How long a press is good for](#how-long-a-press-is-good-for).
- `count` is the reader's one press counter, shared with approvals.
- While a deck is set, the band and `now` change as for any first page.
- Without a tag that verifies, the app draws the keys like dead buttons, and none takes a tap.

## A press

The body, the signature, and the statuses are those of spec 004. `action` is the key's `ACTION`. After the checks of spec 004:

| Case | Answer |
|---|---|
| The command ended within 5 seconds | `200`, with the page and the key's new state |
| It still runs | `200`, with the page and `RUNNING` |
| It was already running | `409`, with the page and `RUNNING`. Nothing starts, and the press's counter is used up, so that it cannot start the command later |
| The action has no command | `200`, with the page as it was. The press is recorded |
| It could not start, or ended with an error | `200`, with the page and `FAILED` |

When an approval waits by the time of the answer, the page in the answer is the approval.

**A press never runs a command twice.** The host stores the counter before it starts the command. A reader that got no answer still holds the old counter, so pressing again sends the same number, and the host answers `409` with the page as it is.

## How long a press is good for

Someone on the reader's Wi-Fi can hold a press back and deliver it later. So a macropad's page expires. The host derives `page` from the page it stored and the current 5 minutes of its clock, and takes a press for that page or the one before it. A press is good for 5 to 10 minutes. After that the answer is `409` with the page as it is, and nothing runs.

A reader can show one macropad for hours, and its owner should not have to press twice. When a press is answered `409`, the app sends it once more for the new page, by itself, if all of this holds:

- the new page verifies, and is a macropad with another `page` and **the same `count`** as the one the press was for;
- it has a key with the same action, label, and taps.

The same `count` says that the first press was never taken. After a lost answer the count has moved, so the app never repeats a press that may have run. It repeats a press once and no more.

The host takes a press only when its `count` is exactly one more than the last one it took, for approvals too. A copy of the card could otherwise send the highest number there is and lock the reader out.

## What the app does

- A tap on a key with `TAPS` 1 sends the press. With 2 it arms the key, which then reads `Tap again`.
- For 3 seconds after a press ends, the key that was pressed takes two taps. The firmware keeps the second half of a double tap while the press is out and gives it to the next page, where it would press again. Other keys keep their one tap.
- While a press is out, its key reads `Sending...`.
- When a press fails, the corner says `No answer`, since the command may have run and the app cannot tell why it failed. An approval keeps `Not sent`.
- Left and Right move between keys, and Confirm presses. Up, Down, and swipes turn the deck's pages. Without a deck, Up and Down ask the host.
- A tap beside the keys asks the host.
- The app asks for the deck after an answer that is a macropad, live or not.

## States

The host keeps one state for each action, shared by every reader that shows it.

| State | Set by |
|---|---|
| The first line of the output, in capitals, when it is 1 to 8 letters or digits | A command that ended well |
| `RUNNING` | A command that has started |
| `FAILED` | A command that did not start, ended with an error, or was stopped after 10 minutes. A later run that ends well clears it, with or without a state of its own |
| `UNKNOWN` | A host that starts and finds `RUNNING` from its last run |
| Any other state, or none | The CLI or `dock_macropad`, while the command does not run |

Only the host sets `RUNNING`, `FAILED`, and `UNKNOWN`. A command that prints one of them sets no state.

## The CLI and the tool

```text
inkslate action add NAME --label LABEL [--one-tap] [-- PROGRAM ARGS...]
inkslate action list
inkslate action remove NAME
inkslate action state NAME [STATE]
inkslate macropad set NAME...  [--device ID]
inkslate macropad show | clear [--device ID]
```

`dock_macropad` takes an optional `device_id`, `keys` as a list of names, and `states` as an object from name to state, where an empty string is none. An empty `keys` clears, and no `keys` leaves them. It answers with the reader's keys and with every action's name, label, taps, state, and last press. It says whether an action has a command and never what the command is.
