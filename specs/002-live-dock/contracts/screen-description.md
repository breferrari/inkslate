# Contract: screen description

The host describes a screen in this format. The reader app lays it out and draws it. Version 1.

> **Replaced.** The host writes and the app reads [version 2](../../003-one-design/contracts/screen-description.md) since 2026-12-21. This version stays on record.

## Request

```text
GET /d/{device_id}/screen
Authorization: Bearer {pull_token}
```

The route is on the public frame listener, beside `/d/{device_id}/frame.bmp`. It uses the same pull token and the same rate limit. `HEAD` is allowed.

## Response

| Status | Meaning |
| --- | --- |
| `200` | The description, `Content-Type: text/plain; charset=utf-8`, `Cache-Control: no-store` |
| `401` | Missing or wrong token, or an unknown device. The response does not say which |
| `404` | The token is right and the device has no description: nothing is set, or an image is set |
| `429` | Too many requests |

There is no `304`. The runtime does not show response headers to an app, so the reader compares the body with the one it kept.

The body is at most 1,024 bytes. That is what the app can hold beside the screen already on the panel, inside the memory every board allows.

## Format

UTF-8 text, lines ended by `\n`. The first line is the version. An optional `title` line follows. Every other line is one component. A child is exactly one space deeper than its parent. Blank lines are ignored.

```text
inkslate 1
title Focus
v 20
 text small FOCUS SESSION 3 / 4
 text title Live dock on dessen
 progress 3 4
 rule
 h 12
  text bold Next
  text body Record the demo
 spacer
 button refresh Refresh
```

| Line | Children | Draws |
| --- | --- | --- |
| `v GAP` | Yes | Its children top to bottom, `GAP` pixels apart |
| `h GAP` | Yes | Its children side by side, `GAP` pixels apart |
| `card` | Yes | Its children in an outlined box |
| `text STYLE WORDS` | No | Wrapped text. `STYLE` is `title`, `body`, `bold`, or `small` |
| `rule` | No | A line across |
| `spacer` | No | The room that is left in its stack |
| `badge LABEL` | No | A short label on a plaque |
| `progress DONE TOTAL` | No | A bar filled to `DONE` of `TOTAL` |
| `button ACTION LABEL` | No | A button. `ACTION` has no spaces |

`GAP`, `DONE`, and `TOTAL` are decimal integers. `WORDS` and `LABEL` run to the end of the line and hold no line break.

## Actions

Version 1 defines one action, `refresh`: the reader fetches the description again. The reader ignores a press on any other action. Actions that reach the host are a later version, because they must be signed (constitution principle III).

## Rules for the reader

- It MUST refuse a first line other than `inkslate 1` and say that the app needs an update.
- It MUST refuse a description with a line it does not understand. It MUST NOT draw part of one.
- It MUST NOT fetch anything a description names from a host other than the one in its settings.

## Rules for the host

- It MUST NOT put a secret in a description.
- It MUST replace a line break inside a payload string with a space, and leave out a text or a badge that is then empty.
- It MUST cut a text, a label, or a title to 240 bytes, at a character boundary.
- It MUST keep a description within 1,024 bytes. It drops whole items from the end of a list first. If that is not enough, it cuts every text shorter.
- It MUST replace a middle dot in any text, which the reader's interface font does not draw: ` · ` becomes `, ` and a bare `·` becomes `-`. Other characters the font lacks are not handled yet.
