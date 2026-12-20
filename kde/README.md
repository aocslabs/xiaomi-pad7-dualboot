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

Diukur 21 Desember 2026 tanpa aplikasi terbuka. Angka sebelum diambil dari sesi yang sudah berjalan beberapa menit, angka sesudah dari sesi baru, sekitar satu setengah menit setelah KDE dijalankan.

| | RAM terpakai |
|---|---|
| Sebelum | 2.609 MB |
| Sesudah | 1.821 MB |

Sesi diuji dari PC, jadi layar login ikut hidup di belakang. Memorinya (sekitar 1,3 GB menurut cgroup) sudah dikurangkan dari kedua angka. Angka setelah login biasa belum diukur.

Yang diubah:

- Memori 2 MB (`transparent_hugepage`) hanya untuk program yang meminta, dan `MALLOC_ARENA_MAX=2`.
- Pengecek pembaruan tidak berjalan di latar; pembaruan tetap ada di Discover.
- Ikon Bluetooth ganda (Blueman) tidak dijalankan di KDE.
- Blur dimatikan, dan beberapa modul KDE yang tidak dipakai tidak dimuat.
- KDE Connect tidak dijalankan otomatis jika belum ada perangkat yang dipasangkan.

Firewall, log audit, dan keyboard layar sengaja dibiarkan.
