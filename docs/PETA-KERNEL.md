# Peta kernel dan hardware

Kernel: `senemos-uke-linux-kernel-mainline-dev` **7.3.9-8** (rilis `7.3.9-8-unstable`) dari COPR `mcc45tr/uke-linux-dev`. Sumbernya ada di submodul `senemos-uke-kernel`, commit di [`sources.lock`](../sources.lock).

## Cara kernel ini menyala

| Hal | Nilai |
|---|---|
| Format | Android boot v4, hanya kernel, tanpa ramdisk terpisah |
| Initramfs | Tertanam di dalam kernel |
| Perintah kernel | Tertanam dan dipaksa (`CONFIG_CMDLINE_FORCE=y`). Argumen bootloader diabaikan, kecuali pemilih root |
| Pemilih root | `senemos.root=linux` di header boot, artinya `PARTLABEL=linux` |
| Image siap pakai | `/usr/lib/senemos/kernel-updates/<versi>/linux.img` di RPM `core`, tinggal diberi footer AVB |

## Spesifikasi resmi dan status Linux

Spesifikasi dari [halaman resmi Xiaomi](https://www.mi.com/global/product/xiaomi-pad-7/specs/). Status dari tabel uji [uke-linux](https://github.com/MCC45TR/uke-linux#readme), **belum diuji di tablet ini**. Jalankan `sudo -E uke-cek` di tablet untuk memeriksa semuanya sekaligus.

| Bagian | Spesifikasi | Status hulu |
|---|---|---|
| CPU | Snapdragon 7+ Gen 3, 8 inti, sampai 2,8 GHz | Jalan. 8 inti, puncak sekitar 1,9 / 2,6 / 2,8 GHz |
| GPU | Adreno 732 | Jalan. OpenGL ES (Freedreno) dan Vulkan (Turnip) |
| RAM | 8 GB | Jalan. Terbaca sekitar 7,2 GiB |
| Penyimpanan | 128 GB UFS | Jalan pada UFS Kioxia. Tablet ini memakai **SK hynix**, lihat catatan UFS |
| Layar | 11,2" LCD 3200×2136, 144 Hz | Jalan. 30–144 Hz dan VRR |
| Layar sentuh | NT36532 | Jalan, termasuk multi-jari dan 4 arah rotasi |
| Kamera belakang | 13 MP | Jalan lewat libcamera, foto 4200×3120, video 1080p30 |
| Kamera depan | 8 MP | Jalan, foto 3272×2460 |
| Speaker dan mikrofon | 4 speaker | Jalan. Volume maksimum dibatasi |
| Wi-Fi dan Bluetooth | Wi-Fi 6E, Bluetooth | Jalan. 6 GHz belum dicoba |
| Baterai | 8850 mAh, 45 W | Status baterai jalan. Pengisian 45 W penuh belum terbukti |
| Sensor | Akselerometer, cahaya, jarak | Jalan |
| Tidur | – | Sebagian, lebih boros daripada Android |

## Driver per bagian

Kolom "Pad 7" berasal dari laporan proyek hulu. **Belum ada yang diuji di tablet ini.**

| Bagian | Driver | Pad 7 (laporan hulu) |
|---|---|---|
| Layar | `panel-xiaomi-o82`, `msm` | Jalan |
| GPU | `msm` + Mesa Freedreno/Turnip | Jalan |
| Layar sentuh | `nt36532-uke-touch` (Novatek NT36532) | Jalan |
| Penyimpanan | `ufs-qcom`, `phy-qcom-qmp-ufs` | Lihat catatan UFS |
| Wi-Fi | `ath12k` | Jalan |
| Bluetooth | `btqca` | Jalan |
| Audio USB-C / codec | `wcd939x` | Speaker dan mikrofon jalan, volume maksimum rendah |
| Baterai dan pengisian | `qcom_battmgr` | Sebagian |
| USB-C | `phy-msm-snps-eusb2-uke`, `wcd939x-uke-typec` | – |
| Sensor rotasi | SSC (`uke-ssc-sensors`), `st_lsm6dsx` | Jalan |
| Dekoder video | `qcom-iris` | – |
| Kamera | Belakang OV13B10, depan OV08D10 | Sebagian |
| Tidur | – | Lebih boros daripada Android |
| NFC, hibernasi, mengisi saat mati | – | Belum ada jaminan |

## Catatan UFS

Tablet ini memakai UFS **SK hynix** 128 GB. Di jenis ini root pernah berubah menjadi read-only ([issue 20](https://github.com/MCC45TR/uke-linux/issues/20)). Catatan perubahan kernel memuat perbaikan MCQ/doorbell UFS, tetapi uji tulis di tablet **wajib** dilakukan sebelum menyimpan data penting. Perhatikan `OCS error` di `dmesg`.

## Layanan yang diubah

| Unit | Perubahan | Alasan |
|---|---|---|
| `uke-userdata-stage`, `-accept`, `-fallback` | Dimatikan (mask) | Bisa menulis ke `boot_a` milik Android |
| `dnf*-automatic`, `packagekit-offline-update` | Dimatikan (mask) | Versi hanya berubah kalau diminta |
| `uke-bootmenu` | Terpasang, **belum diaktifkan** | Menunggu Linux terbukti menyala |
| `uke-devlink`, `sshd` | Aktif sementara | Akses dari PC saat penyiapan |
