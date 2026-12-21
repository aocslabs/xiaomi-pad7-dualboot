# Desain

## Tata letak penyimpanan (UFS LUN 0, blok 4096 byte)

| Bagian | Isi | Ukuran |
|---|---|---|
| 1–30 | Partisi Xiaomi, tidak diubah | – |
| 31 `super` | Sistem Android | 10,5 GiB |
| 32 `userdata` | Data Android, blok 2961408–18165759 | 58,0 GiB |
| 33 `linux` | Root Linux (ext4), blok 18165760–30709754 | 47,9 GiB |

Tabel asli punya tepat 32 entri dan semuanya terpakai, jadi `gpt_split.py` memperluasnya menjadi 64 di ruang yang memang sudah dicadangkan. Bootloader bawaan menerimanya.

| | Slot A | Slot B |
|---|---|---|
| `boot` | Kernel Android | Kernel Linux, initramfs tertanam |
| `init_boot` | Dipatch Magisk | Bawaan |
| `dtbo`, `vendor_boot`, `vbmeta`, firmware | Bawaan | Bawaan |

## Alur menyala

```mermaid
flowchart TD
  P[Tombol power] --> X[Bootloader, slot B aktif]
  X --> K[Kernel Linux]
  K --> M{Menu pilihan}
  M -- Linux --> L[Layar login, lalu Hyprland]
  M -- Android --> S[uke-slot a, restart]
  S --> A[Android di slot A]
  A --> R[Modul Magisk mengaktifkan slot B]
  R -. power on berikutnya .-> P
```

Memilih Android butuh satu restart tambahan. Menu ini berjalan di atas kernel Linux, bukan sebelum OS seperti rEFInd asli. Kalau Linux rusak, menu ikut hilang dan Android dipilih lewat `fastboot set_active a`.

## Menu boot

- Pilihan: Linux, Android, Matikan. Hitung mundur 10 detik ke pilihan terakhir.
- Volume memindah pilihan, power memilih, sentuhan juga bisa.
- Kalau menu gagal tampil, boot lanjut ke Linux.
- `UKE_MENU_ROTATE` mengatur arah layar bila terbalik.

## Desktop

```mermaid
flowchart LR
  L[Login] --> H[Hyprland] --> S[uke-shell]
  S -- terpasang --> Sp[Serpantinum]
  S -- gagal dalam 20 detik --> P[Panel cadangan uke-panel]
  H --> K[Keyboard layar uke-keyboard]
```

| Bagian | Isi |
|---|---|
| Shell | [Serpantinum](https://github.com/ilyamiro/serpantinum) di atas Quickshell 0.3: bar, dock, peluncur, notifikasi, pengaturan |
| Cadangan | `quickshell/panel`, panel kecil bawaan repo. Jalan sendiri bila Serpantinum tidak ada atau mati saat mulai |
| Keyboard layar | `quickshell/keyboard`. Tombol bulat di tepi kanan, jalan di samping Serpantinum maupun panel cadangan |
| Layar mati dan kunci | `hypridle`. Layar mati setelah 5 menit. Idle milik Serpantinum dimatikan supaya tidak dobel |

Serpantinum dipasang langsung ke image, tanpa installer:

| Langkah di `customize-root.sh` | Hasil |
|---|---|
| Paket Fedora dan COPR `nett00n/hyprland` | Hyprland 0.57.2, Quickshell 0.3.2, dan dependensi Serpantinum |
| `serpantinum/build.sh` di dalam root tablet | `serpantinum-core`, `-gamma`, `-audio`, dan `matugen` 4 dikompilasi untuk ARM64 |
| Salin ke `/usr/share/serpantinum` | Tata letak sama dengan paket resmi Arch dan Nix |
| `package-managed` | Pembaruan otomatis mati. Versi hanya berubah saat image dibuat ulang |
| `serpantinum/settings.json` | Pengaturan awal tablet, digabung ke `~/.config/serpantinum` saat login pertama |

Pengaturan awal tablet: bahasa Indonesia, bar 48 px, ikon dock 56 px, jam tanpa detik, telemetri harian dan pembaruan otomatis mati.

Belum ikut di ARM64: `satty` (edit tangkapan layar), `gpu-screen-recorder` (rekam layar), dan `ski` (pemilih berkas). Fedora atau pembuatnya belum menyediakan versi ARM64.

## Aplikasi (KDE dan Hyprland)

| Bagian | Isi |
|---|---|
| `uke-app` | Menjalankan aplikasi Electron/Chromium (VS Code, Chrome, Chromium, Discord, Obsidian, dan lain-lain) dengan flag yang cocok untuk tablet. Entri menunya disalin ke `~/.local/share/applications` dengan `Exec` lewat `uke-app run` |
| Mode bawaan `wayland` | `--ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=3`: tajam di skala 2, sentuhan langsung, keyboard layar bisa mengetik |
| `uke-app fix ID` | Mencoba `wayland`, `wayland-nogpu`, `x11`, `x11-nogpu`, lalu `asli` satu per satu, bertanya di layar, dan menyimpan mode yang berhasil di `~/.config/uke/apps.conf` |
| Log | `~/.local/state/uke-app/ID.log`, satu per aplikasi |
| Lingkungan | `/etc/environment.d/90-uke.conf`: Wayland dulu untuk Electron lama, Firefox, SDL, dan Java |
| KDE | Pengindeks berkas Baloo mati (CPU, baterai, dan tulisan ke UFS SK hynix). Notifikasi pembaruan Discover mati |

Entri menu diperbarui otomatis saat login, di KDE lewat autostart dan di Hyprland lewat `hyprland.lua`. Jadi aplikasi yang dipasang belakangan ikut diatur. Entri menu buatan pengguna sendiri tidak diubah.

## Desain antarmuka panel cadangan

| Elemen | Nilai |
|---|---|
| Latar | `#141a22`, tembus 90% |
| Ubin | `#263241`, aktif `#3a5f7d`, sudut 12–20 px |
| Aksen / teks | `#7fc8ff` / `#eef3f8` |
| Target sentuh | Minimal 44 px |
| Skala layar | 2 (`SCALE` di `hypr/hyprland.lua`, `UKE_SCALE` untuk rotasi) |

Blur dan bayangan dimatikan untuk menghemat baterai, juga saat Serpantinum dipakai. Keyboard layar mengirim ketikan lewat `wtype`, satu proses per ketukan; ganti dengan klien tetap kalau terasa lambat.

Hyprland 0.57 memakai konfigurasi **Lua**, jadi contoh `hyprland.conf` lama tidak berlaku.

## Keputusan penting

| Keputusan | Alasan |
|---|---|
| Fedora, bukan CachyOS | Repo CachyOS hanya x86_64, tablet ini ARM64 |
| `boot_b` memakai footer AVB | `vbmeta` resmi merantai `boot`; tanpa footer tablet kembali ke fastboot |
| Partisi lewat Android yang di-root | Skrip ROM resmi melewati GPT dan OrangeFox menolak mengubah partisi |
| Layanan `uke-userdata-*` dimatikan | Updater kernel bawaan menulis ke slot tidak aktif, yaitu slot Android |
| Pembaruan Android dimatikan | OTA menulis ke slot tidak aktif, yaitu slot Linux |
| KDE tetap terpasang | Sesi cadangan bila Hyprland bermasalah |
| Serpantinum dikompilasi sendiri | Rilis resminya hanya x86_64. Kodenya terbuka (Rust dan C++), jadi bisa dibuat untuk ARM64 |
| Quickshell dari COPR, bukan Fedora | Serpantinum butuh 0.3 ke atas, Fedora baru punya 0.2.1. Skrip berhenti kalau versinya kurang |
| Uke Keyboard dari uke-linux tidak dipakai | Hanya untuk KDE (KWin), tidak jalan di Hyprland |
| Tidak ada kunci otomatis | Layar kunci Serpantinum dan hyprlock belum punya keyboard layar ([#25](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/25)). Tombol power hanya mematikan layar |
| Aplikasi Electron lewat `uke-app`, bukan flag global | Satu aplikasi yang bermasalah bisa diberi mode sendiri tanpa mengubah yang lain. Electron di tablet ARM64 dengan Freedreno belum teruji luas |
| Tidak ada tidur otomatis | Bangun dari tidur belum terbukti ([#20](https://github.com/aocslabs/xiaomi-pad7-dualboot/issues/20)) |
