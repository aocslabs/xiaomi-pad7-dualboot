# Pemindai sebelum memasang

[Rustyard](https://github.com/rustyardorg/rustyard) memeriksa dari mana aplikasi berasal, bukan apa yang dilakukannya. `uke-pindai` menambahkan pemeriksaan itu: tiap aplikasi diunduh ke karantina dulu, dan baru dipasang setelah lolos.

| Pemeriksaan | Ditolak | Diberi peringatan |
|---|---|---|
| Asal | tanpa checksum, butuh akses admin, celah serius yang diketahui | rilis kurang dari 7 hari, kurang dari 1.000 bintang, bukan paket resmi |
| Isi | penambang kripto, pencuri login browser, setuid, bukan ARM64 | skrip `curl \| sh`, webhook Discord/Telegram, isi yang dipadatkan |
| Virus | ClamAV menemukan sesuatu, atau gagal memeriksa | daftar virus lebih dari 3 hari |
| Perilaku | menyentuh data umpan (kunci SSH, data browser, dompet sandi palsu), menjalankan `curl`/`wget`/`ssh` diam-diam, mencoba ke internet saat hanya ditanya versi atau bantuannya | mencoba ke internet saat dijalankan biasa |

Setelah dipasang, berkasnya dibandingkan lagi dengan yang diperiksa. Kalau berbeda, dihapus.

```bash
uke-pindai pasang zellij      # periksa lalu pasang
uke-pindai periksa zellij     # periksa saja
uke-pindai perbarui zellij    # versi baru lewat pemeriksaan yang sama
uke-pindai berkas unduhan.zip # berkas yang Anda unduh sendiri
uke-pindai uji                # uji pemindainya sendiri
```

**Batasnya:** lolos berarti tidak ditemukan yang mencurigakan, bukan jaminan aman. Program yang menunggu berhari-hari sebelum bertindak jahat tetap bisa lolos. Pemeriksaan ini hanya untuk Rustyard dan `uke-pindai berkas`. Toko aplikasi memakai paket Fedora yang bertanda tangan dan tidak lewat sini.
