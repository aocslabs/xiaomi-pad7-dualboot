# uke-ringan

A small desktop panel for Hyprland on the Pad 7, written in Rust. One process handles the wallpaper, clock, bar, dock, app menu, quick panel, and on-screen keyboard.

![Light mode](../docs/potret/ringan-panel.jpg)

```bash
uke-shell ringan     # this panel
uke-shell penuh      # Serpantinum
```

The choice is saved. Xwayland (old X11 apps) is off in light mode and only changes after logging in again.

## Measurements, 21 December 2026

| | Serpantinum + Qt keyboard | uke-ringan |
|---|---|---|
| Total RAM used at idle | 1,757 MB | 957-976 MB |
| RAM of the panel program | about 460 MB | 4 MB, up to 22 MB after the menu is opened |

- The total figures were measured in the same session right after the panel was swapped. About 90 MB of unused system service memory was moved to swap by `uke-hemat`.
- After a few apps were opened and closed, the figure is about 1,080-1,115 MB. About 110 MB of that is GPU reserve that the kernel can take back.
- The figure after a fresh login has not been measured yet.
- Drawing time: menu 21 ms, keyboard 7 ms, quick panel 5 ms. CPU at idle: 0 ticks in 20 seconds.

There is no lock button, because the lock screen has no on-screen keyboard yet.
