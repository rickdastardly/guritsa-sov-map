## Gurista - Sov Map v0.2.7

### ⬇ Download
| File | What |
|---|---|
| **GuristaSovMap-Setup-0.2.7.exe** | **The one most people want.** Installer with Start menu entry, optional desktop shortcut and uninstaller. Sets up Microsoft Edge WebView2 if it's missing. No admin rights needed. |
| Gurista-Sov-Map-0.2.7-windows.zip | Portable: unzip anywhere and run `GuristaSovMap.exe`. |
| GuristaSovMap-0.2.7.exe | The portable app on its own. |
| SHA256SUMS.txt | Checksums. In PowerShell, `Get-FileHash .\GuristaSovMap-Setup-0.2.7.exe` should match. |

Already on 0.2.5 or later? The app offers this update by itself. Click **Update** when the prompt appears.

---

## Patch notes

### 🗺 The map
- **New Region map layout (now the default):** regions are laid out like the in-game region map, so each region sits where you're used to seeing it and keeps its own shape.
- **Compact regions:** each region is drawn as a tight block so the map reads as one connected New Eden, not scattered islands.
- **Bolder territory:** alliance space is drawn as solid, bright influence blobs that fill whole regions, so who holds what is clear at a glance.
- **Gurista wordmark** in the top-right corner of the map.
- **Pochven** is drawn as its triangle, one Krai per side.
- **Exordium, the new player region,** is on the map directly below Pochven. Before, it was drawn on top of Sinq Laison and Everyshore.
- The old **In-game layout** checkbox is now a **Layout** menu in the bottom bar: **Region map**, **True positions** (real star positions seen from above) or **Spread out**. Your choice is remembered.

### 🔄 Updates
- **Updates come from GitHub:** the app checks the [latest GitHub release](https://github.com/rickdastardly/guritsa-sov-map/releases/latest) at start-up and every 6 hours, and offers a one-click update when a newer version is out.
- **Checked before installing:** the download has to match the release's `SHA256SUMS.txt`, or the app keeps the version you have.
- If GitHub can't be reached, the app falls back to the update file on gurista.co.uk.

### 📡 Since 0.2.5 (from 0.2.6)
- Intel channels work again (the chat-log reader wasn't started in 0.2.5).
- Builds and runs on Linux from source (WebKitGTK, X11 and Wayland), and reads EVE chat logs from Steam/Proton.

---

**Privacy:** no account, no tracking. The app talks to gurista.co.uk (map data), CCP's public ESI API and GitHub (update checks).

*EVE Online and the EVE logo are the registered trademarks of CCP hf. All rights reserved. Used with permission. Not affiliated with CCP.*
