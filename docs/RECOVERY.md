# Recovery

Enter fastboot: turn the tablet off, then hold **Volume Down + Power**.

## Linux does not boot or you want to go straight to Android

```powershell
fastboot set_active a
```

```powershell
fastboot reboot
```

The bootloader should switch to the other slot by itself after a few failed boots, but this has not been tested yet.

## Root is lost or Android does not boot after rooting

Flash the original `init_boot.img` from the ROM with the **same** version:

```powershell
fastboot flash init_boot_a images\init_boot.img
```

## Reading the Linux log from Android

With root, the `linux` partition can be read from Android:

```sh
su -c 'mkdir -p /data/local/tmp/l; mount -t ext4 -o ro,noload /dev/block/by-name/linux /data/local/tmp/l; ls /data/local/tmp/l/var/log/journal'
```

Copy the folder to a PC, then read it with `journalctl -D FOLDER -b`.

## Restoring the original Xiaomi layout (removes Linux and Android data)

1. In rooted Android, write `sda-tail.bin` and then `sda-head.bin` from the backup folder. Use the `put` pattern in `scripts/partition.sh`: write, read back, compare.
2. Enter fastboot and run `flash_all.bat` from the official ROM.

The bootloader has code for `fastboot flash partition:0 gpt_both0.bin`, but the official script skips it and this method has not been tested here.

## Warnings

- **Do not** run `flash_all_lock`. Locking the bootloader with a modified system can leave the tablet unable to boot.
- **Do not** use a ROM older than `OS3.0.304.0` (anti-rollback).
- **Do not** install Android system updates while Linux is in slot B.
- **Do not** write `persist` from another tablet. It holds unique calibration data.
- Run `flash_all.bat` with the full path. It always erases Android data and overwrites the Linux slot.
