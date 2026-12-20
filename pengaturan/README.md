# Pengaturan dan AocStore

Dua aplikasi Rust dari satu kode.

## AocStore

| KDE & Fedora | Rustyard |
|---|---|
| ![Katalog KDE & Fedora](../docs/potret/aocstore-kde.jpg) | ![Katalog Rustyard](../docs/potret/aocstore-rustyard.jpg) |
| 1.166 aplikasi dari katalog resmi Fedora | 337 aplikasi yang **terbukti menyala** di Linux ARM64 menurut uji Rustyard; sisanya disembunyikan |
| Dipasang dengan `dnf`, tanda tangannya wajib cocok | Hanya lewat [`uke-pindai`](../keamanan): karantina, virus, perilaku |

- Kedua katalog terpisah. Halaman **Pembaruan** mengecek keduanya.
- Sebelum ada yang berubah, rencananya ditampilkan dulu, termasuk paket lain yang ikut terhapus atau berganti versi.
- Halaman aplikasi menampilkan gambar yang bisa digeser, diambil online dari server Fedora atau README proyeknya di GitHub.
- Aplikasi Rustyard langsung terpasang begitu lolos pindai. Kalau isinya mencurigakan, pemasangan berhenti dan menunggu keputusan Anda.
- Pemindaian hanya berjalan saat seseorang menekan Pasang atau Perbarui. Tidak ada yang memindai di latar.
- Aplikasi Rustyard berjalan di dalam kurungan (`aocstore jalan`): kunci SSH, data browser, dan dompet sandi tidak terlihat, berkas startup terkunci, dan **internet mati sampai Anda mengizinkannya** per aplikasi.

Batasnya: kurungan berlaku untuk aplikasi Rustyard yang dibuka dari menu atau dari terminal `fish`. Menjalankan `~/.local/bin/nama` secara langsung melewatinya. Dokumen di folder Anda tetap bisa dibaca aplikasi itu.

## Gulir

Usapan pendek terus meluncur lalu melambat, seperti di HP. Diukur dengan 8 usapan buatan per katalog di layar virtual: daftar tidak pernah diam saat jari bergerak, dan 99% frame disusun di bawah 1,5 ms (batas layar 144 Hz adalah 6,9 ms). Ulangi dengan `AOC_UJI=1 aocstore`.

## Pengaturan

![Halaman Tampilan](../docs/potret/pengaturan-tampilan.jpg)

Wi-Fi, Bluetooth, suara, layar, baterai, dan **Tampilan**: wallpaper dengan pratinjau, gaya tombol kecilkan/penuhkan/tutup, serta blur untuk semua atau aplikasi pilihan. Tab **Semua pengaturan** membuka setiap halaman Pengaturan KDE.

Di Hyprland latar jendela menjadi buram. Di KDE jendela menjadi tembus pandang, dan buram hanya jika aplikasinya mendukung.

| | Waktu buka | RAM |
|---|---|---|
| Pengaturan KDE | 1,30 dtk | 167 MB |
| uke-pengaturan | 0,08 dtk | 44 MB |
| Discover | 1,36 dtk | 197 MB |
| AocStore (di layar virtual) | 0,06 dtk | 62 MB |

Belum diuji dengan perangkat nyata: menyambung ke Wi-Fi baru, memasangkan Bluetooth, dan blur di Hyprland.
