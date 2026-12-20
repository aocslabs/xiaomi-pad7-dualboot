# uke-ringan

Panel desktop kecil untuk Hyprland di Pad 7, ditulis dengan Rust. Satu proses menangani wallpaper, jam, bar, dock, menu aplikasi, panel cepat, dan keyboard layar.

![Mode ringan](../docs/potret/ringan-panel.jpg)

```bash
uke-shell ringan     # panel ini
uke-shell penuh      # Serpantinum
```

Pilihannya tersimpan. Xwayland (aplikasi X11 lama) mati di mode ringan dan baru berubah setelah login ulang.

## Hasil ukur, 21 Desember 2026

| | Serpantinum + keyboard Qt | uke-ringan |
|---|---|---|
| Total RAM terpakai saat idle | 1.757 MB | 957-976 MB |
| RAM program panel | sekitar 460 MB | 4 MB, sampai 22 MB setelah menu dibuka |

- Angka total diukur di sesi yang sama sesaat setelah panel diganti. Sekitar 90 MB memori layanan sistem yang tidak dipakai dipindah ke swap oleh `uke-hemat`.
- Setelah beberapa aplikasi dibuka dan ditutup, angkanya sekitar 1.080-1.115 MB. Sekitar 110 MB di antaranya cadangan GPU yang bisa diambil kembali oleh kernel.
- Angka setelah login baru belum diukur.
- Waktu menggambar: menu 21 ms, keyboard 7 ms, panel cepat 5 ms. CPU saat idle: 0 tik dalam 20 detik.

Tidak ada tombol kunci, karena layar kunci belum punya keyboard layar.
