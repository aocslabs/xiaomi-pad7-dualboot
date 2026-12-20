# Memasang dari berkas rilis

> [!CAUTION]
> **Data Android akan terhapus, dan kesalahan bisa membuat tablet tidak menyala.** Cara ini untuk yang sudah terbiasa dengan fastboot. Installer dengan tombol masih berupa [desain](../design).

Hanya untuk **Xiaomi Pad 7 (`uke`) 128 GB** dengan **HyperOS OS3.0.304.0**, bootloader terbuka, dan sudah root dengan Magisk. Kapasitas atau versi lain belum pernah dicoba.

## 1. Siapkan berkas

Unduh semua berkas dari [rilis terbaru](https://github.com/aocslabs/xiaomi-pad7-dualboot/releases) ke satu folder. Setelah itu tidak perlu internet lagi.

```powershell
powershell -ExecutionPolicy Bypass -File .\siapkan-image.ps1
```

Di Linux atau Termux:

```sh
sha256sum -c SHA256SUMS --ignore-missing && gunzip -k aocsyslabs-linux.img.gz
```

## 2. Cadangkan dan bagi penyimpanan

Jalankan dari Git Bash di folder `scripts/`, dengan USB debugging menyala dan Shell diizinkan di Magisk. Baca isi setiap skrip lebih dulu.

1. `bash backup.sh FOLDER_CADANGAN`. Simpan hasilnya baik-baik dan jangan dibagikan.
2. `python gpt_split.py plan FOLDER_CADANGAN/sda-head.bin FOLDER_CADANGAN/sda-tail.bin UKURAN_BYTE 58 FOLDER_RENCANA`. `UKURAN_BYTE` ada di `sda.bytes`, dan 58 adalah ruang Android dalam GiB.
3. `bash partition.sh FOLDER_CADANGAN FOLDER_RENCANA ERASE-ANDROID-DATA`. **Langkah ini menghapus data Android.**
4. Flash ulang ROM resmi versi yang sama dengan `flash_all.bat` (bukan `flash_all_lock`), lalu root lagi.

## 3. Flash Linux

```powershell
fastboot flash linux aocsyslabs-linux.img
```

```powershell
fastboot flash boot_b aocsyslabs-boot.img
```

```powershell
fastboot set_active b
```

```powershell
fastboot reboot
```

Saat pertama menyala, Linux menyalin firmware dari partisi Android di tablet itu sendiri. Setelah itu menu boot muncul. Pilih Linux, lalu buat akun.

## 4. Supaya menu kembali setelah memakai Android

Salin `menu-kembali-magisk.zip` ke tablet, lalu pasang lewat Magisk, tab Modules. Lakukan ini **setelah** Linux terbukti menyala.

Kalau ada masalah, baca [PEMULIHAN](PEMULIHAN.md).

## Kenapa firmware Xiaomi tidak disertakan

Hanya Xiaomi dan Qualcomm yang boleh membagikannya. Daftar berkas yang disalin dari tablet ada di [`firmware/firmware.tsv`](../firmware/firmware.tsv).
