# inkslate dock

The reader side of [inkslate](../../README.md)'s live dock: a
[dessen](https://github.com/Free-Ink/dessen) app, built with
[xpui](https://github.com/XPUI-Framework/xpui-framework).

It is outside the host's Cargo workspace, because it builds for RV32IM with
its own toolchain. The plan is in
[`specs/002-live-dock/plan.md`](../../specs/002-live-dock/plan.md).

## Settings

A file named `dock` in the app's folder on the card, `/plugins/inkslate-dock/dock`:

```text
https://host/d/{device_id}
{pull_token}
```

Line 1 is this reader's address on the host, without a trailing path. The app adds `/screen` and `/frame.bmp`. Line 2 is the reader's pull token. Keep the file out of git.

## What it shows

- The screen the host describes for the reader's current layout, at most 1,024 bytes of [description](../../specs/003-one-design/contracts/screen-description.md).
- When the host has a picture instead, the frame, if it is 1-bit (`--mode mono1`). A picture in grays is not drawn; the sleep screen still shows it.
- The last screen it read, at once on start, before it asks the host.

A tap, or Confirm, asks the host again.

## Tools

Three things are needed, none of them in this repository.

| Tool | For | Where it comes from |
|---|---|---|
| `dsn`, the [Dessen CLI](https://github.com/Free-Ink/dessen-cli) | Building, checking, and testing the app | `cargo install --git https://github.com/Free-Ink/dessen-cli` on Linux and macOS |
| [eink-qemu](https://github.com/serialx/eink-qemu) | Running the app on a reader's real firmware, without a reader | Its release archives: the command-line tool, and one emulator per chip |
| A CrossPoint firmware with dessen | The emulator, and a reader | Built from the [`feat/dessen-apps`](https://github.com/crosspoint-reader/crosspoint-reader/pull/4559) branch. No stable release has dessen yet |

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

Download the eink-qemu release archives for your system and unpack them into one folder: `eink-qemu-cli`, `eink-qemu-xtensa-softmmu` for the ESP32-S3 readers (X4 Pro, Picco), and `eink-qemu-riscv32-softmmu` for the ESP32-C3 ones (X3, X4). Then tell `dsn` where it is, once:

```bash
dsn config set --global emulator <folder>/bin/eink-qemu
```

### The firmware

The emulator takes a firmware build folder holding `firmware.bin`, `bootloader.bin`, and `partitions.bin`. That is what PlatformIO leaves in `.pio/build/<env>/`:

```bash
git clone --recurse-submodules -b feat/dessen-apps https://github.com/crosspoint-reader/crosspoint-reader
cd crosspoint-reader
pio run -e x4pro
dsn config set --global firmware.x4pro <path>/.pio/build/x4pro
```

That build was not finished on Windows for this project: the folder used here came from the runtime's maintainer. Keep firmware builds out of git.

## Run it without a reader

From this folder:

```bash
dsn run --board x4pro                                         # a window, or --web for a browser page
dsn run --board x4pro --headless ready wait-quiet:3 shot:open  # no window: steps, then screenshots
```

`dsn run` builds the app, puts it on a blank card, boots the firmware, and opens the app. A headless run writes `build/emulator/<time>-<board>/`, with `shots/`, `log.txt`, and `report.html`. `eink-qemu steps` lists the steps, among them `press:KEY`, `touch:X,Y`, and `swipe:DIR`.

The card is blank, so the app shows its No Host Set screen until a [settings file](#settings) is on it. Unlike `dsn test`, this draws with the firmware's own fonts and margins.

## Checks

From this folder, before a commit that changes it:

```bash
cargo fmt --check
dsn check
dsn test
```

`dsn` is the [Dessen CLI](https://github.com/Free-Ink/dessen-cli). See [Tools](#tools).

## Build

```bash
dsn build     # build/plugin/inkslate-dock/: copy it into /plugins/ on the card
```
