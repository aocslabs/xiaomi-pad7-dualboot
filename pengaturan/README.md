# Settings and AocStore

Two Rust apps from one codebase.

## AocStore

| KDE & Fedora | Rustyard |
|---|---|
| ![KDE & Fedora catalog](../docs/potret/aocstore-kde.jpg) | ![Rustyard catalog](../docs/potret/aocstore-rustyard.jpg) |
| 1,166 apps from the official Fedora catalog | 337 apps that **are proven to run** on Linux ARM64 according to Rustyard's tests; the rest are hidden |
| Installed with `dnf`, the signature must match | Only through [`uke-pindai`](../keamanan): quarantine, virus, behavior |

- The two catalogs are separate. The **Updates** page checks both.
- Before anything changes, the plan is shown first, including other packages that would be removed or change version.
- The app page shows swipeable images, fetched online from the Fedora server or the project's README on GitHub.
- A Rustyard app is installed right after it passes the scan. If its content looks suspicious, installation stops and waits for your decision.
- Scanning only runs when someone presses Install or Update. Nothing scans in the background.
- Rustyard apps run inside a cage (`aocstore jalan`): SSH keys, browser data, and the password wallet are not visible, startup files are locked, and **the internet stays off until you allow it** per app.

Limits: the cage applies to Rustyard apps opened from the menu or from the `fish` terminal. Running `~/.local/bin/name` directly bypasses it. Documents in your folder can still be read by the app.

## Scrolling

A short swipe keeps gliding, then slows down, like on a phone. Measured with 8 synthetic swipes per catalog on a virtual display: the list never stands still while the finger moves, and 99% of frames are composed in under 1.5 ms (the limit for a 144 Hz display is 6.9 ms). Repeat with `AOC_UJI=1 aocstore`.

## Settings

![Appearance page](../docs/potret/pengaturan-tampilan.jpg)

Wi-Fi, Bluetooth, sound, screen, battery, and **Appearance**: wallpaper with preview, the style of the minimize/maximize/close buttons, and blur for all apps or selected ones. The **All settings** tab opens every KDE Settings page.

On Hyprland the window background becomes blurred. On KDE the window becomes transparent, and blurred only if the app supports it.

| | Launch time | RAM |
|---|---|---|
| KDE Settings | 1.30 s | 167 MB |
| uke-pengaturan | 0.08 s | 44 MB |
| Discover | 1.36 s | 197 MB |
| AocStore (on a virtual display) | 0.06 s | 62 MB |

Not tested on real devices yet: connecting to a new Wi-Fi network, pairing Bluetooth, and blur on Hyprland.
