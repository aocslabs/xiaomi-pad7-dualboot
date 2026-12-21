# Installing TuxMetal

> [!CAUTION]
> **Installing erases Android's data, and a mistake can leave a tablet that does not start.** Read [Recovery](RECOVERY.md) first.

For now this is only for the **Xiaomi Pad 7 (`uke`) with 128 GB** and **HyperOS OS3.0.304.0.WOZIDXM**, with an unlocked bootloader and Magisk root. Other sizes and versions were never tried.

You need a PC with Python 3.9+, [adb and fastboot](https://developer.android.com/tools/releases/platform-tools), 30 GB of free space, and on Windows [Git](https://git-scm.com). You also need the official fastboot ROM of exactly the version on your tablet.

## Guided

```sh
python3 cli/tuxmetal.py check
```

```sh
python3 cli/tuxmetal.py next --work ~/tuxmetal
```

Add `--edition fedora` to every command for KDE as Fedora ships it.

`next` looks at the tablet and names one step. Run it with `run STEP --work ~/tuxmetal`, then ask for `next` again. Steps that erase something only run with a phrase you type yourself. To let an AI agent do this with you, see [AGENTS.md](../AGENTS.md).

| Step | Who | What happens |
|---|---|---|
| `files` | CLI | Downloads the release and checks it |
| `root` | you | Root Android with Magisk and allow Shell |
| `backup` | CLI | Saves every partition except your files. Keep it private |
| `partition` | CLI, after your `--confirm` | **Erases Android's data** and makes room for Linux |
| `rom` | you | Flash the same ROM with `flash_all`, never `flash_all_lock` |
| `fastboot` | CLI | Restarts into fastboot |
| `flash` | CLI, after your `--confirm` | Writes Linux, then starts it |
| `finish` | you | Choose Linux, create your account |

## By hand

Download the [latest release](https://github.com/aocslabs/tuxmetal/releases) into one folder: `SHA256SUMS`, `tuxmetal-boot.img`, `menu-kembali-magisk.zip` and the parts of one edition, `tuxmetal-aocsyslabs.img.xz.*` (KDE, Hyprland and Serpantinum) or `tuxmetal-fedora.img.xz*` (KDE as Fedora ships it). GitHub takes files up to 2 GB, so the large image comes in parts. On Linux or in Termux:

```sh
sha256sum -c SHA256SUMS --ignore-missing && cat tuxmetal-aocsyslabs.img.xz.* | xz -d > tuxmetal-aocsyslabs.img && sha256sum -c SHA256SUMS --ignore-missing
```

On Windows, join the parts with `copy /b tuxmetal-aocsyslabs.img.xz.00+tuxmetal-aocsyslabs.img.xz.01 tuxmetal-aocsyslabs.img.xz` (all parts, in order) and unpack it with 7-Zip, or let the CLI do all of it.

Then, from Git Bash in `scripts/`, with USB debugging on and Shell allowed in Magisk:

1. `bash backup.sh BACKUP_FOLDER`
2. `python gpt_split.py plan BACKUP_FOLDER/sda-head.bin BACKUP_FOLDER/sda-tail.bin SIZE 58 PLAN_FOLDER`. `SIZE` is in `sda.bytes`, and 58 is Android's space in GiB.
3. `bash partition.sh BACKUP_FOLDER PLAN_FOLDER ERASE-ANDROID-DATA`. **This erases Android's data.**
4. Flash the same official ROM with `flash_all.bat` (not `flash_all_lock`).

Then in fastboot:

```powershell
fastboot flash linux tuxmetal-aocsyslabs.img
```

```powershell
fastboot flash boot_b tuxmetal-boot.img
```

```powershell
fastboot set_active b
```

```powershell
fastboot reboot
```

On its first start Linux copies the firmware from the tablet's own Android partition. Then the menu appears. Choose Linux and create your account.

## Getting the menu back after using Android

Once Linux has started, root Android again, copy `menu-kembali-magisk.zip` to it and install it in Magisk under Modules.

## Coding tools

The compilers are part of the next image. RSCode and Claude Code belong to your account:

```sh
uke-coding
```

Then run `claude` and sign in yourself.
