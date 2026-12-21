# Changelog

## v0.3.0-alpha.1 (21 December 2026)

First release as **TuxMetal**, in two editions: **Aocsyslabs** (KDE, Hyprland and Serpantinum, chosen at login) and **Fedora** (KDE as Fedora ships it). Each piece below was tested on the reference tablet; the image as a whole has not been flashed onto one yet.

### New

- The on-screen keyboard stays down while a real keyboard (USB, Bluetooth, pogo) is connected, on KDE as on Hyprland, and goes down when one is plugged in; touch keeps working. The keyboard button still brings it up by hand. Test tool: scripts/uji-papan-ketik.py
- Six 8-bit wallpapers (TuxMetal City, Aurora Tux, Ferris Sunset, Space Rocket, RPG Kernel Panic, Katana), listed in Pengaturan > Tampilan; their generator is in design/wallpaper-8bit
- One on-screen keyboard in Rust for KDE and Hyprland, also on the lock screen: five layouts, Esc, Tab, Ctrl, Super, Alt, Fn and arrows; windows move up while you type.
- Settings and AocStore in Rust, in English and Indonesian; blur strength with a live preview.
- Blur behind the background only, text stays sharp (foot, Alacritty, Konsole, kitty).
- Battery with its percentage in the KDE bar.
- Full screen over the bar: on KDE a swipe from the top edge brings the bar back, on Hyprland a handle at the top.
- Ready for programming: C, C++, Rust, Go, Python, Node.js, Java, Zig, PHP, Lua; `uke-coding` adds RSCode and Claude Code.
- `cli/tuxmetal.py` checks support and installs step by step; AGENTS.md lets an AI agent drive it.
- `uke-pulihkan` runs after every dnf transaction and puts back what package updates overwrite.

### Fixed

- RSCode can be used with a finger (through XWayland); foot is the terminal everywhere (KDE dock, KDE default, Serpantinum), like end-4's dots; it scrolls by finger, unlike kitty.
- Closed windows no longer stay on screen as transparent ghosts on KDE.
- Rustyard was missing from the image, so AocStore's Rustyard catalogue was empty.

## v0.2.0-alpha.1 (21 December 2026)

First release with ready-to-flash images, named **Project Aocsyslabs**.

### New in this release

- Linux image and boot image that can be installed without internet.
- New boot menu: black and white, purple logo, Indonesian and English.
- Project Aocsyslabs system name, fastfetch, and boot screen.
- Xiaomi firmware is no longer distributed. Linux copies it from the tablet on first boot.
- Designs for the PC, APK, and Termux installers with Safe Install (images only so far).
- `make-image.sh` refuses public images that still contain keys, accounts, or firmware.

### Since v0.1.0

The first version **proven to work on the tablet**: Linux boots, the boot menu appears, and you can switch back and forth to Android.

### Fixed

- `uke-slot` failed after the bootloader or Android changed the slot, because both only write the primary GPT. The backup copy is now synced when the only difference is the slot status bytes.
- `uke-slot` reads the active slot from `/proc/bootconfig`.
- The power button turns the screen back on immediately after turning it off.
- The boot menu is enabled automatically in new images.

### Added

- Serpantinum 2.7.4 as the desktop shell, installed directly into the image without an installer. `serpantinum-core`, `-gamma`, `-audio`, and `matugen` 4 are compiled for ARM64 from the commit pinned in `sources.lock`.
- Initial tablet settings for Serpantinum: Indonesian language, larger touch targets, telemetry and automatic updates off.
- `uke-shell` starts Serpantinum, or the fallback panel if Serpantinum fails.
- `uke-uji-tulis` tests storage with a checksum.
- `uke-cek` checks CPU, GPU, RAM, display, touch, camera, Wi-Fi, Bluetooth, audio, battery, and Serpantinum on the tablet in one command.

### Changed

- The on-screen keyboard is split out into `quickshell/keyboard`, with an "Aa" button on the right edge, so it can be used together with Serpantinum.
- The old panel moved to `quickshell/panel` and is now the fallback.
- The power button only turns the screen off and on. Automatic lock is off because the lock screen has no on-screen keyboard yet.
- `customize-root.sh` checks packages through `rpm` inside the root and stops if Quickshell is older than 0.3.

## v0.1.0-alpha.1 (19 December 2026)

First code release. **Never booted on the tablet.**

### Added

- Android/Linux boot menu with volume, power, and touch controls.
- `uke-slot` to switch slots from Linux, and a Magisk module to return from Android.
- Hyprland and Quickshell configuration: bar, quick settings, launcher, on-screen keyboard, rotation.
- Backup, partition, root, and image build scripts.
- Documentation for the design, the kernel map, and recovery.

### Done on the tablet

- Official ROM on both slots, root on slot A, partition backup, and the `linux` partition.
