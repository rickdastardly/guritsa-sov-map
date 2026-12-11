# Gurista - Sov Map

**A live EVE Online sovereignty map for Windows** (and Linux, built from source). Every sov holding, ADM and sov fight in New Eden, plus live kills, battles, gatecamps, activity, route and jump planning, killboard, intel tools and an intel-channel tracker, in a fast, lightweight desktop app.

![Gurista - Sov Map](assets/icon-256.png)

**[Download the latest release](https://github.com/rickdastardly/guritsa-sov-map/releases/latest)** · Website version: [gurista.co.uk/sov-map](https://gurista.co.uk/sov-map/)

## What's in it

| | |
|---|---|
| **Sovereignty** | Bold influence-map territory by alliance or coalition, ADM, security, sov fights, changes, history playback |
| **Layouts** | **Region map** (default): regions laid out like the in-game region map, with Pochven as its triangle and the new player region Exordium right below it. Also **True positions** (real star positions) and **Spread out** |
| **Live** | Kills as they happen (zKillboard), kill flashes on the map, filters |
| **Combat** | Battles, gatecamps, PvP heat over 1h to 90 days |
| **Activity** | Jumps, ship kills, pod kills and NPC kills per system |
| **Route & jumps** | Gate routes (safer / shorter, avoid camps, Thera & Turnur), capital jump ranges and fuel |
| **Overlays** | Incursions, faction warfare, Thera/Turnur connections, industry index |
| **Killboard** | Top alliances, corps and pilots, biggest kills, Sov Index |
| **Intel** | Paste Local or d-scan for a threat read-out |
| **Intel channels** | Reads your EVE chat logs, pins reports on the map with age and jumps from you, and alerts you when hostiles are close |

## Install

1. Download **`GuristaSovMap-Setup-<version>.exe`** from [Releases](https://github.com/rickdastardly/guritsa-sov-map/releases/latest) and run it. No admin rights needed.
   Prefer no installer? Download the `.zip`, unzip anywhere and run `GuristaSovMap.exe`.
2. Windows may say *"Windows protected your PC"* the first time: the app is new and isn't code-signed. Click **More info → Run anyway**.

**Needs:** Windows 10 or 11 (64-bit). That's it: the app has no runtime DLLs to install, and the installer sets up Microsoft Edge WebView2 (the engine that draws the map) by itself if your PC doesn't have it yet. The portable version opens Microsoft's download page for WebView2 if it's ever missing.

The app keeps itself up to date from **GitHub Releases**: at start-up and every hour it asks GitHub for the [latest release](https://github.com/rickdastardly/guritsa-sov-map/releases/latest). When there's a newer version it offers a one-click update, and the **Update now** button in the top bar checks straight away (and installs if there's a newer version). The download is checked against the release's `SHA256SUMS.txt`, then the app swaps itself in and restarts. If GitHub can't be reached it falls back to gurista.co.uk/sov-map/app/latest.json.

The map itself is the live [gurista.co.uk/sov-map](https://gurista.co.uk/sov-map/) page shown in the app's window, so map changes (like the region map layout) appear in the app as soon as they're on the website, with no app update.

## Privacy

No account, no tracking. The app talks to gurista.co.uk (map data) and CCP's public ESI API. Chat logs are read on your PC only and never sent anywhere.

## Verify your download

Each release lists SHA-256 hashes. In PowerShell:

```powershell
Get-FileHash .\GuristaSovMap-Setup-0.3.1.exe
```

## Build it yourself

Needs [Rust](https://rustup.rs) (stable) and, for the installer, [Inno Setup 6](https://jrsoftware.org/isinfo.php) (the script installs it with winget if missing).

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Output in `dist\`: the portable `GuristaSovMap.exe`, the installer, and `dist\app\` (the files the website serves for self-update).

| File | What |
|---|---|
| `src/main.rs` | Window (tao) + webview (wry: Edge WebView2 on Windows, WebKitGTK on Linux), window state, links, updates |
| `src/desktop.js` | Script injected into the map: hides web install prompts, Update now button and update prompt, intel bridge |
| `src/chatlogs.rs` | Tails EVE chat logs for the intel-channel tracker |
| `src/update.rs` | Self-update from the latest GitHub release, checksum-verified, with gurista.co.uk/sov-map/app/latest.json as a fallback (Windows only) |
| `installer.iss` | Inno Setup installer |

### Linux

The same source builds on Linux, where wry uses WebKitGTK instead of Edge WebView2. Install the
WebKitGTK 4.1 development package first:

```sh
# Fedora
sudo dnf install webkit2gtk4.1-devel
# Debian / Ubuntu
sudo apt install libwebkit2gtk-4.1-dev

cargo build --release
./target/release/sovmap
```

Both X11 and Wayland sessions are supported. Self-update is Windows-only (releases are `.exe`
files), so on Linux rebuild from source to pick up a new version (`git pull && cargo build --release`).
The map itself comes from gurista.co.uk either way, so new map features need no rebuild.

## Releasing a new version

1. Bump `version` in `Cargo.toml` and add a line to the top of `CHANGELOG.txt`.
2. Run `build.ps1`.
3. Add a `release/v<version>/` folder with `GuristaSovMap-<version>.exe`, the setup `.exe`, the `.zip`, `SHA256SUMS.txt` and `NOTES.md`, and push it to `main`.

The release workflow publishes the GitHub release, and every installed app offers the update within an hour (or straight away with Update now). The portable exe must be named `GuristaSovMap-<version>.exe` and listed in `SHA256SUMS.txt`, because that's what the app looks for.

## Legal

EVE Online and the EVE logo are the registered trademarks of CCP hf. All rights reserved. Used with permission. This project is not affiliated with CCP. Code under the [MIT licence](LICENSE).
