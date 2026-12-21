# Contract: screen description, version 2

The host describes a screen in this format. The reader app lays it out and draws it. Version 2 replaces [version 1](../../002-live-dock/contracts/screen-description.md). The host now writes [version 3](../../004-agent-approvals/contracts/actions.md), which keeps everything here and adds to it. The app reads version 3 only.

## Request and response

Unchanged from version 1: `GET /d/{device_id}/screen` with the pull token, the same statuses, no `304`, and a body of at most 1,024 bytes.

## Format

UTF-8 text, lines ended by `\n`. The first line is the version. The second is the band. Every line after it is one component, except the last, which is the answer time. A child is exactly one space deeper than its parent. Blank lines are ignored.

```text
inkslate 2
band FOCUS
text bold Live dock on dessen
squares 3 4
text small ENDS AT
digits 14 35
card NEXT
 text body Record the demo
now 13:42
```

| Line | Children | Draws |
| --- | --- | --- |
| `band NAME` | No | The bar across the top, in ink, with `NAME` in paper at its left. The app owns the right corner |
| `v GAP` | Yes | Its children top to bottom, `GAP` pixels apart |
| `h GAP` | Yes | Its children side by side, `GAP` pixels apart |
| `card LABEL` | Yes | Its children in a heavy outline, with `LABEL` in paper on ink at the top left corner. At most one in a description |
| `text STYLE WORDS` | No | Wrapped text. `STYLE` is `body`, `bold`, or `small` |
| `digits HOURS MINUTES` | No | A time in seven-segment digits, two digits each, with a colon |
| `squares DONE TOTAL` | No | `TOTAL` squares in a row, the first `DONE` filled |
| `pill KIND LABEL` | No | A short label in a capsule. `KIND` is `fill`, for what needs a look, or `line` |
| `rule` | No | A line across |
| `spacer` | No | The room that is left in its stack |
| `now HH:MM` | No | Nothing. It is the time the host answered, for the band's corner |

`GAP`, `DONE`, `TOTAL`, `HOURS`, and `MINUTES` are decimal integers. `TOTAL` is at most 8. `NAME`, `LABEL`, and `WORDS` run to the end of the line and hold no line break.

Gone from version 1: the `title` line, `text title`, `badge`, `progress`, and `button`. A button returns with signed actions, in a later version.

## The band's corner

The app writes the right corner of the band. The host never does.

| State | Corner |
| --- | --- |
| The host answered | `as of` and the time from `now` |
| A request is out | `Asking...` |
| The request failed and this run of the app had an answer before | `No host, as of` and the last time, in ink on paper |
| The request failed and the screen is the kept one | `Kept screen`, in ink on paper |

## Rules for the reader

- It MUST refuse a first line other than `inkslate 2` and say that the app needs an update.
- It MUST refuse a description with a line it does not understand. It MUST NOT draw part of one.
- It MUST treat two descriptions as the same when only their `now` lines differ, and then change nothing but the corner.
- It MUST keep the last description it read without its `now` line.
- It MUST NOT fetch anything a description names from a host other than the one in its settings.

## Rules for the host

- Every rule of version 1 still holds: no secret, line breaks replaced, texts cut to 240 bytes, the whole kept within 1,024 bytes, the middle dot replaced.
- It MUST replace the ellipsis character with three full stops.
- It MUST add the `now` line when it serves a description, in its local time, and MUST NOT store it.
- It MUST NOT send a value that changes with time alone: no countdown, no elapsed time, no percentage of a session.
