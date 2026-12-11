## Gurista - Sov Map v0.3.1

### ⬇ Download
| File | What |
|---|---|
| **GuristaSovMap-Setup-0.3.1.exe** | **The one most people want.** Installer with Start menu entry, optional desktop shortcut and uninstaller. Sets up Microsoft Edge WebView2 if it's missing. No admin rights needed. |
| Gurista-Sov-Map-0.3.1-windows.zip | Portable: unzip anywhere and run `GuristaSovMap.exe`. |
| GuristaSovMap-0.3.1.exe | The portable app on its own. |
| SHA256SUMS.txt | Checksums. In PowerShell, `Get-FileHash .\GuristaSovMap-Setup-0.3.1.exe` should match. |

On 0.2.7 or 0.2.8? The app offers this update by itself. Click **Update** when the prompt appears. On 0.2.5, run the installer once.

---

## Patch notes

### 🗺 The map
- **Highsec is back where it belongs:** empire space (high and low sec) stays together as one compact block. No highsec or lowsec system is ever painted as someone's sov any more (The Forge, Lonetrek and Khanid were being swallowed).
- **Unclaimable Jove space** (A821-A, UUA-F4, J7HZ-F) is a solid black patch with white stars, as on verite.space, instead of being covered by its neighbours.
- **Split territory joins up again:** Dracarys' Period Basis and Esoteria are one territory with one name.
- **Pochven and Exordium** keep their own clear space in the middle without spreading the rest of empire out.
- **Names:** big territories that had no name now get one (Weapons Of Mass Production, Curatores Veritatis Alliance, Ferrata Victrix and more), and two patches of the same owner side by side aren't named twice.
- **New look:** a faint starfield behind the map, gate lines drawn in the owner's colour, calm blue empire systems and alliance names that glow in their own colour.

### ⚡ Speed
- **Panning is much smoother:** about 4x faster than 0.2.8's map in testing. The map, gates and systems are drawn once and slid around while you drag, the starfield and edge shading are drawn by the browser, and names are cached.

### 🖥 The app
- Version bump to 0.3.1 so everyone on 0.2.7 and 0.2.8 is offered the update from GitHub. The app shows the live map from gurista.co.uk, so map changes reach every version as soon as the site is updated.

---

**Privacy:** no account, no tracking. The app talks to gurista.co.uk (map data), CCP's public ESI API and GitHub (update checks).

*EVE Online and the EVE logo are the registered trademarks of CCP hf. All rights reserved. Used with permission. Not affiliated with CCP.*
