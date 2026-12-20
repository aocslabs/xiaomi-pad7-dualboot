# Progres

<!-- bar:mvp -->
**Menuju MVP: 100%** `████████████████████` 19 dari 19 langkah
<!-- /bar -->

<!-- bar:harian -->
**Siap dipakai harian: 30%** `██████░░░░░░░░░░░░░░` 4 dari 13 langkah
<!-- /bar -->

**MVP** = menu muncul saat power on, bisa memilih Android dan Linux bolak-balik, layar sentuh dan volume berfungsi.

> **Cara memperbarui:** tutup [issue](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues) langkahnya, atau ubah `[ ]` menjadi `[x]` di [mode edit](https://github.com/aocslabs/xiaomi-pad7-dualboot/edit/main/docs/PROGRES.md). Keduanya saling mengikuti, dan bar persen berubah sendiri beberapa saat kemudian. Persen dihitung dari jumlah langkah, bukan dari waktu.

```mermaid
flowchart LR
  A[Siapkan tablet] --> B[Buat image di PC] --> C[Flash dan nyala pertama] --> D[Menu dan pindah OS] --> E((MVP)) --> F[Uji harian]
```

<!-- mvp -->
<details>
<summary><b>1. Siapkan tablet</b></summary>

- [x] ROM resmi di kedua slot, data dihapus
- [x] Root Android dengan Magisk 31.1 di slot A
- [x] Cadangan partisi, checksum cocok
- [x] Partisi `linux` 47,9 GiB, Android tetap menyala
- [x] Pembaruan otomatis Android dimatikan

</details>

<details>
<summary><b>2. Buat image di PC</b></summary>

- [x] Image boot Linux dengan footer AVB, lolos `avbtool verify_image`
- [x] Menu boot dan `uke-slot` dikompilasi untuk ARM64
- [x] Hyprland, Quickshell, dan konfigurasi sentuh masuk image
- [x] Image sistem 5,3 GB, `e2fsck` bersih
- [x] Modul Android pengembali slot dikemas

</details>

<details open>
<summary><b>3. Flash dan nyala pertama</b></summary>

- [x] Image Linux di-flash ke tablet [#2](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/2)
- [x] Linux menyala sampai layar login [#3](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/3)
- [x] Masuk ke Hyprland, panel Quickshell tampil [#4](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/4)
- [x] Layar sentuh berfungsi [#5](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/5)
- [x] Tombol volume berfungsi [#6](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/6)

</details>

<details open>
<summary><b>4. Menu dan pindah OS</b></summary>

- [x] Pindah manual dari Linux ke Android dengan `uke-slot a` [#7](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/7)
- [x] Menu boot muncul di layar tablet saat power on [#8](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/8)
- [x] Modul Magisk dipasang, menu kembali setelah Android [#9](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/9)
- [x] Bolak-balik Linux dan Android 5 kali, termasuk dari mati total [#10](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/10)

</details>
<!-- /mvp -->

<!-- harian -->
<details>
<summary><b>5. Uji sebelum dipakai sehari-hari (setelah MVP)</b></summary>

- [ ] 10 kali power on, menu selalu muncul [#11](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/11)
- [x] Tulis berulang ke penyimpanan, tanpa `OCS error` dan root tidak read-only [#12](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/12)
- [ ] Sentuh multi-jari di 4 arah rotasi [#13](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/13)
- [x] Tombol power dan kecerahan [#14](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/14)
- [ ] Wi-Fi [#15](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/15)
- [ ] Bluetooth [#16](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/16)
- [ ] Speaker dan mikrofon [#17](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/17)
- [ ] Kamera [#18](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/18)
- [ ] Pengisian daya [#19](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/19)
- [ ] Tidur dan bangun [#20](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/20)
- [x] GPU memakai Freedreno/Turnip, bukan llvmpipe [#21](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/21)
- [x] `fastboot set_active a` terbukti mengembalikan Android [#22](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/22)
- [ ] Akses penyiapan lewat USB dilepas [#23](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/23)

</details>
<!-- /harian -->

## Perintah untuk langkah 3 dan 4

<details>
<summary><b>Buka panduan flash</b></summary>

1. Colok tablet dan masuk fastboot (`adb reboot bootloader`). Flash dari folder kerja di PC:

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

2. Tunggu nyala pertama. Kalau gagal, ikuti [PEMULIHAN](PEMULIHAN.md) dan baca log Linux dari Android.
3. Masuk dari PC lewat USB. Beri adaptor USB barunya alamat `10.77.0.1/30`, lalu:

   ```powershell
   ssh -i keys\id_ed25519 root@10.77.0.2
   ```

4. Selesaikan wizard akun di layar. Kata sandi diketik sendiri oleh pemilik. Pilih sesi **Hyprland** di layar login.
5. Jalankan `sudo -E uke-cek` di terminal. Hasilnya satu baris per bagian (CPU, GPU, RAM, layar, sentuh, kamera, Wi-Fi, audio, baterai, Serpantinum). Tempel hasilnya ke issue yang cocok.
6. Cek `uke-slot status`, lalu coba `uke-slot a` dan restart. Harus masuk Android.
7. Mulai ulang dan pastikan menu muncul.
8. Pasang `uke-bootmenu-return.zip` di Magisk, lalu uji bolak-balik 5 kali, termasuk dari mati total.

</details>

## Hasil uji di tablet

Xiaomi Pad 7 `2410CRP4CG`, kernel `7.3.9-8-unstable`, 20 Desember 2026.

| Bagian | Hasil |
|---|---|
| Nyala pertama | Berhasil, sekitar 42 detik sampai USB aktif, tanpa layanan gagal |
| CPU dan RAM | 8 inti, 1,9 / 2,6 / 2,8 GHz, 7,2 GiB |
| GPU | Adreno 732: Freedreno `FD732` dan Turnip, Mesa 26.3.2 |
| Layar sentuh | Jalan tanpa data kalibrasi. Wizard akun selesai dengan sentuhan |
| Tombol volume, power, kecerahan | Jalan di Hyprland |
| Penyimpanan | 10 putaran, 40 GB tulis dan baca ulang, checksum cocok, tanpa `OCS error` |
| Wi-Fi | Tersambung |
| Bluetooth | Adaptor menyala, belum dipasangkan |
| Speaker dan mikrofon | Nada 1 kHz dari speaker terekam jelas oleh mikrofon |
| Kamera | Depan dan belakang mengirim gambar, sekitar 29 fps |
| Sensor rotasi, baterai | Terbaca |
| KDE Plasma | Jalan |
| Hyprland dan Serpantinum | Jalan, 3200×2136 pada 144 Hz, GPU aktif, sentuhan tepat. Dikompilasi langsung di tablet dalam 13 menit |
| RAM saat idle | Hyprland + Serpantinum: 1,9 GB terpakai, 5,5 GB tersedia |
| Menu boot | Muncul 10 dari 10 nyala (9 mulai ulang, 1 dari mati total), sekitar 7 detik setelah kernel mulai |
| Pindah OS | 5 putaran berturut-turut tanpa error. Android siap sekitar 30 sampai 48 detik setelah dipilih |
| Jalur darurat | `fastboot set_active a` mengembalikan Android dengan data utuh |

Yang perlu diketahui:

- Setelah Android menyala, tunggu sekitar 15 detik sebelum memulai ulang. Modul baru mengaktifkan menu setelah itu. Kalau terlalu cepat, tablet masuk Android sekali lagi.
- Menu otomatis memilih OS terakhir setelah 10 detik.
- Mematikan tablet saat kabel USB terpasang membuatnya menyala lagi ke menu.

### Image publik (21 Desember 2026)

| Bagian | Hasil |
|---|---|
| Firmware diambil dari tablet | 222 berkas dalam 1,2 detik, semua hardware di atas tetap jalan |
| Image boot tanpa firmware Xiaomi | Dinyalakan di tablet, layar sentuh tetap jalan |
| Image sistem | Dinyalakan di tablet dari sebuah berkas. Nama, firmware, menu, dan wizard akun muncul |
| Pemasangan penuh ke tablet kosong lewat fastboot | **Belum diuji** dengan image ini |

## Sudah diuji di PC saja

<details>
<summary><b>Buka daftar</b></summary>

- Menu boot: uji mandiri lolos, versi ARM64 juga lolos lewat emulator.
- `hyprland.lua`: lolos `Hyprland --verify-config` versi 0.57.2.
- Panel cadangan Quickshell: tampil benar di compositor uji (sway), **belum** di Hyprland.
- Serpantinum 2.7.4: `customize-root.sh` dijalankan utuh pada root Fedora Rawhide ARM64 lewat emulator. Hyprland 0.57.2 dan Quickshell 0.3.2 dari COPR, program bantu dikompilasi untuk ARM64.
- Serpantinum di layar uji 3200×2136 skala 2 (ukuran layar Pad 7, sway headless): bar, dock, dan peluncur tampil dalam bahasa Indonesia. Keyboard layar bisa dipakai bersamaan.
- `uke-shell`: tanpa Serpantinum, panel cadangan langsung menyala.
- `gpt_split.py`: uji mandiri lolos, hasilnya juga dibaca benar oleh `sgdisk` dan kernel.

</details>

## Belum pasti

- Arah layar dan skala mungkin perlu disetel (`UKE_MENU_ROTATE`, `UKE_SCALE`).
- Hyprland belum menjadi sesi bawaan (pilih di layar login), dan `hyprlock.conf` belum ditulis.
- Paket Quickshell di COPR dibuat dengan Qt 6.12.0, sedangkan Fedora sudah 6.12.1, dan Quickshell memperingatkan bisa crash. Di uji PC tidak crash. Kalau di tablet crash, Serpantinum, panel cadangan, dan keyboard layar ikut mati. Pilih sesi **Plasma** di layar login sebagai jalan keluar.
- Kunci layar otomatis sengaja dimatikan sampai ada layar kunci yang bisa dipakai dengan sentuhan ([#25](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/25)).
- Serpantinum mengambil cuaca dari `open-meteo.com` dan memperkirakan lokasi dari alamat IP (`ipwho.is`, `ipapi.co`).

## Setelah semua jalan

Lepas akses penyiapan:

```sh
systemctl disable --now uke-devlink sshd serial-getty@ttyGS0
rm -r /root/.ssh /etc/ssh/sshd_config.d/10-uke-setup.conf /etc/systemd/system/uke-devlink.service /usr/local/sbin/uke-devlink /etc/systemd/system/serial-getty@ttyGS0.service.d
```

Selama akses ini aktif, siapa pun yang mencolok kabel USB ke tablet mendapat konsol **root tanpa kata sandi**.

## Membangun ulang dari nol

Butuh Fedora di WSL2. Urutannya:

| Urutan | Skrip | Hasil |
|---|---|---|
| 1 | `scripts/1-build-base.sh` | Root Fedora ARM64 dan RPM kernel |
| 2 | `scripts/2-copy-root.sh` | Salinan root yang boleh diubah |
| 3 | `scripts/customize-root.sh` | Hyprland, Serpantinum, menu boot. Mengompilasi program Rust di dalam root ARM64, jadi butuh waktu lebih lama |
| 4 | `scripts/make-image.sh` | Image ext4 untuk partisi `linux` |
| 5 | `scripts/boot-image.sh` | Image untuk `boot_b` |
| 6 | `scripts/root-init-boot.sh` | `init_boot` dengan Magisk |
| 7 | `scripts/android-module.sh` | Modul Magisk pengembali slot |

Untuk tablet: `backup.sh`, `gpt_split.py`, lalu `partition.sh`. **`partition.sh` menghapus data Android.**

## Berkas lokal (tidak di GitHub)

Image siap pakai ada di [rilis](https://github.com/aocslabs/xiaomi-pad7-dualboot/releases). Yang hanya ada di PC: ROM resmi, cadangan tablet, dan kunci SSH.

Semua ada di folder `uke-dualboot` pada drive F di PC: `rom/`, `backup/`, `image/`, `magisk/`, `avb/`, `keys/`, dan WSL `uke-build`.
