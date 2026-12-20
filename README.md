<p align="center"><img src="docs/brand/banner.png" alt="TuxMetal: real Linux on the metal of your tablet"></p>

<p align="center"><b>English</b> · <a href="README.id.md">Bahasa Indonesia</a></p>

<p align="center">
  <a href="https://github.com/aocslabs/tuxmetal/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aocslabs/tuxmetal/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/aocslabs/tuxmetal/releases"><img alt="Release" src="https://img.shields.io/github/v/release/aocslabs/tuxmetal?include_prereleases&label=release&color=7410D2"></a>
  <a href="https://github.com/aocslabs/tuxmetal/milestone/1"><img alt="MVP" src="https://img.shields.io/github/milestones/progress/aocslabs/tuxmetal/1?label=MVP%20issues&color=7410D2"></a>
  <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/github/license/aocslabs/tuxmetal?color=7410D2"></a>
</p>

<p align="center">
  <a href="docs/INSTALL.md">Install</a> ·
  <a href="AGENTS.md">Install with AI</a> ·
  <a href="devices/README.md">Devices</a> ·
  <a href="docs/RECOVERY.md">Recovery</a> ·
  <a href="docs/DESIGN.md">How it works</a> ·
  <a href="docs/PROGRESS.md">Progress</a>
</p>

TuxMetal puts a complete Linux desktop next to Android. A menu at power-on asks which one to start. Linux runs on its own kernel with its own drivers, so there is no proot, no container and no virtual machine in between.

> [!WARNING]
> **Alpha.** It runs on real hardware, but on one tablet so far. Installing erases Android's data, and a mistake can leave a device that does not start. Read [Recovery](docs/RECOVERY.md) before you begin.

## Is my device supported?

| Device | Status |
|---|---|
| **Xiaomi Pad 7** (`uke`), Snapdragon 7+ Gen 3, 8/128 GB, HyperOS `OS3.0.304.0.WOZIDXM` | **Native, tested** |
| Any other phone or tablet | Not yet. [How to add one](devices/README.md) |

Ask the device itself. This only reads:

```sh
python3 cli/tuxmetal.py check
```

A device joins the list only after Linux started on the real thing. Never flash the files of another device.

## Install with AI

Open this repository in an AI coding agent such as Claude Code, connect the tablet, and say:

> Install TuxMetal on my device. Follow AGENTS.md and continue until it is done.

[AGENTS.md](AGENTS.md) and the CLI make the agent work one verified step at a time. It checks the model, ROM, storage size and file checksums itself. It has to stop and ask you before anything is erased, and it never locks the bootloader. You can run the same steps by hand:

```sh
python3 cli/tuxmetal.py next --work ~/tuxmetal
```

The step logic is tested against a simulated device. The scripts behind it installed the reference tablet. The two have not yet been run together on a second device.

## Editions

<p align="center"><img src="docs/brand/editions.png" alt="Aocsyslabs KDE, Aocsyslabs Hyprland, Serpantinum and Fedora KDE on the tablet"></p>

| | Aocsyslabs KDE | Aocsyslabs Hyprland | Fedora KDE |
|---|---|---|---|
| RAM at idle | **1.65 GB** | **0.97 GB** (Serpantinum: 1.76 GB) | about 2.4 GB |
| RAM after using apps | about 1.85 GB | about 1.1 GB | not measured |
| For | a full desktop with windows | the lowest RAM use | KDE exactly as Fedora ships it |

| Time to open | KDE default | TuxMetal |
|---|---|---|
| Settings | 1.30 s | **0.08 s** |
| App store | 1.36 s | **0.06 s** |
| System monitor | 1.04 s | **0.31 s** |
| Terminal | 0.28 s | **0.12 s** |

Measured on one Pad 7 on 21 December 2026. The Fedora KDE figure is calculated. [How it was measured](kde/README.md).

## What is inside

| | |
|---|---|
| ![Keyboard on Hyprland](docs/potret/hyprland-keyboard.jpg) | **A keyboard that stays out of the way.** The window moves up while you type, on KDE and on Hyprland. Esc, Tab, Ctrl, Super, Alt, Fn and arrows are there. Five layouts: full, left hand, right hand, small, split. |
| ![Settings](docs/potret/settings-blur.jpg) | **Settings in Rust.** Wi-Fi, Bluetooth, sound, display, battery, wallpaper, keyboard and language. Blur has a live preview of its strength. English and Indonesian. |
| ![AocStore](docs/potret/aocstore-rustyard.jpg) | **AocStore.** Fedora and Rustyard apps in separate catalogues. Rustyard apps are checked for origin, malware and behaviour before they are installed, then run in a sandbox. |
| ![RSCode](docs/potret/rscode.jpg) | **Ready to code.** C, C++, Rust, Go, Python, Node.js, Java, Zig, PHP and Lua. `uke-coding` adds [RSCode](https://github.com/rokartur/rscode), VS Code rebuilt in Rust, and Claude Code. |

The current release, `v0.2.0-alpha.1`, has the boot menu, Hyprland and Serpantinum. Everything in this section is in the code and runs on the reference tablet, and comes with the next image. The graphical installer is still a [design](design).

## Why native matters

<p align="center"><img src="docs/brand/layers.png" alt="Linux inside an Android app has five layers, TuxMetal has three"></p>

```mermaid
flowchart LR
  P[Power on] --> K[Linux kernel in slot B] --> M{Menu}
  M -- Linux --> H[KDE or Hyprland]
  M -- Android --> A[Restart into slot A]
  A -. Magisk module selects slot B again .-> P
```

Android keeps slot A, and Linux gets slot B and a partition of its own. The kernel and drivers come from [uke-linux](https://github.com/MCC45TR/uke-linux). Details are in [How it works](docs/DESIGN.md).

## Status

<!-- bar:mvp -->
**Towards the MVP: 100%** `████████████████████` 19 of 19 steps
<!-- /bar -->

| Works on the tablet | Still being tested |
|---|---|
| Boot menu, switching both ways | [Sleep and wake](https://github.com/aocslabs/tuxmetal/issues/20) |
| Display at 3200 x 2136, touch, buttons | [Touch in all four rotations](https://github.com/aocslabs/tuxmetal/issues/13) |
| GPU acceleration (Freedreno) | [Bluetooth with other devices](https://github.com/aocslabs/tuxmetal/issues/16) |
| Storage under repeated writes | [Cameras](https://github.com/aocslabs/tuxmetal/issues/18), [speakers and microphones](https://github.com/aocslabs/tuxmetal/issues/17) |
| KDE, Hyprland, Serpantinum | [Charging](https://github.com/aocslabs/tuxmetal/issues/19) |

Everything tested, with results: [Progress](docs/PROGRESS.md).

## Repository

| Folder | Contents |
|---|---|
| [`cli/`](cli), [`devices/`](devices) | Support check, guided installation, device ports |
| `bootmenu/`, `android-module/` | The power-on menu, and what brings it back after Android |
| [`ringan/`](ringan) | Light desktop panel and the on-screen keyboard, in Rust |
| [`pengaturan/`](pengaturan) | Settings and AocStore, in Rust |
| [`keamanan/`](keamanan) | The scanner that checks apps before installation |
| [`kde/`](kde), `hypr/`, `serpantinum/`, [`terminal/`](terminal) | Desktop configuration |
| `hemat/` | Limits for background work, and a recorder for CPU and RAM spikes |
| `firmware/` | Copies Xiaomi's firmware from the tablet's own Android partition |
| `scripts/` | Build, backup, partitioning and image creation |
| [`design/`](design) | Installer screens, logos and wallpapers |

## Not included, on purpose

Xiaomi and Qualcomm firmware may not be redistributed, so Linux copies it from your own tablet on first start. Backups and keys are unique to each device and never belong in a repository. Claude Code is downloaded from Anthropic when you ask for it.

## Contributing

Hardware reports help most, see [CONTRIBUTING](CONTRIBUTING.md). To bring TuxMetal to another device, start with [devices/README.md](devices/README.md). Version history: [CHANGELOG](CHANGELOG.md).

## Credits and license

Built on [uke-linux](https://github.com/MCC45TR/uke-linux), [Fedora Linux](https://fedoraproject.org), COPR `nett00n/hyprland`, [Serpantinum](https://github.com/ilyamiro/serpantinum) (AGPL-3.0, fetched at build time, not copied here), [matugen](https://github.com/InioX/matugen), [Rustyard](https://github.com/rustyardorg/rustyard) and [Magisk](https://github.com/topjohnwu/Magisk). `uke-slot` compiles in slot code from `uke-linux-hardware-support` (MIT). Logo outlines come from [Simple Icons](https://simpleicons.org).

The code is [MIT](LICENSE). The Aocsyslabs name and logo belong to aocslabs and are not covered by it. TuxMetal is not a Fedora product and is not affiliated with Xiaomi, the Fedora Project, the Rust Foundation or the Linux Foundation. Their names and logos belong to them.
