# Implementation Plan: Agent Approvals

**Branch**: `main` | **Date**: 2026-12-21 | **Spec**: [spec.md](./spec.md) | **Status**: Approved by the owner on 2026-12-21. Built on the host and in the app. Run end to end in the emulator and, on 2026-12-21, on an X4 Pro: an approval and a rejection, each read back on the host. The sleep frame and a rotated secret are not yet checked on the reader.

## Summary

Add buttons to the screen description, a signed route for presses, and one page that uses them: an approval an agent queues and the owner answers on the reader. The host owns the approval and its state. The app verifies the page, arms a button on the first tap, posts a signed press on the second, and draws what the host answers.

## Scope

| In this plan | Left for later plans |
|---|---|
| Description version 3: `button`, `page`, `count`, `tag` | Macropad pages and tiles |
| `POST /d/{device_id}/action` with the pull token, a signature, the page, and a counter | The local frame deck |
| An action secret on the operator CLI | Pictures in a page |
| One pending approval per device, with a time limit: ask, outcome, withdraw | A queue or a history of approvals |
| The approval page in the app, with two-tap buttons | Interval refresh, and waking a sleeping reader |
| The `WAITING` sleep frame | A `Diff` button, and telling the owner one is waiting |

## Decisions

Each answers an open question of [spec 002](../002-live-dock/spec.md#open-questions-verify-before-planning), by its number there.

| Question | Decision | Why |
|---|---|---|
| 5. How does the secret reach the card? | `inkslate device actions enable <id>` makes the secret and prints it once. The operator adds it as line 3 of the `dock` file | The card already holds the pull token the same way. No new mechanism |
| 5. Rotation | `inkslate device actions rotate <id>` replaces it. Until the card is updated, pages draw without enabled buttons | A window with two valid secrets costs code on both sides and guards nothing an operator at the desk needs |
| 6. Where does the counter live? | On the host only. Each signed page carries the last counter the host accepted, and the app sends that plus one | The reader writes nothing per press, and a reset reader needs no recovery. The host still refuses any counter it has seen |
| 9. Which MCP tools? | Three more: `dock_ask`, `dock_answer`, and `dock_withdraw`. The rule in `AGENTS.md` that fixes five tools is updated in the same change | An approval is not a layout a caller sets and forgets. It has an identity and an outcome the caller must read back |
| 10. One secret, two uses | One secret. A page's signed text begins `inkslate 3` and a press's begins `press 1` | The first line makes the two messages different by construction. Derived keys would cost the app a second HMAC and more code |
| 11. Freshness | Each page with buttons has a random identity. A press names it, and the host accepts only the active one | A replayed old page can be drawn, and pressing it does nothing |
| 12. How does the tag travel? | As the last line of the description | A description is at most 1,024 bytes, so one HMAC over one buffer covers it. No sidecar and no response header |
| 13. More routes? | No. The page rides on the screen route, and the answer to a press carries the next page | The constitution allows one action route, and this uses exactly one |

Other decisions:

| Subject | Decision | Why |
|---|---|---|
| A second token? | No. The pull token gates the route and the signature authorizes the press. [Spec 002](../002-live-dock/spec.md)'s FR-008 asked for an action token, and is amended | The signature already proves who pressed. A second bearer adds a line to the card and bytes to the app, and stops nothing the signature does not |
| Which pages are tagged | Every page served to a reader that has a secret | A decided page has no buttons. Untagged, someone on the Wi-Fi could show the owner a decision the host never made |
| Where the approval lives | In the host's data directory, one file per device, beside the frame slot. `inkslate-core` holds the model, `inkslate-server` the state changes | The same pattern as the playlist |
| What the reader shows while one is pending | The approval is on top: it takes the screen and the sleep frame. Layouts, images, and playlist steps are still accepted and stored underneath, and show again once it is no longer pending | Refusing them would break every other caller and the playlist for as long as the owner does not answer. The host already stores the layout and its frame, so "on top" is a choice made when serving |
| After the answer | The decided page is the answer to the press. The next fetch, and the next sleep, show what is underneath | The owner sees the decision once, where they pressed. Nothing has to be cleared by hand |
| A time limit | Every approval has one: 15 minutes unless the caller says otherwise, 24 hours at most. Past it the outcome is `expired`. The host checks the time when the approval is read, served, or pressed, and runs no timer for it | The reader cannot be told one is waiting, so an unanswered approval must end by itself |
| The outcome's shape | The approval's id, its state (pending, approved, rejected, withdrawn, or expired), and the time it reached it | The agent needs no more |
| Tag over the answer time | The tag covers the `now` line too, so it is computed when the page is served | A page cannot be replayed with a later time on it |
| Two taps | In the app: the first tap arms and relabels the button `Tap again`, any other input disarms | FR-009. The host never sees the first tap |
| Keys | Up and Down move the focus between the buttons, and Confirm presses the one in focus. With no button on the screen, Confirm asks the host again as today | FR-013, with what every board has |
| Secrets at rest | The host stores the action secret as it stores the pull token, in the devices file, which it writes for the owner only where the system allows. Its type prints nothing in `Debug` | The host must compute the HMAC, so it cannot keep a hash alone |
| Pill and button | `button` is a new component. The `fill` pill stays a label | A control must not look like a status |

## What is measured and what is assumed

Measured, in a throwaway build on 2026-12-21, sized and not run:

- The app with a button, a two-tap confirm, and an HMAC-SHA256 signed POST asked for 56,240 bytes of 61,440. The app today asks for 50,816.

Checked on 2026-12-21 by tasks T122 to T127, before anything was built:

| Assumption | Result |
|---|---|
| Verifying a tag fits | Sized, not run. Adding verification of a page's tag to the throwaway build cost 272 bytes: 54,864 to 55,136. That build also draws its digits by hand, which is unproven, so the honest figure for this plan is about 56,500 of 61,440. Version 3's new lines and the corner's new states are not in it. The heap peak was not measured, because that build's test run hangs. T151 measures the real app |
| The `hash` call takes a whole page | From the firmware's source: it hashes the bytes it is given and sets no limit of its own. The app must hold the page and a 64-byte block in one buffer, about 1,100 bytes of heap for a moment |
| A request gives up by itself | From the firmware's source: each socket step waits up to 60 seconds. Input is dropped meanwhile, except Back, which cancels. On the reader on 2026-12-21, a stopped host behind a running Funnel answered at once and the app said `No host` in a few seconds. A host that is off entirely was not timed |
| Keys move between buttons | Yes, run on 2026-12-22 on the X3 firmware in the emulator: Down and Up moved the focus, and Confirm twice sent the press. The toolkit's change log says keys reach every control. It also says a focused control is filled with light gray, which prints as solid ink on the X4 Pro's panel, so the focused button must be looked at on a reader, and the toolkit's ring style is the fallback |
| A walk can cover a press | Yes. The test runner answers a request from the fixture at its address whatever the method, as the runtime's own network test does with a POST. The answer is fixed for each address, so one walk can press once |
| The emulator reaches this machine | Yes. With `http://10.0.2.2:8788/d/{device_id}` in the settings file, the app on the real X4 Pro firmware in the emulator fetched and drew the host's page. The app accepts a plain `http` address. The settings file is staged by calling the emulator directly, because `dsn run` rebuilds the app's folder |

Built on 2026-12-21, the app asks for 58,432 of 61,440 bytes: code 48,252, a heap of 5,120 with a peak of 4,064, and a stack of 2,304 with a peak of 1,860. That is 7,616 more than before this feature, and about 1,800 more than the checks estimated, most of it the toolkit's button and focus. 3,008 bytes are left. The stack peak is lower than before, because a page is now read after the request that fetched it has returned.

On 2026-12-22, with buttons of the app's own at 88 px, it asks for 59,488, and 1,952 are left. Later that day the app was made smaller with no change to a screen: it asks for 56,768, and 4,672 are left.

Nothing failed. One thing stays open: how a focused button looks on the panel.

If the app comes out over 61,440 bytes, things leave in this order: the 1-bit picture fallback's message screen folds into the other problem screens, then `Reject` loses its second tap, then the owner is asked.

## What the owner should know before approving

The reader cannot be told that an approval is waiting. It asks the host when the app is opened or tapped, and when it goes to sleep. Nothing in this plan changes that, because the runtime has no timer. An approval is answered when the owner next looks at the dock, or it expires.

## Constitution check

Constitution 1.7.1.

| Principle | Compliance |
|---|---|
| I. E-ink physics | Still pages. A press changes the corner, then the page once |
| II. Thin device, smart host | The host chooses the page, its buttons, and every state. The app refuses a version it does not know |
| III. Remote-first | One action route, on the pull listener, gated by the pull token and rate-limited. A press is signed and carries a counter. A page is verified before a button is enabled. The secret is never in a URL or on the wire. Secret management stays on the CLI |
| IV. Upstream hygiene | A `/plugins/` app. No fork |
| V. Spec-driven | This plan follows its spec and precedes its tasks |
| VI. Device profiles and devices | Tools take an optional `device_id`. Sleep frames render per profile and orientation |

**Gate:** Pass. The constitution names no list of MCP tools. The list is a rule in `AGENTS.md` and the MVP spec, and this plan changes both in the open.

## Order of work

1. **A0, checks.** Answer the assumptions above in a throwaway build and in the emulator. Stop and report if one fails.
2. **A1, the model.** The action secret and the approval in `inkslate-core`, with the CLI commands.
3. **A2, the page.** Description version 3 on the host, with the tag on every page, and the `WAITING` sleep frame.
4. **A3, the route.** The action route and its refusals.
5. **A4, the tools.** The three MCP tools and their CLI twins.
6. **A5, the app.** Version 3, the tag, buttons, two taps, the press, and the corner's new states.
7. **A6, the loop.** The emulator against the local host, then the reader.
8. **A7, documents.**

A1 to A4 are host work and do not touch the app. A5 needs A2's contract only, so it can run beside A3 and A4.

## Contracts

- [Pages with buttons, and presses](./contracts/actions.md).
