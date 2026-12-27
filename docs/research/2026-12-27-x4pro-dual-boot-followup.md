---
date: 2026-12-27
question: Which of the points left unverified in 2026-12-27-x4pro-dual-boot.md can be settled from primary sources without a physical X4 Pro (CrossPoint self-confirm under rollback, what `pio run -t upload` writes, eenk, MicroSlate on the X4 Pro, the USB lock, Inkwell, the Free-Ink Licorice audit, CrossPoint nightly builds with dessen)?
status: partially answered
---
# Follow-up to the X4 Pro dual-boot note: the unverified points that need no device

The first note is [2026-12-27-x4pro-dual-boot.md](2026-12-27-x4pro-dual-boot.md).

Short repo names, each pinned in "Sources":

| Short | Repository | Commit |
|---|---|---|
| `CP` | crosspoint-reader/crosspoint-reader (`develop`) | 4298ea7fb49af0cf30e35b35b929031a9ad1b3ec |
| `TOOLS` | crosspoint-reader/crosspoint-tools (`master`) | 11073cb2cae45f564559f95ff4302a6e1fe57625 |
| `PIO` | pioarduino/platform-espressif32 | tag 55.03.311 = 2a01b8848872983802e5f6f17d0b004df659b3c9 |
| `ARD` | espressif/arduino-esp32 | tag 3.3.11 = 189089bb76e74978dc95abebefdad42b0d421ba9 |
| `LB` | espressif/esp32-arduino-lib-builder (`release/v5.5`) | 5a3e8902334ef9d028194901ba863d704fdeafb4 |
| `EENK` | t0mg/eenk (`main`, upstream) | aad3cac01b6dd9dce5a0974a5809258ca679b856 |
| `EENK-F` | TiJof/eenk (`main`, fork) | fb1b9fa3047bde573b9f75c5fc4d44ecbf916036 |
| `MS` | Josh-writes/microslate-firmware (`main`) | 7a0ea0d311f3de3271b1f11a94c8f57999a5d64c |
| `SDK` | Free-Ink/freeink-sdk (`main`) | cd6703041e713ea641fb70086e8ec64529e3a5c2 |

**Answer in short.**
1. Yes. Stock CrossPoint has no call of its own, but the Arduino-ESP32 core it is built on confirms the image at start-up, and the option that guards that code is on in the prebuilt X4 Pro libraries.
2. Yes. The default upload writes bootloader, partition table and `boot_app0.bin` (otadata) as well as the app. CrossPoint's own script says so, and applies the app-only exception to the Picco envs only, not `x4pro`.
3. eenk has firmware-switch code, a raw otadata write copied verbatim from CrossPoint. An `x4pro` build exists and is released. The maintainer states he tested the X4 Pro build on hardware (SD flasher and full USB flash); no statement names the switch itself on an X4 Pro.
4. No statement was found that the round trip was run on an X4 Pro. The README line is the newer one (2026-12-19 against 2026-11-16), and MicroSlate's own reader releases of 2026-12-15 say the X4 Pro reader images were "not yet tested on a device".
5. Partly. People close to CrossPoint say the lock is an eFuse, in issue comments, but no document or fuse dump of a locked unit names which fuse. Locked X4 Pro units are stated to exist, by an organisation member among others.
6. Not traceable. No repository found for an Xteink "Inkwell" launcher.
7. No. The file is still missing on `main`, which is still at cd67030.
8. Yes to both. Nightly builds are made by a workflow in crosspoint-tools and served from crosspointreader.com, not from GitHub releases. The X4 Pro nightly served on 2026-12-27 is built from 4298ea7 and contains the dessen runtime.

## 1. Does stock CrossPoint confirm itself under a rollback-enabled bootloader?

**Answer.** Yes, through the Arduino core, not through its own code. Inference from three sources read together, not a device test.

**Evidence.**
- **CrossPoint has no call of its own.** GitHub code search in `crosspoint-reader/crosspoint-reader` (default branch `develop`) for `mark_app_valid`, `verifyRollbackLater` and `verifyOta` returned no file (searches run 2026-12-27). So CrossPoint neither confirms explicitly nor overrides the core's two weak hooks.
- **What it is built on.** `[base]` pins `platform = https://github.com/pioarduino/platform-espressif32/releases/download/55.03.311/platform-espressif32.zip` with `framework = arduino` (`CP` `platformio.ini` L10, L12). That platform pins the core: `"version": "https://github.com/espressif/arduino-esp32/releases/download/3.3.11/esp32-core-3.3.11.tar.xz"` and the libraries `.../3.3.11/esp32-core-3.3.11-libs.tar.xz` (`PIO` `platform.json` L32-43).
- **The `x4pro` env uses the prebuilt libraries, with no sdkconfig override.** `[env:x4pro]` has `extends = base` and `board_build.arduino.memory_type = dio_opi`, with the comment "Use the prebuilt dio_opi Arduino variant ... This profile deliberately extends base rather than firmware_tuned, whose custom SDK rebuild omits that component." (`CP` `platformio.ini` L491-498). `custom_sdkconfig` is set only in `[firmware_tuned]` (L215-268) and `[ble_page_turner]` (L298-300); `[env:x4pro-gh_release]`, the release env, also extends `base` only (L752-767).
- **The core confirms at start-up.** `ARD` `cores/esp32/esp32-hal-misc.c` L306-329, inside `initArduino()`:
  ```
  #ifdef CONFIG_APP_ROLLBACK_ENABLE
    if (!verifyRollbackLater()) {
      const esp_partition_t *running = esp_ota_get_running_partition();
      esp_ota_img_states_t ota_state;
      if (esp_ota_get_state_partition(running, &ota_state) == ESP_OK) {
        if (ota_state == ESP_OTA_IMG_PENDING_VERIFY) {
          if (verifyOta()) {
            esp_ota_mark_app_valid_cancel_rollback();
  ```
  The call is at L321. The weak defaults are `verifyOta()` returning `true` (L261-264) and `verifyRollbackLater()` returning `false` (L285-288). `initArduino()` is called from `app_main` before the loop task is created (`ARD` `cores/esp32/main.cpp` L112).
- **The guard is defined in the prebuilt ESP32-S3 `dio_opi` libraries.** `esp32s3-libs/dio_opi/include/sdkconfig.h` inside the release asset `esp32s3-libs-3.3.11.zip` of arduino-esp32 3.3.11: L404 `#define CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE 1`, L1740 `#define CONFIG_APP_ROLLBACK_ENABLE CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE` (IDF 5.5.5, L395). The lib-builder's defaults have the same line: `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE=y` (`LB` `configs/defconfig.common` L4), and ESP-IDF maps the old name to it (espressif/esp-idf tag v5.5 `components/bootloader/sdkconfig.rename` L12).
- **So** on an X4 Pro, a CrossPoint image booted in state `PENDING_VERIFY` is marked valid during `initArduino()`, before `setup()` runs.
- **What the web flasher writes, and why.** `TOOLS` `src/lib/flasher.js` L395-405, above `buildNewOtadataSector`:
  > State is NEW, not VALID — this preserves the bootloader's app-rollback safety net. On rollback-enabled bootloaders (the X4 Pro), a NEW slot is booted once as "pending verify"; if that image can't boot (e.g. a firmware flashed onto a mismatched bootloader/partition table), the bootloader ROLLS BACK to the previous, working slot instead of boot-looping the broken one. Writing VALID removes that fallback and can strand a device on a bad flash (see the X4 Pro stock->CrossPoint mismatch incident). The trade-off is the known "may need to flash twice" case when the new app doesn't self-confirm via esp_ota_mark_app_valid_cancel_rollback() — that's the lesser evil vs. losing rollback. On non-rollback bootloaders (x4/x3) ota_state is ignored, so this is a no-op there.

  The write is L409: `newData.set(u32ToLeBytes(OTA_STATE.NEW), 0x18);` with `OTA_STATE = { NEW: 0, PENDING_VERIFY: 1, VALID: 2, ... }` (L318).
- **Bearing on a custom firmware.** The same holds for any firmware built on the prebuilt Arduino-ESP32 3.3.x ESP32-S3 libraries without overriding the two hooks. A firmware built on plain ESP-IDF, or on a rebuilt core with the option off, has to make the call itself.

**Limits.** The sdkconfig was read from the per-SoC zip of the 3.3.11 release, not from the `esp32-core-3.3.11-libs.tar.xz` that the platform downloads (299 MB, not opened). Both are assets of the same release. No device log of a CrossPoint boot from `PENDING_VERIFY` to `VALID` was read.

## 2. Does `pio run -e x4pro -t upload` write the bootloader and partition table?

**Answer.** Yes: four images in one esptool call. It also writes `boot_app0.bin` over otadata at 0xe000.

**Evidence.**
- **The upload command.** `PIO` `builder/main.py` L1907-1933, for `upload_protocol == "esptool"` (the default, L1870): `UPLOADERFLAGS` end in `"write-flash", "-z", "--flash-mode", ..., "--flash-size", "detect"`, `UPLOADCMD='$UPLOADER $UPLOADERFLAGS $ESP32_APP_OFFSET $SOURCE'` (L1930), then
  ```
  for image in env.get("FLASH_EXTRA_IMAGES", []):
      env.Append(UPLOADERFLAGS=[image[0], env.subst(image[1])])
  ```
  (L1932-1933). Every extra image is appended to the same `write-flash`.
- **What the extra images are.** The platform runs the core's build script (`PIO` `builder/frameworks/arduino.py` L534-535). `ARD` `tools/pioarduino-build.py` L214-235 sets `FLASH_EXTRA_IMAGES` to: the bootloader at `"0x0000"` for an ESP32-S3 (L217-224; `"0x1000"` only for esp32/esp32s2, `"0x2000"` for p4/c5/s31), `partitions.bin` from the build directory at `board_config.get("upload.arduino.partitions_bin", "0x8000")` (L225-228), and `tools/partitions/boot_app0.bin` at `board_config.get("upload.arduino.boot_app0", "0xe000")` (L229-232). The bootloader image is generated from the libraries' `bootloader_<mode>_<freq>.elf` unless the board variant ships one (L68-90). `partitions.bin` is built from the csv named by `board_build.partitions` (L49-65, L245-249), which for `x4pro` is CrossPoint's `partitions.csv` (`CP` `platformio.ini` L147).
- **The `x4pro` env changes none of it.** It sets no `upload_protocol`, no upload flags and no extra script beyond `[base]`'s (`CP` `platformio.ini` L491-511; the only `board_upload` keys are flash size, maximum size and `offset_address = 0x10000`, L34-36). The board file `esp32-s3-devkitc1-n16r8.json` sets none of the `upload.arduino.*` offsets (`PIO` `boards/esp32-s3-devkitc1-n16r8.json`).
- **CrossPoint says the same, and exempts only the Picco.** `CP` `scripts/app_only_upload.py` L1-4: "Upload only the application image, at the ota_0 offset taken from the partition table. For boards that keep their vendor bootloader, partition table, otadata and recovery partition (Onyx Picco): pio's default upload would also write the Arduino bootloader, partition table and boot_app0.bin." It is attached to `[env:picco]`, `[env:picco-gh_release]` and `[env:picco-gh_release_rc]` only (`CP` `platformio.ini` L925, L948, L970). The `x4pro` env carries the usage comment `pio run -e x4pro -t upload` (L490) and no such script.
- **Consequence for an X4 Pro.** The upload replaces the stock ESP-IDF v6.0.1 bootloader with the Arduino 3.3.11 one, replaces the stock table (0x7E0000 slots) with CrossPoint's (0x640000 slots, second slot at 0x650000), resets otadata to boot `app0`, and writes the app at 0x10000. An image that sat in stock `app1` at 0x7F0000 is no longer at a slot boundary.

**Limits.** Read from the builder scripts; no upload log was read. Whether the Arduino 3.3.11 bootloader has rollback enabled follows from the same sdkconfig as in part 1 (`CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE 1`), not from a boot log.

## 3. eenk: switch code, mechanism, x4pro build, hardware test

**Answer.** Switch code exists and is the same in the fork and upstream. It writes otadata raw. An `x4pro` env and released `x4pro-firmware.bin` exist. The maintainer states an X4 Pro hardware test of the build and of both install routes; a test of "Switch Firmware" on an X4 Pro is not stated in so many words.

**Evidence.**
- **Fork and upstream.** TiJof/eenk is a fork of t0mg/eenk; upstream `main` is 8 commits ahead of the fork's fb1b9fa and 0 behind (GitHub compare, 2026-12-27). The five files under `src/fwupdate/` cited below, and `partitions.csv`, are byte-identical in both (compared with `cmp`). Line numbers are upstream's; the fork's differ by one or two lines in `SdFirmwareUpdate.cpp`.
- **The switch.** `SdFirmwareUpdate::switchToOtherSlot` takes `esp_ota_get_next_update_partition(nullptr)`, probes the other slot's image header, asks for confirmation, runs `verifyPartitionIntegrity(dest)`, then `ota_boot::switchTo(dest)` and `ESP.restart()` (`EENK` `src/fwupdate/SdFirmwareUpdate.cpp` L357-415; fork L356-414). The Story Menu path is `switchToOtherSlotImmediate` (L328-344). The Options row calls it at `EENK` `src/ui/SettingsView.cpp` L466-472 (fork L449-455).
- **Raw otadata, not `esp_ota_set_boot_partition`.** `EENK` `src/fwupdate/OtaBootSwitch.h` L35-37: "Switch the bootloader's selected app partition to `dest` by writing a fresh otadata entry into the inactive otadata slot. Bypasses esp_ota_set_boot_partition's esp_image_verify call." The implementation finds otadata by type, picks the next sequence "assuming 2 OTA partitions", writes `next.ota_state = kOtaImgNew` and a CRC over the sequence (`EENK` `src/fwupdate/OtaBootSwitch.cpp` L17-18, L57-66). The file is CrossPoint's: "`OtaBootSwitch.h/.cpp` | `src/network/` verbatim | byte-identical, never edit", "Synced from `crosspoint-reader @ 209cb53a`" (`EENK` `src/fwupdate/README.md` L14, L22).
- **Integrity check before switching.** `ota_slot::verifyImageStream` checks magic, chip id, segment table, XOR checksum and the SHA-256 trailer, "so a half-written or corrupted inactive OTA slot ... can never be booted" (`EENK` `src/fwupdate/OtaSlotDesc.h` L83-90).
- **Partition table.** "verbatim match of crosspoint-reader/partitions.csv so devices can switch between eenk and CrossPoint via SD card without repartitioning", app0 0x10000 and app1 0x650000, 0x640000 each (`EENK` `partitions.csv` L1-10).
- **x4pro build.** `[env:x4pro]` extends `esp32s3_base`, with `-DFREEINK_DEVICE_X4PRO=1` (`EENK` `platformio.ini` L105-116; fork L99-110); `src/fwupdate/` is compiled into it, minus `skip_efuse_blk_check.c` (L99-102). Every release from v0.1.0 (2026-08-10) carries `x4pro-firmware.bin` and `x4pro-firmware-factory.bin`; latest stable v0.2.3 (2026-12-14), latest nightly `nightly-20261226-40` (t0mg/eenk releases list). The fork has no releases of its own.
- **One direction only is on the device menu.** `EENK` `docs/pages/userguide.md` L62: "Right now, switching is one-tap from **eenk**, while returning from **CrossPoint or stock firmware** takes an extra step because those firmwares do not yet include a built-in partition switcher". CrossPoint → eenk is a reinstall: "In CrossPoint, open **SD Firmware Update**, pick the eenk `.bin` file, and confirm (~15 seconds). CrossPoint remains installed in its own slot." (L66-68). So eenk works beside an unpatched CrossPoint, at the cost of rewriting eenk's slot on each return.
- **Hardware test statements.**
  - Maintainer, t0mg/eenk issue #3, comment of 2026-11-27T09:39:10Z, about `nightly-20261127-29`: "It worked on my unlocked X4. I also tested the X4Pro build successfully (both sd flasher and full usb flash)."
  - The commit that put the X4 Pro on the shared layout is b7b102d, 2026-11-27, "Unify esp32s3 (X4 Pro) onto shared CrossPoint layout and enable in-app SD updater".
  - `EENK` `README.md` L19: "Seeed Studio reTerminal Sticky has not yet been tested on actual hardware and is therefore currently not distributed in eenk releases." The X4 Pro is distributed. That the distributed targets were tested is an inference from this line.
  - The README claim itself, unchanged in substance: "both USB-unlocked and USB-locked X3/X4/X4 Classic/X4 Pro devices can **dual-boot `eenk` alongside CrossPoint** ... and switch back in ~1 second from **Options → Switch Firmware** or the **Story Menu**" (`EENK` `README.md` L9; fork L9 without "X4 Classic").
  - No release note, issue or commit message read says that "Switch Firmware" was exercised on an X4 Pro, or names the panel or lock state of the X4 Pro tested.
- **Stale file inside the repo.** `EENK` `src/fwupdate/README.md` L1-3 still titles itself "eenk SD firmware updater (locked X4 only)" and names `[env:esp32c3_locked]`, an env that no longer exists (`EENK` `AGENTS.md` L88: "There is no separate `esp32c3_updater` environment"; `platformio.ini` L4-9).
- **Rollback.** eenk is an Arduino firmware on pioarduino 55.03.37 (`EENK` `platformio.ini` L16) and has no `mark_app_valid` call of its own (code search, no hit). Whether the mechanism of part 1 applies to it was not checked for that core version.

## 4. MicroSlate on the X4 Pro: was the reader round trip run?

**Answer.** No statement found that MicroSlate → CrossPoint → MicroSlate was run on an X4 Pro. README L15 is newer than the build comment, and the reader images' own release notes, four days older than README L15, say they were not tested on an X4 Pro.

**Evidence.**
- **Which line is newer.** GitHub blame at `MS` 7a0ea0d:
  - `README.md` L15, "| Xteink X4 Pro | **v3**, this branch. Tested on our own X4 Pro. X4 Pros come with different screens: see Screen refresh (a link to `#screen-refresh`). |", last changed by 7a0ea0d, 2026-12-19T23:35:15Z ("3.0.6: faster typing on every screen ...").
  - `platformio.ini` L169-179, including L170-171 "Experimental: FreeInk's X4 Pro profile (confirmed on hardware by FreeInk; Draftling runs on it too), not yet run by us.", last changed by f8bec30, 2026-11-16T22:12:36Z ("MicroSlate v3.0: ...").
  - Until 7a0ea0d the README row read "v3, this branch. *Experimental*: built on the FreeInk SDK's X4 Pro support, not yet tested on hardware by us. Feedback welcome." (README at f04fabe, 2026-11-20, L15; same text at 9ff9ada, b8d5c09, f8bec30). So the build comment is a leftover from 2026-11-16 and the README is the current statement.
- **What "tested" covers, as far as stated.** Release v3.0.6 (2026-12-19) notes: "From a key press to the screen being ready, measured on our own devices" with a row "Xteink X4 Pro (UC8279 0x67-0x69) | about 160-200 ms | not measured | about 360 ms". That is a typing-refresh measurement on one panel type. Under "Screens we could not test: beta refresh" the same notes say other X4 Pro screens were not tuned.
- **The reader images.** Release `v2.1.0-ms1` of Josh-writes/crosspoint-microslate and `v2.0.0-ms1` of Josh-writes/crossink-microslate, both published 2026-12-15, each say: "Tested on the Sticky. The X4 Pro and X4 Classic images are built from the same code but not yet tested on a device." These are the latest releases of both repositories as of 2026-12-27, and are the images MicroSlate installs as the reader.
- **Dual boot was introduced untested on the X4 Pro.** Release v3.0.4 (2026-11-20), section "E-reader next to MicroSlate (Sticky, X4 Pro, X4 Classic)"; the same notes list the file as "Xteink X4 Pro (experimental)" and say of the X4 Classic "Not yet tested on hardware by us, like the X4 Pro."
- **One line that presupposes a reader running on an X4 Pro.** v3.0.6 "Known issues": "CrossInk's "Disable Touchscreen" can leave an X4 Pro with no way back to MicroSlate (this is CrossInk's own behaviour). Press Up and Down together in the reader; if that does not work, the device needs a cable flash." It does not say who observed it or that the return path was run.
- **Searched without result.** Issue search in Josh-writes/microslate-firmware for "X4 Pro" and "x4pro": no issues. The ten commit messages on `main` since 2026-11-01: none states an X4 Pro dual-boot test.

## 5. The USB lock: mechanism, and whether locked X4 Pro units exist

**Answer.** Mechanism: stated as eFuse in maintainer-side issue comments, never in a document, and never with the fuse named from a locked unit. Locked X4 Pro units: stated to exist.

**Evidence, mechanism.**
- **CrossPoint documents give the symptom only.** `CP` `README.md` L71: "Some Xteink units purchased from third-party stores (e.g. AliExpress) ship with USB flashing locked from the factory." `TOOLS` `src/pages/UnlockerPage.jsx` L82: "Some XTEINK readers ship with USB flashing disabled." `TOOLS` `unlocker-tool/app/src/screens/Consent.tsx` L85-87: "If your Xteink wouldn't enter download mode and the flasher couldn't connect, that's the lockdown Unlocker is designed for." `TOOLS` `unlocker-tool/INTEGRATION.md` L78: "A botched OTA on a USB-locked device may only be recoverable via the OTA partition's A/B rollback or via UART." Code search in crosspoint-tools and crosspoint-reader for `DIS_DOWNLOAD_MODE` and `DIS_USB_SERIAL_JTAG`: no file. The word "efuse" in `unlocker-tool/` refers only to the X3 eFuse block-revision check (`INTEGRATION.md` L38-72), a different matter.
- **The Unlocker does not remove it.** "It does not unlock your USB flashing capabilities, but it does allow flashing of custom firmware." (`TOOLS` `src/pages/UnlockerPage.jsx` L85-86); "USB flashing will still be disabled" (L119).
- **Why Xteink did it, per CrossPoint's blog.** `TOOLS` `blog/custom-firmware-for-dummies.md` L51: "In April 2026, they started selling devices in mainland China that are locked against alternative firmware — the idea being to sell devices cheaper domestically without cutting into what overseas buyers already paid full price for."
- **Issue comments that say eFuse.**
  - Uri-Tauber (organisation member), crosspoint-reader issue #2622, 2026-07-16, about an X4 (ESP32-C3): "Xteink appears to have permanently disabled external access to the ESP32-C3 by burning the relevant eFuse (I don't remember exactly which one). Think of it as a one-way security switch: once it's set, the chip won't enter the normal serial download mode, regardless of the state of the TX, RX, or boot pins." (issuecomment-4988342177). Worded as "appears to".
  - crosspoint-reader issue #4251, 2026-11-02: a user asks "1. Is USB Serial/JTAG download mode disabled by eFuse on Chinese X4 Pro units?" and itsthisjustin answers "1. yes" (issuecomment-6585507146). itsthisjustin is the author of 85 of the commits under `unlocker-tool/` in crosspoint-tools; GitHub shows his association with crosspoint-reader as contributor, and he is not among the organisation's public members.
- **A pull request that reads the fuses, unmerged.** crosspoint-reader PR #4042 (fsocietyipa, closed unmerged 2026-10-26), "feat: add USB DFU for Chinese X3/X4/X4 Pro readers with eFuse-disabled USB Serial/JTAG": "Chinese-market readers whose USB Serial/JTAG download path is disabled by eFuse. Eligibility follows the actual fuse state". Its code tests `ESP_EFUSE_DIS_USB_SERIAL_JTAG`, `ESP_EFUSE_DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE` and `ESP_EFUSE_DIS_DOWNLOAD_MODE` and treats any one of them as locked (diff of PR head c04fc33, `docs/usb-dfu.md` and `src/network/UsbDfuService.cpp`). It names three candidate fuses and does not say which a real unit has set.
- **Other firmware authors.** `EENK` `src/fwupdate/README.md` L3-5, about the X4: "USB-locked Xteink X4 units ..., where the factory eFuse disables ROM download mode and `esp_ota_set_boot_partition()` fails its image verify." A statement by a third party, with no dump.
- **Free-Ink SDK.** `SDK` `docs/xteink-x4pro-support.md`, `docs/xteink-x4c-support.md`, `docs/README.md` and `README.md` contain no mention of locked units, eFuses or download mode (grep on the files at cd67030). `libs/hardware/XteinkDetect/include/XteinkDetect.h` L77 mentions "(locked units)" only as a reason to read a value from a file on the SD card.
- **The one fuse dump read is of an unlocked unit** (kycube/x4pro-emu, in the first note, part 2). No eFuse summary of a locked unit was found in any repository read.
- **Symptoms reported by users of locked X4 Pro units**, crosspoint-reader issue #4441: Windows shows "Unknown USB device (Device Descriptor Request Failed)", Code 43 (comment of 2026-11-13); the web flasher finds no device (2026-11-23). User reports, not measurements.

**Evidence, locked X4 Pro units exist.**
- osteotek (organisation member), PR #4042, 2026-10-20: "I have locked X4Pro that I'm tired of updating via SD card every time" (issuecomment-6303386703).
- `TOOLS` `unlocker-tool/README.md` L21: "The X4 Pro (`ESP32S3_X4_TL`) is a different, more locked-down OTA design than the X3/X4", and the Unlocker page's X4 Pro box (`TOOLS` `src/pages/UnlockerPage.jsx` L69-74).
- MicroSlate release v3.0.0 (2026-11-16), "X4 Pro (experimental)": "Units sold in China are locked and won't accept it; retail units elsewhere and the Developer Edition flash over USB."
- Users: crosspoint-reader issues #4408 ("X4 Pro (China/CN version, USB-locked)"), #4441, #4548, #4251; in #4441 one reports a serial prefix "X4CB02CN" and a successful SD-card install of CrossPoint 2.0.0 on a locked CN X4 Pro (comments of 2026-11-14).

## 6. Inkwell

**Answer.** Not traceable to a repository. No primary source for its device list or boot mechanism.

**Evidence.**
- **einktools.com/xteink-firmware was fetched** (HTTP 200, 2026-12-27). It says: "Keep two firmwares: Inkwell. A 700 KB launcher in the OTA_0 slot, leaving about 15 MB for other firmwares, with a shared reading-stats backup. For people who want to switch firmware without giving up stats; not a firmware itself." and, in its FAQ, "It is early software; keep a recovery card." Its only link for Inkwell is reddit.com/r/xteinkereader/comments/1x7toa9/inkwell_firmware_launcher/. The page links GitHub releases for CrossNext, Ink-boy, CrossInk, Xerif and Vellum-OS, and none for Inkwell. Third-party page.
- **The Reddit thread refused the request** (HTTP 403 to a plain fetch of its `.json`). Not retried.
- **GitHub repository searches** (2026-12-27), with result counts: `inkwell xteink` 0; `inkwell x4` 0; `inkwell x4pro` 0; `inkwell ereader` 0; `inkwell in:name esp32` 0; `inkwell launcher` 5, none for Xteink (a Splatoon launcher, an Android E Ink launcher, three unrelated); `inkwell crosspoint` 1 and `inkwell firmware esp32` 1, both davozola/Inkwell; `xteink launcher` 2 (de1eteit/NNLauncher_S4, Vaibhav-Sahai/muse-pocket-x4-classic). A listing of 355 repositories matching `xteink` or `topic:xteink`, filtered for launcher, inkwell, multi-boot, dual-boot: only bigbag/papyrix-flasher, de1eteit/NNLauncher_S4 and lvturner/x4-dual-boot.
- **GitHub code searches:** `inkwell xteink` 16 files, `"Inkwell" xteink launcher` 8, `inkwell ota_0` 6. None is a launcher's source. The Xteink-related hits are MaxRink/x4c-travel `docs/FIRMWARE_COMPARISON.md` L96 (a bare mention, already in the first note) and jellydn's notes, where "Inkwell" is pragyaangaur/Inkwell, an Alpine Linux system for the Kindle Paperwhite 4 (jellydn/my-kindle `resources/links.md` L9-12).
- **The nearest name, and why it is not it.** davozola/Inkwell @ 81ce2c1 (created 2026-12-09) is "A desk companion for the Seeed reTerminal Sticky", a CrossPoint-based firmware, not a launcher: "Inkwell runs on the **Seeed reTerminal Sticky** ... That's the only device it's built and tested for. The underlying CrossPoint firmware also runs on Xteink e-readers; if that's what you have, use CrossPoint or CrossPlay." (`README.md` L222-226) and "Inkwell uses one large app slot on the Sticky, so it doesn't update itself over Wi-Fi." (L199-200). It has a "Reading Stats" app (L132). It matches the name and nothing else in the einktools description.

## 7. Free-Ink SDK: `docs/xteink-x4pro-licorice-analysis.md`

**Answer.** It does not exist on `main`. Nothing to summarise.

**Evidence.**
- `main` is still cd6703041e713ea641fb70086e8ec64529e3a5c2 (committed 2026-12-27T09:35:14Z), the commit the first note read.
- `GET repos/Free-Ink/freeink-sdk/contents/docs/xteink-x4pro-licorice-analysis.md?ref=main` returns 404. The recursive tree of `main` has `docs/xteink-x4pro-support.md` and `docs/xteink-x4c-support.md` and no file with "licorice" in its name.
- The commit history for that path is empty, so it was never on `main`. The same request against each of the repository's 35 branches found it on none.
- It is linked from two places: `SDK` `docs/xteink-x4pro-support.md` L67 ("the Licorice firmware audit (a link to `xteink-x4pro-licorice-analysis.md`) for version-scoped controller findings") and `SDK` `docs/README.md` L44 ("X4 Pro Licorice firmware audit (a link to `xteink-x4pro-licorice-analysis.md`): findings tied to specific OEM firmware images."). Both describe it as about display-controller findings, not partitions or OTA.
- A GitHub-wide code search for that file name returned 0. The only pull request or issue in the SDK mentioning Licorice is #249 "fix(display): match Licorice X4 Pro text refresh" (closed, 2026-12-06).

## 8. CrossPoint nightly builds, and dessen in the X4 Pro build

**Answer.** Nightly builds exist, outside GitHub releases. The X4 Pro nightly served on 2026-12-27 is built from `develop` @ 4298ea7 and contains dessen. No GitHub release or pre-release since 2026-12-25 exists.

**Evidence.**
- **Releases list** (crosspoint-reader, 2026-12-27): newest is `2.1.0`, published 2026-12-15T06:41:05Z, not a pre-release; before it `2.1.0rc` (2026-11-25, pre-release), `2.0.0` (2026-11-01), `2.0.0rc` (2026-10-19, pre-release). No tag or release named nightly. Nothing published after 2026-12-15.
- **Workflows in crosspoint-reader** (`CP` `.github/workflows/`): `ci.yml`, `pr-firmware-links.yml`, `pr-formatting-check.yml`, `release-fonts.yml`, `release.yml`, `release_candidate.yml`. None has a schedule.
  - `ci.yml` runs on `push: branches: [develop]` and on pull requests (L3-6), builds `x4pro` (L102-103) and uploads the artifact `firmware-x4pro.bin` (L181-186). This is the development env, not the release env.
  - `release.yml` runs on `release: types: [published]` (L6-8). `release_candidate.yml` runs on `workflow_dispatch` only (L3-4).
- **The nightly job is in crosspoint-tools.** `TOOLS` `.github/workflows/build-firmware.yml`: `schedule: - cron: '0 6 * * *'` and `workflow_dispatch` (L3-11); it checks out `crosspoint-reader/crosspoint-reader` at `ref: develop` with `submodules: recursive` (L89-91), runs `pio run -e gh_release -e sticky-gh_release -e x4pro-gh_release ...` (L148) and uploads each image with `PUT ${WEBHOOK_BASE_URL}/api/build/upload?device=${device}` for a list that includes `x4pro` (L170-186). It skips the build when the site already has the latest `develop` commit (L55-60).
- **Where it is published.** The site worker stores uploads in a bucket under `builds/latest/firmware-<device>.bin` and `builds/<commit>/...` (`TOOLS` `worker/index.ts` L704-713, L850-889), `x4pro` being in `NIGHTLY_DEVICE_BUILDS` (L707). The page is "Insider Builds / Nightly Builds / Latest nightly firmware compiled from master", with "Nightly builds are tested internally but may introduce regressions." (`TOOLS` `src/pages/InsiderPage.jsx` L445-463; "master" there is the page's wording, the workflow builds `develop`). The worker comment says "Paywall temporarily disabled - serve insider page to everyone" (`worker/index.ts` L1372).
- **Runs since 2026-12-25** (crosspoint-tools, `build-firmware.yml`): 2026-12-25 schedule, failure; 2026-12-26 schedule, failure; 2026-12-26T21:21 manual, success; 2026-12-27T08:26 manual, failure; 2026-12-27T12:15 schedule, success (run 52107063897).
- **What is being served.** `GET https://crosspointreader.com/api/build/latest` on 2026-12-27: `"status":"success","commit":"4298ea7fb49af0cf30e35b35b929031a9ad1b3ec","version":"2.1.0-dev+4298ea7"`. `GET https://crosspointreader.com/api/build/firmware?device=x4pro` returned 5,288,400 bytes with headers `x-build-commit: 4298ea7fb49af0cf30e35b35b929031a9ad1b3ec`, `x-build-date: 2026-12-27T14:24:06.632Z`, `x-build-version: 2.1.0-dev+4298ea7`; SHA-256 4a94f856132ebbc08962ca17cb2a26ef08c4783a78dd5543997786ffee97447c.
- **dessen is in it.**
  - By configuration: `[env:x4pro-gh_release]` extends `base` and takes `${base.build_flags}` (`CP` `platformio.ini` L752-767); `[base]` build flags include `${dessen_apps.build_flags}` (L40) and its libraries `${dessen_apps.lib_deps}` (L173); `[dessen_apps]` sets `-DCROSSPOINT_DESSEN_APPS=1` and `Dessen=symlink://dessen` (L292-296). 4298ea7 is after the merge of PR #4559 (a7821a2, 2026-12-25T03:11:33Z).
  - By content: the downloaded image contains the strings `CrossPoint version: 2.1.0-dev+4298ea7`, `CROSSPOINT-BOARD-V1:x4pro;`, `DessenApp` and `Not a valid dessen app: %s` (`strings` on the file; image header magic 0xE9, chip id 0x0009).
- **The CI artifacts carry it too.** `ci.yml` run 51715003933 on a7821a2 (the dessen merge, 2026-12-25) and run 52085450197 on 4298ea7 (2026-12-27) each have an unexpired `firmware-x4pro.bin` artifact (expiring 2027-03-25 and 2027-03-27). Those need a GitHub login to download and were not opened.

## Checks made on this file

Four citations were followed to their source on 2026-12-27 and each said what this file says: `cores/esp32/esp32-hal-misc.c` L314-321 of arduino-esp32 at tag 3.3.11; `src/lib/flasher.js` L395-409 of crosspoint-tools at 11073cb; `scripts/app_only_upload.py` L1-4 of CrossPoint at 4298ea7; and the maintainer's comment of 2026-11-27 on t0mg/eenk issue #3. The rest were not re-checked.

## Unverified

- **[unverified] A boot log of stock CrossPoint going from `PENDING_VERIFY` to `VALID` on an X4 Pro.** Part 1 is an inference from the core's source, the prebuilt sdkconfig and the absence of an override. From: the first note. Tried: code search, core source, release asset. Needs a device.
- **[unverified] That the sdkconfig in `esp32-core-3.3.11-libs.tar.xz` equals the one in `esp32s3-libs-3.3.11.zip`.** Same release, different asset; the tarball was not opened.
- **[unverified] Whether eenk confirms itself on an X4 Pro**, on Arduino core as pinned by pioarduino 55.03.37. Not checked for that version.
- **[unverified] That eenk's "Switch Firmware" was run on an X4 Pro.** The maintainer's statement covers the X4 Pro build, the SD flasher and a full USB flash. From: t0mg/eenk issue #3. Tried: README, user guide, AGENTS.md, release notes v0.2.0 to v0.2.3, issue and commit search.
- **[unverified] That MicroSlate's reader round trip was run on an X4 Pro.** No statement found; the reader releases of 2026-12-15 say the X4 Pro images were untested. Whether "Tested on our own X4 Pro" (2026-12-19) includes dual boot is not said. Tried: README history, platformio.ini blame, all release notes of the three repositories, issues, commit messages since 2026-11-01.
- **[unverified] Which eFuse a locked unit has burned** (`DIS_USB_SERIAL_JTAG`, `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE`, `DIS_DOWNLOAD_MODE`, or another), and whether it is the same on the X4 Pro as on the X3/X4. The eFuse statements are issue comments, one of them hedged ("appears to", "I don't remember exactly which one"), one a one-word "yes". No fuse summary of a locked unit was found. Tried: crosspoint-tools unlocker docs and source, crosspoint-reader README, docs and issues, freeink-sdk docs.
- **[unverified] That units sold by xteink.com are never locked**, and that the lock is limited to mainland-China stock. From CrossPoint's README and blog and MicroSlate's notes; no Xteink statement read.
- **[unverified] Everything about Inkwell**: its repository, devices, the "700 KB launcher in OTA_0", "about 15 MB for other firmwares", and how it switches. From: einktools.com/xteink-firmware (third-party). Tried: the searches in part 6; the Reddit thread returned 403.
- **[unverified] The content of the Free-Ink "Licorice firmware audit".** The file is not published. Its two link texts suggest display-controller findings.
- **[unverified] That the nightly X4 Pro image actually runs dessen apps on a device.** The image contains the runtime's strings; it was not flashed or run.
- **[unverified] Which Arduino bootloader behaviour an X4 Pro shows after `pio run -t upload`** (boots, rollback state handling, stock images at the old 0x7F0000 offset). Read from scripts only.

## Sources

All retrieved 2026-12-27.

- crosspoint-reader/crosspoint-reader, `develop` @ 4298ea7fb49af0cf30e35b35b929031a9ad1b3ec: `platformio.ini`, `scripts/app_only_upload.py`, `README.md`, `docs/fix-bricked-xteink.md`, `.github/workflows/ci.yml`, `release.yml`, `release_candidate.yml`, workflow directory listing. Releases list and tags. Actions runs of `ci.yml` on `develop` (51715003933, 52085450197) and their artifact lists. Issues #2622, #1918, #4251, #4408, #4441, #4519, #4548; PR #4042 (head c04fc3307c57b5ff4b87b896ba40ef3f4a3b0567, diff). Commit a7821a29aa61677a0a768dd84dfc60a0404b74ff. Organisation public members list. Code search (default branch `develop`).
- crosspoint-reader/crosspoint-tools, `master` @ 11073cb2cae45f564559f95ff4302a6e1fe57625: `src/lib/flasher.js`, `src/pages/UnlockerPage.jsx`, `src/pages/UnlockPage.jsx`, `src/pages/home/UnlockSection.jsx`, `src/pages/InsiderPage.jsx`, `src/pages/device-comparison.md`, `blog/custom-firmware-for-dummies.md`, `worker/index.ts`, `.github/workflows/build-firmware.yml`, `unlocker-tool/README.md`, `unlocker-tool/INTEGRATION.md`, `unlocker-tool/app/src/screens/Consent.tsx`, `FINDINGS.md`, repository tree. Actions runs of `build-firmware.yml`. Commit list for `unlocker-tool/`.
- https://crosspointreader.com/api/build/latest and https://crosspointreader.com/api/build/firmware?device=x4pro (image of 5,288,400 bytes, SHA-256 4a94f856132ebbc08962ca17cb2a26ef08c4783a78dd5543997786ffee97447c).
- pioarduino/platform-espressif32, tag 55.03.311 @ 2a01b8848872983802e5f6f17d0b004df659b3c9: `platform.json`, `builder/main.py`, `builder/frameworks/arduino.py`, `boards/esp32-s3-devkitc1-n16r8.json`.
- espressif/arduino-esp32, tag 3.3.11 @ 189089bb76e74978dc95abebefdad42b0d421ba9: `cores/esp32/esp32-hal-misc.c`, `cores/esp32/main.cpp`, `tools/pioarduino-build.py`, `package/package_esp32_index.template.json`. Release 3.3.11 asset `esp32s3-libs-3.3.11.zip`, member `esp32s3-libs/dio_opi/include/sdkconfig.h` (read by range request; the rest of the archive was not downloaded).
- espressif/esp32-arduino-lib-builder, `release/v5.5` @ 5a3e8902334ef9d028194901ba863d704fdeafb4: `configs/defconfig.common`.
- espressif/esp-idf, tag v5.5: `components/bootloader/sdkconfig.rename`.
- t0mg/eenk, `main` @ aad3cac01b6dd9dce5a0974a5809258ca679b856: `README.md`, `AGENTS.md`, `platformio.ini`, `partitions.csv`, `docs/pages/userguide.md`, `docs/pages/home.md`, `docs/pages/build.md`, `credits.md`, `src/fwupdate/README.md`, `OtaBootSwitch.h`, `OtaBootSwitch.cpp`, `OtaSlotDesc.h`, `FirmwareFlasher.h`, `FirmwareBoardTag.h`, `SdFirmwareUpdate.h`, `SdFirmwareUpdate.cpp`, `src/ui/SettingsView.cpp`, `src/os/BootManager.cpp`, `src/engine/InkInputHandler.cpp`, `src/main.cpp`. Releases list, release notes v0.2.0, v0.2.2, v0.2.3. Issue #3 with comments. Commit b7b102d.
- TiJof/eenk, `main` @ fb1b9fa3047bde573b9f75c5fc4d44ecbf916036: the same `src/fwupdate/` files, `README.md`, `AGENTS.md`, `platformio.ini`, `partitions.csv`, `src/ui/SettingsView.cpp`, repository tree, releases list (empty). Compare fb1b9fa...aad3cac.
- Josh-writes/microslate-firmware, `main` @ 7a0ea0d311f3de3271b1f11a94c8f57999a5d64c: `README.md` and its history (f04fabe, 9ff9ada, b8d5c09, f8bec30), `platformio.ini`, blame of both, all release notes (v1.0.0 to v3.0.6), commit messages since 2026-11-01, issue search.
- Josh-writes/crosspoint-microslate releases v2.0.0-ms1 (2026-11-20) and v2.1.0-ms1 (2026-12-15); Josh-writes/crossink-microslate releases v1.6.1-ms1 (2026-11-20) and v2.0.0-ms1 (2026-12-15): release notes.
- Free-Ink/freeink-sdk, `main` @ cd6703041e713ea641fb70086e8ec64529e3a5c2: recursive tree, `docs/xteink-x4pro-support.md`, `docs/xteink-x4c-support.md`, `docs/README.md`, `README.md`, `libs/hardware/XteinkDetect/include/XteinkDetect.h`; branch list (35 branches, each asked for the Licorice file); path history; PR #249.
- davozola/Inkwell @ 81ce2c18c731624160752921d231cec2d1c88ef4: `README.md`. Read to rule it out.
- Not primary, read only to locate claims: https://einktools.com/xteink-firmware (fetched, HTTP 200); jellydn/my-kindle `resources/links.md` and `README.md`; MaxRink/x4c-travel `docs/FIRMWARE_COMPARISON.md`; Pauked/inkwell `README.md`.
- Could not be read: https://www.reddit.com/r/xteinkereader/comments/1x7toa9/inkwell_firmware_launcher/ (HTTP 403). The GitHub Actions artifacts `firmware-x4pro.bin` (login required; not attempted).
