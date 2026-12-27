# Decisions

This note records why inkslate is shaped the way it is. The system design lives in [`architecture.md`](architecture.md). Phasing and milestones live in [`../ROADMAP.md`](../ROADMAP.md). Binding rules live in the [constitution](../.specify/memory/constitution.md).

## Why Phases 0–1 ship first

The host renderer, dithering pipeline, `DeviceProfile` / `Device` registry, and Tailnet MCP/CLI surface are the core of inkslate. Shipping them first against stock CrossPoint stable lets contributors build and use the AI-to-e-ink workflow on every CrossPoint device, without gating progress on a firmware fork or upstream PR [#4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559).

Phase 0 and Phase 1 need no firmware changes on current stable CrossPoint. SD-card plugins, the CUSTOM sleep screen, the on-device HTTP server, and grayscale BMP display are already in stable releases. A CrossPoint SD plugin downloads a panel-sized BMP at sleep, and a token-gated Tailscale Funnel endpoint serves that frame from anywhere.

The reader stays a thin display client. Rendering, dithering, playlists, and control logic live on the host. That split is what lets ESP32-C3 readers without PSRAM show the same dock frames as S3 boards. Phase 2 adds one exception, described under [Why Phase 2 uses Free-Ink/dessen](#why-phase-2-uses-free-inkdessen).

## Why Phases 0–1 use sleep-screen snapshots

Stock CrossPoint stable can download `/sleep.bmp` at `sleep.enter` and show it as the CUSTOM sleep screen. That path works on every current CrossPoint target without a new firmware activity.

Those frames are snapshots. Widget and status frames carry one stamp, `MMM DD · HH:MM`, and never a ticking clock or a live countdown. The stamp is the payload age, not the render time, so a playlist tick that re-renders old data cannot make it look fresh. Artwork frames omit the stamp so the image stays uncaptioned. The per-layout rules are in [`ui-ux-mockup.md`](frame-layouts-mvp.md#modes).

Upstream `docs/plugin-events.md` and `src/main.cpp` document that the sleep-entry drain runs before the sleep screen renders, and CUSTOM sleep reads `/sleep.bmp` first. The fetched image appears on that same sleep. Step 0 confirms that on hardware.

## Why Funnel is on HTTPS 443

The device pull is published with Tailscale Funnel on HTTPS 443, so guest and corporate Wi-Fi networks that allow only outbound 443 can still reach the reader.

The exact commands are in the [plan](../specs/001-smart-dock-mvp/plan.md#private-host-bind).

MCP and the admin API stay private on the tailnet with `tailscale serve` on HTTPS 8443. Serve and Funnel use different HTTPS ports and different local listeners, so Funnel cannot route to MCP endpoints. The pull URL is `/d/{device_id}/frame.bmp`. The pull token travels in an `Authorization: Bearer` header, not in the path, so it stays out of access logs, proxy logs, and anything else that records request URLs. The stock plugin `download` handler supports headers.

Phase 2 keeps that Funnel pull. The current `dessen` ABI has no Tailnet client, so Phase 2 does not fork CrossPoint to put the reader on the tailnet.

## Device model

A `DeviceProfile` describes a hardware model. A registered `Device` is one reader: `device_id`, `profile_id`, `panel_variant`, optional `gray_levels` override, `orientation`, `is_primary`, pull token, and frame slot. Exactly one registered device is primary. Tools accept an optional `device_id` and default to that primary device.

Layouts, the renderer, and the HTTP/MCP APIs resolve the target device. They do not hardcode a single board or a single pixel size. The Xteink X4 Pro is one reference profile. X4 Pro units may probe `SSD1677`, `UC8179`, or `UC8279`. The default reference preset is `SSD1677`. Dithering uses `Device.gray_levels` when set, otherwise the perceptual table keyed by `profile_id` and `panel_variant`. The served BMP uses the native palette `0/85/170/255`.

`T009` scaffolds all 11 current CrossPoint targets as starter profiles marked `upstream-documented`. A profile becomes `hardware-verified` only after real physical-device testing in Step 0. Field notes can still say a value needs confirmation.

## Why Phase 2 uses Free-Ink/dessen

Phase 2 upgrades delivery from sleep-screen snapshots to a live dock. [`Free-Ink/dessen`](https://github.com/Free-Ink/dessen) is the preferred Free-Ink sandboxed RISC-V app runtime for CrossPoint Reader. The name is the project name. If `dessen` stalls, PR #4559 remains unmerged, or the runtime cannot expose the required syscalls, a documented firmware-fork fallback may be chosen through an ADR. Phase 2 cannot close without a working live dock. An upstream proposal is a milestone, not a substitute for that dock.

Apps compile to `.bin` files in `/plugins/` and run without an inkslate firmware fork. They can be written in Rust with [XPUI](https://github.com/XPUI-Framework/xpui-framework), in C, or in Zig. Build and install them with [`dsn`](https://github.com/Free-Ink/dessen-cli). Reference apps live in [Free-Ink/dessen-apps](https://github.com/Free-Ink/dessen-apps).

CrossPoint merged the integration into its `develop` branch on 2026-12-25 ([PR #4559](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559)). No stable release includes it yet: 2.1.0 does not. The runtime is pre-release v0.2.0. Until that runtime lands in a stable release, Phase 2 may use a newer CrossPoint build that includes it. Phases 0–1 stay on stable.

An app built for every board gets 64 KB, of which `dsn` lets it ask for 61,440 bytes. The firmware gives an app up to 128 KB on a board without PSRAM and up to 4 MB on one with it. `dsn` lets an app go past 64 KB only when it declares `requires` `psram`, and such an app installs on no ESP32-C3 reader. The dock app is built for every board. The sources are in [`research/2026-12-27-x4pro-dual-boot.md`](research/2026-12-27-x4pro-dual-boot.md#6-dessen-app-size-and-ram). The dock app joins Wi-Fi, downloads the frame over HTTPS, draws it, and returns to the reader. It may draw lightweight live tick overlays, such as clock digits or an active countdown, on top of a host-rendered frame.

A prototype on an Xteink X4 Pro showed what a full frame costs inside the app sandbox: seconds to draw, every gray printed as solid ink, edges lost to the app's smaller drawing area, and no way to mark a button. So in Phase 2 the app may also lay out and draw a screen the host describes from a fixed component vocabulary. The host still chooses the content, and pictures are still rendered, dithered, and encoded on the host. The measurements and the proposed vocabulary are in [`specs/002-live-dock/spec.md`](../specs/002-live-dock/spec.md).

The three Phase 2 questions asked here have first answers, recorded with their evidence in the spec:

1. `dessen` has no timer wake or timed event. `wait_event` returns only input. The call would have to be proposed in `abi/freeink.api`.
2. On an X4 Pro, a frame's gray planes print as solid ink. Whether text and fills drawn by the app show true gray is not yet tested.
3. An open, idle app does not hold off auto-sleep.

## Where the reader app lives

The Phase 2 reader app lives in this repository, in `apps/dock/`, outside the host Cargo workspace.

The app and the host are two sides of one contract, the screen description. One repository keeps the format, the host that writes it, and the app that reads it in the same change and the same review. The app builds for another target with another toolchain, so the root `Cargo.toml` excludes its folder and the host's four checks do not build it. It has its own checks, listed in the Phase 2 plan.

Two spikes were built outside this repository before the decision. They are evidence for the spec, not the implementation.

The app is GPL-3.0-only, as the repository is. Its dependencies were read on 2026-12-21 at the commits the spikes used:

| Dependency | Licence | May a GPL-3.0-only app link it |
| --- | --- | --- |
| `xpui` (`bbf706e`) | MIT, with a `LICENSE` file | Yes |
| `xpui-dessen` (`bd89782`) | MIT, with a `LICENSE` file | Yes |
| `xpui-chrome` (`7dc085b`) | MIT, with a `LICENSE` file | Yes |
| `dessen` Rust SDK (`0d9a4f0`) | MIT in the crate's `Cargo.toml`. The repository has no licence file | Yes, on the crate's declaration. A licence file upstream would settle it |

## One design, two faces

On 2026-12-21 the dock app drew all four layouts on an X4 Pro. It was quick, and it looked nothing like the sleep frames. Three facts decided what to do about that.

- **The app cannot match the frames.** Its toolkit has three fixed faces, no grays, and no way to load a font. The app has a few hundred bytes of memory to spare. On the reader the title face drew at body size.
- **The host can match the app.** It draws with its own fonts and shapes, so it can draw anything the toolkit can.
- **Neither face changes by itself.** The app redraws only when it is touched, and an idle app sleeps after ten minutes. A sleep frame changes only when the reader sleeps again.

So there is one design, made of what the app can draw, and both renderers draw it. The sleep frame stays, because it is what a docked reader shows most of the day and the only path for a reader that cannot run the app. It becomes a still of the same screen: dated, without controls, and worded so that it stays true.

The design gets its hierarchy from an inverted band, large seven-segment digits, bold, and one outlined card, because type size is not available. It shows an end time and never a countdown, because nothing on either face ticks. The app answers every tap in the corner of the band, because a tap that found nothing new looked like a dead screen.

The requirements are in [spec 003](../specs/003-one-design/spec.md), the design in [`ui-ux-mockup.md`](ui-ux-mockup.md), and the layouts it replaced in [`frame-layouts-mvp.md`](frame-layouts-mvp.md). Grays stay only in pictures: the owner chose on 2026-12-21 to draw everything else on the sleep frame in ink and paper, so the two faces match. Dropping the sleep frame was considered and rejected for the two reasons above.

## TLS trade-off

Plugin downloads go through `src/util/PluginHttp.cpp`. That client calls `setInsecure()` because no CA bundle ships. Phase 1 relies on unverified HTTPS plus a high-entropy bearer token. An on-path attacker on untrusted Wi-Fi could intercept the pull token or substitute the BMP. The pull stays read-only, scoped to one device, and revocable. Frames stay free of secrets.

Phase 2 does not assume TLS becomes verified. A `dessen` app can add frame integrity verification, for example HMAC-SHA256 of the frame payload with a shared secret, using `dessen` crypto APIs. That check is required on any page that offers actions, as described under the action channel below.

## Control surface

MCP tools are `dock_set_layout`, `dock_set_image`, `dock_playlist`, `dock_status`, and `dock_list_devices`, and since [spec 004](../specs/004-agent-approvals/spec.md) `dock_ask`, `dock_answer`, and `dock_withdraw`, since [spec 005](../specs/005-frame-deck/spec.md) `dock_deck`, and since [spec 006](../specs/006-macropad/spec.md) `dock_macropad`. Device, token, action, and action-secret management stays on the operator CLI: `inkslate device add|list|set-primary|remove|rotate-token` and `inkslate device actions enable|rotate|disable`, and `inkslate action add|list|remove`. An MCP agent on the tailnet cannot rotate a pull token, delete a device, turn a reader's buttons on, add or read a command that a key runs, or read a secret into agent context.

Approvals got three tools of their own because an agent has to read the outcome back, and none of the five returns one. An agent can ask and withdraw. It must name the approval it means by id, because two agents can use one reader, and one must not read the other's `approved`. It cannot answer: only a press signed by the reader does that.

A playlist advances when the daemon’s host-side scheduler tick renders the next item into the device frame slot. The reader `GET /d/{device_id}/frame.bmp` stays read-only and idempotent.

## Gray levels and cover filter

CrossPoint 2.1.0 `SleepActivity.cpp` draws `/sleep.bmp` directly only when the BMP matches the sleep screen size and `Bitmap.cpp` reports a native palette. A 1-bit or 2-bit BMP is always native, whatever its palette says, and each pixel maps to a panel level by palette luminance divided by 64. A 4-bit or 8-bit indexed BMP is native only when every palette entry is within ±21 of `0/85/170/255`. Driver levels such as `0/89/204/255` are wrong in both cases. In a 2-bit file, 204 lands on the white level, so light gray is lost. In a 4-bit or 8-bit file they fail the tolerance test, so the firmware scales and re-dithers into a `/.crosspoint/` cache file. Palette order matters too: index 0 is `0`, 1 is `85`, 2 is `170`, and 3 is `255`. The firmware’s direct row copy applies only to that identity order.

The wire contract is therefore a 2-bit BMP, or an indexed BMP with palette `0/85/170/255`, at the exact sleep-screen size. A 480×800 2-bit frame is about 96 KB. Default dithering levels come from the Free-Ink SDK table, which records each measured controller’s hardcoded `display.imageGrayLevels()` values. A per-unit `Device.gray_levels` override comes from photographing the four-band gray chart and running `tools/gray-levels/gray_levels.py`, as described in `freeink-sdk` `docs/measuring-gray-levels.md`. The host uses those levels while dithering. It does not emit them as the BMP palette.

Each profile records `sleep_screen_size`. `Device.orientation` is `portrait`, `landscape-cw`, or `landscape-ccw`. The host rotates 90° only when that logical orientation differs from `sleep_screen_size`, and the direction follows the orientation enum. Step 0 checks that path on natively landscape boards such as Sticky, Picco, and Waveshare.

Device setup sets **Sleep Screen Cover Filter** to **None**.

## Host stack and simulators

The host stack is Rust. One self-contained binary covers macOS, Linux, Raspberry Pi, and Windows, and it matches the Rust tooling already used by `Free-Ink/dessen-apps` and `dessen-cli`. The crate choices are in the [plan](../specs/001-smart-dock-mvp/plan.md#host-stack). `T010` scaffolds the workspace before the device CLI and M2.

Step 0 uses the SDK palette table for the probed controller, and a gray-chart photo measured with `gray_levels.py` when a unit needs its own `Device.gray_levels` override. It also tests a 2-bit BMP on hardware to confirm the fast path.

[`crosspoint-reader/crosspoint-simulator`](https://github.com/crosspoint-reader/crosspoint-simulator) and [`serialx/eink-qemu`](https://github.com/serialx/eink-qemu) verify C3 rendering, layout, and BMP compatibility locally. Wi-Fi pull is verified on real hardware, or in QEMU only when host networking is enabled. A simulator run does not mark a profile `hardware-verified`.

## Target firmware and host

- Firmware: [CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader) (latest stable release forward) on [Free-Ink SDK](https://github.com/Free-Ink/freeink-sdk).
- Phase 2 device runtime: preferred `Free-Ink/dessen`. A firmware-fork fallback is allowed only through an ADR in `docs/adr/NNNN-<slug>.md` with Context, Decision, and Consequences.
- Host networking: Tailscale Funnel on HTTPS 443 for the public BMP pull, and `serve` on HTTPS 8443 for private MCP/CLI.
- Reference profile for early bring-up: Xteink X4 Pro, default panel preset SSD1677. Details are in [`hardware-and-firmware.md`](hardware-and-firmware.md).

## Interactive dock primitives

Phase 1 stays a set of host-rendered snapshots. The layouts already specified cover a daily brief, a desk sign, agent status, and reference cards when the caller supplies those payloads. Phase 2 does not add a pile of one-off device apps. It adds two primitives.

**Local Frame Deck (Phase 2A).** The host sends a short read-only deck. The reader flips its pages locally. There is no write channel on this path. [Spec 005](../specs/005-frame-deck/spec.md) decided on 2026-12-22 that the pages are described screens, not pictures: one takes 1 KB where a picture takes 48 KB, and the app draws them already. They are flipped with keys and swipes, without buttons on the screen, and a tap returns to the first page and asks the host. The deck rides on the screen route, so the public listener keeps three routes. Both sides are built. A page's name holds up to 8 characters: a few very wide ones, such as `WWWWWWWW`, cut the time in the corner when the host is away, and a limit of 6 would have refused `RELEASES` for it.

**Declarative Macropad (Phase 2B).** The host renders one grid of labeled, stateful keys. That grid is the interactive surface for Agent Approvals, media control, task triage, home or lab toggles, meeting replies, and habit check-ins. Agent Approvals is the first page to ship: a pending decision with Approve, Show Diff, and Reject.

[Spec 006](../specs/006-macropad/spec.md) decided on 2026-12-22 how a key does something. A press may run a command on the host, because presses that are only recorded do nothing while no agent runs. Only the operator adds a command, on the CLI: an agent that could name one would turn a tailnet tool into a shell. Two taps are the default, and the operator may choose one for a harmless action. A security review before the merge showed that a press held back on the network could run days later, so a macropad's page expires, which an approval did already.

[Spec 007](../specs/007-now-playing/spec.md) decided on 2026-12-22 that the transport buttons of Now Playing are those same actions, named by each payload, and not a player the host knows. The host stays free of player APIs. The middle key has one fixed label, because a label that follows the payload would let an agent rename what a key says it does. The cover's identity is inside its file, so the page and the picture on the card cannot disagree about which cover it is.

**Hardened action channel.** Built by [spec 004](../specs/004-agent-approvals/spec.md). The frame GET stays read-only. Presses go to `POST /d/{device_id}/action`, behind the pull token. The host honors only the actions of the reader's active page and returns `403` for anything else. Each press carries an HMAC-SHA256 signature, the identity of its page, and a counter, so a captured POST cannot be replayed. The signing key is a per-device `action_secret`. It is provisioned on the SD card and is never sent over the network.

The design first had a separate `action_token` for the route. It was dropped on 2026-12-21: the signature already proves who pressed, so a second bearer token added a line to the card and bytes to an app with few to spare, and stopped nothing the signature does not. The pull token gates and rate-limits the route.

The counter lives on the host and travels in the signed page, not on the card. A reader that is reset or re-flashed therefore needs no repair, and the host is the only place that has to remember.

A signed press is only as trustworthy as the prompt the reader showed. Frames arrive over unverified HTTPS, so an on-path attacker could swap the picture and leave the action ids intact. Every page the host serves to a reader with a secret therefore carries an HMAC-SHA256 tag under the same `action_secret`, with buttons or without: a page that only says `APPROVED` is as worth forging as one that asks. The app verifies that tag before it enables a button. A page that fails the check is drawn with dead buttons and says it was not verified. A press takes two taps, and the app shows no decision until the host has answered.

**An approval sits on top, and ends by itself.** A pending approval takes the screen and the sleep frame, and layouts, images, and playlist steps are still accepted underneath. Refusing them would have broken every other caller for as long as the owner did not answer. Every approval has a time limit, 15 minutes by default, because the reader cannot be told one is waiting: the app has no timer, so the owner sees a request only when they next look at the dock. An agent that asks must be ready for `expired`.

The honest limits stay in the design. A press takes about 0.5–3 seconds to settle on e-ink over Wi-Fi. That fits approvals and toggles. It does not fit push-to-talk. `dessen` is not a USB or Bluetooth keyboard, so workstation keystrokes need a small optional tailnet helper. Signed frames stop tampering. They do not stop an observer on untrusted Wi-Fi from reading the image, so private previews belong on trusted networks.

## Adding a profile or layout

inkslate grows by adding profiles and layouts, without forking the renderer for each board.

**New device profile.** Add a `DeviceProfile` with `id`, `name`, `mcu`, `has_psram`, `width`, `height`, `orientations`, `panel_controllers`, `inputs`, `has_frontlight`, `has_rtc`, `power_detect`, and `verification_status`. Start it as `upstream-documented`. Mark it `hardware-verified` only after physical-device testing. Register each reader as a `Device` with `device_id`, `profile_id`, `panel_variant`, optional `gray_levels`, `orientation`, `is_primary`, and `pull_token`. Update [`hardware-and-firmware.md`](hardware-and-firmware.md) in the same change.

**New widget layout.** Author a layout that reads `width`, `height`, `orientation`, and `inputs` from the active profile. Templates reflow for the matrix sizes, including 480×800, 800×480, 528×792, 552×768, and 768×552. Button-only devices use physical keys. Touch devices may add tap targets. Preview the result in [`ui-ux-mockup.md`](ui-ux-mockup.md) and [`mockup/index.html`](mockup/index.html). A new layout follows the design in [spec 003](../specs/003-one-design/spec.md) once that spec is planned.

Open a spec under `specs/NNN-<slug>/` before implementing a new capability.
