# Pengaturan dan AocStore

Dua aplikasi Rust dari satu kode.

## AocStore

| KDE & Fedora | Rustyard |
|---|---|
| ![Katalog KDE & Fedora](../docs/potret/aocstore-kde.jpg) | ![Katalog Rustyard](../docs/potret/aocstore-rustyard.jpg) |
| 1.166 aplikasi dari katalog resmi Fedora | 364 aplikasi yang punya versi untuk tablet ini |
| Dipasang dengan `dnf`, tanda tangannya wajib cocok | Hanya lewat [`uke-pindai`](../keamanan): karantina, virus, perilaku |

- Kedua katalog terpisah. Halaman **Pembaruan** mengecek keduanya.
- Sebelum ada yang berubah, rencananya ditampilkan dulu, termasuk paket lain yang ikut terhapus atau berganti versi.
- Pemindaian hanya berjalan saat seseorang menekan Pasang atau Perbarui. Tidak ada yang memindai di latar.
- Aplikasi Rustyard berjalan di dalam kurungan (`aocstore jalan`): kunci SSH, data browser, dan dompet sandi tidak terlihat, berkas startup terkunci, dan **internet mati sampai Anda mengizinkannya** per aplikasi.

Batasnya: kurungan berlaku untuk aplikasi Rustyard yang dibuka dari menu atau dari terminal `fish`. Menjalankan `~/.local/bin/nama` secara langsung melewatinya. Dokumen di folder Anda tetap bisa dibaca aplikasi itu.

## Pengaturan

![Halaman Jendela](../docs/potret/pengaturan-jendela.jpg)

Wi-Fi, Bluetooth, suara, layar, baterai, wallpaper, dan **Jendela**: gaya tombol kecilkan/penuhkan/tutup, serta blur untuk semua atau aplikasi pilihan. Tab **Semua pengaturan** membuka setiap halaman Pengaturan KDE.

Di Hyprland latar jendela menjadi buram. Di KDE jendela menjadi tembus pandang, dan buram hanya jika aplikasinya mendukung.

| | Waktu buka | RAM |
|---|---|---|
| Pengaturan KDE | 1,30 dtk | 167 MB |
| uke-pengaturan | 0,08 dtk | 44 MB |
| Discover | 1,36 dtk | 197 MB |
| AocStore (di layar virtual) | 0,06 dtk | 62 MB |

Belum diuji dengan perangkat nyata: menyambung ke Wi-Fi baru, memasangkan Bluetooth, dan blur di Hyprland.
