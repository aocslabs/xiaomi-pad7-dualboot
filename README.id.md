<p align="center"><img src="docs/brand/banner.png" alt="TuxMetal: Linux sungguhan langsung di hardware tablet Anda"></p>

<p align="center"><a href="README.md">English</a> · <b>Bahasa Indonesia</b></p>

<p align="center">
  <a href="https://github.com/aocslabs/tuxmetal/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aocslabs/tuxmetal/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/aocslabs/tuxmetal/releases"><img alt="Rilis" src="https://img.shields.io/github/v/release/aocslabs/tuxmetal?include_prereleases&label=rilis&color=7410D2"></a>
  <a href="https://github.com/aocslabs/tuxmetal/milestone/1"><img alt="MVP" src="https://img.shields.io/github/milestones/progress/aocslabs/tuxmetal/1?label=issue%20MVP&color=7410D2"></a>
  <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/github/license/aocslabs/tuxmetal?label=lisensi&color=7410D2"></a>
</p>

<p align="center">
  <a href="docs/INSTALL.md">Pasang</a> ·
  <a href="AGENTS.md">Pasang dengan AI</a> ·
  <a href="devices/README.md">Perangkat</a> ·
  <a href="docs/RECOVERY.md">Pemulihan</a> ·
  <a href="docs/DESIGN.md">Cara kerja</a> ·
  <a href="docs/PROGRESS.md">Progres</a>
</p>

TuxMetal memasang desktop Linux lengkap di samping Android. Saat dinyalakan, muncul menu untuk memilih yang mana. Linux berjalan dengan kernel dan driver sendiri, jadi tidak ada proot, kontainer, atau mesin virtual di antaranya.

> [!WARNING]
> **Tahap alpha.** Sudah jalan di hardware asli, tetapi baru di satu tablet. Pemasangan menghapus data Android, dan kesalahan bisa membuat perangkat tidak menyala. Baca [Pemulihan](docs/RECOVERY.md) sebelum mulai.

Dokumen lain di repo ini berbahasa Inggris.

## Apakah perangkat saya didukung?

| Perangkat | Status |
|---|---|
| **Xiaomi Pad 7** (`uke`), Snapdragon 7+ Gen 3, 8/128 GB, HyperOS `OS3.0.304.0.WOZIDXM` | **Native, sudah diuji** |
| HP atau tablet lain | Belum. [Cara menambahkannya](devices/README.md) |

Tanyakan langsung ke perangkatnya. Perintah ini hanya membaca:

```sh
python3 cli/tuxmetal.py check
```

Perangkat baru masuk daftar setelah Linux benar-benar menyala di perangkat aslinya. Jangan pernah mem-flash berkas milik perangkat lain.

## Pasang dengan AI

Buka repo ini di agen AI untuk coding seperti Claude Code, sambungkan tablet, lalu katakan:

> Install TuxMetal on my device. Follow AGENTS.md and continue until it is done.

[AGENTS.md](AGENTS.md) dan CLI membuat agen bekerja satu langkah demi satu langkah yang diperiksa. Model, ROM, ukuran penyimpanan, dan checksum berkas dicek sendiri. Agen wajib berhenti dan bertanya kepada Anda sebelum ada yang dihapus, dan tidak pernah mengunci bootloader. Langkah yang sama bisa dijalankan sendiri:

```sh
python3 cli/tuxmetal.py next --work ~/tuxmetal
```

Logika langkahnya sudah diuji dengan perangkat tiruan. Skrip di baliknya dipakai untuk memasang tablet acuan. Keduanya belum pernah dijalankan bersama di perangkat kedua.

## Pilihan versi

<p align="center"><img src="docs/brand/editions.png" alt="Aocsyslabs KDE, Aocsyslabs Hyprland, Serpantinum, dan Fedora KDE di tablet"></p>

| | Aocsyslabs KDE | Aocsyslabs Hyprland | Fedora KDE |
|---|---|---|---|
| RAM saat idle | **1,65 GB** | **0,97 GB** (Serpantinum: 1,76 GB) | sekitar 2,4 GB |
| RAM setelah aplikasi dipakai | sekitar 1,85 GB | sekitar 1,1 GB | belum diukur |
| Cocok untuk | desktop lengkap dengan jendela | RAM serendah mungkin | KDE persis seperti dari Fedora |

| Waktu membuka | Bawaan KDE | TuxMetal |
|---|---|---|
| Pengaturan | 1,30 dtk | **0,08 dtk** |
| Toko aplikasi | 1,36 dtk | **0,06 dtk** |
| Pemantau sistem | 1,04 dtk | **0,31 dtk** |
| Terminal | 0,28 dtk | **0,12 dtk** |

Diukur di satu Pad 7 pada 21 Desember 2026. Angka Fedora KDE hasil hitungan. [Cara mengukurnya](kde/README.md).

## Isinya

| | |
|---|---|
| ![Keyboard di Hyprland](docs/potret/hyprland-keyboard.jpg) | **Keyboard yang tidak menghalangi.** Jendela naik saat Anda mengetik, di KDE maupun Hyprland. Ada Esc, Tab, Ctrl, Super, Alt, Fn, dan panah. Lima gaya: penuh, satu tangan kiri, satu tangan kanan, kecil, terbelah. |
| ![Pengaturan](docs/potret/settings-blur.jpg) | **Pengaturan dengan Rust.** Wi-Fi, Bluetooth, suara, layar, baterai, wallpaper, keyboard, dan bahasa. Kekuatan blur bisa dilihat langsung di pratinjau. Bahasa Indonesia dan Inggris. |
| ![AocStore](docs/potret/aocstore-rustyard.jpg) | **AocStore.** Aplikasi Fedora dan Rustyard di katalog terpisah. Aplikasi Rustyard diperiksa asal, virus, dan perilakunya sebelum dipasang, lalu dijalankan di sandbox. |
| ![RSCode](docs/potret/rscode.jpg) | **Siap untuk coding.** C, C++, Rust, Go, Python, Node.js, Java, Zig, PHP, dan Lua. `uke-coding` menambahkan [RSCode](https://github.com/rokartur/rscode), yaitu VS Code yang dibuat ulang dengan Rust, dan Claude Code. |

Rilis saat ini, `v0.2.0-alpha.1`, berisi menu boot, Hyprland, dan Serpantinum. Semua yang ada di bagian ini sudah ada di kode dan jalan di tablet acuan, dan akan ikut di image berikutnya. Installer dengan tombol masih berupa [desain](design).

## Kenapa native itu penting

<p align="center"><img src="docs/brand/layers.png" alt="Linux di dalam aplikasi Android punya lima lapisan, TuxMetal tiga"></p>

```mermaid
flowchart LR
  P[Dinyalakan] --> K[Kernel Linux di slot B] --> M{Menu}
  M -- Linux --> H[KDE atau Hyprland]
  M -- Android --> A[Restart ke slot A]
  A -. modul Magisk memilih slot B lagi .-> P
```

Android tetap di slot A, sedangkan Linux memakai slot B dan partisinya sendiri. Kernel dan driver berasal dari [uke-linux](https://github.com/MCC45TR/uke-linux). Rinciannya ada di [Cara kerja](docs/DESIGN.md).

## Status

| Jalan di tablet | Masih diuji |
|---|---|
| Menu boot, pindah ke dua arah | [Tidur dan bangun](https://github.com/aocslabs/tuxmetal/issues/20) |
| Layar 3200 x 2136, sentuh, tombol | [Sentuh di empat arah rotasi](https://github.com/aocslabs/tuxmetal/issues/13) |
| Akselerasi GPU (Freedreno) | [Bluetooth dengan perangkat lain](https://github.com/aocslabs/tuxmetal/issues/16) |
| Penyimpanan saat ditulis berulang | [Kamera](https://github.com/aocslabs/tuxmetal/issues/18), [speaker dan mikrofon](https://github.com/aocslabs/tuxmetal/issues/17) |
| KDE, Hyprland, Serpantinum | [Pengisian daya](https://github.com/aocslabs/tuxmetal/issues/19) |

Semua yang sudah diuji beserta hasilnya: [Progres](docs/PROGRESS.md).

## Isi repo

| Folder | Isi |
|---|---|
| [`cli/`](cli), [`devices/`](devices) | Cek dukungan, pemasangan terpandu, port per perangkat |
| `bootmenu/`, `android-module/` | Menu saat dinyalakan, dan yang memunculkannya lagi setelah Android |
| [`ringan/`](ringan) | Panel desktop ringan dan keyboard layar, dengan Rust |
| [`pengaturan/`](pengaturan) | Pengaturan dan AocStore, dengan Rust |
| [`keamanan/`](keamanan) | Pemindai yang memeriksa aplikasi sebelum dipasang |
| [`kde/`](kde), `hypr/`, `serpantinum/`, [`terminal/`](terminal) | Konfigurasi desktop |
| `hemat/` | Batas untuk pekerjaan latar belakang, dan pencatat lonjakan CPU dan RAM |
| `firmware/` | Menyalin firmware Xiaomi dari partisi Android di tablet itu sendiri |
| `scripts/` | Build, cadangan, partisi, dan pembuatan image |
| [`design/`](design) | Layar installer, logo, dan wallpaper |

## Yang sengaja tidak disertakan

Firmware Xiaomi dan Qualcomm tidak boleh dibagikan ulang, jadi Linux menyalinnya dari tablet Anda sendiri saat pertama menyala. Cadangan dan kunci unik untuk setiap perangkat dan tidak boleh masuk repo. Claude Code diunduh dari Anthropic saat Anda memintanya.

## Berkontribusi

Laporan uji hardware paling membantu, lihat [CONTRIBUTING](CONTRIBUTING.md). Untuk membawa TuxMetal ke perangkat lain, mulai dari [devices/README.md](devices/README.md). Riwayat versi: [CHANGELOG](CHANGELOG.md).

## Kredit dan lisensi

Dibangun di atas [uke-linux](https://github.com/MCC45TR/uke-linux), [Fedora Linux](https://fedoraproject.org), COPR `nett00n/hyprland`, [Serpantinum](https://github.com/ilyamiro/serpantinum) (AGPL-3.0, diambil saat build, tidak disalin ke sini), [matugen](https://github.com/InioX/matugen), [Rustyard](https://github.com/rustyardorg/rustyard), dan [Magisk](https://github.com/topjohnwu/Magisk). `uke-slot` menyertakan kode slot dari `uke-linux-hardware-support` (MIT) saat dikompilasi. Bentuk logo berasal dari [Simple Icons](https://simpleicons.org).

Kodenya berlisensi [MIT](LICENSE). Nama dan logo Aocsyslabs milik aocslabs dan tidak termasuk lisensi itu. TuxMetal bukan produk Fedora dan tidak berafiliasi dengan Xiaomi, Fedora Project, Rust Foundation, atau Linux Foundation. Nama dan logo mereka milik masing-masing.
