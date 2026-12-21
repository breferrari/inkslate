# inkslate dock

The reader side of [inkslate](../../README.md)'s live dock: a
[dessen](https://github.com/Free-Ink/dessen) app, built with
[xpui](https://github.com/XPUI-Framework/xpui-framework).

It is outside the host's Cargo workspace, because it builds for RV32IM with
its own toolchain. The plan is in
[`specs/002-live-dock/plan.md`](../../specs/002-live-dock/plan.md).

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
