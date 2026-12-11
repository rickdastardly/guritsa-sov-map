## Gurista - Sov Map v0.3.2

### ⬇ Download
| File | What |
|---|---|
| **GuristaSovMap-Setup-0.3.2.exe** | **The one most people want.** Installer with Start menu entry, optional desktop shortcut and uninstaller. Sets up Microsoft Edge WebView2 if it's missing. No admin rights needed. |
| Gurista-Sov-Map-0.3.2-windows.zip | Portable: unzip anywhere and run `GuristaSovMap.exe`. |
| GuristaSovMap-0.3.2.exe | The portable app on its own. |
| SHA256SUMS.txt | Checksums. In PowerShell, `Get-FileHash .\GuristaSovMap-Setup-0.3.2.exe` should match. |

On 0.2.7 or later? The app offers this update by itself. Click **Update** when the prompt appears. On 0.2.5, run the installer once.

---

## Patch notes

### 🖥 The app
- **Update now button** in the top bar, next to the search box. One click checks GitHub for a newer version. If there is one, the app downloads it, checks it against the release checksum and restarts into it. If there isn't, the button shows **Up to date**.
- When a newer version is found, the button turns gold (**Update now v…**) and stays there even if you close the pop-up.
- The app now looks for updates **every hour** instead of every 6 hours.

### 🗺 The map
The app shows the live map from gurista.co.uk, so these reach every version as soon as the site is updated:
- **Smoother panning and zooming**, especially on big screens: panels no longer blur the map behind them, and nothing redraws the page when nothing on screen is moving.
- **System names are back** when you zoom in.
- **Coalition boxes** list each alliance's **pilots** and **sov systems** in labelled columns, with no scroll bars.

---

**Privacy:** no account, no tracking. The app talks to gurista.co.uk (map data), CCP's public ESI API and GitHub (update checks).

*EVE Online and the EVE logo are the registered trademarks of CCP hf. All rights reserved. Used with permission. Not affiliated with CCP.*
