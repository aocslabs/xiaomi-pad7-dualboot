# uke-pengaturan

Pengaturan harian dalam satu jendela: Wi-Fi, Bluetooth, suara, layar, baterai, wallpaper, dan info tablet. Tab **Semua pengaturan** mencari dan membuka setiap halaman Pengaturan KDE, jadi tidak ada fungsi yang hilang.

![Halaman layar](../docs/potret/pengaturan-layar.jpg)

| | Waktu buka | RAM |
|---|---|---|
| Pengaturan KDE | 1,30 dtk | 167 MB |
| uke-pengaturan | 0,08 dtk | 44 MB |

Password Wi-Fi dikirim ke `nmcli` lewat stdin, bukan argumen, supaya tidak terlihat di daftar proses. Menyambung ke jaringan baru dan memasangkan Bluetooth belum diuji dengan perangkat nyata.
