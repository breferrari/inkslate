# Contract: the deck

The host in `crates/` and the app in `apps/dock/` both build this.

A deck is one to eight described screens that follow the one a reader shows today. That one is the first page, and `GET /d/{device_id}/screen` serves it as before. This contract adds one answer to that route. It adds no route, no method, and no description version.

## The request

```text
GET /d/{device_id}/screen?deck
Authorization: Bearer {pull_token}
```

The query is exactly `deck`. With any other query the route answers as it does without one. `HEAD` is allowed, as on the route itself.

| Status | When | Body |
|---|---|---|
| `200` | The token is right and a deck is set | The deck |
| `200` | The token is right and no deck is set, or its record is damaged | `none` and a line end |
| `401` | No token, a wrong one, or an unknown reader | Empty |
| `429` | Too many requests. The count is shared with the other routes | Empty |

There is no `404`. The runtime's download call cannot tell one from a host that is away, and would keep the old deck. For the same reason "no deck" has a body.

A deck request is not recorded as a pull of the screen. A pending approval does not change the answer.

## The body

The pages come one after another, each in exactly 1,024 bytes: a screen description, [version 3](../../004-agent-approvals/contracts/actions.md), then line feeds to fill. The page the band calls 2 starts at byte 0, page 3 at byte 1,024. The body's length is therefore 1,024 times the number of deck pages.

```text
inkslate 3
band CI 2/4
card LATEST
 h 8
  text bold release-watch
  spacer
  text small 14:10
 text body Build 412 is out.
now Dec 21, 13:42
tag 5b0e...
```

Rules for a deck page:

- `band` ends in a space, the page's place, `/`, and the number of pages, the first one counted.
- `now` holds the month, the day, and the time its content was last set, in the host's local time: `Dec 21, 13:42`. It is not the time of the answer.
- `tag` is there when the reader has an action secret. It covers every byte before it in its own page, the page's place and date among them. It does not cover the line feeds after it.
- There is no `page`, no `count`, and no `button`.
- The description with its `now` and `tag` is at most 1,024 bytes. Items are dropped and texts cut to fit, as for a layout.

## The first page while a deck is set

`GET /d/{device_id}/screen` changes in two lines:

- `band` ends in ` 1/N`, where `N` is the number of deck pages plus one. `NOW PLAYING` becomes `PLAYING`, which leaves room for the corner.
- `now` holds the date and the time of the answer: `Dec 22, 13:42`.

The tag covers both. When the two lines take the page past 1,024 bytes, its longest text is cut to make room and ends in `...`.

An approval, pending or decided, keeps its band and its bare time. Without a deck, every answer is what it was before this contract, byte for byte.

An app that does not know about decks draws such a page as it is.

## What the app does

- It asks for the deck after each answer to a request for the screen, unless the page it then shows has live buttons.
- It saves the body to a file on the card. A download that fails or stops leaves the file from before.
- It reads a page as 1,024 bytes at 1,024 times the page's place in the file, drops the line feeds at the end down to one, and then opens it as any page: tag, time, description.
- It passes over a page that is empty or does not read. `none` is such a page.
- It draws every button on a deck page dead, whatever the tag says.
- It keeps the first page's `now` line on the card with the page when the line has a date.

## The corner with the host away

| `now` holds | Corner |
|---|---|
| A date and a time | `No host, Dec 21, 13:42` |
| A bare time | `No host, as of 13:42`, as today |

The longer form with a date is cut on a 480 px panel.

## Setting a deck

```json
{
  "pages": [
    { "name": "CI", "layout": "agent_feed", "payload": { "items": [] } },
    { "layout": "focus", "payload": { "session": "Deep work", "target": "Write tests" } }
  ]
}
```

- `pages` holds one to eight pages, in order. Each is a layout and its payload, as in a playlist's layout entry. An image is not a page.
- `name` is optional: 1 to 8 letters, digits, spaces, or ASCII marks, drawn in capitals. Without one a page is named `COMMAND`, `FOCUS`, `AGENT FEED`, or `PLAYING`.
- Every page is checked before anything is stored. A bad one refuses the whole deck, and the deck from before stays.
- The CLI takes this document as a file: `inkslate deck set <file>`. `inkslate deck show` and `inkslate deck clear` take none.
- The MCP tool `dock_deck` takes `pages` and an optional `device_id`. Without `pages` it reads the deck. With an empty list it clears it.
- Both answer with the reader, when the deck was set, and its pages in the same form. A cover is not among them.
