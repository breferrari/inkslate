---
date: 2026-12-27
question: As of 2026-12-27, can an Xteink X4 Pro hold a reader firmware (CrossPoint Reader or stock XTOS Licorice) and a separate custom firmware in different flash app slots at the same time, and switch between them on the device without a PC?
status: partially answered
---
# Can an Xteink X4 Pro hold a reader firmware and a separate custom firmware in different app slots, and switch between them on the device without a PC?

Short repo names used below, each pinned in "Sources":

| Short | Repository | Commit |
|---|---|---|
| `CP` | crosspoint-reader/crosspoint-reader (`develop`) | 4298ea7fb49af0cf30e35b35b929031a9ad1b3ec |
| `TOOLS` | crosspoint-reader/crosspoint-tools (`master`) | 11073cb2cae45f564559f95ff4302a6e1fe57625 |
| `EH` | crosspoint-reader/escape-hatch | 122aaa5511d0a40da1ec3cae1a92f66a6c4fab36 |
| `EMU` | kycube/x4pro-emu | 7df1a46360e16ab9b1165f883572020dbf84b7c9 |
| `XTYPE` | arussellturner/XType | b2d01aa7775a384626c978314acfc6650d10fe63 |
| `MS` | Josh-writes/microslate-firmware (`main`, v3) | 7a0ea0d311f3de3271b1f11a94c8f57999a5d64c |
| `DRAFT` | clackups/draftling | 0155ead1866d6e8d7fa549177ccdb92f641068c4 |
| `SDK` | Free-Ink/freeink-sdk (`main`) | cd6703041e713ea641fb70086e8ec64529e3a5c2 |
| `DSN` | Free-Ink/dessen (`master`) | 7a281f70de44c2f4f0c79be18e79d2d81898e3b2 |
| `DSNCLI` | Free-Ink/dessen-cli (`main`) | 388b8885c2bebd5455932fd402ae49557e9a110a |
| `IDF` | espressif/esp-idf | tag v6.1.1 |

**Answer.**
- Yes for CrossPoint + a custom firmware. The X4 Pro has exactly two OTA app slots and one otadata partition, under both the stock table and CrossPoint's own (`TOOLS` `src/lib/flasher.js` L254-264; `CP` `partitions.csv` L1-7). Three published firmwares document dual boot with CrossPoint on the X4 Pro, with a menu item on each side that selects the other slot and restarts: XType (`XTYPE` `README.md` L59-65, L110-127), MicroSlate v3 (`MS` `README.md` L15, L51-52; `MS` `src/microslate_switch.h` L123-131) and eenk (TiJof/eenk `README.md` L9).
- The cost: with two slots, each firmware's self-update targets the slot the other one lives in. CrossPoint's Wi-Fi OTA and SD update both write `esp_ota_get_next_update_partition(nullptr)` (`CP` `src/network/OtaUpdater.cpp` L114; `CP` `src/network/FirmwareFlasher.cpp` L285). XType and MicroSlate therefore ship a patched CrossPoint that refuses to self-update (`XTYPE` `README.md` L119-121; `MS` `src/microslate_switch.h` L133-135). eenk is the exception: it runs beside an unpatched CrossPoint, switches to it from its own menu, and comes back by being installed again through CrossPoint's SD update ([the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 3).
- Stock Licorice as one half: the two images can share the flash, since Licorice and CrossPoint use the same stock bootloader and table and the web flasher writes app-only into the inactive slot (`TOOLS` `src/pages/install/FlashTools.jsx` L327-330; `EMU` `docs/stock-licorice.md` L29). But no primary source shows a way to leave Licorice for the other slot on the device, and every observed Licorice OTA wrote the other slot (`EMU` `docs/stock-licorice.md` L27, L102, L186). A round trip with Licorice is not documented anywhere and needs a device test. The "Inkwell" launcher could not be traced to a repository.

## Evidence

### 1. Partition tables

**1a. CrossPoint's own table (what the `x4pro` env builds with).** `[env:x4pro]` has `extends = base` and `board = esp32-s3-devkitc1-n16r8` (`CP` `platformio.ini` L491-493). `[base]` sets `board_build.flash_mode = dio`, `board_build.flash_size = 16MB`, `board_build.partitions = partitions.csv` (`CP` `platformio.ini` L145-147) and `board_upload.offset_address = 0x10000` (L36). The `x4pro` env does not override the partitions file. `CP` `partitions.csv` L1-7:

| Name | Type | SubType | Offset | Size |
|---|---|---|---|---|
| nvs | data | nvs | 0x9000 | 0x5000 (20 KB) |
| otadata | data | ota | 0xe000 | 0x2000 (8 KB) |
| app0 | app | ota_0 | 0x10000 | 0x640000 (6,553,600 B) |
| app1 | app | ota_1 | 0x650000 | 0x640000 (6,553,600 B) |
| spiffs | data | spiffs | 0xc90000 | 0x360000 (3,538,944 B) |
| coredump | data | coredump | 0xFF0000 | 0x10000 (64 KB) |

Two app slots, no factory slot, one otadata. The rows run from 0x9000 to 0x1000000 with no gap, so no flash is unallocated (arithmetic on the rows). The CrossPoint 2.1.0 X4 Pro image is 5,360,960 bytes (asset `crosspoint-2.1.0-x4pro.bin` of release 2.1.0), leaving 1,192,640 bytes of a 0x640000 slot.

**1b. Stock table (7.x and Licorice).** Four first-hand readings agree:

| Name | SubType | Offset | Size |
|---|---|---|---|
| nvs | nvs | 0x9000 | 0x5000 |
| otadata | ota | 0xE000 | 0x2000 |
| app0 | ota_0 | 0x10000 | 0x7E0000 (8,257,536 B) |
| app1 | ota_1 | 0x7F0000 | 0x7E0000 (8,257,536 B) |
| spiffs | spiffs | 0xFD0000 | 0x14000 (80 KB) |
| coredump | coredump | 0xFE4000 | 0x1C000 (112 KB) |

- `TOOLS` `src/lib/flasher.js` L254-264: "Factory X4 Pro layout, verified against a 16 MB full-flash dump."
- `TOOLS` `unlocker-tool/README.md` L69-80, which adds "app1/ota_1 @ 0x7f0000 (0x7e0000)   # blank on a factory device".
- `EMU` `docs/device/partitions.md` L5-15, decoded from a 2026-09-06 dump: "otadata (0xE000): entry 0 `seq=1 state=2 (VALID) crc=0x4743989a`; entry 1 erased." and bootloader "ESP-IDF v6.0.1 second-stage bootloader, built Aug 14 2026" (L19).
- `SDK` `docs/xteink-x4pro-support.md` L366-375. The X4 Classic has the same offsets (`SDK` `docs/xteink-x4c-support.md` L113-116).
- Licorice did not change it: see part 7a.

Also two slots, no factory slot, no unallocated space.

**1c. Which table a CrossPoint X4 Pro actually has.** The official web flasher does not write a partition table on the X4 Pro. It reads the device's table, writes the image into the inactive slot, and writes a new otadata entry: "Xteink-class ESP32-S3 devices (X4 Pro, X4C). Both flash through the normal OTA-slot flow" (`TOOLS` `src/pages/install/FlashTools.jsx` L327-330; flow in `TOOLS` `src/lib/flasher.js` L842-906, destination chosen at L873, size check at L874-875). A unit installed that way keeps the stock table with 0x7E0000 slots, and the firmware it ran before stays in the other slot. `EMU` `docs/hardware.md` L36-39 says the same: "The community installs CrossPoint by writing only the app at 0x10000 over the stock bootloader and stock table". The 0x640000 table applies only when something writes CrossPoint's table to 0x8000, for example XType's `scripts/flash_dual.sh` ("It writes the stock bootloader, a two-slot partition table (partitions_dual.csv)", `XTYPE` `scripts/flash_dual.sh` L7-8; write at L136: `0x0 "$BOOT" 0x8000 "$TABLE" 0x10000 "$BIN" 0x650000 "$OTHER"`).

**1d. Image sizes, for fit.**

| Image | Bytes | Source |
|---|---|---|
| CrossPoint 2.1.0 x4pro | 5,360,960 | release 2.1.0 asset |
| Stock 7.2.4 | 5,503,680 | `EMU` `docs/device/flash-crosspoint-log.txt` |
| Stock 7.0.8 (decrypted) | 6,792,544 | `TOOLS` `unlocker-tool/README.md` L52; `TOOLS` `public/firmware/x4pro-stock-en.bin` |
| Stock 7.6.8 | 6,250,640 | `EMU` `docs/stock-licorice.md` L14 |
| Licorice 261013 | 5,821,312 | same, L14 |
| Licorice 26102901 | 6,446,912 | same, L96 |
| Licorice 26110701 | 6,137,296 | same, L180 |
| MicroSlate's CrossPoint build for x4pro (v2.1.0-ms1) | 5,362,800 | Josh-writes/crosspoint-microslate release asset `crosspoint-x4pro.bin` |
| MicroSlate's CrossInk build for x4pro (v2.0.0-ms1) | 5,816,448 | Josh-writes/crossink-microslate release asset `crossink-x4pro.bin` |

All fit a stock 0x7E0000 slot. A 0x640000 slot holds 6,553,600 bytes: stock 7.0.8 does not fit, and `TOOLS` `src/lib/flasher.js` L254-256 warns "the Pro's current stock image is larger than the generic CrossPoint layout's 0x640000-byte slots".

### 2. Secure boot, flash encryption, "USB-locked" units

- **One unit, read directly.** `EMU` `docs/device/efuse-summary.txt` (esptool eFuse summary of the author's X4 Pro): `SPI_BOOT_CRYPT_CNT ... = Disable` (L108), `SECURE_BOOT_EN ... = False` (L119), `DIS_DOWNLOAD_MODE ... = False` (L122), `ENABLE_SECURITY_DOWNLOAD ... = False` (L124), `SECURE_VERSION ... = 0` (L125), `DIS_USB_SERIAL_JTAG ... = False` (L171), `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE ... = False` (L176), all `KEY_PURPOSE_n = USER` (L113-118). Summarised at `EMU` `docs/hardware.md` L17: "no secure boot, no flash encryption, all key purposes USER, USB Serial/JTAG enabled". After the Licorice update: "no flash encryption, no secure boot, `SECURE_VERSION` 0, download mode open. The update locked nothing." (`EMU` `docs/stock-licorice.md` L29-31), re-read after all three Licorice updates (`EMU` `CLAUDE.md` L153-155). That unit was written over USB with plain esptool into both slots (`EMU` `docs/device/flash-crosspoint-log.txt`). It enumerates as 0x303A:0x1001 "USB JTAG_serial debug unit" and esptool reports "Embedded PSRAM 8MB (AP_3v3)" (`EMU` `docs/device/inventory.md`; `docs/device/chip_id.txt` L8-11).
- **Stock OTA is not signed.** "Stock Xteink builds **do not** ship `CONFIG_SECURE_SIGNED_OTA`. Unlocker depends on this." (`TOOLS` `unlocker-tool/INTEGRATION.md` L36; the section is written for X3/X4.) The X4 Pro stock OTA is delivered as an AES-128-CTR encrypted `.xota` checked against a SHA-256 (`TOOLS` `unlocker-tool/README.md` L62-66). That is transport packaging, not flash encryption: "Once installed, the decrypted firmware lives in the device's app partition, so an app-slot dump over USB yields the plain, flashable image." (L67).
- **Rollback is enabled in the stock bootloader.** "The Pro's bootloader has **app-rollback enabled** — the device's own otadata sits at state `VALID` (`0x2`). An externally-flashed slot written with state `NEW` gets booted once as "pending verify" and then **rolled back** to the old slot unless the freshly-booted app self-confirms via `esp_ota_mark_app_valid_cancel_rollback()`." (`TOOLS` `unlocker-tool/README.md` L82; also `TOOLS` `src/lib/flasher.js` L395-404; `EMU` `docs/stock-firmware.md` L386-394). This matters in parts 4 and 7.
- **What "USB-locked" means, per CrossPoint.** "Some Xteink units purchased from third-party stores (e.g. AliExpress) ship with USB flashing locked from the factory." and "**You do not need this tool if you bought your device directly from xteink.com.** Those units are not locked." (`CP` `README.md` L71-75). The symptom given: "If the browser's serial device picker does not show your device ... Only reach for the unlocker if the device still doesn't appear." (L77-79). The website: "Some XTEINK readers ship with USB flashing disabled" (`TOOLS` `src/pages/home/UnlockSection.jsx` L64-67).
- **Which units can be flashed over USB.** Per the above: units bought from xteink.com, and any unit that appears as a serial device. Locked units are installed from the SD card or by the Wi-Fi OTA "Unlocker", which builds the X4 Pro's channel-specific `.xota` (`TOOLS` `unlocker-tool/README.md` L94). CrossPoint warns that on a locked unit "your only way back is via OTA, and if the firmware you flashed doesn't support OTA, **there is no way out**" (`CP` `README.md` L85-87). Draftling supports the X4 Pro on "**unlocked devices only!**" (`DRAFT` `README.md` L41).
- **Not answered by a primary source:** the mechanism of the lock (eFuse, bootloader or firmware), and whether any X4 Pro unit has secure boot or flash encryption burned. See "Unverified".

### 3. "Inkwell" and other dual-boot or multi-firmware projects

**3a. Inkwell: unanswerable from primary sources.** No repository was found. GitHub repository and code searches for "inkwell" with xteink, x4pro, ota_0, crosspoint, launcher, firmware and esp32 returned no launcher; nothing in `CP`, `TOOLS`, `EMU`, the Free-Ink org or uxjulia/CrossInk mentions it (searches run 2026-12-27). The only trail is third-party: einktools.com/xteink-firmware describes it and links a Reddit thread that could not be fetched. A web search result named `mops1k/inkwell` as an X3 reader firmware, which is a different thing, and that repository returns 404 as of 2026-12-27.

**3b. Every method found, and whether it is documented on the X4 Pro (ESP32-S3) as opposed to the X4 (ESP32-C3).**

| Project | Pairing | Table | How the user switches | Documented on X4 Pro? |
|---|---|---|---|---|
| XType (`XTYPE`) | XType + patched CrossPoint | CrossPoint's table, written with the bootloader | Menu item in each firmware | Yes, "verified on physical X4 Pro hardware" |
| MicroSlate v3 (`MS`) | MicroSlate + its own CrossPoint or CrossInk build | CrossPoint's table as the build default; app flashed alone at 0x10000 | Main-menu entry in MicroSlate, home-screen entry in the reader | Yes, README lists X4 Pro as tested; a build comment says "not yet run by us" (conflict, see 3d) |
| eenk (TiJof/eenk, fork of t0mg/eenk) | eenk + CrossPoint | "symmetric A/B partition table" shared with CrossPoint | "Options → Switch Firmware" | An `x4pro` build is released, and the maintainer says he tested it on an X4 Pro (SD flasher and full USB flash). No statement names the switch itself on an X4 Pro. Only eenk to CrossPoint is a menu item ([the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 3) |
| Draftling (`DRAFT`) | Draftling in ota_0, second slot "kept for" CrossPoint | Its own dual-OTA table | Not documented in the repository | Layout is for the X4 Pro; switching is not documented |
| Escape Hatch (`EH`) | SD flasher in ota_0 + any firmware in ota_1 | Stock dual-OTA layout | "Boot Other Slot" menu; Back + Up boot combo compiled into each firmware | An `x4pro` build exists and is distributed through the Unlocker (`TOOLS` `worker/index.ts` L1033-1039); README names no X4 Pro test |
| MicroSlate v2.1 dual-boot edition | MicroSlate + CrossPoint | CrossPoint's table | Menu | No, original X4 only |
| lvturner/x4-dual-boot | MicroSlate + CrossInk | stock X4 two-slot | Menu, raw otadata write | No, USB-locked X4 only |
| LowIO "dualboot-x4" web flasher | CrossPoint + LowIOWiki or any app .bin | "community partition table" + a custom "dual-bootloader" | Hold a face button at boot | No, "only for the (unlocked) original XTEINK X4 (esp32c3)" (third-party guide; no source repo found) |
| Launcher-X4 (juicecultus/Launcher-X4) | one app slot, firmwares take turns | single app | Reinstall from SD each time | No, "X4 v1 only" per `XTYPE` `README.md` L147-158 |
| Inkwell | unknown | unknown | unknown | Unknown, no primary source |

Every method documented on the X4 Pro uses the same mechanism: two OTA slots, otadata rewritten by the running firmware, restart. None uses a third app partition or a replacement bootloader on the X4 Pro. None involves stock Licorice as a switchable half.

**3c. XType.** XType in `ota_0`, a patched CrossPoint in `ota_1`. `XTYPE` `partitions_dual.csv` L12-17 has the same six rows as CrossPoint's table (1a), with the comment "XType sits in app0, CrossPoint in app1, and "otadata" records which of the two the bootloader starts; each firmware's "Switch to ..." menu item rewrites that record. With otadata blank the device starts app0, XType." (L5-8).
- Install: `scripts/flash_dual.sh --x4pro --replace-firmware dist/CrossPoint-XType-x4pro.bin` over USB (`XTYPE` `README.md` L107). It writes bootloader, table and both apps (`scripts/flash_dual.sh` L136) and blanks otadata.
- Switch, CrossPoint side: `other_app::partition()` takes `esp_ota_get_next_update_partition(nullptr)`, checks image magic `0xE9` and app-descriptor magic `0xABCD5432`, and `select()` calls `ota_boot::switchTo(partition())` (`XTYPE` `crosspoint/switch-to-xtype.patch` L403-421). "CrossPoint gets **Switch to XType** in all five UI themes" (`README.md` L114-117).
- "Whichever firmware you chose last keeps starting across sleep and power-off." (`README.md` L118).
- Updates: "CrossPoint's in-app OTA and SD-card firmware updates are refused in this build so they cannot overwrite XType; rebuild with `crosspoint/build.sh` and re-flash to update CrossPoint." (`README.md` L119-121; patch L158-162, L355-356, L379).
- Both firmwares share `nvs` (`README.md` L122-124).
- X4 Pro: "**Xteink X4 Pro (ESP32-S3)** images (`dist/XType-x4pro.bin` and `dist/CrossPoint-XType-x4pro.bin`) are verified on physical X4 Pro hardware: ... and dual-booting with CrossPoint." (`README.md` L59-65). "both XType -> CrossPoint and CrossPoint -> XType switching have been verified on both X4 v1 (USB-C) and X4 Pro" (L638-639). The test unit had a UC8179 panel; "SSD1677 X4 Pro builds remain untested in hardware" (L640-642).

**3d. MicroSlate (lead 1).**
- Devices (`MS` `README.md` L12-18): Seeed reTerminal Sticky, Seeed reTerminal E1001, "Xteink X4 Pro | **v3**, this branch. Tested on our own X4 Pro.", Xteink X4 Classic ("Confirmed working on hardware by a user"), original X4 on the `v2.1` branch only, X3 "Not supported yet". "The v3 files on this page are for the Sticky, E1001, X4 Pro and X4 Classic only. They do not run on the original X4." (L26).
- Conflict inside the repo: the build file says of the X4 Pro env "Experimental: FreeInk's X4 Pro profile (confirmed on hardware by FreeInk; Draftling runs on it too), not yet run by us." (`MS` `platformio.ini` L170-171). The two statements disagree. The README line is the newer one, of 2026-12-19, and the build comment is left over from 2026-11-16 ([the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 4).
- Dual boot is offered on three devices: "**E-reader next to MicroSlate** (Sticky, X4 Pro, X4 Classic): install CrossPoint or CrossInk from Settings and switch between writing and reading from the main menu." (`MS` `README.md` L51-52); `readers::supported()` is documented as "this device has reader builds (reTerminal Sticky, Xteink X4 Pro, X4 Classic)" (`MS` `src/update/readers.h` L49), and the device id is `"x4pro"` under `FREEINK_DEVICE_X4PRO` (`MS` `src/update/readers.cpp` L36-37).
- Partition table: `MS` `partitions.csv` L1-8, "Matches CrossPoint's standard partition table so their web flasher always works." Same six rows as 1a. Used by every env through `board_build.partitions = partitions.csv` (`MS` `platformio.ini` L20), env `xteink_x4pro` on `board = esp32-s3-devkitc1-n16r8` with `-DFREEINK_DEVICE_X4PRO=1` (L174-187).
- Which slot: not fixed. "Layout: the stock two-slot table (app0 0x10000, app1 0x650000). MicroSlate is in one slot, the reader in the other; they swap slots when MicroSlate updates." (`MS` `src/microslate_switch.h` L19-21). The hand-install flashes "**the app only, at 0x10000**" after `erase_region 0xE000 0x2000` (`MS` `README.md` L65-71), so on an X4 Pro that still has the stock table (slots at 0x10000 and 0x7F0000) MicroSlate runs under the stock table. The code finds the other slot by iterating app partitions, not by address (`MS` `src/microslate_switch.h` L92-105).
- How the reader gets there: MicroSlate downloads it over Wi-Fi into the other slot. "MicroSlate stays in one app slot of the stock partition table; the writer can install one reader, CrossPoint or CrossInk, into the other slot from its GitHub release (Josh-writes/crosspoint-microslate, Josh-writes/crossink-microslate: <id>-<device>.bin)." (`MS` `src/update/readers.h` L2-4). Written with `esp_ota_begin(slot, total, &ota)` on `msswitch::otherSlot()` and checked by `esp_ota_end` (`MS` `src/update/readers.cpp` L229, L260-261, L314). A copy is kept on the SD card under `/microslate/readers` (`readers.h` L8-9). After a USB install of MicroSlate, no PC is needed to add or re-add the reader.
- How the user switches: MicroSlate's main menu shows the installed reader by name; the reader's home screen has a "MicroSlate" entry (`readers.h` L5-6). Both call `esp_ota_set_boot_partition(slot)` then `esp_restart()` (`MS` `src/microslate_switch.h` L123-126). A slot is recognised by a 136-byte marker `"MSSWITCH"` at file offset 0x120, right after `esp_app_desc_t` (L47-64, L108-114).
- Updates: "A reader must not flash itself next to MicroSlate: its updater writes the other slot, which is MicroSlate. MicroSlate installs and updates the reader instead." and `selfUpdateAllowed() { return !microslatePresent(); }` (`MS` `src/microslate_switch.h` L133-135). "A MicroSlate update writes over the reader; the new version brings the same reader back after the restart." (`readers.h` L6-7).
- The readers are MicroSlate's own builds, not stock CrossPoint: release `v2.1.0-ms1` of Josh-writes/crosspoint-microslate has `crosspoint-x4pro.bin`, `crosspoint-x4c.bin`, `crosspoint-sticky.bin`; release `v2.0.0-ms1` of Josh-writes/crossink-microslate has the matching `crossink-*.bin` (both published 2026-12-15).
- MicroSlate release v3.0.6 (2026-12-19) ships `microslate-x4pro-v3.0.6.bin`; X4 Pro files exist from v3.0.0 (2026-11-16).
- The original X4 dual boot is the separate v2.1 line: assets `dualboot-v2.1.0.bin` and `microslate-v2.1.0.bin` (release v2.1.0, 2026-10-15), branch `v2.1` @ 823f346, same partition table. The earlier design, three OTA slots with `esp_ota_set_boot_partition()` + `esp_restart()`, is described by the author in `CP` issue #868 (2026-02-13, closed; CrossPoint did not adopt it).

**3e. The readme.club guide (lead 2).** Third-party; used only to find its tools. "Dualbooting the X4 made simple", by "Low", published 2026-10-06, states it is "only for the (unlocked) original XTEINK X4 (esp32c3)" and does not claim X4 Pro support. It relies on a web flasher at lowio.xyz/tools/dualboot-x4/ that writes a "dual-bootloader", the "community partition table" (app slots at 0x10000 and 0x650000, each app under 6.25 MB) and two app images. The second slot is chosen by holding a face button at boot, and it warns that an in-app update overwrites the other slot. No source repository for that flasher or bootloader was found: the guide links only the author's GitHub account (LowFlowIO), whose public repositories as of 2026-12-27 include none named for dual boot. Not documented on the X4 Pro. A replacement second-stage bootloader is a different mechanism from otadata switching; it is the only project found that selects the slot from outside both firmwares (relevant to part 7d).

**3f. Draftling (lead 3).** "A writerdeck firmware for ESP32 and Linux devices" (repository description), ESP-IDF based, with a web flasher at flasher.draftling.art (clackups/draftling-flasher @ 8a5dcb8). It supports the "Xteink X4 Pro and Xteink X4 Classic (**unlocked devices only!**)" (`DRAFT` `README.md` L41), built on the FreeInk SDK's reverse engineering (`README.md` L875-877).
- It flashes its own partition table on the X4 Pro, `DRAFT` `firmware/partitions_xteink_x4_pro.csv` L27-31 (selected by `CONFIG_PARTITION_TABLE_CUSTOM_FILENAME`, `firmware/sdkconfig.defaults.xteink_x4_pro` L14):

| Name | Type | SubType | Offset | Size |
|---|---|---|---|---|
| nvs | data | nvs | 0x9000 | 0x4000 |
| otadata | data | ota | 0xd000 | 0x2000 |
| phy_init | data | phy | 0xf000 | 0x1000 |
| ota_0 | app | ota_0 | 0x10000 | 0x7F0000 (8,323,072 B) |
| ota_1 | app | ota_1 | 0x800000 | 0x7F0000 (8,323,072 B) |

  This differs from both the stock table and CrossPoint's: otadata is at 0xd000 not 0xe000, nvs is 0x4000, the second slot starts at 0x800000, and there is no spiffs or coredump. The last 0x10000 bytes of flash (0xFF0000 onward) are unallocated (arithmetic on the rows).
- Stated purpose: "Draftling runs from ota_0; ota_1 is left empty." and "a stock or Crosspoint image fits in either slot too" (csv L6-7, L18-20); "Keeping an OTA layout here means the device can be returned to stock, or moved to Crosspoint, without having to re-flash a partition table over USB first." (L13-15; same in `CHANGELOG.md` L2017-2025 and `HARDWARE.md` L255-256 under "## Xteink X4 Pro" at L227).
- Coexistence with a reader is acknowledged: "The Seeed reTerminal Sticky and the Xteink X4 Pro / X4 Classic also have two app slots, but they keep the second one for another firmware (Crosspoint, side by side with Draftling), which an update would overwrite. They are updated over USB with the web flasher." (`DRAFT` `docs/firmware-update.md` L9-12). The build option that offers SD/Wi-Fi self-update is "Off for the boards whose second slot is kept for another firmware (the reTerminal Sticky and the Xteink X4 boards dual-boot Crosspoint): an update would overwrite it." (`DRAFT` `firmware/main/Kconfig.projbuild` L1988-1991).
- What is not documented: how to put CrossPoint into `ota_1` next to Draftling, and how to switch. A code search of the repository found `esp_ota_set_boot_partition` only in the self-update installer (`DRAFT` `firmware/components/fw_update/fw_update.c` L222), and the README has no "switch firmware" item. Draftling documents that the layout leaves room for CrossPoint and that the two are meant to sit side by side, but not a working round trip on the X4 Pro.

**3g. eenk and Escape Hatch.**
- eenk: "Because `eenk` shares the symmetric A/B partition table with CrossPoint, both USB-unlocked and USB-locked X3/X4/X4 Pro devices can **dual-boot `eenk` alongside CrossPoint** (flashing `x3x4-firmware.bin` / `x4pro-firmware.bin` from MicroSD or via the OTA-aware Web Flasher) and switch back in ~1 second from **Options → Switch Firmware** or the **Story Menu**." (TiJof/eenk @ fb1b9fa `README.md` L9). The source was read afterwards: see [the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 3.
- Escape Hatch: "`partitions.csv` matches the device's stock 16 MB dual-OTA layout (`otadata` + `ota_0` + `ota_1`) ... Escape Hatch is uploaded to **`ota_0`** (`offset_address = 0x10000`); a flashed firmware lands in **`ota_1`**." (`EH` `README.md` L110-114). "**Boot Other Slot** points the bootloader at the *other* OTA app partition and reboots into it ... It first checks that slot actually starts with a valid app image (`0xE9` magic)" (L23-26). Coming back needs code in the other firmware: "The stock second-stage bootloader can't read buttons — only the firmware that boots can — so this check has to run inside *each* firmware, as the first line of `setup()`." (L166-168), via `freeink::recovery::checkBootCombo()` from the SDK's `RecoveryBoot` lib, combo Back + Up (L162-164). Build env `pio run -e x4pro` (L81).

### 4. How the boot slot is switched, and what two firmwares do to each other's OTA

**ESP-IDF** (`IDF` `docs/en/api-reference/system/ota.rst`, published as the v6.1.1 ESP32-S3 OTA page):
- Selection: "For factory boot settings, the OTA data partition should contain no data (all bytes erased to 0xFF). In this case, the ESP-IDF second stage bootloader boots the factory app if it is present in the partition table. If no factory app is included in the partition table, the first available OTA slot (usually ``ota_0``) is booted." (L30). "After the first OTA update, the OTA data partition is updated to specify which OTA app slot partition should be booted next." (L32).
- Where an update goes: "The OTA operation functions write a new app firmware image to whichever OTA app slot that is currently not selected for booting. Once the image is verified, the OTA Data partition is updated to specify that this image should be used for the next boot." (L15).
- `esp_ota_get_next_update_partition`: "Finds next partition round-robin, starting from the current running partition." and, of its argument, "The result of this function is never the same as this argument." (`IDF` `components/app_update/include/esp_ota_ops.h` L283-290).
- `esp_ota_set_boot_partition` verifies the target image first (`image_validate(partition, ESP_IMAGE_VERIFY)`, `IDF` `components/app_update/esp_ota_ops.c` L849-855), then writes otadata with state `ESP_OTA_IMG_NEW` when rollback is enabled or `ESP_OTA_IMG_UNDEFINED` when not (`ota.rst` L141-142).
- Rollback states (`ota.rst` L83-91): `ESP_OTA_IMG_VALID` and `ESP_OTA_IMG_UNDEFINED` "None restriction. Will be selected."; `ESP_OTA_IMG_INVALID` and `ESP_OTA_IMG_ABORTED` "Will not be selected."; `ESP_OTA_IMG_NEW` "If CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE option is set it will be selected only once. In bootloader the state immediately changes to ``ESP_OTA_IMG_PENDING_VERIFY``."; `ESP_OTA_IMG_PENDING_VERIFY` "it will not be selected, and the state will change to ``ESP_OTA_IMG_ABORTED``."
- "the application must confirm its operability by calling `esp_ota_mark_app_valid_cancel_rollback` function, otherwise the application will be rolled back upon reboot. ... Thus, a new application has only one attempt to boot successfully." (`ota.rst` L96). "Only ``OTA`` partitions can be rolled back. Factory partition is not rolled back." (L122).
- Partition table rules: "Partitions of type `app` have to be placed at offsets aligned to 0x10000 (64 KB)." and the otadata partition "should be 0x2000 bytes in size." (ESP-IDF v6.1.1 partition tables guide, as read on 2026-12-27).

**Consequence for two different firmwares in two slots.** With exactly two OTA slots, the slot that is "currently not selected for booting" (`ota.rst` L15) is always the other firmware.
- **CrossPoint Wi-Fi OTA** takes `esp_ota_get_next_update_partition(nullptr)` (`CP` `src/network/OtaUpdater.cpp` L114), `esp_ota_begin(updatePartition, OTA_SIZE_UNKNOWN, &otaHandle)` (L121), `esp_ota_write` (L164), `esp_ota_end` (L194), then `esp_ota_set_boot_partition(updatePartition)` (L200). Its only content checks are the chip id and an embedded board tag (L130-163). Nothing checks whether another firmware is in that slot.
- **CrossPoint SD-card update** does the same: `esp_ota_get_next_update_partition(nullptr)` (`CP` `src/network/FirmwareFlasher.cpp` L285), raw erase and write (L329, L345), then `ota_boot::switchTo(dest)` (L356).
- So an unpatched CrossPoint self-update erases the other firmware and boots the new CrossPoint from that slot. The old CrossPoint stays in its original slot.
- **Stock firmware OTA** behaves the same (part 7b).
- **A fourth way, found afterwards:** leave CrossPoint unpatched and let its SD update put the other firmware back each time the user returns to it, as eenk does ([the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 3).
- **The three ways the other projects handle it:** refuse the reader's self-update and reflash over USB (`XTYPE` `README.md` L119-121); refuse it and let the other firmware install and update the reader (`MS` `src/microslate_switch.h` L133-135); turn off the custom firmware's own self-update on these boards (`DRAFT` `firmware/main/Kconfig.projbuild` L1988-1991).
- The only update that leaves the other slot alone rewrites a firmware's slot from outside it: USB, or a flasher running from the other slot. ESP-IDF does not update the running slot in place (`esp_ota_begin` on the running partition fails, "cannot update in place", v6.1.1 OTA page, as read).

**How CrossPoint itself switches slots.** `ota_boot::switchTo` writes otadata directly: "Switch the bootloader's selected app partition to `dest` by writing a fresh otadata entry into the inactive otadata slot. Bypasses esp_ota_set_boot_partition's esp_image_verify call." (`CP` `src/network/OtaBootSwitch.h` L35-38). It picks the new sequence "assuming 2 OTA partitions (matches our partitions.csv with ota_0 + ota_1)" (`CP` `src/network/OtaBootSwitch.cpp` L57-60), writes state `kOtaImgNew` (L65) and a CRC over the 4-byte sequence (L66; `OtaBootSwitch.h` L32). It locates otadata by partition type, not by address (`OtaBootSwitch.cpp` L17-18).

**Rollback on the X4 Pro.** Because the stock bootloader has rollback enabled (part 2), a firmware entered through an otadata entry in state `NEW` is booted once as pending-verify and must call `esp_ota_mark_app_valid_cancel_rollback()`, or the next reset returns to the previous slot (`TOOLS` `unlocker-tool/README.md` L82; `TOOLS` `src/lib/flasher.js` L395-404). A custom firmware meant to be switched into on this device has to confirm itself on each such boot. A firmware built on the prebuilt Arduino-ESP32 3.3.x libraries, as stock CrossPoint is, does so in `initArduino()` without code of its own; one built on plain ESP-IDF has to make the call itself ([the follow-up](2026-12-27-x4pro-dual-boot-followup.md), part 1). lvturner/x4-dual-boot records the same two traps on the X4: rollback unless the app self-confirms, and a slot switch that is "done by **writing otadata directly**" (`README.md` L28-37).

### 5. Free-Ink SDK and a standalone X4 Pro firmware

- **A library set, not a firmware.** "FreeInk is a set of libraries, not an app — copy the [base] + the [env:*] you need into your own project's platformio.ini" (`SDK` `platformio.sample.ini` L8-9). It carries a sample `[env:x4pro]`: `board = esp32-s3-devkitc1-n16r8  ; 16 MB flash + 8 MB PSRAM (matches the X4 Pro dump)`, `-DBOARD_HAS_PSRAM`, `-DFREEINK_DEVICE_X4PRO=1` (`SDK` `platformio.sample.ini` L345-352).
- **Boards listed.** `SDK` `README.md` "Supported devices" (L131 onward) has the row "**Xteink X4 Pro** | ESP32-S3 | SSD1677, UC8179, **or UC8279** (per batch) | 800×480 B/W | GT911 touch, dual warm/cold frontlight, native 1-bit SDMMC, BM8563 RTC, CW2017 battery gauge; controller auto-detected at boot" (L144). Board profiles in `SDK` `libs/hardware/BoardConfig/include/BoardConfig.h`: XTEINK_X4 (L1143), XTEINK_X3 (L1180), XTEINK_X3_UC8279 (L1219), M5STACK_PAPER_COLOR (L1245), PAPER_MONO (L1301), MURPHY_M3 (L1343), MURPHY_M4 (L1377), SILKSCREEN (L1448), LILYGO_T5S3 (L1484), M5PAPER_V11 (L1552), M5PAPER_S3 (L1627), EEGO_A4 (L1686), STICKY (L1769), WS_EPAPER_397 (L1865), METALIO_EINK4 (L1906), PICCO (L1948), METALIO_EINK4_PLUS (L2047), SEEED_E1001 (L2109), XTEINK_X4_PRO (L2151), XTEINK_X4_CLASSIC (L2314), ONEPAGE (L2374).
- **Display.** Drivers exist for all three controllers: `libs/display/FreeInkDisplay/src/driver/Ssd1677Driver.{h,cpp}`, `Uc8179Driver.{h,cpp}`, `Uc8279X4Driver.{h,cpp}`, plus `X4ProTextAa.h` and LUTs `lut/X4ProImageLuts.h`, `lut/X4ProTextAaLuts.h` (`SDK` tree). "`FREEINK_DRIVER_SSD1677`, `FREEINK_DRIVER_UC8179`, `FREEINK_DRIVER_UC8279_X4`, `FREEINK_CAP_TOUCH`, and `FREEINK_CAP_FRONTLIGHT` auto-enable." (`SDK` `docs/xteink-x4pro-support.md` L14-16). The controller is probed at boot by `applyXteinkDisplayController()` from `XteinkDetect.h` (L26-31); the profile default is `DisplayController::SSD1677` (`BoardConfig.h` L2155). BOE 4.28 panels (VER 0x40/0x41/0x42) are "Pending hardware validation" (doc L54). Display pins: SCLK 12, MOSI 11, CS 13, DC 18, RST 14, BUSY 6 (L98-106).
- **Touch.** GT911 at I2C 0x5D on SDA39/SCL38, `{TouchController::Gt911, ...` (`SDK` `BoardConfig.h` L2192-2204; doc L163-204).
- **Buttons.** Left/Right/Power on GPIO0/7/3, Home as a GT911 capacitive key bit (`SDK` `docs/xteink-x4pro-support.md` L210-230, L388). "GPIO0 is a boot" strapping pin (`BoardConfig.h` L2179).
- **SD.** "**SDMMC, not SPI — CONFIRMED WORKING on hardware.**" native 1-bit (doc L274); the consumer build must set `USE_BLOCK_DEVICE_INTERFACE=1` (L16-17).
- **Battery gauge.** `{39, 38, 400000, 0x63, 0, 0, GaugeType::Cw2017}` (`SDK` `BoardConfig.h` L2247).
- **RTC.** BM8563 driven as `RtcType::Pcf8563` at I2C 0x51 (`SDK` `BoardConfig.h` L2249-2253).
- **Frontlight.** Dual warm/cold LEDC PWM on GPIO8 (cool) and GPIO9 (warm) through `FrontlightManager` (`SDK` `docs/xteink-x4pro-support.md` L346-362).
- **Status.** "**All peripherals are up:** display, buttons, frontlight, RTC, SDMMC, **GT911 touch + capacitive Home key**, and the **CW2017 battery percentage**." (doc L391-394).
- **Wi-Fi.** The SDK has no Wi-Fi driver of its own. Its network libraries sit on the Arduino-ESP32 core: `freeink::SecureClient` is "an Arduino `Client` doing TLS 1.3 over `WiFiClient`" (`SDK` `README.md`, section "Networking — TLS 1.3 (`SecureNet`)"). Wi-Fi comes from the framework the firmware is built on.
- **Slot switching helper.** `libs/hardware/RecoveryBoot` exists in the SDK tree (`include/`, `src/`, `library.json`); its use is documented in `EH` `README.md` L162-174.
- **Proof by existence.** Standalone third-party firmwares for the X4 Pro built on these profiles: XType (`XTYPE` `README.md` L51-65), MicroSlate v3 (`MS` `platformio.ini` L174-187), and, on ESP-IDF using the SDK's reverse engineering, Draftling (`DRAFT` `README.md` L875-877).

### 6. dessen app size and RAM

- **Documented default: 64 KB.** "**Memory:** one fixed block, 64 KB today (see `sdk/app.ld`). No `malloc` is wired up; use static and stack storage. Keep big arrays modest. (On PSRAM boards this cap can be raised per-app later; ask if you need it.)" (`DSN` `docs/writing-apps.md` L666-668). Linker script: `MEMORY { ram (rwx) : ORIGIN = 0, LENGTH = DEFINED(APP_MEM) ? APP_MEM : 64K }` (`DSN` `sdk/app.ld` L7). The README table: "Xteink X3, X4 | ESP32-C3 | keys | 64 KB" and "Xteink X4 Pro | ESP32-S3 + PSRAM | touch and keys | more, with PSRAM", with no number (`DSN` `README.md` L104-105).
- **Firmware cap: 4 MB with PSRAM, 128 KB without.** `CP` `src/activities/plugins/DessenAppActivity.h` L28-36:
  ```
  // Every app gets one fixed block; nothing else is allocated while it runs.
  // The app declares how much memory it wants in its image header; we allocate
  // exactly that (one block), capped for sanity. On PSRAM boards a block over
  // ~4 KB lands in PSRAM automatically, so apps can ask for hundreds of KB.
  #ifdef BOARD_HAS_PSRAM
    static constexpr uint32_t MAX_APP_MEMORY = 4u * 1024 * 1024;
  #else
    static constexpr uint32_t MAX_APP_MEMORY = 128u * 1024;  // C3: internal RAM only
  #endif
  ```
  The X4 Pro envs define `-DBOARD_HAS_PSRAM` (`CP` `platformio.ini` L503, L761). Code, data and stack share that one block, and the loader rejects an image whose declared memory is smaller than the file or above the cap (`CP` `src/activities/plugins/DessenAppActivity.cpp` L50-56).
- **CLI rule.** "`APP_MEM` is at most 64 KB; for an app that `requires` `psram`, at most what a PSRAM board gives an app (4 MB)." (`DSNCLI` `docs/dsn.md` L199-200). The ceiling checked for an app meant for every board is "61,440 B ... (64 KB less a 4 KB buffer kept free)" (L203, L310). A PSRAM app "links within 128 KB, `--defsym=APP_MEM=131072` in its `.cargo/config.toml`, not 64 KB: one line to raise, up to what a PSRAM board gives an app (4 MB)" (L90-93). `x4pro` is a listed device with `psram = true` (`DSNCLI` `devices.toml` L101-108).
- So: 64 KB by default on every board; up to 128 KB accepted by the firmware on an ESP32-C3 but held to 64 KB by the CLI; up to 4 MB on an ESP32-S3 with PSRAM when the app declares `requires` `psram`.
- **Storage.** An app is "`<plugin dir>/app.bin`" on the SD card, "run by a small RV32IM interpreter" (`CP` `platformio.ini` L288-289), and "an app lives on the card and runs in memory" (`DSNCLI` `docs/dsn.md` L301). A dessen app uses no flash app slot, which makes it the alternative to dual boot.
- **Release status.** PR #4559 "feat: Adds dessen runtime for custom home launchers" was merged into `develop` on 2026-12-25 (merge commit a7821a29aa61677a0a768dd84dfc60a0404b74ff). The latest release, 2.1.0, was published 2026-12-15, and its `platformio.ini` has no "dessen" (checked at tag 2.1.0). So as of 2026-12-27 dessen is on `develop` only and in no released CrossPoint build, for the X4 Pro or any other device. On `develop` it is "Enabled for every env through [base]" (`CP` `platformio.ini` L288-296), which includes `x4pro`. The dessen README still says "CrossPoint's dessen support is in review" (`DSN` `README.md` L112-113), which is out of date.

### 7. Stock XTOS Licorice as one half of a dual boot

**7a. Licorice's flash layout.**
- **Same partition table and bootloader as stock 7.x.** After the first Licorice OTA (261013, taken 2026-10-13): "**Bootloader, partition table, coredump: unchanged.**" (`EMU` `docs/stock-licorice.md` L29). After 26102901: "Bootloader, partition table and coredump are unchanged" (L104). After 26110701: "Below 0x10000 only NVS and otadata's second sector changed (bootloader and partition table unchanged)" (L187-188). So Licorice runs under the table in 1b: two app slots of 0x7E0000 (8,257,536 bytes) at 0x10000 and 0x7F0000, bootloader "ESP-IDF v6.0.1 ... built Aug 14 2026" (`EMU` `docs/device/partitions.md` L19).
- **What Licorice is.** "the image calls itself **XTOS Licorice 261013** and was built from a different project"; `esp_app_desc` project `dragon_example`, ESP-IDF "v6.1-dirty", IROM load address "0x42000020 (the default layout)" (`EMU` `docs/stock-licorice.md` L4-5, L10-16).
- **App image sizes.** 261013: 5,821,312 bytes; 26102901: 6,446,912 bytes; 26110701: 6,137,296 bytes (`EMU` `docs/stock-licorice.md` L14, L96, L180). Free space in a 0x7E0000 slot: 2,436,224, 1,810,624 and 2,120,240 bytes (arithmetic).
- **Other flash it uses.**
  - `spiffs` (0xFD0000, 80 KB): "is now a LittleFS holding `/radio/wifi_known.bin` and `/radio/bt_bonds.bin`. Every earlier dump had a SPIFFS there with only `/README.md`." (L32-33); 26102901 adds `wifi_last.bin` and `excerpt_digest.bin` (L106-107). "The firmware formats it again at the next mount." when blanked (L35-36).
  - `nvs` (0x9000, 20 KB): a new namespace `fw` (`pwr_off`, `rd_combo`, `home_app`, `lang`, `tz_min`) beside `user_config`, `hw_calib`, `phy`, `nvs.net80211` (L37-38); later `fw/boot_pin_fw` (startup passcode digest), `nimble_bond/local_irk_1`, `fw/wifi_on` (L109-111), and a DRM device key in `drm_os_prod/keys` (L193-195). `hw_calib/screenType` selects the panel controller (`EMU` `docs/device/partitions.md` L26).
  - No `nvs_keys` partition and no eFuse key: "the six key blocks still blank, so the DRM device key below lives in NVS only" (`EMU` `docs/stock-licorice.md` L190-191).
  - No fonts or assets partition exists in the table. Licorice keeps user data on the SD card: mini apps at `/sdcard/XTApps/<app_id>/` (L77), DRM licences under `/sdcard/XTData/drm/` (L196).
- **What a second firmware shares with it.** NVS and the 80 KB `spiffs` partition are common to both slots. CrossPoint on the stock table reads `hw_calib/screenType` from the same NVS (`EMU` `docs/hardware.md` L39-40). A second firmware that reformats `spiffs` or erases NVS removes Licorice's Wi-Fi list, pairing and DRM key. Whether CrossPoint or a custom firmware leaves those intact is not documented.
- **Does Xteink publish the image and flashing instructions?** Not as a plain file with offsets, as far as could be read. Xteink serves updates through `GET http://api-prod.xteink.cc/api/v1/check-update?...&device_type=ESP32S3_X4_TL_SSD1677&...&ota_type=1`, which returns a `download_url` to an encrypted `.xota` (`TOOLS` `unlocker-tool/README.md` L25-60; `TOOLS` `worker/index.ts` L1104-1105). xteink.com/pages/firmware and xtcloud.xteink.com/firmware exist ("Find official XTEINK firmware updates and full-flash options.", "For USB updates, use Chrome or Edge on a computer."), but their content is rendered client-side and could not be read; no offsets were obtained. See "Unverified".

**7b. Where Licorice's update writes.**
- **Over the air: the inactive slot, every observed time.** Four consecutive stock OTAs on one unit alternated slots and left the other image intact:

| Date | Update | Written to | otadata after | Other slot after | Source |
|---|---|---|---|---|---|
| 2026-09-07 | 7.2.4 → 7.5.4 | app1 | (not stated) | app0 = 7.2.4 | `EMU` `docs/hardware.md` L31 |
| 2026-10-12 | 7.5.4 → 7.6.8 | app0 | entry 0 seq 3 | app1 = 7.5.4 | `EMU` `docs/hardware.md` L32-33 |
| 2026-10-13 | 7.6.8 → Licorice 261013 | app1 | entry 1 seq 4 VALID | "app0 still holds the pristine 7.6.8 byte for byte" | `EMU` `docs/stock-licorice.md` L27-28 |
| 2026-10-29 | Licorice 261013 → 26102901 | app0 | entry 0 seq 5 | "app1 still holds 261013 byte for byte" | same, L102-103 |
| 2026-11-10 | Licorice 26102901 → 26110701 | app1 | entry 1 seq 6 | "app0 still holds 26102901 byte for byte" | same, L186-187 |

  "The OTA wrote the other slot as always" (`EMU` `docs/stock-licorice.md` L102). So a second firmware in the inactive slot is overwritten by the next Licorice OTA. Each OTA erases the image that was two versions back ("the 7.5.4 that was in app1 is gone from the device", L28).
- **The move from old stock to Licorice** (the row of 2026-10-13) was an ordinary OTA into the inactive slot: "On 2026-10-13 the owner took the OTA update offered as "v261013" ... It is not a 7.x point release" (L3-4), and it did not rewrite the partition table or bootloader (L29). Whether the on-screen label was "Upgrade to new system" is not recorded in the source.
- **It does not repartition or lock.** "The efuses read exactly as before ... The update locked nothing." (L29-31).
- **SD-card install from Licorice.** CrossPoint's site says, for the X4 Pro, "update to the latest Licorice OS from XTEINK to enable SD card flashing. On older firmware, use the Unlocker" (`TOOLS` `src/pages/UnlockerPage.jsx` L69-73; `TOOLS` `src/pages/home/UnlockSection.jsx` L79-88). No source read says which slot that path writes or how it is triggered on the X4 Pro. The steps shown on that page ("hold the power + up buttons ... The OEM bootloader flashes CrossPoint from the SD card", `UnlockSection.jsx` L39-48) are written for the X3/X4 and name a file `update.bin`.
- **Rollback behaviour.** The stock app uses `esp_ota_mark_app_valid_cancel_rollback` (`EMU` `docs/stock-firmware.md` L386-389, for 7.x), and the device's otadata entries sit at `VALID` after each OTA (the table above).

**7c. Licorice and CrossPoint: same table and bootloader, or repartition?**
- **Same, when installed the official way.** CrossPoint's web flasher treats the X4 Pro as an OTA-slot device: it reads the table at 0x8000, writes the app to the inactive slot, and adds an otadata entry (`TOOLS` `src/pages/install/FlashTools.jsx` L327-330; `TOOLS` `src/lib/flasher.js` L842-906). It writes no bootloader and no table. That contrasts with the non-Xteink devices, which get "the full boot-region install (bootloader + partition table + otadata + firmware)" (`FlashTools.jsx` L193-197).
- **Return to stock is the same flow.** "To revert to the official firmware, you can also flash the latest official firmware using https://crosspointreader.com/#flash-tools." (`CP` `README.md` L102-104). The X4 Pro "offer[s] official stock firmware alongside the admin build" (`FlashTools.jsx` L327-328). The site fetches the build live from Xteink's check-update endpoint and decrypts the `.xota` in a worker (`TOOLS` `worker/index.ts` L1089-1105, L1116-1142), falling back to a pinned plain image, `public/firmware/x4pro-stock-en.bin`, version "V7.0.8", 6,792,544 bytes (`worker/index.ts` L1156-1163). It is flashed app-only into the inactive slot like any other image.
- **Consequence:** installing CrossPoint from Licorice, or Licorice from CrossPoint, with that flasher leaves the previous firmware intact in the other slot. The two then coexist until either one self-updates.
- **When a repartition does happen.** If the device carries a table whose slots are too small for the stock image, the flasher fails with "Firmware too large: ... won't fit in app..." and sends the user to a repair page (`FlashTools.jsx` L811-822). The repair "writes a device-specific bootloader and partition layout" and "leaves NVS untouched, rewrites the boot region, and resets the OTA selector" (`TOOLS` `src/pages/DebugPage.jsx` L1003-1009). For the X4 Pro the only layout offered is "Factory-compatible (X4 Pro) layout" (`DebugPage.jsx` L42-46), with the bundled `public/firmware/x4pro-bootloader.bin` (18,736 bytes; `DebugPage.jsx` L709-712). This is how a device that was given CrossPoint's 0x640000 table (by PlatformIO upload, XType's `flash_dual.sh`, or similar) gets back to the stock table.
- **Table compatibility in the other direction.** Licorice 26102901 (6,446,912 bytes) and 26110701 (6,137,296) fit CrossPoint's 0x640000 slots; stock 7.0.8 (6,792,544) does not. Licorice is linked at "the default layout" (`EMU` `docs/stock-licorice.md` L15), unlike 7.6.8, whose "IROM load address" was "app offset + 0x41da0000" (L15) and whose image "is not relocatable" (`EMU` `docs/stock-firmware.md` L62). Whether a Licorice image boots from a slot at 0x650000 under CrossPoint's table has not been documented.

**7d. Choosing the slot from outside Licorice.** Four candidate mechanisms; none is documented working with Licorice.
1. **Anything Licorice itself exposes.** Nothing found. No source describes a Licorice setting or key combination that boots the other slot. `EMU`'s walk of Licorice's Settings lists Account, General, Display, Network, Buttons, Reading, About (`EMU` `docs/stock-licorice.md` L53-54, L75) with no such item. Its only known slot-changing actions are its OTA and the SD install in 7b, both of which also overwrite.
2. **A launcher or second firmware occupying a slot.** This is the mechanism every project in part 3 uses, and what Inkwell is described as (unverified). It works in one direction only: the launcher can boot Licorice by rewriting otadata, as Escape Hatch's "Boot Other Slot" does (`EH` `README.md` L23-26), but Licorice then stays selected, because "The stock second-stage bootloader can't read buttons — only the firmware that boots can — so this check has to run inside *each* firmware" (`EH` `README.md` L166-168). With Licorice closed, nothing running can hand control back. One possible way round it, untested: the launcher writes Licorice's otadata entry in state `NEW`. Under the rollback-enabled bootloader a `NEW` image "will be selected only once" (`IDF` `ota.rst` L87-89), and is then rolled back unless the app confirms itself (L96). That would boot Licorice for one session per selection, but the stock app calls `esp_ota_mark_app_valid_cancel_rollback` (`EMU` `docs/stock-firmware.md` L386-389), which would make the selection permanent. Whether Licorice confirms itself, and when, can only be settled on a device.
3. **A replacement second-stage bootloader that reads a button at power-on.** ESP-IDF supports this, at bootloader build time only:
   - The bootloader's job is to "Select the application partition to boot, based on the partition table and ota_data (if any)" (`IDF` `docs/en/api-guides/bootloader.rst` L10).
   - **Factory reset GPIO.** `CONFIG_BOOTLOADER_FACTORY_RESET` with `CONFIG_BOOTLOADER_NUM_PIN_FACTORY_RESET` ("The input GPIO number used to trigger a factory reset. This GPIO must be pulled low or high (configurable) on reset to trigger this.", L87) and `CONFIG_BOOTLOADER_OTA_DATA_ERASE`: "will cause the device to boot from the default "factory" app partition after a factory reset (or if there is no factory app partition in the partition table then the default ota app partition is selected instead). This reset process involves erasing the OTA data partition" (L81).
   - **Test app GPIO.** `CONFIG_BOOTLOADER_APP_TEST` with `CONFIG_BOOTLOADER_NUM_PIN_APP_TEST`: "The project partition table will need a dedicated app partition entry for this testing app, type ``app`` and subtype ``test``" (L111), and "Once the GPIO input is released and the device has been rebooted, the default boot sequence will be enabled again" (L119).
   - **Hold time.** `CONFIG_BOOTLOADER_HOLD_TIME_GPIO`: "(by default 5 seconds). The GPIO must be held continuously for this period of time after reset" (L121).
   - **Custom code.** "The current bootloader implementation allows a project to extend it or modify it. There are two ways of doing it: by implementing hooks or by overriding it", examples `custom_bootloader/bootloader_hooks` and `custom_bootloader/bootloader_override`; code used there must live in the project's `bootloader_components` directory (L185-190).
   - What this means here: these are options of the bootloader binary. The stock bootloader's configuration is not documented, so they are available only by flashing a new bootloader at 0x0, which needs USB access and a unit without secure boot. The one unit read has no secure boot (part 2). The test-app route also needs a new partition table with a `test` slot, which neither stock table has room for without shrinking a slot. The factory-reset route fits the existing table: with no factory partition it boots "the default ota app partition" and erases otadata, so a held button at reset would always land in `ota_0`. The LowIO X4 tool (3e) is the only project found that ships a button-reading bootloader, on the ESP32-C3 X4, source not found. Nobody has documented a replacement bootloader on an X4 Pro. Open points that need a device: whether the stock app images boot under a self-built bootloader, which button GPIO is usable (GPIO0 is a strapping pin, `SDK` `BoardConfig.h` L2179; Power is GPIO3, the EXT1 deep-sleep wake pin, `EMU` `docs/stock-licorice.md` L69), and how the check behaves on a wake from deep sleep, which is how these readers normally start.
4. **From a PC or another host.** otadata can be rewritten over USB (`XTYPE` `README.md` L125-127, "blanks `otadata` at `0xE000`"), and the Unlocker can push any image through Licorice's OTA by spoofing Xteink's servers (`TOOLS` `unlocker-tool/README.md` L94), including an X4 Pro Escape Hatch build (`TOOLS` `worker/index.ts` L1033-1039). Both need a computer, so they are outside the question.

**7e. Documented cases of Licorice coexisting with another firmware.**
- **Licorice next to another Xteink image: yes.** Each OTA leaves the previous stock image in the other slot (table in 7b). On 2026-11-10 one unit held "**app1 = XTOS Licorice 26110701**, app0 = Licorice 26102901" (`EMU` `CLAUDE.md` L151-153).
- **Old stock (7.2.4) next to CrossPoint on an X4 Pro: yes, placed and selected by PC.** "wrote the stock 7.2.4 image ... into app1 @0x7F0000, wrote CrossPoint 1.6.0-x4pro (5,387,264 bytes) into app0 @0x10000, read-backs OK, otadata untouched." (`EMU` `docs/log.md` L147-150); "Device state at the end of the session: app0 = CrossPoint 1.6.0-x4pro ..., app1 = stock 7.2.4, bootloader/partition table/otadata untouched" (L338-340). This shows both images resident under the stock table and CrossPoint booting there. It does not show switching on the device: the stock copy was a backup, and return was by `restore-stock` over USB.
- **Licorice next to CrossPoint on an X4 Pro: implied by the flasher's design, not reported by anyone.** After a web-flasher install of CrossPoint from Licorice, Licorice remains in the other slot (7c). No source read states that someone then booted back into it without reflashing. The same unit's tools refuse the case: "writing app1 would overwrite Licorice 26110701" (`EMU` `CLAUDE.md` L158-159).
- **Draftling:** "a stock or Crosspoint image fits in either slot too" (`DRAFT` `firmware/partitions_xteink_x4_pro.csv` L18-20). A statement about room, under Draftling's own table, not a report of Licorice running there.
- **X4 Classic:** nothing found. The X4C has the same stock offsets (`SDK` `docs/xteink-x4c-support.md` L113-116) and the same OTA-slot flashing flow (`FlashTools.jsx` L327-330). No document read reports Licorice, or any stock image, coexisting and switching with another firmware on an X4C.
- **Licorice with on-device switching, on either device: none found.**

**7f. What can only be settled by testing on a device.**
- Whether Licorice has any hidden control or key combination that boots the other slot.
- Which slot Licorice's SD-card install writes, what file it expects, and whether it can serve as a reinstall-to-switch route.
- Whether Licorice confirms itself (`esp_ota_mark_app_valid_cancel_rollback`) on every boot, which decides whether a one-shot `NEW` boot into Licorice returns to the launcher at the next reset.
- Whether Licorice and the other firmware tolerate each other's use of NVS and the 80 KB `spiffs`/LittleFS partition, including Licorice's DRM key and Wi-Fi store.
- Whether a Licorice image boots from 0x650000 under CrossPoint's 0x640000 table.
- Whether Licorice and CrossPoint boot under a self-built bootloader, and whether a button check in it works across deep-sleep wakes.
- Whether a Licorice OTA prompt can be declined indefinitely, since accepting it erases the other firmware (`force_update` is a field of the check-update response, `TOOLS` `unlocker-tool/README.md` L57; `user_config/otaPromptDay` exists in NVS, `EMU` `docs/device/partitions.md` L24).

## Against this repository's documents

Read against the repository at commit 5d16b42 on 2026-12-27. The change that added this file also corrected the lines listed under "Corrected with this file". The rest is for whoever decides.

**Confirmed by the research**

- `docs/hardware-and-firmware.md` gives the X4 Pro 16 MB flash and 8 MB PSRAM, both `upstream-documented`, on board `esp32-s3-devkitc1-n16r8`. CrossPoint builds `x4pro` on that board with a 16 MB flash size (part 1a), and one unit's esptool reading reports 8 MB embedded PSRAM (part 2). That is someone else's unit, so the label stays `upstream-documented`.
- The same document's X4 Pro peripherals (SSD1677 / UC8179 / UC8279, GT911, BM8563, CW2017, warm and cool frontlight) match the Free-Ink SDK's `XTEINK_X4_PRO` profile (part 5).
- The owner's X4 Pro enumerated over USB as 0x303A:0x1001 on 2026-12-26, the same identity as the unit read in part 2. That shows the chip's USB serial interface is present. It does not show the unit is unlocked.
- `README.md` says the dock app is held to 61,440 bytes. That is the Dessen CLI's ceiling for an app meant for every board, 64 KB less 4 KB (part 6).

**Corrected with this file**

- "CrossPoint integration is in review at PR #4559" in `ROADMAP.md`, `docs/decisions.md`, `docs/architecture.md` and `docs/hardware-and-firmware.md`. The pull request was merged into `develop` on 2026-12-25 and no stable release has it (part 6). Checked again on GitHub on 2026-12-27.
- "ESP32-S3 boards with PSRAM can run larger apps", with no number, in the same four documents. They now give the numbers of part 6: 4 MB for an app that declares `requires` `psram`.
- `apps/dock/README.md` pointed at the CI of the `feat/dessen-apps` branch for a firmware. That branch no longer exists. The CI of `develop` publishes the same `firmware-x4pro.bin` artifact (run 52085450197, 2026-12-27), and the file now says so.
- `README.md` said the dock app asks for 59,552 bytes. `dsn report` on 2026-12-27 gives 61,168, which is what `specs/007-now-playing/plan.md` says.

**Left as written**

- "If `dessen` stalls, PR #4559 remains unmerged, or the runtime cannot expose the required syscalls" in `docs/decisions.md`, `ROADMAP.md`, `docs/architecture.md` and the constitution. The second condition can no longer occur. It is a rule, the constitution carries it too, and changing a rule is an amendment.
- `AGENTS.md` names "the `dessen` runtime in PR #4559" as a reason to use a newer build. Still true while no release has it.
- The spec files that mention `feat/dessen-apps` or the open pull request are dated records of what was read or run then.

**Gaps the research fills, with no document to put them in yet**

- `apps/dock/.cargo/config.toml` links the dock app with `APP_MEM=65536`, the every-board size. Inference, not tested: a build that declares `requires` `psram` would lift the 61,440-byte ceiling on the X4 Pro without leaving CrossPoint, and would no longer install on the ESP32-C3 readers.
- No document here describes the X4 Pro's flash layout, its two app slots, the rollback-enabled bootloader, or what a firmware update does to the other slot (parts 1, 2, 4). The firmware-fork fallback named in `AGENTS.md`, `docs/decisions.md` and the constitution is written without them. They bear on any ADR for it: a second firmware beside CrossPoint needs a CrossPoint build that refuses to update itself (part 4), and a firmware entered by a slot switch must confirm itself or be rolled back (part 2).
- Stock Licorice is not mentioned anywhere else in the repository. Part 7 records its layout and update behaviour, and that it runs Lua mini apps installed under `/sdcard/XTApps/`.

**Not touched by the research**

- The sleep-frame contract, the host, the public routes and the control surface. Nothing here bears on them.

## Checks made on this file

Five citations were followed to their source on 2026-12-27 and each said what this file says: CrossPoint's `partitions.csv` at 4298ea7; `src/network/OtaUpdater.cpp` L114 and L200 at the same commit; `src/activities/plugins/DessenAppActivity.h` L28-36; XType's `README.md` L59-65 and L118-121 at b2d01aa; and `docs/stock-licorice.md` L27-31 of kycube/x4pro-emu at 7df1a46. The rest of the citations were not re-checked that day by hand.

Later on 2026-12-27 every quotation in the Answer and the Evidence was checked by a script against the file it names, fetched at the pinned commit: 66 files, and the two README files of TiJof/eenk and lvturner/x4-dual-boot. 125 quotations are in their sources, apart from markup such as link targets and reStructuredText roles. Three were not as the source has them and are corrected here: a paraphrase of `ota.rst` L15 that stood in quotation marks in part 4, the hold-time sentence of `bootloader.rst` L121 in part 7d, and a table cell of `docs/stock-licorice.md` L15 that was joined to its row name in parts 7a and 7c. The title of PR #4559 and the description of clackups/draftling were read again on GitHub. For 64 of the quotations the cited line numbers were compared with where the text is, and none was more than 12 lines off. Not checked: the quotations from the readme.club guide and from Xteink's two pages, which are not primary sources or could not be read, and figures and statements that are not quotations.

The r/XTEINK thread "Dual boot guide?" listed under "Unverified" as unread was seen by the owner as screenshots on 2026-12-27: its author had not tried dual boot on an X4 Pro, and one commenter pointed to MicroSlate and another to the readme.club guide.

## Unverified

[The follow-up](2026-12-27-x4pro-dual-boot-followup.md) went through the points below that need no reader. What it settled is marked, and what is left is said.

- **Inkwell.** Still not traceable. "A 700 KB launcher in the OTA_0 slot, leaving about 15 MB for other firmwares, with a shared reading-stats backup." Source: einktools.com/xteink-firmware (third-party), which links only reddit.com/r/xteinkereader/comments/1x7toa9/inkwell_firmware_launcher/ (fetch refused, twice). davozola/Inkwell has the name and is a firmware for the Seeed reTerminal Sticky, not a launcher (follow-up, part 6). "About 15 MB for other firmwares" matches neither two-slot table above, so if true it implies a different partition table.
- **What the USB lock is.** Narrowed, not settled. People close to CrossPoint say in issue comments that it is an eFuse, one of them with "appears to", and an unmerged pull request tests three candidate fuses. No document and no fuse summary of a locked unit names the fuse. Locked X4 Pro units are stated to exist, by an organisation member among others (follow-up, part 5).
- **Secure boot and flash encryption across units.** The eFuse evidence is one unit (`EMU`). No Xteink document was found. That locked units have neither is an inference from the Unlocker installing unsigned third-party images on them.
- **"Xteink-store units are unlocked."** Stated by CrossPoint's README and blog and by MicroSlate's notes, not by Xteink.
- **Xteink's own firmware pages.** xteink.com/pages/firmware and xtcloud.xteink.com/firmware could not be read past their headings. A search-engine summary of the xtcloud page said it lists a version "V6.5.5 released 2026-10-22", offers flashing over WebSerial, warns that the package "only applies to updating from an older official system to the latest official firmware" and that third-party firmware voids the warranty. None of that was confirmed on the page, the device it refers to is not known, and the version number does not match the X4 Pro numbering seen elsewhere. Whether Xteink's flasher writes a full image or an app slot is not known.
- **Licorice's "Upgrade to new system" label and SD install path.** The move to Licorice is documented as a normal OTA by `EMU`; the label and any separate upgrade path were not found in a source. The SD-install claim is from CrossPoint's website only.
- **`docs/xteink-x4pro-licorice-analysis.md`** is linked from `SDK` `docs/xteink-x4pro-support.md` L67 as the "Licorice firmware audit". It is still on no branch of the repository, and its two link texts describe display-controller findings (follow-up, part 7).
- **Whether stock CrossPoint confirms itself under the X4 Pro's rollback bootloader.** Settled from source: yes, in the Arduino core's `initArduino()`, with the guarding option on in the prebuilt ESP32-S3 libraries (follow-up, part 1). A boot log from a reader was not read.
- **MicroSlate on the X4 Pro: tested or not.** The conflict is settled: the README line is newer. Whether the reader round trip was run on an X4 Pro is still not stated anywhere, and the reader images' own release notes of 2026-12-15 say the X4 Pro images were "not yet tested on a device" (follow-up, part 4).
- **eenk's X4 Pro dual boot.** The source was read: the switch is CrossPoint's own raw otadata write, an `x4pro` build is released, and the maintainer reports a test of that build on an X4 Pro. That "Switch Firmware" itself was run on an X4 Pro is not stated (follow-up, part 3).
- **Draftling next to CrossPoint on an X4 Pro.** The repository says the second slot is kept for CrossPoint but documents no install-and-switch procedure. Whether CrossPoint's web flasher and `ota_boot::switchTo` work against Draftling's table (otadata at 0xd000) is untested; both locate otadata through the partition table, which suggests they would.
- **The Reddit thread "Dual boot guide?" in r/XTEINK**, source of three leads, was seen by the owner as screenshots: see "Checks made on this file". A commenter there called MicroSlate the only firmware known to dual boot with CrossPoint, which the XType and eenk sources contradict as of 2026-12-27.
- **LowIO dual-boot flasher.** Described only by the readme.club guide and lowio.xyz; no source code found. X4 (ESP32-C3) only by its own statement.
- **Nightly builds.** Settled: the nightly X4 Pro image served by crosspointreader.com on 2026-12-27 is built from `develop` at 4298ea7 and contains the dessen runtime's strings (follow-up, part 8). It was not run on a reader.
- **`pio run -e x4pro -t upload`.** Settled from the builder scripts: it writes the Arduino bootloader, CrossPoint's partition table and a blank-otadata image as well as the app, so it replaces the stock table with the 0x640000 one (follow-up, part 2).
- Quotes marked "as read" from the two docs.espressif.com pages came through a page-to-text fetch. The OTA and bootloader quotes that carry `.rst` line numbers were checked against the files at tag v6.1.1.

## Sources

All retrieved 2026-12-27.

- crosspoint-reader/crosspoint-reader, `develop` @ 4298ea7fb49af0cf30e35b35b929031a9ad1b3ec: `partitions.csv`, `partitions_picco.csv`, `partitions_metalio_eink4_plus.csv`, `platformio.ini`, `README.md`, `USER_GUIDE.md`, `docs/fix-bricked-xteink.md`, `src/network/OtaUpdater.cpp`, `src/network/OtaBootSwitch.h`, `src/network/OtaBootSwitch.cpp`, `src/network/FirmwareFlasher.cpp`, `src/activities/plugins/DessenAppActivity.h`, `src/activities/plugins/DessenAppActivity.cpp`. Tag `2.1.0`: `platformio.ini`. Releases list (2.1.0 published 2026-12-15) and 2.1.0 assets. PR #4559 (merged 2026-12-25). Issue #868.
- crosspoint-reader/crosspoint-tools, `master` @ 11073cb2cae45f564559f95ff4302a6e1fe57625: `src/lib/flasher.js`, `src/pages/install/FlashTools.jsx`, `src/pages/DebugPage.jsx`, `src/pages/UnlockerPage.jsx`, `src/pages/home/UnlockSection.jsx`, `worker/index.ts`, `unlocker-tool/README.md`, `unlocker-tool/INTEGRATION.md`, `unlocker-tool/crates/unlocker-core/src/http.rs`, directory listing of `public/firmware/` (`x4pro-bootloader.bin` 18,736 bytes, `x4pro-stock-en.bin` 6,792,544 bytes).
- crosspoint-reader/escape-hatch @ 122aaa5511d0a40da1ec3cae1a92f66a6c4fab36: `README.md`.
- kycube/x4pro-emu @ 7df1a46360e16ab9b1165f883572020dbf84b7c9: `CLAUDE.md`, `docs/device/partitions.md`, `docs/device/efuse-summary.txt`, `docs/device/chip_id.txt`, `docs/device/inventory.md`, `docs/device/flash-crosspoint-log.txt`, `docs/hardware.md`, `docs/log.md`, `docs/stock-firmware.md`, `docs/stock-7.6.8.md`, `docs/stock-licorice.md`. Third-party reverse engineering; used as first-hand dumps and logs of one unit.
- arussellturner/XType @ b2d01aa7775a384626c978314acfc6650d10fe63: `README.md`, `partitions_dual.csv`, `crosspoint/switch-to-xtype.patch`, `scripts/flash_dual.sh`. (bottd/XType-mog is a fork at the same commit.)
- Josh-writes/microslate-firmware, `main` @ 7a0ea0d311f3de3271b1f11a94c8f57999a5d64c: `README.md`, `partitions.csv`, `platformio.ini`, `src/microslate_switch.h`, `src/update/readers.h`, `src/update/readers.cpp`. Branch `v2.1` @ 823f346a83b2cf28eb6c1d084abebdbfc845e14c: `partitions.csv`. Releases list (v3.0.6, 2026-12-19; v2.1.0, 2026-10-15).
- Josh-writes/crosspoint-microslate release v2.1.0-ms1 and Josh-writes/crossink-microslate release v2.0.0-ms1 (asset names and sizes only).
- clackups/draftling, `main` @ 0155ead1866d6e8d7fa549177ccdb92f641068c4: `README.md`, `HARDWARE.md`, `CHANGELOG.md`, `docs/firmware-update.md`, `firmware/partitions_xteink_x4_pro.csv`, `firmware/sdkconfig.defaults.xteink_x4_pro`, `firmware/main/Kconfig.projbuild`, `firmware/components/fw_update/fw_update.c`, `firmware/components/fw_update/include/fw_update.h`. clackups/draftling-flasher @ 8a5dcb87ab662ebea0edc6a1d8ebf6bcdbf4b4e6: `README.md`.
- TiJof/eenk @ fb1b9fa3047bde573b9f75c5fc4d44ecbf916036 (fork of t0mg/eenk): `README.md`.
- lvturner/x4-dual-boot @ e17a111ee36aa6a7bf928f0d1202c5e988cbee50: `README.md`.
- Free-Ink/freeink-sdk, `main` @ cd6703041e713ea641fb70086e8ec64529e3a5c2: `README.md`, `platformio.sample.ini`, `docs/xteink-x4pro-support.md`, `docs/xteink-x4c-support.md`, `libs/hardware/BoardConfig/include/BoardConfig.h`, repository tree. (CrossPoint `develop` pins this submodule at 4aee76c9d865acfadceb27cd3d44c725b46d9f57, not the commit read.)
- Free-Ink/dessen, `master` @ 7a281f70de44c2f4f0c79be18e79d2d81898e3b2: `README.md`, `docs/writing-apps.md`, `docs/architecture.md`, `docs/building.md`, `sdk/app.ld`. (CrossPoint `develop` pins this submodule at ab09b6073d71b532e55215d8204bf746b216355b.)
- Free-Ink/dessen-cli, `main` @ 388b8885c2bebd5455932fd402ae49557e9a110a: `docs/dsn.md`, `devices.toml`.
- espressif/esp-idf tag v6.1.1: `docs/en/api-reference/system/ota.rst`, `docs/en/api-guides/bootloader.rst`, `components/app_update/include/esp_ota_ops.h`, `components/app_update/esp_ota_ops.c`. Rendered pages, both showing v6.1.1: https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/api-reference/system/ota.html and https://docs.espressif.com/projects/esp-idf/en/stable/esp32s3/api-guides/partition-tables.html
- Xteink, headings only: https://www.xteink.com/pages/firmware and https://xtcloud.xteink.com/firmware
- Not primary, read only to locate claims and tools: https://einktools.com/xteink-firmware ; https://www.readme.club/guide/dualbooting-the-x4-made-simple ; MaxRink/x4c-travel `docs/FIRMWARE_COMPARISON.md` (lists "Inkwell, XType dual-boot, MicroSlate/eenk" as "Experimental multi-boot/launchers"); GitHub account LowFlowIO (repository list).
- Could not be read: reddit.com/r/xteinkereader/comments/1x7toa9/inkwell_firmware_launcher/ (fetch refused); the r/XTEINK thread "Dual boot guide?" (no URL given); github.com/mops1k/inkwell (404).
