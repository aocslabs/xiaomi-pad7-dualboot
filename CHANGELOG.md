# Catatan perubahan

## v0.2.0-alpha.1 (21 Desember 2026)

Rilis pertama dengan image siap flash, dengan nama **Project Aocsyslabs**.

### Baru di rilis ini

- Image Linux dan image boot yang bisa dipasang tanpa internet.
- Menu boot baru: hitam putih, logo ungu, bahasa Indonesia dan Inggris.
- Nama sistem, fastfetch, dan layar boot Project Aocsyslabs.
- Firmware Xiaomi tidak lagi ikut dibagikan. Linux menyalinnya dari tablet saat pertama menyala.
- Desain installer PC, APK, dan Termux dengan Safe Install (baru gambar).
- `make-image.sh` menolak image publik yang masih berisi kunci, akun, atau firmware.

### Sejak v0.1.0

Versi pertama yang **terbukti jalan di tablet**: Linux menyala, menu boot muncul, dan bisa bolak-balik ke Android.

### Diperbaiki

- `uke-slot` gagal setelah bootloader atau Android mengubah slot, karena keduanya hanya menulis GPT utama. Salinan cadangan sekarang disamakan bila bedanya hanya byte status slot.
- `uke-slot` membaca slot aktif dari `/proc/bootconfig`.
- Tombol power langsung menyalakan layar lagi setelah mematikannya.
- Menu boot aktif otomatis di image baru.

### Ditambahkan

- Serpantinum 2.7.4 sebagai shell desktop, dipasang langsung ke image tanpa installer. `serpantinum-core`, `-gamma`, `-audio`, dan `matugen` 4 dikompilasi untuk ARM64 dari commit yang dikunci di `sources.lock`.
- Pengaturan awal tablet untuk Serpantinum: bahasa Indonesia, ukuran sentuh lebih besar, telemetri dan pembaruan otomatis mati.
- `uke-shell` menyalakan Serpantinum, atau panel cadangan bila Serpantinum gagal.
- `uke-uji-tulis` menguji penyimpanan dengan checksum.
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
