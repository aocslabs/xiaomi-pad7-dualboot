<p align="center"><img src="branding/logo.svg" alt="Logo Project Aocsyslabs" height="110"></p>

<h1 align="center">Project Aocsyslabs</h1>

<p align="center">
  Android dan Linux di satu Xiaomi Pad 7, dengan menu pilihan saat dinyalakan.<br>
  Hyprland · Serpantinum · berbasis Fedora Linux ARM64
</p>

<p align="center">
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aocslabs/xiaomi-pad7-dualboot/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/milestone/1"><img alt="Progres MVP" src="https://img.shields.io/github/milestones/progress/aocslabs/xiaomi-pad7-dualboot/1?label=issue%20MVP"></a>
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/issues"><img alt="Issue terbuka" src="https://img.shields.io/github/issues/aocslabs/xiaomi-pad7-dualboot?label=issue"></a>
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/releases"><img alt="Rilis" src="https://img.shields.io/github/v/release/aocslabs/xiaomi-pad7-dualboot?include_prereleases&label=rilis"></a>
  <a href="LICENSE"><img alt="Lisensi MIT" src="https://img.shields.io/github/license/aocslabs/xiaomi-pad7-dualboot?label=lisensi"></a>
</p>

<p align="center"><img src="docs/img/bootmenu-tablet.png" alt="Menu boot dengan pilihan Linux, Android, dan Matikan" width="640"></p>

<p align="center">
  <a href="docs/PASANG.md">Pasang</a> ·
  <a href="docs/PROGRES.md">Progres</a> ·
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/milestones">Roadmap</a> ·
  <a href="https://github.com/aocslabs/xiaomi-pad7-dualboot/issues">Tracker</a> ·
  <a href="docs/DESAIN.md">Cara kerja</a> ·
  <a href="design">Desain layar</a> ·
  <a href="docs/PETA-KERNEL.md">Peta kernel</a> ·
  <a href="docs/PEMULIHAN.md">Pemulihan</a>
</p>

## Status

<!-- bar:mvp -->
**Menuju MVP: 100%** `████████████████████` 19 dari 19 langkah
<!-- /bar -->

> [!WARNING]
> **Tahap alpha, diuji di satu tablet.** Menu boot, perpindahan OS, dan Hyprland sudah jalan di Xiaomi Pad 7 acuan. Tidur, Bluetooth dengan perangkat lain, dan rotasi belum selesai diuji. Lihat [hasil uji](docs/PROGRES.md#hasil-uji-di-tablet). Membuka bootloader dan mengubah partisi menghapus data, dan kesalahan bisa membuat tablet tidak menyala.

## Pilih versi

| | Aocsyslabs KDE | Aocsyslabs Hyprland |
|---|---|---|
| | ![Aocsyslabs KDE](docs/potret/kde-desktop.jpg) | ![Aocsyslabs Hyprland](docs/potret/ringan-panel.jpg) |
| RAM saat idle | **1,65 GB**, sekitar 1,85 GB setelah dipakai | **0,97 GB**, sekitar 1,1 GB setelah dipakai |
| Pembanding | KDE sebelum diubah: ± 2,4 GB (dihitung) | Serpantinum: 1,76 GB |
| Cocok untuk | Desktop lengkap dengan jendela dan tombolnya | RAM serendah mungkin |

| Waktu membuka | Bawaan KDE | Aocsyslabs |
|---|---|---|
| Pengaturan | 1,30 dtk | **0,08 dtk** |
| Toko aplikasi | 1,36 dtk | **0,30 dtk** |
| Pemantau sistem | 1,04 dtk | **0,31 dtk** |
| Terminal | 0,28 dtk | **0,12 dtk** |

Diukur di satu Pad 7, 21 Desember 2026. Aplikasi KDE yang sudah cepat (KWrite, Gwenview, Okular, Dolphin) dipertahankan, karena padanan Rust-nya tidak lebih baik. [Cara ukur dan rinciannya](kde/README.md).

> Semua ini ada di kode, tetapi **belum ada di image rilis v0.2.0-alpha.1**. Pilihan versi di installer masih [desain](design/pratinjau/pemasang-pilih-versi.png).

## Fitur

| Fitur | Status |
|---|---|
| Menu boot dengan volume, power, dan sentuh, dalam bahasa Indonesia dan Inggris | Jalan di tablet |
| Pemasangan tanpa internet, dari berkas rilis | Lewat [perintah fastboot](docs/PASANG.md). Installer dengan tombol masih [desain](design) |
| Pindah slot dari Linux (`uke-slot`) dan dari Android (modul Magisk) | Jalan di tablet, 5 putaran tanpa error |
| Hyprland: gestur, rotasi, tombol power dan volume | Jalan di tablet. Rotasi dan gestur belum diuji |
| Serpantinum: bar, dock, peluncur, notifikasi, pengaturan | Jalan di tablet |
| Keyboard layar dan panel cadangan (Quickshell) | Keyboard jalan di tablet, panel cadangan baru di PC |
| Cadangan dan partisi dengan baca ulang | Dipakai di tablet |

<p align="center"><img src="docs/img/serpantinum-tablet.png" alt="Serpantinum di Xiaomi Pad 7" width="640"></p>

*Kedua gambar diambil langsung dari tablet. Nama Wi-Fi ditutup. [Layar boot](docs/img/layar-boot.png) dan [fastfetch](design/pratinjau/fastfetch.png) memakai logo yang sama.*

<details>
<summary><b>Tampilan panel cadangan</b> (diambil di PC, bukan di tablet)</summary>

| Pengaturan cepat dan keyboard | Peluncur |
|---|---|
| ![Pengaturan cepat dan keyboard layar](docs/img/panel-keyboard.png) | ![Peluncur aplikasi](docs/img/launcher.png) |

</details>

## Dukungan hardware

Rincian ada di [hasil uji](docs/PROGRES.md#hasil-uji-di-tablet). Issue yang masih terbuka berarti ujinya belum lengkap. Laporan dari proyek hulu ada di [peta kernel](docs/PETA-KERNEL.md).

| Bagian | Uji | Bagian | Uji |
|---|---|---|---|
| Layar sentuh | [#5](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/5) | Tombol volume | [#6](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/6) |
| Sentuh saat rotasi | [#13](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/13) | Power dan kecerahan | [#14](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/14) |
| Wi-Fi | [#15](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/15) | Bluetooth | [#16](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/16) |
| Speaker dan mikrofon | [#17](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/17) | Kamera | [#18](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/18) |
| Pengisian daya | [#19](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/19) | Tidur dan bangun | [#20](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/20) |
| GPU | [#21](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/21) | Penyimpanan | [#12](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/12) |

**Perangkat acuan:** Xiaomi Pad 7 `2410CRP4CG` (`uke`), Snapdragon 7+ Gen 3 (SM7675), 8/128 GB, HyperOS `OS3.0.304.0.WOZIDXM` (Android 16), bootloader terbuka. Jangan pakai untuk model, ROM, atau kapasitas lain tanpa memeriksa ulang setiap langkah.

## Cara kerja

```mermaid
flowchart LR
  P[Power on] --> K[Kernel Linux di slot B] --> M{Menu}
  M -- Linux --> H[Hyprland]
  M -- Android --> A[Restart ke slot A]
  A -. modul Magisk mengaktifkan slot B .-> P
```

Android ada di slot A dan Linux di slot B dengan partisi sendiri. Rinciannya ada di [desain](docs/DESAIN.md).

## Memulai

1. Unduh berkas dari [rilis terbaru](https://github.com/aocslabs/xiaomi-pad7-dualboot/releases). Setelah itu tidak perlu internet lagi.
2. Baca [panduan pemulihan](docs/PEMULIHAN.md) **sebelum** menulis apa pun ke tablet.
3. Ikuti [cara memasang](docs/PASANG.md).

Image tidak berisi browser. Pasang dari Discover setelah Linux menyala. Untuk membangun sendiri, lihat [Membangun ulang dari nol](docs/PROGRES.md#membangun-ulang-dari-nol).

## Struktur repo

| Folder | Isi |
|---|---|
| `bootmenu/` | Menu Android/Linux (DRM + cairo + evdev) dan `uke-slot` untuk pindah slot |
| `android-module/` | Modul Magisk yang mengaktifkan lagi slot B setelah Android menyala |
| `serpantinum/` | Skrip build dan pengaturan awal Serpantinum untuk tablet |
| `hypr/`, `quickshell/` | Hyprland, keyboard layar, panel cadangan, rotasi, tombol power |
| `devlink/` | Jalur USB sementara (serial + SSH) untuk penyiapan. **Wajib dilepas setelah selesai** |
| `branding/` | Nama sistem, logo, ASCII, fastfetch, dan layar boot |
| `firmware/` | Menyalin firmware dari partisi Android di tablet itu sendiri |
| `design/` | Desain semua layar, termasuk tiga installer |
| [`ringan/`](ringan) | Panel desktop kecil dengan Rust, untuk RAM idle serendah mungkin |
| [`terminal/`](terminal) | Fish dengan ghost text dan perbaikan salah ketik |
| [`pengaturan/`](pengaturan) | Aplikasi Pengaturan dengan Rust, terbuka dalam 0,08 detik |
| [`hemat/`](hemat) | Batas untuk pekerjaan otomatis, dan pencatat lonjakan CPU/RAM |
| [`keamanan/`](keamanan) | Pemindai yang memeriksa aplikasi Rustyard sebelum dipasang |
| [`kde/`](kde) | Tema KDE ungu Aocsyslabs dan penghematan RAM |
| `scripts/` | Build, root, cadangan, partisi, pembuatan image |
| `sources.lock` | Commit persis dari proyek uke-linux yang dipakai |

## Yang sengaja tidak ada di sini

| Berkas | Cara mendapatkannya |
|---|---|
| ROM fastboot resmi (7,2 GB) | `uke_id_global_images_OS3.0.304.0.WOZIDXM…tgz` dari `cdnorg.d.miui.com`, MD5 `47f7a3cc332f80e77e25d735795764e5` |
| Firmware Xiaomi dan Qualcomm | Tidak boleh dibagikan ulang. Linux menyalinnya sendiri dari tablet saat pertama menyala |
| Magisk 31.1 | [Rilis resmi](https://github.com/topjohnwu/Magisk/releases/tag/v31.1), SHA-256 `89cefac0…c6e7` |
| Cadangan tablet, kunci SSH | Unik dan rahasia, hanya ada di PC. **Jangan pernah di-commit** |

## Berkontribusi

Laporan uji hardware paling membantu. Lihat [CONTRIBUTING](CONTRIBUTING.md), pilih [issue yang terbuka](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues), atau [kirim laporan](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/new/choose). Riwayat versi ada di [CHANGELOG](CHANGELOG.md).

## Kredit dan lisensi

Dibangun di atas [MCC45TR/uke-linux](https://github.com/MCC45TR/uke-linux) (kernel, firmware, paket hardware), COPR `nett00n/hyprland`, [Serpantinum](https://github.com/ilyamiro/serpantinum) (AGPL-3.0), [matugen](https://github.com/InioX/matugen), dan [Magisk](https://github.com/topjohnwu/Magisk). `uke-slot` menyertakan kode slot dari `uke-linux-hardware-support` (MIT) saat dikompilasi.

Berbasis Fedora Linux, tetapi bukan produk Fedora dan tidak didukung oleh Fedora Project. Sumber setiap paket tersedia di Fedora dan COPR di atas.

Kode di repo ini berlisensi [MIT](LICENSE). Nama dan logo Project Aocsyslabs milik aocslabs dan tidak termasuk lisensi itu. Logo GitHub milik GitHub. Komponen lain mengikuti lisensinya masing-masing. Kode Serpantinum tidak disalin ke repo ini; skrip build mengambilnya dari commit yang dikunci di `sources.lock`. Proyek ini tidak berafiliasi dengan Xiaomi.
