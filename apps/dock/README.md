# inkslate dock

The reader side of [inkslate](../../README.md)'s live dock: a
[dessen](https://github.com/Free-Ink/dessen) app, built with
[xpui](https://github.com/XPUI-Framework/xpui-framework).

It is outside the host's Cargo workspace, because it builds for RV32IM with
its own toolchain. The plans are in
[`specs/002-live-dock/plan.md`](../../specs/002-live-dock/plan.md), for buttons in
[`specs/004-agent-approvals/plan.md`](../../specs/004-agent-approvals/plan.md), and for
the macropad in [`specs/006-macropad/plan.md`](../../specs/006-macropad/plan.md).

## Settings

A file named `dock` in the app's folder on the card, `/plugins/inkslate-dock/dock`:

```text
https://host/d/{device_id}
{pull_token}
{action_secret}
```

Line 1 is this reader's address on the host, without a trailing path. The app adds `/screen`, `/frame.bmp`, and `/action`. Line 2 is the reader's pull token. Keep the file out of git.

Line 3 is optional. It is the reader's action secret, 64 hex digits, which turns its buttons on. The host makes it and prints it once:

```bash
inkslate device actions enable <device_id>
```

Without it the app works as before and no button takes a tap. `inkslate device actions rotate` replaces the secret, and the buttons stay off until the new one is on the card.

## What it shows

- The screen the host describes for the reader's current layout, at most 1,024 bytes of [description](../../specs/003-one-design/contracts/screen-description.md), in [version 3](../../specs/004-agent-approvals/contracts/actions.md), or [version 4](../../specs/006-macropad/contracts/macropad.md) for a [macropad](#the-macropad) or a page with keys, or [version 5](../../specs/007-now-playing/contracts/now-playing.md) for [Now Playing](#now-playing) with a cover.
- An approval an agent asked for, while one is pending, with `Reject` and `Approve`.
- When the host has a picture instead, the frame, if it is 1-bit (`--mode mono1`). A picture in grays is not drawn; the sleep screen still shows it.
- The last screen it read, at once on start, before it asks the host.
- The pages of the host's [deck](#the-deck), when one is set.

A tap, or Confirm, asks the host again. If the host does not answer, what is shown stays and the corner says `No host`. A picture has no corner, so the bar is drawn over its top until the host answers.

### The deck

A deck is up to eight more pages behind the host's screen, by [its contract](../../specs/005-frame-deck/contracts/deck.md). The band counts them: `FOCUS 1/4` is the host's screen, and `CI 2/4` the first page of the deck.

| To | Keys | Touch |
|---|---|---|
| Show the next page | Next | Swipe up |
| Show the page before | Previous | Swipe down |
| Go back to the first page and ask the host | Confirm | Tap |

After the last page comes the first. A swipe right is the firmware's Back, and leaves the app.

- The app asks for the deck each time the host has answered it with a screen, and keeps it on the card. Turning a page sends nothing, so it works with the host away. A deck that does not arrive whole leaves the one from before.
- The corner says when a page was last set, such as `as of Dec 21, 13:42`, or `No host, Dec 21, 13:42` while the host is away. The first page's date is kept on the card with it.
- While a question has live buttons, keys and swipes stay with it, no page turns, and no deck is asked for.
- A button on a page of the deck takes no tap, even if the page's tag verifies. A page the app cannot read is passed over.

### The macropad

A macropad is one to six keys in place of the layout, by [its contract](../../specs/006-macropad/contracts/macropad.md). A key shows its label and its last state, and is solid while that state is `ON`. A press is signed as a [button's](#buttons) is.

| To | Keys | Touch |
|---|---|---|
| Move between keys | Left, Right | |
| Press a key | Confirm | Tap |
| Turn the deck's pages | Up, Down | Swipe up or down |
| Ask the host | Up or Down, without a deck | Tap beside the keys |

- A key takes one tap or two, as the operator chose for its action. One that takes two reads `Tap again` after the first.
- While a press is out, its key and the corner read `Sending...`. The corner says `No answer` when none came: the command may have run.
- A macropad's page is good for a few minutes. A press for one that expired is refused, and the app sends it once more for the new page by itself, if the host's counter shows it was never taken and the key is still the same.
- For three seconds after a press ends, the key that was pressed takes two taps. Other keys keep theirs. The firmware keeps the second half of a double tap while the press is out and gives it to the next page, where it would press again. It is counted by the reader's clock, so on a reader whose clock does not run it holds until another key is pressed or the app is opened again.
- On a page that does not verify, that came from the card, or that is in the deck, the keys take no tap, and are drawn as dead buttons are.

### Now Playing

The track's cover, its texts, and up to three keys, by [its contract](../../specs/007-now-playing/contracts/now-playing.md). The keys are used as a [macropad's](#the-macropad) are.

- The app keeps one cover on the card. It asks for one only when the page names another, so a pause downloads nothing.
- A cover that is not this page's is not drawn. Its place stays empty, and the keys work.
- For a page that does not verify, no cover is asked for.

### Buttons

A reader with an action secret checks the tag on every page the host serves. A page that fails says `Not verified` in the corner, and its buttons take no tap: each is the same capsule in a dotted grey outline, with no fill.

A button takes two taps. The first arms it and its label reads `Tap again`. The second sends the press, signed with the secret; until the host answers, the pressed button reads `Sending...` and both are drawn disabled the same way. Any other tap disarms it. With keys alone, Next and Prev move between buttons and Confirm taps the one in focus. If the host does not take the press, the corner says `Not sent` and the page keeps its buttons.

The reader is not told when an approval is waiting. It finds out when the app is opened or tapped, or when the reader goes to sleep, where the sleep frame says `WAITING`.

## Tools

Three things are needed, none of them in this repository.

| Tool | For | Where it comes from |
|---|---|---|
| `dsn`, the [Dessen CLI](https://github.com/Free-Ink/dessen-cli) | Building, checking, and testing the app | Its [install script](https://github.com/Free-Ink/dessen-cli#install), or `cargo binstall --git https://github.com/Free-Ink/dessen-cli dessen-cli`, on Linux and macOS |
| [eink-qemu](https://github.com/serialx/eink-qemu) | Running the app on a reader's real firmware, without a reader | Its release archives: the command-line tool, and one emulator per chip |
| A CrossPoint firmware with dessen | The emulator, and a reader | The CI of the [`feat/dessen-apps`](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) branch. No stable release has dessen yet |

The Rust toolchain and its RV32IM target are pinned by `rust-toolchain.toml`, so `rustup` installs them on the first build.

### dsn on Windows

`dsn` has no Windows release. Until its Windows support is upstream, build it from the `windows-support` branch of [this fork](https://github.com/breferrari/dessen-cli/tree/windows-support):

```bash
git clone -b windows-support https://github.com/breferrari/dessen-cli
cd dessen-cli
OPENSSL_DIR=<an OpenSSL install> cargo build --no-default-features
```

The `dsn.exe` it builds needs that OpenSSL's `bin` folder, and an SDL3 library, on the `PATH` when it runs. A Miniconda `Library` folder supplies both.

### The emulator

On macOS (Apple silicon), the desktop app is enough: copy `eink-qemu.app` from the release's `.dmg` into `/Applications`. It holds both emulators and the command-line tool, and `dsn` finds it there. To call `eink-qemu` yourself, put it on your `PATH`:

```bash
ln -s /Applications/eink-qemu.app/Contents/MacOS/eink-qemu ~/.local/bin/
```

Elsewhere, or without the desktop app, download the release archives for your system and unpack them into one folder: `eink-qemu-cli`, `eink-qemu-xtensa-softmmu` for the ESP32-S3 readers (X4 Pro, Picco), and `eink-qemu-riscv32-softmmu` for the ESP32-C3 ones (X3, X4). Then tell `dsn` where it is, once:

```bash
dsn config set --global emulator <folder>/bin/eink-qemu
```

### The firmware

The CI of the [firmware's pull request](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) builds one for each board, so there is nothing to compile. Take a run that passed, and tell `dsn` where the file is:

```bash
gh run list -R crosspoint-reader/crosspoint-reader --branch feat/dessen-apps --workflow ci.yml
gh run download <run> -R crosspoint-reader/crosspoint-reader -n firmware-x4pro.bin -D <folder>/x4pro
dsn config set --global firmware.x4pro <folder>/x4pro/firmware.bin
```

`firmware.bin` is the X3 and X4 build, and `firmware-picco.bin` the Picco's. GitHub deletes these files after 90 days. `dsn` also takes a PlatformIO build folder, `.pio/build/<env>/`. Keep firmware builds out of git. `dsn doctor` lists what it found.

## Run it without a reader

From this folder:

```bash
dsn run --board x4pro                                         # a window, or --web for a browser page
dsn run --board x4pro --headless ready wait-quiet:3 shot:open  # no window: steps, then screenshots
```

`dsn run` builds the app, puts it on a blank card, boots the firmware, and opens the app. A headless run writes `build/emulator/<time>-<board>/`, with `shots/`, `log.txt`, and `report.html`. `eink-qemu steps` lists the steps, among them `press:KEY`, `touch:X,Y`, and `swipe:DIR`.

The card is blank, so the app shows its No Host Set screen until a [settings file](#settings) is on it. Unlike `dsn test`, this draws with the firmware's own fonts and margins.

### Against a host on the same machine

`dsn run` rebuilds the app's folder, so a settings file is staged by calling the emulator directly. The emulated reader reaches the machine it runs on at `10.0.2.2`, and the app accepts a plain `http` address:

```bash
dsn build
mkdir -p stage && cp -r build/plugin/inkslate-dock stage/
printf 'http://10.0.2.2:8788/d/<device_id>\n<pull_token>\n<action_secret>\n' > stage/inkslate-dock/dock
inkslate serve &
eink-qemu run <firmware> --machine x4pro --wifi --out out \
  --put stage/inkslate-dock=/plugins --put build/emulator/card/.crosspoint=/ \
  ready wait-quiet:4 shot:page touch:355,740 wait-quiet:3 touch:355,740 wait-quiet:6 shot:answer
```

`build/emulator/card/.crosspoint` is there after one `dsn run`. Use a host data directory made for the test (`INKSLATE_DATA_DIR`), keep `stage/` out of git, and stop the host afterwards.

### In a window

Add `--gui --sleep on` to that `eink-qemu run`, and end the steps at `ready`, for a window where a click is a tap. It needs eink-qemu's desktop app, which is a separate download from the same release (an installer on Windows), and `EINK_QEMU_DESKTOP` set to its executable when it is not found. On Windows the installer also adds a service for bridged Wi-Fi, `eink-qemu-bridge`, that starts with the machine. NAT, the default, does not use it.

`dsn run --web` is no use against a host. The browser emulator has no network of its own: it turns the reader's requests into the browser's, takes GET and HEAD only, and cannot reach `10.0.2.2`. The app opens there and says the host was not reached. It also takes no card over 2 GiB, which the smallest card `eink-qemu sd new` makes is.

### As the reader has it

The card's `/.crosspoint/settings.json` decides what boots. `dsn run` writes `customHomeApp: /plugins/inkslate-dock/app.bin`, so the app is the Home screen and nothing else shows. With only `pluginsEnabled: 1`, CrossPoint's own Home shows and the app opens from Plugins, as on a reader.

To try the sleep frame too, put `plugins/inkslate/` from this repository on the card with a `config.json` whose `server` is `http://10.0.2.2:8788`, and add `sleepScreen: 2`, `sleepScreenCoverFilter: 0`, and `quickResumeSleepScreen: 0` to the settings. `press:power:1200` puts the emulated reader to sleep.

## Checks

From this folder, before a commit that changes it:

```bash
cargo fmt --check
dsn check
dsn test
```

`dsn` is the [Dessen CLI](https://github.com/Free-Ink/dessen-cli). See [Tools](#tools). `dsn check` reads the image already built, so run `dsn build` first.

The pages under `tests/fixtures/net/` were served by a real host, except the ones two scripts write by the contracts. [`tests/fixtures/deck.py`](tests/fixtures/deck.py) writes the deck's, the macropad's, and the one of 1,024 bytes. [`tests/fixtures/playing.py`](tests/fixtures/playing.py) writes Now Playing's, with its covers. They need no host, and write the same bytes each time:

```bash
python tests/fixtures/deck.py tests/fixtures
python tests/fixtures/playing.py tests/fixtures
```

A reader with the test secret in `tests/fixtures/storage/*/app/dock` verifies them, so a page changed by hand needs its tag again: HMAC-SHA256 of every byte before the `tag` line, keyed with the secret's 64 characters as text.

```bash
head -c -69 screen | openssl dgst -sha256 -hmac <the 64 characters>
```

That secret is in the repository on purpose, and is used by no host.

To make them all again after the host's pages change, [`tests/fixtures/make.py`](tests/fixtures/make.py) runs a host in a data directory of its own and writes what it serves:

```bash
cargo build -p inkslate-cli                       # from the repository root
python apps/dock/tests/fixtures/make.py target/debug/inkslate <a new folder> apps/dock/tests/fixtures
```

Then run `deck.py`, which puts the approval on some of its cards. The pages carry the time they were served, so `dsn test` then fails on the walks that show them. Open each new reference screen before `dsn test --update` keeps it.

## Build and install

```bash
dsn build     # build/plugin/inkslate-dock/: copy it into /plugins/ on the card
```

With the reader in USB drive mode, `dsn install --board <board> --no-home` builds the app and copies it to the card. It does not write the [settings file](#settings): put that in the app's folder on the card afterwards. `dsn flash --board <board> --firmware <firmware.bin>` writes a firmware over USB, and `--dry-run` shows its checks and writes nothing.
