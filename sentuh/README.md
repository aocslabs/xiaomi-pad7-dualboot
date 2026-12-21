# Touch for every app

A tablet has no mouse, so every app has to answer a finger. Most toolkits do that themselves on Wayland: Qt, GTK, Electron, SDL, Firefox, winit, iced, egui. Two do not: **GPUI** (Zed, RSCode) and **GLFW** (kitty, many games).

`uke-sentuh` reads the files of each installed app, its package's libraries or its own folder, and recognises those two. They start through `uke-x11`, which runs them on XWayland, where a tap becomes a click. In Hyprland's light mode there is no XWayland, so `xwayland-satellite` is started for that app alone.

It runs by itself:

| When | How |
|---|---|
| after every `dnf install` or update | the dnf actions plugin runs `uke-sentuh scan --sistem`; overrides go to `/usr/local/share/applications` |
| when an app appears in `~/.local/share/applications` (downloads, AppImages) or in Flatpak's exports | `uke-sentuh.path` (systemd user unit) |
| for apps from Rustyard | AocStore asks `uke-sentuh` when it sets an app up, and its sandbox starts it on XWayland |

`uke-sentuh daftar` lists every app with its verdict. Settings > Touch switches one on or off by hand. What it cannot change: under XWayland a swipe is a mouse drag, so those apps scroll with their scrollbar, not with a swipe.

| Tested on the tablet, 21 December 2026 | Verdict |
|---|---|
| kitty | XWayland (GLFW) |
| RSCode | XWayland (GPUI) |
| Dolphin, Konsole, KWrite, Firefox, Alacritty, foot, Cosmic Files, mpv, Bluetooth Manager, Settings, AocStore | native |
