# Progress

<!-- bar:mvp -->
**Towards the MVP: 100%** `████████████████████` 19 of 19 steps
<!-- /bar -->

<!-- bar:harian -->
**Ready for daily use: 30%** `██████░░░░░░░░░░░░░░` 4 of 13 steps
<!-- /bar -->

**MVP** = the menu appears at power on, you can switch between Android and Linux back and forth, and the touchscreen and volume buttons work.

> **How to update:** close the step's [issue](https://github.com/aocslabs/tuxmetal/issues), or change `[ ]` to `[x]` in [edit mode](https://github.com/aocslabs/tuxmetal/edit/main/docs/PROGRESS.md). Each follows the other, and the percent bar updates by itself a little later. The percent is counted from the number of steps, not from time.

```mermaid
flowchart LR
  A[Prepare the tablet] --> B[Build the image on the PC] --> C[Flash and first boot] --> D[Menu and OS switching] --> E((MVP)) --> F[Daily-use tests]
```

<!-- mvp -->
<details>
<summary><b>1. Prepare the tablet</b></summary>

- [x] Official ROM on both slots, data wiped
- [x] Android root with Magisk 31.1 on slot A
- [x] Partition backup, checksums match
- [x] 47.9 GiB `linux` partition, Android still boots
- [x] Android automatic updates turned off

</details>

<details>
<summary><b>2. Build the image on the PC</b></summary>

- [x] Linux boot image with AVB footer, passes `avbtool verify_image`
- [x] Boot menu and `uke-slot` compiled for ARM64
- [x] Hyprland, Quickshell, and touch configuration included in the image
- [x] 5.3 GB system image, `e2fsck` clean
- [x] Android slot-return module packaged

</details>

<details open>
<summary><b>3. Flash and first boot</b></summary>

- [x] Linux image flashed to the tablet [#2](https://github.com/aocslabs/tuxmetal/issues/2)
- [x] Linux boots to the login screen [#3](https://github.com/aocslabs/tuxmetal/issues/3)
- [x] Enter Hyprland, Quickshell panel appears [#4](https://github.com/aocslabs/tuxmetal/issues/4)
- [x] Touchscreen works [#5](https://github.com/aocslabs/tuxmetal/issues/5)
- [x] Volume buttons work [#6](https://github.com/aocslabs/tuxmetal/issues/6)

</details>

<details open>
<summary><b>4. Menu and OS switching</b></summary>

- [x] Manual switch from Linux to Android with `uke-slot a` [#7](https://github.com/aocslabs/tuxmetal/issues/7)
- [x] Boot menu appears on the tablet screen at power on [#8](https://github.com/aocslabs/tuxmetal/issues/8)
- [x] Magisk module installed, the menu returns after Android [#9](https://github.com/aocslabs/tuxmetal/issues/9)
- [x] Back and forth between Linux and Android 5 times, including from a full power-off [#10](https://github.com/aocslabs/tuxmetal/issues/10)

</details>
<!-- /mvp -->

<!-- harian -->
<details>
<summary><b>5. Tests before daily use (after the MVP)</b></summary>

- [ ] 10 power-ons, the menu always appears [#11](https://github.com/aocslabs/tuxmetal/issues/11)
- [x] Repeated writes to storage, no `OCS error` and root is not read-only [#12](https://github.com/aocslabs/tuxmetal/issues/12)
- [ ] Multi-finger touch in all 4 rotation directions [#13](https://github.com/aocslabs/tuxmetal/issues/13)
- [x] Power button and brightness [#14](https://github.com/aocslabs/tuxmetal/issues/14)
- [ ] Wi-Fi [#15](https://github.com/aocslabs/tuxmetal/issues/15)
- [ ] Bluetooth [#16](https://github.com/aocslabs/tuxmetal/issues/16)
- [ ] Speakers and microphone [#17](https://github.com/aocslabs/tuxmetal/issues/17)
- [ ] Camera [#18](https://github.com/aocslabs/tuxmetal/issues/18)
- [ ] Charging [#19](https://github.com/aocslabs/tuxmetal/issues/19)
- [ ] Sleep and wake [#20](https://github.com/aocslabs/tuxmetal/issues/20)
- [x] GPU uses Freedreno/Turnip, not llvmpipe [#21](https://github.com/aocslabs/tuxmetal/issues/21)
- [x] `fastboot set_active a` proven to bring Android back [#22](https://github.com/aocslabs/tuxmetal/issues/22)
- [ ] Setup access over USB removed [#23](https://github.com/aocslabs/tuxmetal/issues/23)

</details>
<!-- /harian -->

## Commands for steps 3 and 4

<details>
<summary><b>Open the flash guide</b></summary>

1. Plug in the tablet and enter fastboot (`adb reboot bootloader`). Flash from the working folder on the PC:

   ```powershell
   fastboot flash linux image\linux-hyprland.sparse.img
   ```

   ```powershell
   fastboot flash boot_b image\boot_b-7.3.9-8.img
   ```

   ```powershell
   fastboot set_active b
   ```

   ```powershell
   fastboot reboot
   ```

2. Wait for the first boot. If it fails, follow [RECOVERY](RECOVERY.md) and read the Linux log from Android.
3. Log in from the PC over USB. Give the new USB adapter the address `10.77.0.1/30`, then:

   ```powershell
   ssh -i keys\id_ed25519 root@10.77.0.2
   ```

4. Complete the account wizard on screen. The owner types the password themselves. Choose the **Hyprland** session on the login screen.
5. Run `sudo -E uke-cek` in a terminal. The output is one line per part (CPU, GPU, RAM, display, touch, camera, Wi-Fi, audio, battery, Serpantinum). Paste the output into the matching issue.
6. Check `uke-slot status`, then try `uke-slot a` and restart. It must boot into Android.
7. Restart and make sure the menu appears.
8. Install `uke-bootmenu-return.zip` in Magisk, then test going back and forth 5 times, including from a full power-off.

</details>

## Test results on the tablet

Xiaomi Pad 7 `2410CRP4CG`, kernel `7.3.9-8-unstable`, 20 December 2026.

| Part | Result |
|---|---|
| First boot | Succeeded, about 42 seconds until USB was active, no failed services |
| CPU and RAM | 8 cores, 1.9 / 2.6 / 2.8 GHz, 7.2 GiB |
| GPU | Adreno 732: Freedreno `FD732` and Turnip, Mesa 26.3.2 |
| Touchscreen | Works without calibration data. The account wizard was completed by touch |
| Volume, power, and brightness buttons | Work in Hyprland |
| Storage | 10 rounds, 40 GB written and read back, checksums match, no `OCS error` |
| Wi-Fi | Connected |
| Bluetooth | Adapter turns on, not paired yet |
| Speakers and microphone | A 1 kHz tone from the speaker was recorded clearly by the microphone |
| Camera | Front and rear send images, about 29 fps |
| Rotation sensor, battery | Readable |
| KDE Plasma | Works |
| Hyprland and Serpantinum | Work, 3200×2136 at 144 Hz, GPU active, accurate touch. Compiled directly on the tablet in 13 minutes |
| RAM at idle | Hyprland + Serpantinum: 1.9 GB used, 5.5 GB available |
| Boot menu | Appeared on 10 of 10 boots (9 restarts, 1 from a full power-off), about 7 seconds after the kernel started |
| OS switching | 5 rounds in a row without errors. Android is ready about 30 to 48 seconds after it is chosen |
| Emergency path | `fastboot set_active a` brings Android back with data intact |

Good to know:

- After Android boots, wait about 15 seconds before restarting. The module only activates the menu after that. If you restart too soon, the tablet boots into Android once more.
- The menu automatically selects the last OS after 10 seconds.
- Turning the tablet off while the USB cable is connected makes it turn on again into the menu.

### Public image (21 December 2026)

| Part | Result |
|---|---|
| Firmware taken from the tablet | 222 files in 1.2 seconds, all the hardware above still works |
| Boot image without Xiaomi firmware | Booted on the tablet, touchscreen still works |
| System image | Booted on the tablet from a single file. The name, firmware, menu, and account wizard appear |
| Full install onto a blank tablet through fastboot | **Not tested yet** with this image |

## Tested on the PC only

<details>
<summary><b>Open the list</b></summary>

- Boot menu: self-test passes, the ARM64 version also passes through an emulator.
- `hyprland.lua`: passes `Hyprland --verify-config` version 0.57.2.
- Quickshell fallback panel: displays correctly in a test compositor (sway), **not yet** in Hyprland.
- Serpantinum 2.7.4: `customize-root.sh` was run in full on a Fedora Rawhide ARM64 root through an emulator. Hyprland 0.57.2 and Quickshell 0.3.2 from COPR, helper programs compiled for ARM64.
- Serpantinum on a 3200×2136 test display at scale 2 (the Pad 7 screen size, sway headless): the bar, dock, and launcher appear in Indonesian. The on-screen keyboard can be used at the same time.
- `uke-shell`: without Serpantinum, the fallback panel starts right away.
- `gpt_split.py`: self-test passes, and the result is also read correctly by `sgdisk` and the kernel.

</details>

## Uncertain

- The screen direction and scale may need tuning (`UKE_MENU_ROTATE`, `UKE_SCALE`).
- Hyprland is not the default session yet (choose it on the login screen), and `hyprlock.conf` has not been written.
- The Quickshell package in COPR was built with Qt 6.12.0, while Fedora is already on 6.12.1, and Quickshell warns it may crash. It did not crash in the PC test. If it crashes on the tablet, Serpantinum, the fallback panel, and the on-screen keyboard all go down. Choose the **Plasma** session on the login screen as a way out.
- Automatic screen lock is off on purpose until there is a lock screen that works by touch ([#25](https://github.com/aocslabs/tuxmetal/issues/25)).
- Serpantinum fetches the weather from `open-meteo.com` and estimates the location from the IP address (`ipwho.is`, `ipapi.co`).

## Once everything works

Remove the setup access:

```sh
systemctl disable --now uke-devlink sshd serial-getty@ttyGS0
rm -r /root/.ssh /etc/ssh/sshd_config.d/10-uke-setup.conf /etc/systemd/system/uke-devlink.service /usr/local/sbin/uke-devlink /etc/systemd/system/serial-getty@ttyGS0.service.d
```

While this access is active, anyone who plugs a USB cable into the tablet gets a **root console without a password**.

## Rebuilding from scratch

Needs Fedora on WSL2. The order:

| Order | Script | Result |
|---|---|---|
| 1 | `scripts/1-build-base.sh` | Fedora ARM64 root and kernel RPM |
| 2 | `scripts/2-copy-root.sh` | A copy of the root that can be modified |
| 3 | `scripts/customize-root.sh` | Hyprland, Serpantinum, boot menu. Compiles the Rust programs inside the ARM64 root, so it takes longer |
| 4 | `scripts/make-image.sh` | ext4 image for the `linux` partition |
| 5 | `scripts/boot-image.sh` | Image for `boot_b` |
| 6 | `scripts/root-init-boot.sh` | `init_boot` with Magisk |
| 7 | `scripts/android-module.sh` | Magisk slot-return module |

For the tablet: `backup.sh`, `gpt_split.py`, then `partition.sh`. **`partition.sh` erases Android data.**

## Local files (not on GitHub)

Ready-to-use images are in the [releases](https://github.com/aocslabs/tuxmetal/releases). Only on the PC: the official ROM, the tablet backup, and the SSH keys.

All of it is in the `uke-dualboot` folder on drive F on the PC: `rom/`, `backup/`, `image/`, `magisk/`, `avb/`, `keys/`, and the WSL `uke-build`.

## Touch test of the apps (21 December 2026)

Each app was opened alone in an off-screen KWin and touched with a simulated finger (`scripts/uji-sentuh.sh`).

| Works with a finger: tap and swipe | Limits |
|---|---|
| Dolphin, Gwenview, Ark, KWrite, Konsole, Info Center, System Monitor, Camera, Uke Control (Qt) | |
| Settings, AocStore (egui), Cosmic Files, Cosmic Monitor, Firefox, Alacritty, Foot, PdfCraft | Cosmic Files also selects the row a swipe starts on |
| Bluetooth Manager (GTK 3): buttons | Its menu bar only highlights; Settings > Bluetooth covers the same |
| RSCode: taps, through XWayland | A swipe selects text; drag the minimap to scroll (rokartur/rscode#22) |
| | Kitty does not scroll with a finger, so Serpantinum now uses Alacritty |
