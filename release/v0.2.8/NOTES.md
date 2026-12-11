## Gurista - Sov Map v0.2.8

### ⬇ Download
| File | What |
|---|---|
| **GuristaSovMap-Setup-0.2.8.exe** | **The one most people want.** Installer with Start menu entry, optional desktop shortcut and uninstaller. Sets up Microsoft Edge WebView2 if it's missing. No admin rights needed. |
| Gurista-Sov-Map-0.2.8-windows.zip | Portable: unzip anywhere and run `GuristaSovMap.exe`. |
| GuristaSovMap-0.2.8.exe | The portable app on its own. |
| SHA256SUMS.txt | Checksums. In PowerShell, `Get-FileHash .\GuristaSovMap-Setup-0.2.8.exe` should match. |

On 0.2.7? The app offers this update by itself. Click **Update** when the prompt appears. On 0.2.5, run the installer once.

---

## Patch notes

### 🗺 The map: influence like verite.space
- **Sov fills the space around it:** NPC and unclaimed nullsec (Great Wildlands, Outer Ring, Syndicate, Curse, Stain…) no longer black out. The nearest sov holder's colour flows over them, as on verite.space's influence maps.
- **Split territory joins up:** when one alliance or coalition holds patches close to each other (e.g. Period Basis and Paragon Soul), they're drawn as one area.
- **Empire space** (high and low sec) is a clean black shape with soft edges.
- **No more jagged black gaps** cut into territory next to NPC space.
- Bigger, fuller sov bubbles in both **Alliance** and **Coalition** colours, with a crisp line where two owners meet.
- **Layout:** the in-game map with a little more room between regions (extra room in highsec). **Pochven** sits on its own as a triangle with **Exordium**, the new player region, directly below it. Choose **In-game map**, **True positions** or **Spread out** under **Layout** in the bottom bar.
- A small **GURISTA** mark in the top-right corner.

### 🖥 The app
- Version bump to 0.2.8 so everyone on 0.2.7 is offered the update from GitHub.

---

**Privacy:** no account, no tracking. The app talks to gurista.co.uk (map data), CCP's public ESI API and GitHub (update checks).

*EVE Online and the EVE logo are the registered trademarks of CCP hf. All rights reserved. Used with permission. Not affiliated with CCP.*
