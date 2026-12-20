# Tema KDE Aocsyslabs

![Desktop KDE](../docs/potret/kde-desktop.jpg)

Panel, ikon, warna, splash, layar login, dan terminal dibuat dari satu palet ungu gelap. Tema dan ikon dihasilkan oleh `buat-tema.py`; folder dan ikon lain memakai [Papirus](https://github.com/PapirusDevelopmentTeam/papirus-icon-theme) (GPL-3.0) yang diwarnai ulang di tablet.

```bash
python3 kde/buat-tema.py /tmp/tema
sudo dnf install papirus-icon-theme papirus-icon-theme-dark
sudo bash kde/pasang-tema.sh /tmp/tema
uke-kde-rice            # di dalam sesi KDE, tanpa sudo
uke-kde-rice kembali    # tampilan sebelumnya
```

## RAM saat idle

Diukur 21 Desember 2026 setelah login biasa lewat layar login, tanpa aplikasi terbuka.

| | RAM terpakai |
|---|---|
| Login asli, sebelum pangkasan terakhir | 2.049-2.109 MB |
| Sesudah | 1.649 MB |

Sekitar 200 MB memori program latar yang tidak dipakai dipindah ke swap. Panel Plasma dinyalakan ulang di antara kedua pengukuran, jadi sebagian selisihnya berasal dari sana.

## Aplikasi yang diganti

Waktu buka dan RAM diukur dua kali per aplikasi, yang dicatat kali kedua.

| | KDE | Rust | Dipakai |
|---|---|---|---|
| Toko | 1,36 dtk, 197 MB | 0,06 dtk, 62 MB (diukur di layar virtual) | AocStore |
| Pemantau sistem | 1,04 dtk, 142 MB | 0,31 dtk, 76 MB | COSMIC Monitor |
| Terminal | 0,28 dtk, 78 MB | 0,12 dtk, 49 MB | Alacritty |
| Pengaturan | 1,30 dtk, 167 MB | 0,08 dtk, 44 MB | [uke-pengaturan](../pengaturan), halaman lain tetap membuka Pengaturan KDE |
| File | 0,44 dtk, 85 MB | 0,33 dtk, 77 MB | Dolphin, fiturnya lebih banyak |
| Editor | 0,25 dtk, 63 MB | 0,30 dtk, 74 MB | KWrite |
| Gambar | 0,34 dtk, 126 MB | 0,81 dtk, 125 MB | Gwenview |
| PDF | 0,39 dtk, 64 MB | 0,26 dtk, 176 MB | PdfCraft dari Rustyard: lebih cepat dan lebih lengkap, tetapi RAM-nya lebih besar |

Yang diubah:

- Memori 2 MB (`transparent_hugepage`) hanya untuk program yang meminta, dan `MALLOC_ARENA_MAX=2`.
- Pengecek pembaruan tidak berjalan di latar; pembaruan tetap ada di Discover.
- Ikon Bluetooth ganda (Blueman) tidak dijalankan di KDE.
- Blur dimatikan, dan beberapa modul KDE yang tidak dipakai tidak dimuat.
- KDE Connect tidak dijalankan otomatis jika belum ada perangkat yang dipasangkan.

Firewall, log audit, dan keyboard layar sengaja dibiarkan.
