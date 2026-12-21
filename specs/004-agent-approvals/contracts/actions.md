# Contract: pages with buttons, and presses

Proposed with [the plan](../plan.md). Not built.

## Screen description, version 3

Version 3 is [version 2](../../003-one-design/contracts/screen-description.md) with three additions. The host writes version 3 only, and the app reads version 3 only. An app that reads version 2 refuses it with its update screen.

The first line is `inkslate 3`. Every version 2 component keeps its meaning.

| Line | Where | Meaning |
|---|---|---|
| `page ID` | Third line, after the band. Optional | The identity of a page with buttons: 16 lowercase hex digits the host chose at random when it made the page |
| `count N` | Fourth line, with `page` | The highest press counter the host has accepted for this reader |
| `button KIND ACTION LABEL` | A component | A button. `KIND` is `fill` or `line`. `ACTION` is 1 to 24 characters of `a` to `z`, digits, and `-`. `LABEL` is the rest of the line |
| `tag HEX` | The last line, after `now` | HMAC-SHA256 of every byte before this line, as 64 lowercase hex digits |

Rules:

- `page`, `count`, and `tag` appear together or not at all. A description with a `button` and without them is refused as unreadable.
- A description holds at most four buttons, and at most one `h` row of buttons.
- The 1,024-byte limit covers the whole body, the tag included.
- The host writes `tag` only for a reader that has an action secret.

### What the app does with a tag

The app verifies `tag` with the action secret from its settings before it draws. When the tag is missing or wrong, or the app has no secret, it draws the page with every button outlined and inert, and the corner says `Not verified` in ink on paper.

## A press

```text
POST /d/{device_id}/action
Authorization: Bearer {action_token}
Content-Type: text/plain
```

The body is UTF-8 text, lines ended by `\n`:

```text
press 1
page 9f2c41d07a3be518
action approve
count 42
mac 5b0e...
```

| Line | Meaning |
|---|---|
| `press 1` | The format and its version |
| `page ID` | The identity of the page the button was on |
| `action ACTION` | The button's action |
| `count N` | The page's `count` plus one |
| `mac HEX` | HMAC-SHA256 of every byte before this line, as 64 lowercase hex digits |

A page's signed text begins `inkslate 3` and a press's begins `press 1`, so neither signature can stand for the other under the one secret.

### Responses

| Status | When | Body |
|---|---|---|
| `200` | The press was accepted and recorded | The page as it now is, as the screen route would serve it |
| `401` | No token, or a wrong one, or an unknown reader | Empty |
| `403` | The signature is wrong, the body is malformed, or the page does not offer the action | Empty |
| `409` | The page is not the reader's active page, or the counter is not higher than the last accepted | The page as it now is |
| `429` | Too many requests | Empty |

A press is recorded at most once. A `403` and a `409` record nothing. The host compares the token and the signature in constant time.

### What the app does with a response

- `200` and `409`: it reads the body as a description, verifies its tag, and draws it.
- Anything else, or no answer: it keeps the page and its buttons, and the corner says `Not sent` in ink on paper.

## The settings file

The `dock` file gains two optional lines:

```text
https://host/d/{device_id}
{pull_token}
{action_token}
{action_secret}
```

The action secret is 64 hex digits. A file with two lines works as before, and pages draw without enabled buttons.
