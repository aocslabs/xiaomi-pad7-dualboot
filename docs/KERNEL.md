# Kernel and hardware map

Kernel: `senemos-uke-linux-kernel-mainline-dev` **7.3.9-8** (release `7.3.9-8-unstable`) from the COPR `mcc45tr/uke-linux-dev`. The source is in the `senemos-uke-kernel` submodule, with the commit in [`sources.lock`](../sources.lock).

## How this kernel boots

| Item | Value |
|---|---|
| Format | Android boot v4, kernel only, no separate ramdisk |
| Initramfs | Embedded in the kernel |
| Kernel command line | Embedded and forced (`CONFIG_CMDLINE_FORCE=y`). Bootloader arguments are ignored, except the root selector |
| Root selector | `senemos.root=linux` in the boot header, meaning `PARTLABEL=linux` |
| Ready-to-use image | `/usr/lib/senemos/kernel-updates/<version>/linux.img` in the `core` RPM, only needs an AVB footer |

## Official specifications and Linux status

Specifications from the [official Xiaomi page](https://www.mi.com/global/product/xiaomi-pad-7/specs/). Status from the [uke-linux](https://github.com/MCC45TR/uke-linux#readme) test table, **not tested on this tablet yet**. Run `sudo -E uke-cek` on the tablet to check everything at once.

| Part | Specification | Upstream status |
|---|---|---|
| CPU | Snapdragon 7+ Gen 3, 8 cores, up to 2.8 GHz | Works. 8 cores, peaks around 1.9 / 2.6 / 2.8 GHz |
| GPU | Adreno 732 | Works. OpenGL ES (Freedreno) and Vulkan (Turnip) |
| RAM | 8 GB | Works. Reads about 7.2 GiB |
| Storage | 128 GB UFS | Works on Kioxia UFS. This tablet uses **SK hynix**, see the UFS note |
| Display | 11.2" LCD 3200×2136, 144 Hz | Works. 30–144 Hz and VRR |
| Touchscreen | NT36532 | Works, including multi-finger and 4 rotation directions |
| Rear camera | 13 MP | Works through libcamera, photo 4200×3120, video 1080p30 |
| Front camera | 8 MP | Works, photo 3272×2460 |
| Speakers and microphone | 4 speakers | Works. Maximum volume is limited |
| Wi-Fi and Bluetooth | Wi-Fi 6E, Bluetooth | Works. 6 GHz not tried yet |
| Battery | 8850 mAh, 45 W | Battery status works. Full 45 W charging is not proven |
| Sensors | Accelerometer, light, proximity | Works |
| Sleep | – | Partial, uses more power than Android |

## Drivers per part

The "Pad 7" column comes from upstream project reports. **None of it has been tested on this tablet.**

| Part | Driver | Pad 7 (upstream report) |
|---|---|---|
| Display | `panel-xiaomi-o82`, `msm` | Works |
| GPU | `msm` + Mesa Freedreno/Turnip | Works |
| Touchscreen | `nt36532-uke-touch` (Novatek NT36532) | Works |
| Storage | `ufs-qcom`, `phy-qcom-qmp-ufs` | See the UFS note |
| Wi-Fi | `ath12k` | Works |
| Bluetooth | `btqca` | Works |
| USB-C audio / codec | `wcd939x` | Speakers and microphone work, maximum volume is low |
| Battery and charging | `qcom_battmgr` | Partial |
| USB-C | `phy-msm-snps-eusb2-uke`, `wcd939x-uke-typec` | – |
| Rotation sensor | SSC (`uke-ssc-sensors`), `st_lsm6dsx` | Works |
| Video decoder | `qcom-iris` | – |
| Camera | Rear OV13B10, front OV08D10 | Partial |
| Sleep | – | Uses more power than Android |
| NFC, hibernation, charging while off | – | No guarantee |

## UFS note

This tablet uses **SK hynix** 128 GB UFS. On this type, the root has turned read-only before ([issue 20](https://github.com/MCC45TR/uke-linux/issues/20)). The kernel changelog includes a fix for UFS MCQ/doorbell, but a write test on the tablet is **required** before storing important data. Watch for `OCS error` in `dmesg`.

## Changed services

| Unit | Change | Reason |
|---|---|---|
| `uke-userdata-stage`, `-accept`, `-fallback` | Disabled (masked) | Can write to Android's `boot_a` |
| `dnf*-automatic`, `packagekit-offline-update` | Disabled (masked) | The version only changes when asked |
| `uke-bootmenu` | Enabled before the login screen | Android or Linux choice menu |
| `uke-devlink`, `sshd` | Enabled temporarily | Access from a PC during setup |
