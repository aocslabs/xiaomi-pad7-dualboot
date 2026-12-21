//! Indonesian is the language of the source; English follows the language of the system, or ~/.config/aocsyslabs/bahasa ("id" or "en").
use std::{env, fmt::Display, fs, sync::OnceLock};

/// Text that stands in the source as a whole.
const WORDS: &[(&str, &str)] = &[
    ("gagal tanpa keterangan", "failed without a reason"),
    ("Suara", "Sound"), ("Layar", "Display"), ("Baterai", "Battery"), ("Tampilan", "Appearance"), ("Keyboard", "Keyboard"), ("Bahasa", "Language"), ("Tentang", "About"), ("Semua pengaturan", "All settings"), ("Pengaturan", "Settings"),
    ("sedang diisi", "charging"), ("penuh", "full"), ("terhubung, tidak mengisi", "plugged in, not charging"), ("memakai baterai", "on battery"),
    ("Sistem", "System"), ("Perangkat", "Device"), ("Penyimpanan terpakai", "Storage used"), ("Menyala selama", "Running for"), ("{} dari {}", "{} of {}"), ("{} jam {} menit", "{} h {} min"),
    ("Mengubah Wi-Fi", "Changing Wi-Fi"), ("{}%, berpassword", "{}%, secured"), ("{}%, terbuka", "{}%, open"), ("terhubung", "connected"), ("Menyambungkan", "Connecting"), ("Password Wi-Fi", "Wi-Fi password"), ("Tampilkan", "Show"), ("Sambungkan", "Connect"), ("Pindai ulang", "Scan again"), ("Memindai", "Scanning"),
    ("Mengubah Bluetooth", "Changing Bluetooth"), ("terhubung, ketuk untuk putuskan", "connected, tap to disconnect"), ("ketuk untuk hubungkan", "tap to connect"), ("ketuk untuk pasangkan", "tap to pair"), ("Menghubungi perangkat", "Contacting the device"), ("Cari perangkat", "Search for devices"), ("Mencari selama 10 detik", "Searching for 10 seconds"),
    ("Mikrofon", "Microphone"), ("Pilih perangkat suara dan volume per aplikasi", "Audio devices and volume per app"),
    ("Kecerahan", "Brightness"), ("Skala dan rotasi diatur lewat KDE; di Hyprland lewat hyprland.lua.", "Scale and rotation are set in KDE; on Hyprland in hyprland.lua."), ("Ukuran tampilan", "Interface size"), ("Kecil", "Small"), ("Sedang", "Medium"), ("Besar", "Large"), ("Sangat besar", "Extra large"), ("Kecepatan layar", "Refresh rate"), ("Arah layar", "Orientation"), ("Kiri", "Left"), ("Terbalik", "Upside down"), ("Kanan", "Right"), ("Mengubah layar", "Changing the display"),
    ("Kencang", "Performance"), ("Seimbang", "Balanced"), ("Hemat", "Power saver"), ("Mode daya", "Power mode"), ("Mengubah mode daya", "Changing the power mode"), ("Waktu layar mati dan tidur", "Screen-off and sleep times"),
    ("Wallpaper, ketuk untuk memasang", "Wallpaper, tap to use"), ("tidak bisa dibaca", "cannot be read"), ("Memasang wallpaper", "Setting the wallpaper"), ("Lainnya, dibuka di Pengaturan KDE", "More, opens in KDE settings"), ("Warna", "Colours"), ("Ikon", "Icons"), ("Font", "Fonts"), ("Animasi", "Animations"), ("Kursor", "Cursor"),
    ("Tombol kecilkan, penuhkan, dan tutup", "Minimise, maximise and close buttons"), ("Garis tipis", "Thin lines"), ("Titik warna", "Coloured dots"), ("Titik ungu", "Violet dots"), ("Bawaan KDE", "KDE default"), ("Mengganti tombol", "Changing the buttons"),
    ("Mati", "Off"), ("Semua aplikasi", "All apps"), ("Pilih aplikasi", "Chosen apps"), ("Mematikan blur", "Switching blur off"), ("Mengatur blur", "Setting the blur"), ("Kepekatan latar", "Background opacity"), ("Sentuh", "Touch"), ("Setiap aplikasi diperiksa saat terpasang, dari mana pun asalnya. Yang toolkit-nya tidak menanggapi jari di Wayland (GPUI, GLFW) dibuka lewat XWayland: ketukan menjadi klik. Ubah di sini kalau ada yang keliru.", "Every app is checked when it is installed, wherever it comes from. Those whose toolkit ignores a finger on Wayland (GPUI, GLFW) open through XWayland, where a tap becomes a click. Change it here if one is wrong."), ("lewat XWayland", "through XWayland"), ("Mengatur sentuh", "Setting up touch"), ("Hanya latar aplikasi yang tembus pandang dan buram; teks dan tombol tetap tajam. Berlaku di KDE dan Hyprland untuk aplikasi yang bisa memintanya sendiri: foot, Alacritty, Konsole, dan kitty. Blur menambah kerja GPU.", "Only the background of an app turns see-through and blurred; text and controls stay sharp. Works on KDE and Hyprland for apps that can ask for it themselves: foot, Alacritty, Konsole and kitty. Blur adds GPU work."), ("Kepekatan jendela", "Window opacity"), ("Kekuatan blur", "Blur strength"), ("Contoh jendela", "Sample window"),
    ("Di Hyprland latar jendela menjadi buram. Di KDE jendela menjadi tembus pandang, dan buram hanya jika aplikasinya mendukung. Blur menambah kerja GPU.", "On Hyprland the background of windows is blurred. On KDE windows become see-through, and blurred only if the app supports it. Blur makes the GPU work harder."),
    ("Gaya", "Style"), ("Penuh", "Full width"), ("Satu tangan, kiri", "One hand, left"), ("Satu tangan, kanan", "One hand, right"), ("Kecil di tengah", "Small, centred"), ("Terbelah", "Split"), ("Tinggi", "Height"), ("Lebar", "Width"), ("Baris Esc, Tab, Ctrl, Super, Alt, dan panah", "Row with Esc, Tab, Ctrl, Super, Alt and arrows"), ("Ketuk di sini untuk mencoba", "Tap here to try it"), ("Mengatur keyboard", "Setting the keyboard"),
    ("Keyboard muncul sendiri saat kolom teks disentuh, dan jendela naik supaya yang diketik tetap terlihat. Tinggi juga bisa ditarik dari garis di atas keyboard.", "The keyboard opens when you touch a text field, and the window moves up so you can see what you type. You can also drag the line on top of the keyboard to resize it."),
    ("Ikut sistem", "Follow the system"), ("Berlaku untuk AocStore, Pengaturan, dan panel ringan setelah dibuka ulang.", "Applies to AocStore, Settings and the light panel after they are reopened."), ("Bahasa untuk aplikasi lain", "Language of other apps"),
    ("RAM: {} dari {} GB", "RAM: {} of {} GB"), ("Buka pemantau sistem", "Open the system monitor"), ("Cari pengaturan", "Search settings"), ("Dibuka di Pengaturan KDE.", "Opens in KDE settings."), ("Tidak berhasil: {}", "Did not work: {}"),
    // AocStore
    ("{} bintang, versi {}, dirilis {}, lisensi {}", "{} stars, version {}, released {}, licence {}"), ("tidak diketahui", "unknown"),
    ("Semua", "All"), ("Buatan KDE", "Made by KDE"), ("Grafis", "Graphics"), ("Musik dan video", "Music and video"), ("Perkantoran", "Office"), ("Permainan", "Games"), ("Pendidikan", "Education"), ("Pemrograman", "Development"), ("Alat", "Utilities"),
    ("Cari di KDE & Fedora", "Search KDE & Fedora"), ("Cari di Rustyard", "Search Rustyard"), ("Memuat katalog...", "Loading the catalogue..."),
    ("{} aplikasi. Paket resmi Fedora, tanda tangannya diperiksa.", "{} apps. Official Fedora packages, signatures are checked."), ("{} aplikasi, semuanya terbukti menyala di Linux ARM64. Dipindai sebelum dipasang. {} lainnya disembunyikan.", "{} apps, all proven to start on Linux ARM64. Scanned before they are installed. {} more are hidden."),
    ("Kembali", "Back"), ("terpasang", "installed"), ("Pasang", "Install"), ("Pasang {}", "Install {}"), ("Buka", "Open"), ("Hapus", "Remove"), ("Hapus {}", "Remove {}"), ("Izinkan internet", "Allow internet"),
    ("Mati sampai Anda menyalakannya. Kunci SSH, data browser, dan dompet sandi selalu disembunyikan dari aplikasi ini.", "Off until you switch it on. SSH keys, browser data and password wallets are always hidden from this app."), ("Ketik di terminal: {}", "Type in a terminal: {}"), ("Paket {}, lisensi {}", "Package {}, licence {}"),
    ("Mengecek pembaruan", "Checking for updates"), ("Perbarui", "Update"), ("Perbarui {}", "Update {}"), ("Semua sudah terbaru.", "Everything is up to date."), ("{} paket sistem punya versi baru", "{} system packages have a newer version"),
    ("Versi sistem di tablet ini sengaja dikunci karena sudah diuji. Memperbarui semuanya bisa membuat desktop tidak jalan. Cadangkan dulu data Anda.", "The system versions on this tablet are held on purpose, because they were tested. Updating everything can break the desktop. Back up your data first."), ("Lihat dan perbarui semua", "Review and update all"), ("Perbarui seluruh sistem", "Update the whole system"), ("{}, pindai lalu perbarui", "{}, scan and update"), ("Belum ada aplikasi Rustyard yang terpasang.", "No Rustyard apps are installed yet."),
    ("Menghitung perubahan", "Working out the changes"), ("Tidak ada yang perlu diubah.", "Nothing needs to change."), ("{} paket dipasang", "{} packages will be installed"), ("{} paket dipasang, unduhan {}", "{} packages will be installed, {} to download"), ("{} paket sistem ikut berganti versi: {}", "{} system packages change version as well: {}"), ("{} paket lain IKUT TERHAPUS: {}", "{} other packages will be REMOVED TOO: {}"), ("Lanjutkan", "Continue"), ("Saya mengerti, lanjutkan", "I understand, continue"),
    ("Memindai di karantina, sekitar setengah menit. Kalau lolos langsung terpasang.", "Scanning in quarantine, about half a minute. If it passes it is installed right away."), ("Bekerja", "Working"), ("Selesai", "Done"), ("Isinya mencurigakan, jadi tidak dipasang otomatis. Baca dulu sebelum memutuskan.", "Its contents look suspicious, so it was not installed automatically. Read this before you decide."), ("Tetap pasang", "Install anyway"), ("Ditolak pemindai. Tidak ada yang dipasang.", "Rejected by the scanner. Nothing was installed."), ("Dibatalkan: izin admin tidak diberikan.", "Cancelled: no admin permission."), ("Gagal (kode {}).", "Failed (code {})."), ("Tutup", "Close"), ("{}, dan {} lagi", "{}, and {} more"), ("Pembaruan", "Updates"), ("Terpasang", "Installed"),
];
/// Parts of what uke-pindai prints, longest first where one contains another.
const SCANNER: &[(&str, &str)] = &[
    ("Memeriksa ", "Checking "), (" bintang, rilis ", " stars, released "), (" hari lalu", " days ago"), ("asal berkas cocok", "origin of the file confirmed"), ("tidak ada pola mencurigakan", "no suspicious patterns"), ("ClamAV: bersih", "ClamAV: clean"), ("saat dicoba tidak menyentuh data pribadi atau internet", "touched neither private data nor the internet when tried"),
    ("Terpasang. Tidak ditemukan yang mencurigakan.", "Installed. Nothing suspicious found."), ("Terpasang dengan peringatan di atas.", "Installed, with the warnings above."), ("DITOLAK. Tidak ada yang dipasang.", "REJECTED. Nothing was installed."), ("DITOLAK. Berkas yang terpasang berbeda dari yang diperiksa, jadi sudah dihapus lagi.", "REJECTED. The installed file differs from the one that was checked, so it was removed again."), ("Dibatalkan.", "Cancelled."), ("Gagal dipasang", "Could not be installed"),
    ("katalog terbaru tidak bisa diambil; periksa internet", "the latest catalogue could not be fetched; check the internet"), ("tidak ada di katalog", "is not in the catalogue"), ("rilis baru ", "released only "), (" hari; pembajakan akun pengembang biasanya ketahuan dalam minggu pertama", " days ago; a hijacked developer account is usually noticed within the first week"), ("proyek kecil, ", "small project, "), (" bintang", " stars"), ("ditandai proyek baru oleh Rustyard", "marked as a new project by Rustyard"), ("proyek sudah ditinggalkan pembuatnya", "abandoned by its maker"), ("bukan paket resmi dari pembuatnya", "not an official package of its maker"), ("celah keamanan serius yang sudah diketahui", "serious known vulnerabilities"),
    ("berkasnya tidak punya checksum", "the file has no checksum"), ("butuh akses admin", "needs admin rights"), ("minta hak admin", "asks for admin rights"), ("bukan untuk ARM64", "not for ARM64"), ("diam-diam menjalankan", "secretly starts"), ("membuka data pribadi", "opens private data"), ("mencoba ke internet", "tries to reach the internet"), ("mencoba menyusup ke program lain", "tries to get into another program"), ("penambang kripto", "crypto miner"), ("mengunduh lalu langsung menjalankan skrip", "downloads a script and runs it"), ("isinya dipadatkan sehingga sulit diperiksa", "packed, so it is hard to check"), ("isi AppImage tidak bisa dibuka untuk diperiksa", "the contents of the AppImage could not be opened for checking"), ("gagal diunduh ke karantina", "could not be downloaded into quarantine"),
];

fn choice() -> String { fs::read_to_string(crate::home().join(".config/aocsyslabs/bahasa")).unwrap_or_default().trim().to_string() }
/// Indonesian for "id", English for everything else. KDE keeps its choice in plasma-localerc; a session started before a change still has the old variables.
fn is_english(chosen: &str, locale_file: &str, vars: [Option<String>; 4]) -> bool {
    if chosen == "id" || chosen == "en" { return chosen == "en" }
    let kde = |k: &str| locale_file.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(String::from)).filter(|v| !v.is_empty());
    let lang = kde("LANGUAGE").or_else(|| kde("LANG")).or_else(|| vars.into_iter().flatten().find(|v| !v.is_empty() && !v.starts_with("C.") && v != "C" && v != "POSIX")).unwrap_or_default();
    !(lang.starts_with("id") || lang.starts_with("in_"))
}
pub fn english() -> bool {
    static EN: OnceLock<bool> = OnceLock::new();
    *EN.get_or_init(|| is_english(&choice(), &fs::read_to_string(crate::home().join(".config/plasma-localerc")).unwrap_or_default(), ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|v| env::var(v).ok())))
}
fn lookup(s: &'static str) -> Option<&'static str> { WORDS.iter().find(|w| w.0 == s).map(|w| w.1) }
pub fn t(s: &'static str) -> &'static str { if english() { lookup(s).unwrap_or(s) } else { s } }
/// Puts values where {} stands.
pub fn fill(text: &str, values: &[&dyn Display]) -> String {
    let (mut out, mut parts) = (String::new(), text.split("{}"));
    out.push_str(parts.next().unwrap_or(""));
    for (n, p) in parts.enumerate() { if let Some(v) = values.get(n) { out += &v.to_string() } out.push_str(p) }
    out
}
pub fn scanner(line: &str) -> String { if english() { translate(line) } else { line.into() } }
fn translate(line: &str) -> String { SCANNER.iter().fold(line.to_string(), |l, (a, b)| l.replace(a, b)) }

#[cfg(test)]
mod tests {
    use super::*;
    /// Every text the apps ask for is in the table, with the same number of places for values.
    #[test]
    fn complete() {
        let source = [include_str!("main.rs"), include_str!("aocstore.rs"), include_str!("lib.rs")].map(|s| s.split("#[cfg(test)]").next().unwrap()).join("\n");
        for part in source.split(" t(\"").skip(1).chain(source.split("(t(\"").skip(1)).chain(source.split("[t(\"").skip(1)) {
            let key = part.split("\")").next().unwrap();
            let hit = WORDS.iter().find(|w| w.0 == key).unwrap_or_else(|| panic!("not translated: {key}"));
            assert_eq!(hit.0.matches("{}").count(), hit.1.matches("{}").count(), "{key}");
        }
        for (n, w) in WORDS.iter().enumerate() { assert!(WORDS[..n].iter().all(|o| o.0 != w.0), "twice: {}", w.0) }
    }
    #[test]
    fn which_language() {
        let none = || [None, None, None, None];
        assert!(is_english("", "", none()) && !is_english("id", "LANG=en_US", none()) && is_english("en", "LANG=id_ID", none()));
        assert!(!is_english("", "[Formats]\nLANG=id_ID.UTF-8\n", none()) && is_english("", "[Formats]\nLANG=id_ID.UTF-8\n[Translations]\nLANGUAGE=en_US\n", none()));
        assert!(!is_english("", "", [None, None, None, Some("id_ID.UTF-8".into())]) && is_english("", "", [None, None, None, Some("de_DE.UTF-8".into())]));
        assert_eq!(fill("{} of {}", &[&1, &"b"]), "1 of b");
        assert_eq!(translate("  ✓ 24024 bintang, rilis 18 hari lalu"), "  ✓ 24024 stars, released 18 days ago");
    }
}
