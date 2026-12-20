# Project Aocsyslabs design

Open [`aocsyslabs.figcraft`](aocsyslabs.figcraft) with [FigCraft](https://github.com/storytold/figcraft). All screens are available in Indonesian and English.

| Part | Status |
|---|---|
| Boot menu | **Done** and running on the tablet ([code](../bootmenu)) |
| Fastfetch, boot screen, system name | **Done** ([files](../branding)) |
| PC, APK, and Termux installers | Design only, the apps do not exist yet |

![Installer choice](pratinjau/pilihan-installer.png)

| Preview | |
|---|---|
| PC installer | [Indonesian](pratinjau/installer-pc.png), [English](pratinjau/installer-pc-english.png) |
| APK installer | [Indonesian](pratinjau/installer-apk.png), [English](pratinjau/installer-apk-english.png) |
| Termux installer | [Indonesian](pratinjau/installer-termux.png) |
| Failure reasons | [Table](pratinjau/alasan-gagal.png) |

Colors: black, white, and the logo purple `#4C019A`. On black, the logo sits in a white box. In the terminal, the purple is `#9A55F5` so it stays readable.

The [`skrip/`](skrip) folder holds the Python scripts that draw all the screens through `figcraft-cli mcp --attach`.

The GitHub logo is a trademark of GitHub and is used only to link to the profile.
