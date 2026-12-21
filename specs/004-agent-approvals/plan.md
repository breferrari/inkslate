# Implementation Plan: Agent Approvals

**Branch**: `main` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md) | **Status**: Proposed, for the owner's review. Nothing here is built.

## Summary

Add buttons to the screen description, a signed route for presses, and one page that uses them: an approval an agent queues and the owner answers on the reader. The host owns the approval and its state. The app verifies the page, arms a button on the first tap, posts a signed press on the second, and draws what the host answers.

## Scope

| In this plan | Left for later plans |
|---|---|
| Description version 3: `button`, `page`, `count`, `tag` | Macropad pages and tiles |
| `POST /d/{device_id}/action` with token, signature, page, and counter | The local frame deck |
| Action token and secret on the operator CLI | Pictures in a page |
| One pending approval per device: ask, outcome, withdraw | A queue or a history of approvals |
| The approval page in the app, with two-tap buttons | Interval refresh, and waking a sleeping reader |
| The `WAITING` and decided sleep frames | A `Diff` button |

## Decisions

Each answers an open question of [spec 002](../002-live-dock/spec.md#open-questions-verify-before-planning), by its number there.

| Question | Decision | Why |
|---|---|---|
| 5. How does the secret reach the card? | `inkslate device actions enable <id>` makes the token and the secret and prints them once. The operator adds them as lines 3 and 4 of the `dock` file | The card already holds the pull token the same way. No new mechanism |
| 5. Rotation | `inkslate device actions rotate <id>` replaces both at once. Until the card is updated, pages draw without enabled buttons | A window with two valid secrets costs code on both sides and guards nothing an operator at the desk needs |
| 6. Where does the counter live? | On the host only. Each signed page carries the last counter the host accepted, and the app sends that plus one | The reader writes nothing per press, and a reset reader needs no recovery. The host still refuses any counter it has seen |
| 9. Which MCP tools? | Three more: `dock_ask`, `dock_answer`, and `dock_withdraw`. The rule in `AGENTS.md` that fixes five tools is updated in the same change | An approval is not a layout a caller sets and forgets. It has an identity and an outcome the caller must read back |
| 10. One secret, two uses | One secret. A page's signed text begins `inkslate 3` and a press's begins `press 1` | The first line makes the two messages different by construction. Derived keys would cost the app a second HMAC and more code |
| 11. Freshness | Each page with buttons has a random identity. A press names it, and the host accepts only the active one | A replayed old page can be drawn, and pressing it does nothing |
| 12. How does the tag travel? | As the last line of the description | A description is at most 1,024 bytes, so one HMAC over one buffer covers it. No sidecar and no response header |
| 13. More routes? | No. The page rides on the screen route, and the answer to a press carries the next page | The constitution allows one action route, and this uses exactly one |

Other decisions:

| Subject | Decision | Why |
|---|---|---|
| Where the approval lives | In the host's data directory, one file per device, beside the frame slot. `inkslate-core` holds the model, `inkslate-server` the state changes | The same pattern as the playlist |
| What the reader shows while one is pending | The approval page takes the screen and the sleep frame. Setting a layout or an image while one is pending is refused with a clear error, until it is answered or withdrawn | An approval that a playlist step can bury is not an approval. One rule, no layering |
| After the answer | The decided page stays until the next layout, image, or playlist is set | It is the record the owner sees |
| The answer's shape | `approve` or `reject`, the time, and the approval's id | The agent needs no more |
| Tag over the answer time | The tag covers the `now` line too, so it is computed when the page is served | A page cannot be replayed with a later time on it |
| Two taps | In the app: the first tap arms and relabels the button `Tap again`, any other input disarms | FR-009. The host never sees the first tap |
| Keys | Up and Down move the focus between the buttons, and Confirm presses the one in focus. With no button on the screen, Confirm asks the host again as today | FR-013, with what every board has |
| Secrets at rest | The host stores the action secret as it stores the pull token, in the device registry, readable by the owner only. Its type prints nothing in `Debug` | The host must compute the HMAC, so it cannot keep a hash alone |
| Pill and button | `button` is a new component. The `fill` pill stays a label | A control must not look like a status |

## What is measured and what is assumed

Measured, in a throwaway build on 2026-12-21, sized and not run:

- The app with a button, a two-tap confirm, and an HMAC-SHA256 signed POST asked for 56,240 bytes of 61,440. The app today asks for 50,816.

Assumed, and checked by the first tasks before anything is built on them:

- Verifying a page's tag reuses the press's HMAC and adds under 1,000 bytes.
- The runtime's `hash` call takes a buffer the size of a description plus an HMAC block.
- The runtime's request gives up by itself when the host does not answer, in a time the owner accepts. If it does not, the plan needs a decision.
- The toolkit moves focus between two buttons with Up and Down on a board without touch.
- `dsn test` can answer a POST from a fixture, so a walk can cover a press. If it cannot, presses are covered by the emulator against the local host.
- The emulator's reader can reach a host on this machine, so the whole loop runs without a reader or a Funnel.

If the app comes out over 61,440 bytes, things leave in this order: the 1-bit picture fallback's message screen folds into the other problem screens, then `Reject` loses its second tap, then the owner is asked.

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
|---|---|
| I. E-ink physics | Still pages. A press changes the corner, then the page once |
| II. Thin device, smart host | The host chooses the page, its buttons, and every state. The app refuses a version it does not know |
| III. Remote-first | One action route, on the pull listener, token-gated and rate-limited. A press is signed and carries a counter. A page is verified before a button is enabled. The secret is never in a URL or on the wire. Token and secret management stays on the CLI |
| IV. Upstream hygiene | A `/plugins/` app. No fork |
| V. Spec-driven | This plan follows its spec and precedes its tasks |
| VI. Device profiles and devices | Tools take an optional `device_id`. Sleep frames render per profile and orientation |

**Gate:** Pass. The constitution names no list of MCP tools. The list is a rule in `AGENTS.md` and the MVP spec, and this plan changes both in the open.

## Order of work

1. **A0, checks.** Answer the assumptions above in a throwaway build and in the emulator. Stop and report if one fails.
2. **A1, the model.** Tokens, secrets, and the approval in `inkslate-core`, with the CLI commands.
3. **A2, the page.** Description version 3 on the host, with the tag, and the approval's two sleep frames.
4. **A3, the route.** The action route and its refusals.
5. **A4, the tools.** The three MCP tools and their CLI twins.
6. **A5, the app.** Version 3, the tag, buttons, two taps, the press, and the corner's new states.
7. **A6, the loop.** The emulator against the local host, then the reader.
8. **A7, documents.**

A1 to A4 are host work and do not touch the app. A5 needs A2's contract only, so it can run beside A3 and A4.

## Contracts

- [Pages with buttons, and presses](./contracts/actions.md).
