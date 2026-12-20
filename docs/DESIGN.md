# Design

## Storage layout (UFS LUN 0, 4096-byte blocks)

| Partition | Contents | Size |
|---|---|---|
| 1–30 | Xiaomi partitions, unchanged | – |
| 31 `super` | Android system | 10.5 GiB |
| 32 `userdata` | Android data, blocks 2961408–18165759 | 58.0 GiB |
| 33 `linux` | Linux root (ext4), blocks 18165760–30709754 | 47.9 GiB |

The original table has exactly 32 entries and all of them are used, so `gpt_split.py` expands it to 64 in space that was already reserved. The stock bootloader accepts it.

| | Slot A | Slot B |
|---|---|---|
| `boot` | Android kernel | Linux kernel, embedded initramfs |
| `init_boot` | Patched with Magisk | Stock |
| `dtbo`, `vendor_boot`, `vbmeta`, firmware | Stock | Stock |

## Boot flow

```mermaid
flowchart TD
  P[Power button] --> X[Bootloader, slot B active]
  X --> K[Linux kernel]
  K --> M{Choice menu}
  M -- Linux --> L[Login screen, then Hyprland]
  M -- Android --> S[uke-slot a, restart]
  S --> A[Android in slot A]
  A --> R[Magisk module activates slot B]
  R -. next power on .-> P
```

Choosing Android takes one extra restart. The menu runs on top of the Linux kernel, not before the OS like the real rEFInd. If Linux is broken, the menu is gone too, and Android is selected with `fastboot set_active a`.

## Boot menu

- Choices: Linux, Android, Power off. A 10-second countdown leads to the last choice.
- Volume moves the selection, power selects, and touch also works.
- If the menu fails to show, boot continues to Linux.
- `UKE_MENU_ROTATE` sets the screen direction if it is upside down.

## Desktop

```mermaid
flowchart LR
  L[Login] --> H[Hyprland] --> S[uke-shell]
  S -- installed --> Sp[Serpantinum]
  S -- fails within 20 seconds --> P[Fallback panel uke-panel]
  H --> K[On-screen keyboard uke-keyboard]
```

| Part | Contents |
|---|---|
| Shell | [Serpantinum](https://github.com/ilyamiro/serpantinum) on top of Quickshell 0.3: bar, dock, launcher, notifications, settings |
| Fallback | `quickshell/panel`, a small panel shipped in this repo. It starts by itself if Serpantinum is missing or dies at startup |
| On-screen keyboard | `quickshell/keyboard`. A round button on the right edge, runs alongside both Serpantinum and the fallback panel |
| Screen off and lock | `hypridle`. The screen turns off after 5 minutes. Serpantinum's own idle handling is turned off so it does not run twice |

Serpantinum is installed directly into the image, without an installer:

| Step in `customize-root.sh` | Result |
|---|---|
| Fedora packages and COPR `nett00n/hyprland` | Hyprland 0.57.2, Quickshell 0.3.2, and the Serpantinum dependencies |
| `serpantinum/build.sh` inside the tablet root | `serpantinum-core`, `-gamma`, `-audio`, and `matugen` 4 compiled for ARM64 |
| Copy to `/usr/share/serpantinum` | Same layout as the official Arch and Nix packages |
| `package-managed` | Automatic updates off. The version only changes when the image is rebuilt |
| `serpantinum/settings.json` | Initial tablet settings, merged into `~/.config/serpantinum` at first login |

Initial tablet settings: Indonesian language, 48 px bar, 56 px dock icons, clock without seconds, daily telemetry and automatic updates off.

Not included on ARM64: `satty` (screenshot editor), `gpu-screen-recorder` (screen recording), and `ski` (file picker). Fedora or their authors do not provide an ARM64 version yet.

## Fallback panel interface design

| Element | Value |
|---|---|
| Background | `#141a22`, 90% opaque |
| Tiles | `#263241`, active `#3a5f7d`, corners 12–20 px |
| Accent / text | `#7fc8ff` / `#eef3f8` |
| Touch target | At least 44 px |
| Screen scale | 2 (`SCALE` in `hypr/hyprland.lua`, `UKE_SCALE` for rotation) |

Blur and shadows are off to save battery, also when Serpantinum is used. The on-screen keyboard sends keystrokes through `wtype`, one process per tap; replace it with a persistent client if it feels slow.

Hyprland 0.57 uses a **Lua** configuration, so old `hyprland.conf` examples do not apply.

## Key decisions

| Decision | Reason |
|---|---|
| Fedora, not CachyOS | The CachyOS repos are x86_64 only, and this tablet is ARM64 |
| `boot_b` uses an AVB footer | The official `vbmeta` chains `boot`; without the footer the tablet returns to fastboot |
| Partitioning through rooted Android | The official ROM script skips the GPT and OrangeFox refuses to change partitions |
| `uke-userdata-*` services masked | The stock kernel updater writes to the inactive slot, which is the Android slot |
| Android updates off | OTA writes to the inactive slot, which is the Linux slot |
| KDE stays installed | Fallback session if Hyprland has problems |
| Serpantinum compiled locally | Its official release is x86_64 only. The code is open (Rust and C++), so it can be built for ARM64 |
| Quickshell from COPR, not Fedora | Serpantinum needs 0.3 or newer, and Fedora only has 0.2.1. The script stops if the version is too low |
| Uke Keyboard from uke-linux not used | It is KDE (KWin) only and does not work on Hyprland |
| No automatic lock | The Serpantinum lock screen and hyprlock have no on-screen keyboard yet ([#25](https://github.com/aocslabs/tuxmetal/issues/25)). The power button only turns the screen off |
| No automatic sleep | Waking from sleep is not proven yet ([#20](https://github.com/aocslabs/tuxmetal/issues/20)) |
