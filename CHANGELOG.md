# Catatan perubahan

## Belum dirilis

### Ditambahkan

- Serpantinum 2.7.4 sebagai shell desktop, dipasang langsung ke image tanpa installer. `serpantinum-core`, `-gamma`, `-audio`, dan `matugen` 4 dikompilasi untuk ARM64 dari commit yang dikunci di `sources.lock`.
- Pengaturan awal tablet untuk Serpantinum: bahasa Indonesia, ukuran sentuh lebih besar, telemetri dan pembaruan otomatis mati.
- `uke-shell` menyalakan Serpantinum, atau panel cadangan bila Serpantinum gagal.
- `uke-app` menjalankan aplikasi Electron/Chromium (VS Code, Chrome, dan lain-lain) di Wayland dengan dukungan sentuh dan keyboard layar, di KDE maupun Hyprland. `uke-app fix` mencari mode yang berhasil kalau aplikasi macet.
- `apps/install.sh` memasang `uke-app` dan optimasi aplikasi langsung di tablet yang sudah berjalan, tanpa flash ulang.
- KDE: pengindeks berkas Baloo dan notifikasi pembaruan Discover dimatikan.
- `uke-cek` memeriksa CPU, GPU, RAM, layar, sentuh, kamera, Wi-Fi, Bluetooth, audio, baterai, dan Serpantinum di tablet dalam satu perintah.

### Diubah

- Keyboard layar dipisah menjadi `quickshell/keyboard`, dengan tombol "Aa" di tepi kanan, supaya bisa dipakai bersama Serpantinum.
- Panel lama pindah ke `quickshell/panel` dan menjadi cadangan.
- Tombol power hanya mematikan dan menyalakan layar. Kunci otomatis dimatikan karena layar kunci belum punya keyboard layar.
- `customize-root.sh` memeriksa paket lewat `rpm` di dalam root dan berhenti kalau Quickshell di bawah 0.3.

## v0.1.0-alpha.1 (19 Desember 2026)

Rilis kode pertama. **Belum pernah dinyalakan di tablet.**

### Ditambahkan

- Menu boot Android/Linux dengan tombol volume, power, dan sentuh.
- `uke-slot` untuk pindah slot dari Linux, dan modul Magisk untuk kembali dari Android.
- Konfigurasi Hyprland serta Quickshell: bar, pengaturan cepat, peluncur, keyboard layar, rotasi.
- Skrip cadangan, partisi, root, dan pembuatan image.
- Dokumentasi desain, peta kernel, dan pemulihan.

### Sudah dilakukan di tablet

- ROM resmi di kedua slot, root di slot A, cadangan partisi, dan partisi `linux`.
