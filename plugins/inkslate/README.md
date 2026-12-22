# inkslate reader plugin

A stock CrossPoint SD plugin. When the reader goes to sleep, it downloads that reader's current frame from the inkslate host and saves it as `/sleep.bmp`, which the CUSTOM sleep screen then shows. It needs no firmware change.

| File | Purpose |
|------|---------|
| `manifest.json` | Plugin name, description, and version |
| `device.json` | The `sleep.enter` download: URL, bearer header, and destination |
| `config.example.json` | Template for the `config.json` you write on the card |

## On the host

1. Register the reader. The pull token is printed once.

   ```bash
   inkslate device add desk --profile xteink-x4-pro
   ```

2. Run the frame listener. It binds to `127.0.0.1` only.

   ```bash
   inkslate serve
   ```

3. Publish it with Tailscale Funnel, so the reader can reach it from any Wi-Fi network. Funnel must be enabled for the tailnet in the Tailscale admin console.

   ```bash
   tailscale funnel --bg --https=443 http://127.0.0.1:8788
   ```

   `tailscale funnel --https=443 off` takes it down again.

## On the reader

1. Enable **Settings → Connectivity → Plugins**. A fresh install has it disabled.
2. Put the reader in USB drive mode and copy this folder to `/plugins/inkslate/` on the SD card.
3. Copy `config.example.json` to `config.json` in that folder and fill it in:

   | Key | Value |
   |-----|-------|
   | `server` | The Funnel address, `https://<machine>.<tailnet>.ts.net`, with no trailing slash |
   | `device_id` | The id the reader was registered with |
   | `token` | That reader's pull token |

4. Leave USB drive mode. The reader restarts and loads the plugin. If the card was written another way and the first sleep does not pull, open the Plugins screen once.
5. Set the sleep screen to **CUSTOM**.
6. Set **Sleep Screen Cover Filter** to **None**.
7. Turn **Quick Resume on Auto-Sleep** off. With it on, an inactivity sleep keeps the last screen and skips `/sleep.bmp`.
8. Put the reader to sleep. It joins Wi-Fi, downloads the frame, and shows it on that same sleep. `inkslate status` on the host then reports the pull.

## Notes

- `config.json` holds a secret. Keep it on the card and out of any repository. `inkslate device rotate-token <id>` replaces a token that has leaked; the reader then needs the new one in `config.json`.
- If the host is unreachable or the token is wrong, the download fails and the reader keeps showing the previous `/sleep.bmp`.
- Below 20% battery CrossPoint skips the download, and the reader keeps showing the previous `/sleep.bmp`.
- A reader with a UC8179, UC8279, or UC8279C panel that stays on USB power takes about 9 extra seconds to sleep while CrossPoint calibrates the panel.
- If photographs look washed out or too dark, the panel's grays differ from the table. Run `inkslate set-chart`, sleep the reader, photograph the four bands in even light, and store the measured levels with `inkslate device set-gray-levels <id> <levels>`.
