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

- The screen the host describes for the reader's current layout, at most 1,024 bytes of [description](../../specs/002-live-dock/contracts/screen-description.md).
- When the host has a picture instead, the frame, if it is 1-bit (`--mode mono1`). A picture in grays is not drawn; the sleep screen still shows it.
- The last screen it read, at once on start, before it asks the host.

A tap, or Confirm, asks the host again.

## Checks

From this folder, before a commit that changes it:

```bash
cargo fmt --check
dsn check
dsn test
```

`dsn` is the [Dessen CLI](https://github.com/Free-Ink/dessen-cli). It has no
Windows release.

## Build

```bash
dsn build     # build/plugin/inkslate-dock/: copy it into /plugins/ on the card
```
