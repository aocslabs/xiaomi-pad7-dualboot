//! Fast settings for everyday use. Anything not covered here is one search away: every KDE settings page is listed too.
//! All work is done by the system's own tools (nmcli, bluetoothctl, wpctl, kscreen-doctor ...) on worker threads, so the window never waits.
use eframe::egui::{self, Color32, FontId, Margin, RichText, Sense, Ui, Vec2};
use std::{sync::mpsc, time::{Duration, Instant}};
use uke_pengaturan::*;


// --- reading the system; every parser takes text, so it can be tested without a tablet

#[derive(Clone, Debug, PartialEq)]
struct Net { ssid: String, signal: u32, locked: bool, active: bool }
/// `nmcli -t` separates with ':' and writes a colon inside a field as '\:'.
fn fields(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut it) = (vec![], String::new(), line.chars());
    while let Some(c) = it.next() { match c { '\\' => cur.extend(it.next()), ':' => out.push(std::mem::take(&mut cur)), c => cur.push(c) } }
    out.push(cur);
    out
}
fn parse_nets(text: &str) -> Vec<Net> {
    let mut v: Vec<Net> = vec![];
    for f in text.lines().map(fields).filter(|f| f.len() >= 4 && !f[3].is_empty()) {
        let n = Net { active: f[0] == "*", signal: f[1].parse().unwrap_or(0), locked: !f[2].is_empty() && f[2] != "--", ssid: f[3].clone() };
        match v.iter_mut().find(|o| o.ssid == n.ssid) { Some(o) => { o.active |= n.active; o.signal = o.signal.max(n.signal) } None => v.push(n) }
    }
    v.sort_by_key(|n| (!n.active, std::cmp::Reverse(n.signal)));
    v
}
#[derive(Clone, Debug, PartialEq)]
struct Device { mac: String, name: String, paired: bool, connected: bool }
fn parse_devices(all: &str, paired: &str, connected: &str) -> Vec<Device> {
    let list = |t: &str| t.lines().filter_map(|l| { let (mac, name) = l.trim().strip_prefix("Device ")?.split_once(' ')?; Some((mac.to_string(), name.to_string())) }).collect::<Vec<_>>();
    let (p, c) = (list(paired), list(connected));
    let has = |v: &[(String, String)], m: &str| v.iter().any(|x| x.0 == m);
    // Devices without a name report their address with dashes: noise from neighbours.
    let mut v: Vec<Device> = list(all).into_iter().map(|(mac, name)| Device { paired: has(&p, &mac), connected: has(&c, &mac), name, mac }).filter(|d| d.paired || d.name != d.mac.replace(':', "-")).collect();
    v.sort_by_key(|d| (!d.connected, !d.paired, d.name.to_lowercase()));
    v
}
/// "Volume: 0.70 [MUTED]"
fn parse_volume(t: &str) -> (f32, bool) { (t.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0.), t.contains("MUTED")) }
#[derive(Clone, Default, Debug, PartialEq)]
struct Screen { output: String, scale: f32, modes: Vec<(String, u32, bool)>, rotation: u32 }
fn parse_screen(json: &str) -> Option<Screen> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let o = v["outputs"].as_array()?.iter().find(|o| o["enabled"].as_bool() == Some(true))?;
    let now = o["currentModeId"].as_str().unwrap_or("");
    let mut modes: Vec<(String, u32, bool)> = o["modes"].as_array()?.iter().filter_map(|m| { let id = m["id"].as_str()?; Some((id.to_string(), m["refreshRate"].as_f64()?.round() as u32, id == now)) }).collect();
    modes.sort_by_key(|m| (m.1, !m.2));
    modes.dedup_by_key(|m| m.1);
    Some(Screen { output: o["name"].as_str()?.into(), scale: o["scale"].as_f64()? as f32, modes, rotation: o["rotation"].as_u64().unwrap_or(1) as u32 })
}
/// "kcm_kscreen   - Display Configuration"
fn parse_pages(t: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = t.lines().filter_map(|l| l.trim().split_once(" - ").map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).filter(|(a, _)| a.starts_with("kcm")).collect();
    v.sort_by_key(|p| p.1.to_lowercase());
    v
}
fn meminfo(t: &str) -> (f32, f32) {
    let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<f32>().ok()).unwrap_or(0.) / 1048576.;
    (get("MemTotal:") - get("MemAvailable:"), get("MemTotal:"))
}

// --- window buttons and blur, for KDE and for Hyprland

#[derive(Clone, Default, Debug, PartialEq)]
struct Blur { mode: String, opacity: u32, apps: Vec<String> }
fn own(name: &str) -> std::path::PathBuf { std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config/aocsyslabs").join(name) }
/// Three lines: mode, opacity in percent, window classes separated by commas. hypr/hyprland.lua reads the same file.
fn parse_blur(t: &str) -> Blur {
    let mut l = t.lines();
    let mode = l.next().filter(|m| ["all", "some"].contains(m)).unwrap_or("off").to_string();
    Blur { mode, opacity: l.next().and_then(|v| v.parse().ok()).unwrap_or(85).clamp(50, 100), apps: l.next().unwrap_or("").split(',').filter(|a| safe_class(a)).map(String::from).collect() }
}
/// Classes go into a configuration file and a pattern: letters, digits and . _ - only.
fn safe_class(c: &str) -> bool { !c.is_empty() && c.len() < 120 && c.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) }
fn programs() -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut v: Vec<(String, String)> = [format!("{home}/.local/share/applications"), "/usr/local/share/applications".into(), "/usr/share/applications".into()].iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten())
        .filter_map(|e| { let p = e.path(); (p.extension()? == "desktop").then_some(())?; program(p.file_stem()?.to_str()?, &std::fs::read_to_string(&p).ok()?) }).collect();
    v.sort_by_key(|p| p.1.to_lowercase());
    v.dedup_by(|a, b| a.0 == b.0);
    v
}
fn program(file: &str, text: &str) -> Option<(String, String)> {
    let body = text.split("[Desktop Entry]").nth(1)?.split("\n[").next()?;
    let get = |k: &str| body.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(|v| v.trim().to_string()));
    if get("NoDisplay").as_deref() == Some("true") || get("Hidden").as_deref() == Some("true") || get("Type").as_deref() != Some("Application") { return None }
    // Wayland windows carry the name of their desktop file, unless the file says otherwise.
    let class = get("StartupWMClass").filter(|c| safe_class(c)).unwrap_or_else(|| file.into()).to_lowercase();
    safe_class(&class).then_some((class, get("Name[id]").or_else(|| get("Name"))?))
}
fn kwin(changes: &[(&str, &str, &str)]) -> Result<(), String> {
    for (group, key, value) in changes { attempt("kwriteconfig6", &["--file", "kwinrc", "--group", group, "--key", key, value], None)? }
    if std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("KDE")) { attempt("qdbus-qt6", &["org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"], None)? }
    Ok(())
}
fn set_buttons(theme: &str) -> Result<(), String> {
    std::fs::create_dir_all(own("")).and_then(|_| std::fs::write(own("tombol"), theme)).map_err(|e| e.to_string())?;
    let t = format!("__aurorae__svg__{theme}");
    let (library, theme) = if theme == "Breeze" { ("org.kde.breeze", "Breeze") } else { ("org.kde.kwin.aurorae", t.as_str()) };
    kwin(&[("org.kde.kdecoration2", "library", library), ("org.kde.kdecoration2", "theme", theme)])
}
fn set_blur(b: &Blur) -> Result<(), String> {
    let (apps, opacity, on) = (b.apps.join(","), b.opacity.to_string(), if b.mode == "off" { "false" } else { "true" });
    std::fs::create_dir_all(own("")).and_then(|_| std::fs::write(own("blur"), format!("{}\n{opacity}\n{apps}\n", b.mode))).map_err(|e| e.to_string())?;
    kwin(&[("Plugins", "blurEnabled", on), ("Plugins", "aocblurEnabled", on), ("Effect-aocblur", "Mode", &b.mode), ("Effect-aocblur", "Apps", &apps), ("Effect-aocblur", "Opacity", &opacity)])?;
    if std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("KDE")) { attempt("qdbus-qt6", &["org.kde.KWin", "/Effects", "org.kde.kwin.Effects.reconfigureEffect", "aocblur"], None) }
    else if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() { attempt("hyprctl", &["reload"], None) } else { Ok(()) }
}

// --- the window

#[derive(Clone, Copy, PartialEq)]
enum Page { Wifi, Bluetooth, Sound, Screen, Power, Look, About, All }
const PAGES: [(Page, &str, &str); 8] = [(Page::Wifi, "📶", "Wi-Fi"), (Page::Bluetooth, "🔗", "Bluetooth"), (Page::Sound, "🔊", "Suara"), (Page::Screen, "🖥", "Layar"), (Page::Power, "🔋", "Baterai"), (Page::Look, "🖼", "Tampilan"), (Page::About, "ℹ", "Tentang"), (Page::All, "⚙", "Semua pengaturan")];

enum News {
    Wifi(bool, Vec<Net>), Bluetooth(bool, Vec<Device>), Sound([(f32, bool); 2]), Screen(Option<Screen>, f32), Power(String, Vec<String>, String), Look(Vec<String>), Windows(String, Blur, Vec<(String, String)>), About(Vec<(String, String)>, (f32, f32)), All(Vec<(String, String)>),
    Done(Page, Result<(), String>),
}
struct App {
    page: Page, tx: mpsc::Sender<News>, rx: mpsc::Receiver<News>, busy: Option<&'static str>, note: Option<String>, loaded: Option<Instant>, slid: Instant,
    wifi: (bool, Vec<Net>), join: Option<String>, password: String, reveal: bool, bluetooth: (bool, Vec<Device>), sound: [(f32, bool); 2], screen: Option<Screen>, bright: f32,
    power: (String, Vec<String>, String), walls: Vec<String>, buttons: String, blur: Blur, apps: Vec<(String, String)>, about: (Vec<(String, String)>, (f32, f32)), all: Vec<(String, String)>, search: String, pics: Pictures, hand: Hand,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        dress(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let wanted = std::env::args().nth(1).unwrap_or_default();
        let page = PAGES.iter().find(|p| p.2.to_lowercase() == wanted).map_or(Page::Wifi, |p| p.0);
        let mut a = App { page, tx, rx, busy: None, note: None, loaded: None, slid: Instant::now(), wifi: (true, vec![]), join: None, password: String::new(), reveal: false, bluetooth: (true, vec![]), sound: [(0., false); 2], screen: None, bright: 0.5, power: Default::default(), walls: vec![], buttons: String::new(), blur: Blur::default(), apps: vec![], about: Default::default(), all: vec![], search: String::new(), pics: Pictures::new(&cc.egui_ctx), hand: Hand::default() };
        a.load(&cc.egui_ctx);
        a
    }
    fn work(&self, ctx: &egui::Context, job: impl FnOnce() -> News + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || { let _ = tx.send(job()); ctx.request_repaint(); });
    }
    /// Run a command that changes something, then read the page again.
    fn change(&mut self, ctx: &egui::Context, what: &'static str, job: impl FnOnce() -> Result<(), String> + Send + 'static) {
        let page = self.page;
        self.busy = Some(what);
        self.note = None;
        self.work(ctx, move || News::Done(page, job()));
    }
    fn load(&mut self, ctx: &egui::Context) {
        self.loaded = Some(Instant::now());
        match self.page {
            Page::Wifi => self.work(ctx, || News::Wifi(out("nmcli", &["radio", "wifi"]).trim() == "enabled", parse_nets(&out("nmcli", &["-t", "-f", "IN-USE,SIGNAL,SECURITY,SSID", "device", "wifi", "list"])))),
            Page::Bluetooth => self.work(ctx, || News::Bluetooth(out("bluetoothctl", &["show"]).contains("Powered: yes"), parse_devices(&out("bluetoothctl", &["devices"]), &out("bluetoothctl", &["devices", "Paired"]), &out("bluetoothctl", &["devices", "Connected"])))),
            Page::Sound => self.work(ctx, || News::Sound(["@DEFAULT_AUDIO_SINK@", "@DEFAULT_AUDIO_SOURCE@"].map(|d| parse_volume(&out("wpctl", &["get-volume", d]))))),
            Page::Screen => self.work(ctx, || News::Screen(parse_screen(&out("kscreen-doctor", &["-j"])), out("brightnessctl", &["-m"]).split(',').nth(3).and_then(|v| v.trim_end_matches('%').parse::<f32>().ok()).unwrap_or(50.) / 100.)),
            Page::Power => self.work(ctx, || {
                let p = std::fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.join("capacity").exists());
                let read = |f: &str| p.as_ref().and_then(|p| std::fs::read_to_string(p.join(f)).ok()).unwrap_or_default().trim().to_string();
                let state = match read("status").as_str() { "Charging" => "sedang diisi", "Full" => "penuh", "Not charging" => "terhubung, tidak mengisi", _ => "memakai baterai" };
                let list = out("powerprofilesctl", &["list"]);
                News::Power(format!("{}%, {state}", read("capacity")), list.lines().filter(|l| l.ends_with(':') && !l.starts_with("    ")).map(|l| l.trim_matches([' ', '*', ':']).to_string()).collect(), out("powerprofilesctl", &["get"]).trim().into())
            }),
            Page::Look => {
                self.work(ctx, || {
                let home = std::env::var("HOME").unwrap_or_default();
                let mut v: Vec<String> = ["/usr/share/aocsyslabs/wallpaper".to_string(), format!("{home}/Pictures/Wallpapers"), format!("{home}/Gambar")].iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()).map(|e| e.path().to_string_lossy().into_owned()).filter(|p| [".png", ".jpg", ".jpeg", ".webp"].iter().any(|x| p.to_lowercase().ends_with(x)) && !p.ends_with("/masuk.png")).collect();
                v.sort();
                v.dedup_by(|a, b| a.rsplit('/').next() == b.rsplit('/').next());
                News::Look(v)
            });
                self.work(ctx, || {
                let lib = out("kreadconfig6", &["--file", "kwinrc", "--group", "org.kde.kdecoration2", "--key", "library"]);
                let theme = out("kreadconfig6", &["--file", "kwinrc", "--group", "org.kde.kdecoration2", "--key", "theme"]);
                News::Windows(if lib.contains("aurorae") { theme.trim().trim_start_matches("__aurorae__svg__").into() } else { "Breeze".into() }, parse_blur(&std::fs::read_to_string(own("blur")).unwrap_or_default()), programs())
            });
            }
            Page::About => self.work(ctx, || {
                let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
                let name = os.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("").trim_matches('"').to_string();
                let model = std::fs::read_to_string("/proc/device-tree/model").unwrap_or_default().trim_matches('\0').to_string();
                let disk = out("df", &["-h", "--output=used,size", "/"]).lines().nth(1).map(|l| l.split_whitespace().collect::<Vec<_>>().join(" dari ")).unwrap_or_default();
                let up = std::fs::read_to_string("/proc/uptime").unwrap_or_default().split('.').next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0) / 60;
                let desk = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
                News::About([("Sistem", name), ("Perangkat", model), ("Desktop", desk), ("Kernel", out("uname", &["-r"]).trim().into()), ("Penyimpanan terpakai", disk), ("Menyala selama", format!("{} jam {} menit", up / 60, up % 60))].map(|(a, b)| (a.to_string(), b)).into(), meminfo(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default()))
            }),
            Page::All => if self.all.is_empty() { self.work(ctx, || News::All(parse_pages(&out("kcmshell6", &["--list"])))) },
        }
    }
    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(n) = self.rx.try_recv() {
            match n {
                News::Wifi(on, v) => self.wifi = (on, v), News::Bluetooth(on, v) => self.bluetooth = (on, v), News::Sound(v) => self.sound = v,
                News::Screen(s, b) => { self.screen = s; self.bright = b } News::Power(a, b, c) => self.power = (a, b, c), News::Look(v) => self.walls = v, News::Windows(b, l, a) => (self.buttons, self.blur, self.apps) = (b, l, a), News::About(a, m) => self.about = (a, m), News::All(v) => self.all = v,
                News::Done(page, r) => {
                    self.busy = None;
                    match r { Ok(()) => { self.join = None; self.password.clear() } Err(e) => self.note = Some(e) }
                    if page == self.page { self.load(ctx) }
                }
            }
        }
    }

    fn wifi(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut on = self.wifi.0;
        if switch(ui, "Wi-Fi", &mut on) { self.wifi.0 = on; self.change(&ctx, "Mengubah Wi-Fi", move || attempt("nmcli", &["radio", "wifi", if on { "on" } else { "off" }], None)) }
        if !on { return }
        for n in self.wifi.1.clone() {
            let open = self.join.as_ref() == Some(&n.ssid);
            let detail = if n.active { "terhubung".into() } else { format!("{}%{}", n.signal, if n.locked { ", berpassword" } else { ", terbuka" }) };
            if row(ui, &n.ssid, &detail, n.active) && !n.active {
                self.note = None;
                let ssid = n.ssid.clone();
                // A known network needs no password; only an unknown locked one asks for it.
                let known = out("nmcli", &["-t", "-f", "NAME", "connection", "show"]).lines().any(|l| fields(l)[0] == ssid);
                if known { self.change(&ctx, "Menyambungkan", move || attempt("nmcli", &["connection", "up", "id", &ssid], None)) }
                else if n.locked { self.join = if open { None } else { Some(ssid) }; self.password.clear() }
                else { self.change(&ctx, "Menyambungkan", move || attempt("nmcli", &["device", "wifi", "connect", &ssid], None)) }
            }
            if open {
                card(ui, |ui| {
                    let edit = ui.add(egui::TextEdit::singleline(&mut self.password).password(!self.reveal).hint_text("Password Wi-Fi").desired_width(360.).margin(Margin::symmetric(12, 10)));
                    ui.checkbox(&mut self.reveal, "Tampilkan");
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (ui.button("Sambungkan").clicked() || enter) && self.password.chars().count() >= 8 {
                        let (ssid, pw) = (n.ssid.clone(), self.password.clone());
                        // Through stdin: arguments are visible to every program in the process list.
                        self.change(&ctx, "Menyambungkan", move || attempt("nmcli", &["--ask", "device", "wifi", "connect", &ssid], Some(&pw)));
                    }
                });
            }
        }
        if ui.button("Pindai ulang").clicked() { self.change(&ctx, "Memindai", || { let _ = attempt("nmcli", &["device", "wifi", "rescan"], None); std::thread::sleep(Duration::from_secs(3)); Ok(()) }) }
    }
    fn bluetooth(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut on = self.bluetooth.0;
        if switch(ui, "Bluetooth", &mut on) { self.bluetooth.0 = on; self.change(&ctx, "Mengubah Bluetooth", move || attempt("bluetoothctl", &["power", if on { "on" } else { "off" }], None)) }
        if !on { return }
        for d in self.bluetooth.1.clone() {
            let detail = if d.connected { "terhubung, ketuk untuk putuskan" } else if d.paired { "ketuk untuk hubungkan" } else { "ketuk untuk pasangkan" };
            if row(ui, &d.name, detail, d.connected) {
                let verb = if d.connected { "disconnect" } else if d.paired { "connect" } else { "pair" };
                self.change(&ctx, "Menghubungi perangkat", move || { attempt("bluetoothctl", &["--timeout", "20", verb, &d.mac], None)?; if verb == "pair" { attempt("bluetoothctl", &["trust", &d.mac], None)?; attempt("bluetoothctl", &["--timeout", "10", "connect", &d.mac], None) } else { Ok(()) } });
            }
        }
        if ui.button("Cari perangkat").clicked() { self.change(&ctx, "Mencari selama 10 detik", || { let _ = attempt("bluetoothctl", &["--timeout", "10", "scan", "on"], None); Ok(()) }) }
    }
    fn sound(&mut self, ui: &mut Ui) {
        for (i, (label, dev)) in [("Speaker", "@DEFAULT_AUDIO_SINK@"), ("Mikrofon", "@DEFAULT_AUDIO_SOURCE@")].into_iter().enumerate() {
            card(ui, |ui| {
                ui.vertical(|ui| {
                    let mut on = !self.sound[i].1;
                    if switch(ui, label, &mut on) { self.sound[i].1 = !on; launch("wpctl", &["set-mute", dev, if on { "0" } else { "1" }]) }
                    let mut v = self.sound[i].0 * 100.;
                    let r = ui.add(egui::Slider::new(&mut v, 0.0..=100.).suffix("%").fixed_decimals(0));
                    if r.changed() { self.sound[i].0 = v / 100.; if self.slid.elapsed() > Duration::from_millis(40) { self.slid = Instant::now(); launch("wpctl", &["set-volume", dev, &format!("{:.2}", v / 100.)]) } }
                    if r.drag_stopped() { launch("wpctl", &["set-volume", dev, &format!("{:.2}", v / 100.)]) }
                });
            });
        }
        if ui.button("Pilih perangkat suara dan volume per aplikasi").clicked() { launch("systemsettings", &["kcm_pulseaudio"]) }
    }
    fn screen(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        card(ui, |ui| { ui.vertical(|ui| {
            ui.label("Kecerahan");
            let mut v = self.bright * 100.;
            let r = ui.add(egui::Slider::new(&mut v, 2.0..=100.).suffix("%").fixed_decimals(0));
            if r.changed() { self.bright = v / 100.; if self.slid.elapsed() > Duration::from_millis(40) { self.slid = Instant::now(); launch("brightnessctl", &["-q", "set", &format!("{v:.0}%")]) } }
            if r.drag_stopped() { launch("brightnessctl", &["-q", "set", &format!("{v:.0}%")]) }
        }); });
        let Some(s) = self.screen.clone() else { ui.label(RichText::new("Skala dan rotasi diatur lewat KDE; di Hyprland lewat hyprland.lua.").color(DIM)); return };
        let mut set: Option<String> = None;
        choice(ui, "Ukuran tampilan", &[(1.5, "Kecil"), (2.0, "Sedang"), (2.5, "Besar"), (3.0, "Sangat besar")].map(|(v, l)| (l.to_string(), (s.scale - v).abs() < 0.05, format!("scale.{v}"))), &mut set);
        choice(ui, "Kecepatan layar", &s.modes.iter().map(|m| (format!("{} Hz", m.1), m.2, format!("mode.{}", m.0))).collect::<Vec<_>>(), &mut set);
        choice(ui, "Arah layar", &[(1, "Normal", "none"), (2, "Kiri", "left"), (4, "Terbalik", "inverted"), (8, "Kanan", "right")].map(|(n, l, k)| (l.to_string(), s.rotation == n, format!("rotation.{k}"))), &mut set);
        if let Some(v) = set { let arg = format!("output.{}.{v}", s.output); self.change(&ctx, "Mengubah layar", move || attempt("kscreen-doctor", &[&arg], None)) }
    }
    fn power(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        card(ui, |ui| { ui.label(RichText::new(&self.power.0).size(22.)); });
        let mut set = None;
        let name = |p: &str| match p { "performance" => "Kencang", "balanced" => "Seimbang", "power-saver" => "Hemat", o => o }.to_string();
        choice(ui, "Mode daya", &self.power.1.iter().map(|p| (name(p), *p == self.power.2, p.clone())).collect::<Vec<_>>(), &mut set);
        if let Some(p) = set { self.change(&ctx, "Mengubah mode daya", move || attempt("powerprofilesctl", &["set", &p], None)) }
        if ui.button("Waktu layar mati dan tidur").clicked() { launch("systemsettings", &["kcm_powerdevilprofilesconfig"]) }
    }
    fn look(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.label(RichText::new("Wallpaper, ketuk untuk memasang").color(DIM));
        let across = (ui.available_width() / 250.).floor().max(2.);
        let size = Vec2::new((ui.available_width() - (across - 1.) * 10.) / across, (ui.available_width() / across - 10.) * 0.66);
        ui.horizontal_wrapped(|ui| for p in self.walls.clone() {
            let name = p.rsplit('/').next().unwrap_or(&p).rsplit_once('.').map_or("", |x| x.0).replace(['-', '_'], " ");
            let (rect, r) = ui.allocate_exact_size(size, Sense::click());
            match self.pics.get(&p) {
                Pic::Ready(t) => {
                    // fill the tile, cutting what sticks out
                    let (z, want) = (t.size_vec2(), size.x / size.y);
                    let cut = if z.x / z.y > want { Vec2::new(want * z.y / z.x, 1.) } else { Vec2::new(1., z.x / z.y / want) };
                    egui::Image::new((t.id(), size)).uv(egui::Rect::from_center_size(egui::pos2(0.5, 0.5), cut)).corner_radius(14).paint_at(ui, rect);
                }
                Pic::Wait => { ui.painter().rect_filled(rect, 14., CARD); }
                Pic::None => { ui.painter().rect_filled(rect, 14., CARD); ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "tidak bisa dibaca", FontId::proportional(14.), DIM); }
            }
            let strip = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 30.), rect.max);
            ui.painter().rect_filled(strip, egui::CornerRadius { nw: 0, ne: 0, sw: 14, se: 14 }, Color32::from_black_alpha(150));
            ui.painter().text(strip.left_center() + Vec2::new(12., 0.), egui::Align2::LEFT_CENTER, &name, FontId::proportional(14.), Color32::WHITE);
            if r.is_pointer_button_down_on() { ui.painter().rect_stroke(rect, 14., egui::Stroke::new(3.0_f32, ACC), egui::StrokeKind::Inside); }
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
            if r.clicked() { self.change(&ctx, "Memasang wallpaper", move || attempt("plasma-apply-wallpaperimage", &[&p], None)) }
        });
        self.windows(ui);
        ui.label(RichText::new("Lainnya, dibuka di Pengaturan KDE").color(DIM));
        ui.horizontal_wrapped(|ui| { for (l, k) in [("Warna", "kcm_colors"), ("Ikon", "kcm_icons"), ("Font", "kcm_fonts"), ("Animasi", "kcm_animations"), ("Kursor", "kcm_cursortheme")] { if ui.button(l).clicked() { launch("systemsettings", &[k]) } } });
    }
    fn windows(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut set = None;
        choice(ui, "Tombol kecilkan, penuhkan, dan tutup", &[("Garis tipis", "AocGaris"), ("Titik warna", "AocTitik"), ("Titik ungu", "AocUngu"), ("Bawaan KDE", "Breeze")].map(|(l, v)| (l.to_string(), self.buttons == v, v.to_string())), &mut set);
        if let Some(t) = set { self.buttons = t.clone(); self.change(&ctx, "Mengganti tombol", move || set_buttons(&t)) }
        let mut set = None;
        choice(ui, "Blur", &[("Mati", "off"), ("Semua aplikasi", "all"), ("Pilih aplikasi", "some")].map(|(l, v)| (l.to_string(), self.blur.mode == v, v.to_string())), &mut set);
        let mut changed = set.is_some();
        if let Some(m) = set { self.blur.mode = m }
        if self.blur.mode == "off" { if changed { let b = self.blur.clone(); self.change(&ctx, "Mematikan blur", move || set_blur(&b)) } return }
        ui.label(RichText::new("Di Hyprland latar jendela menjadi buram. Di KDE jendela menjadi tembus pandang, dan buram hanya jika aplikasinya mendukung. Blur menambah kerja GPU.").color(DIM).size(14.));
        card(ui, |ui| ui.vertical(|ui| {
            ui.label("Kepekatan jendela");
            let mut v = self.blur.opacity as f32;
            let r = ui.add(egui::Slider::new(&mut v, 50.0..=100.).suffix("%").fixed_decimals(0));
            self.blur.opacity = v as u32;
            changed |= r.drag_stopped() || (r.changed() && !r.dragged());
        }));
        if self.blur.mode == "some" {
            for (class, name) in self.apps.clone() {
                let on = self.blur.apps.contains(&class);
                if row(ui, &name, if on { "blur" } else { "" }, on) { if on { self.blur.apps.retain(|a| *a != class) } else { self.blur.apps.push(class) } changed = true }
            }
        }
        if changed { let b = self.blur.clone(); self.change(&ctx, "Mengatur blur", move || set_blur(&b)) }
    }
    fn about(&mut self, ui: &mut Ui) {
        for (a, b) in &self.about.0 { row(ui, a, b, false); }
        let (used, total) = self.about.1;
        card(ui, |ui| { ui.vertical(|ui| { ui.label(format!("RAM: {used:.1} dari {total:.1} GB")); ui.add(egui::ProgressBar::new(used / total.max(0.1)).fill(ACC).desired_height(12.)); }); });
        if ui.button("Buka pemantau sistem").clicked() { launch("cosmic-monitor", &[]) }
    }
    fn all(&mut self, ui: &mut Ui) {
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Cari pengaturan").desired_width(f32::INFINITY).margin(Margin::symmetric(14, 11)));
        ui.label(RichText::new("Dibuka di Pengaturan KDE.").color(DIM));
        let q = self.search.to_lowercase();
        for (id, name) in self.all.iter().filter(|(a, b)| a.to_lowercase().contains(&q) || b.to_lowercase().contains(&q)) { if row(ui, name, "", false) { launch("systemsettings", &[id]) } }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) { self.hand.input(ctx, raw) }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        self.pics.poll(ctx);
        // Pages that change by themselves are read again now and then, but only while the window is looked at.
        let fresh = match self.page { Page::Power | Page::About => 5, Page::Wifi => 15, _ => 3600 };
        if self.busy.is_none() && self.join.is_none() && ctx.input(|i| i.focused) && self.loaded.is_some_and(|t| t.elapsed() > Duration::from_secs(fresh)) { self.load(ctx) }
        if fresh < 3600 { ctx.request_repaint_after(Duration::from_secs(fresh)) }
        let narrow = ctx.screen_rect().width() < 760.;
        egui::SidePanel::left("halaman").exact_width(if narrow { 68. } else { 232. }).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(SIDE).inner_margin(10)).show(ctx, |ui| {
            for (p, icon, name) in PAGES {
                let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.), Sense::click());
                if self.page == p { ui.painter().rect_filled(rect, 14., ACC); }
                ui.painter().text(rect.left_center() + Vec2::new(24., 0.), egui::Align2::CENTER_CENTER, icon, FontId::proportional(19.), Color32::WHITE);
                if !narrow { ui.painter().text(rect.left_center() + Vec2::new(50., 0.), egui::Align2::LEFT_CENTER, name, FontId::proportional(16.5), Color32::WHITE); }
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
                if r.clicked() && self.page != p { self.page = p; self.note = None; self.join = None; self.load(ctx) }
            }
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(24, 18))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(PAGES.iter().find(|p| p.0 == self.page).unwrap().2);
                if let Some(b) = self.busy { ui.add(egui::Spinner::new().size(18.).color(ACC)); ui.label(RichText::new(b).color(DIM)); }
            });
            if let Some(n) = &self.note { ui.label(RichText::new(format!("Tidak berhasil: {n}")).color(Color32::from_rgb(255, 140, 160))); }
            egui::ScrollArea::vertical().id_salt(self.page as u8).auto_shrink(false).show(ui, |ui| match self.page {
                Page::Wifi => self.wifi(ui), Page::Bluetooth => self.bluetooth(ui), Page::Sound => self.sound(ui), Page::Screen => self.screen(ui),
                Page::Power => self.power(ui), Page::Look => self.look(ui), Page::About => self.about(ui), Page::All => self.all(ui),
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_app_id("uke-pengaturan").with_title("Pengaturan").with_inner_size([980., 680.]).with_min_inner_size([420., 400.]), ..Default::default() };
    eframe::run_native("uke-pengaturan", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wifi() {
        let v = parse_nets("*:80:WPA2:Rumah\n :60:WPA2:Rumah\n :90::Kafe\\: gratis\n :50:WPA2:\n :99:--:Terbuka\n");
        assert_eq!(v.iter().map(|n| (n.ssid.as_str(), n.signal, n.locked, n.active)).collect::<Vec<_>>(), [("Rumah", 80, true, true), ("Terbuka", 99, false, false), ("Kafe: gratis", 90, false, false)]);
    }
    #[test]
    fn bluetooth() {
        let v = parse_devices("Device AA:BB:CC:DD:EE:FF Buds\nDevice 11:22:33:44:55:66 11-22-33-44-55-66\nDevice 01:02:03:04:05:06 TV\n", "Device 01:02:03:04:05:06 TV\n", "");
        assert_eq!(v.iter().map(|d| (d.name.as_str(), d.paired)).collect::<Vec<_>>(), [("TV", true), ("Buds", false)]);
    }
    #[test]
    fn blur() {
        assert_eq!(parse_blur("some\n70\nalacritty,org.kde.dolphin,a b,\"x\n"), Blur { mode: "some".into(), opacity: 70, apps: vec!["alacritty".into(), "org.kde.dolphin".into()] });
        assert_eq!(parse_blur(""), Blur { mode: "off".into(), opacity: 85, apps: vec![] });
        assert_eq!(program("org.x.Y", "[Desktop Entry]\nType=Application\nName=Y\nName[id]=Ye\n"), Some(("org.x.y".into(), "Ye".into())));
        assert_eq!(program("a", "[Desktop Entry]\nType=Application\nName=Y\nStartupWMClass=Why\n"), Some(("why".into(), "Y".into())));
        assert!(program("a", "[Desktop Entry]\nType=Application\nName=Y\nNoDisplay=true\n").is_none());
    }
    #[test]
    fn rest() {
        assert_eq!((parse_volume("Volume: 0.70\n"), parse_volume("Volume: 0.35 [MUTED]")), ((0.7, false), (0.35, true)));
        let s = parse_screen(r#"{"outputs":[{"enabled":false,"name":"X","modes":[]},{"enabled":true,"name":"DSI-1","scale":2,"rotation":1,"currentModeId":"2","modes":[{"id":"1","refreshRate":60.0},{"id":"2","refreshRate":143.99}]}]}"#).unwrap();
        assert_eq!((s.output.as_str(), s.scale, s.modes.len(), s.modes[1].clone()), ("DSI-1", 2., 2, ("2".to_string(), 144, true)));
        assert_eq!(parse_pages("The following modules are available:\nkcm_b  - Zed\nkcm_a - Alpha - x\n"), [("kcm_a".to_string(), "Alpha - x".to_string()), ("kcm_b".to_string(), "Zed".to_string())]);
        assert_eq!(attempt("sh", &["-c", "read a; test \"$a\" = rahasia"], Some("rahasia")), Ok(()));
        assert_eq!(attempt("sh", &["-c", "echo salah >&2; exit 3"], None), Err("salah".into()));
    }
}
