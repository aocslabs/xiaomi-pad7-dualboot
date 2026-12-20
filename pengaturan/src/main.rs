//! Fast settings for everyday use. Anything not covered here is one search away: every KDE settings page is listed too.
//! All work is done by the system's own tools (nmcli, bluetoothctl, wpctl, kscreen-doctor ...) on worker threads, so the window never waits.
use eframe::egui::{self, Align, Color32, CornerRadius, FontData, FontFamily, FontId, Layout, Margin, RichText, Sense, Stroke, TextStyle, Ui, Vec2};
use std::{io::Write, process::{Command, Stdio}, sync::{mpsc, Arc}, time::{Duration, Instant}};

const BG: Color32 = Color32::from_rgb(24, 18, 30);
const SIDE: Color32 = Color32::from_rgb(33, 20, 50);
const CARD: Color32 = Color32::from_rgb(41, 28, 60);
const TILE: Color32 = Color32::from_rgb(58, 28, 98);
const ACC: Color32 = Color32::from_rgb(174, 61, 251);
const FG: Color32 = Color32::from_rgb(236, 228, 245);
const DIM: Color32 = Color32::from_rgb(166, 146, 190);
const GOOD: Color32 = Color32::from_rgb(98, 230, 168);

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

fn out(cmd: &str, args: &[&str]) -> String { Command::new(cmd).args(args).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
/// The last line of what a command said, as an error when it failed.
fn attempt(cmd: &str, args: &[&str], input: Option<&str>) -> Result<(), String> {
    let mut c = Command::new(cmd).args(args).env("LC_ALL", "C.UTF-8").stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{cmd}: {e}"))?;
    if let (Some(text), Some(mut i)) = (input, c.stdin.take()) { let _ = writeln!(i, "{text}"); }
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    if o.status.success() { return Ok(()) }
    let all = String::from_utf8_lossy(&o.stderr).into_owned() + &String::from_utf8_lossy(&o.stdout);
    Err(all.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("gagal tanpa keterangan").trim().to_string())
}
fn launch(cmd: &str, args: &[&str]) { let _ = Command::new("setsid").arg("-f").arg(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status(); }

// --- the window

#[derive(Clone, Copy, PartialEq)]
enum Page { Wifi, Bluetooth, Sound, Screen, Power, Look, About, All }
const PAGES: [(Page, &str, &str); 8] = [(Page::Wifi, "📶", "Wi-Fi"), (Page::Bluetooth, "🔗", "Bluetooth"), (Page::Sound, "🔊", "Suara"), (Page::Screen, "🖥", "Layar"), (Page::Power, "🔋", "Baterai"), (Page::Look, "🖼", "Tampilan"), (Page::About, "ℹ", "Tentang"), (Page::All, "⚙", "Semua pengaturan")];

enum News {
    Wifi(bool, Vec<Net>), Bluetooth(bool, Vec<Device>), Sound([(f32, bool); 2]), Screen(Option<Screen>, f32), Power(String, Vec<String>, String), Look(Vec<String>), About(Vec<(String, String)>, (f32, f32)), All(Vec<(String, String)>),
    Done(Page, Result<(), String>),
}
struct App {
    page: Page, tx: mpsc::Sender<News>, rx: mpsc::Receiver<News>, busy: Option<&'static str>, note: Option<String>, loaded: Option<Instant>, slid: Instant,
    wifi: (bool, Vec<Net>), join: Option<String>, password: String, reveal: bool, bluetooth: (bool, Vec<Device>), sound: [(f32, bool); 2], screen: Option<Screen>, bright: f32,
    power: (String, Vec<String>, String), walls: Vec<String>, about: (Vec<(String, String)>, (f32, f32)), all: Vec<(String, String)>, search: String,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        if let Ok(d) = std::fs::read("/usr/share/fonts/vernnobile-nunito-fonts/Nunito-SemiBold.otf") {
            fonts.font_data.insert("nunito".into(), Arc::new(FontData::from_owned(d)));
            fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "nunito".into());
        }
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.style_mut(|s| {
            s.text_styles = [(TextStyle::Heading, 25.), (TextStyle::Body, 16.), (TextStyle::Button, 16.), (TextStyle::Monospace, 14.), (TextStyle::Small, 13.)].map(|(t, z)| (t, FontId::proportional(z))).into();
            s.spacing.item_spacing = Vec2::new(10., 8.);
            s.spacing.button_padding = Vec2::new(16., 9.);
            s.spacing.interact_size = Vec2::new(44., 40.); // a finger, not a mouse
            s.spacing.slider_width = 420.;
            s.spacing.slider_rail_height = 12.;
            let v = &mut s.visuals;
            (v.panel_fill, v.window_fill, v.extreme_bg_color) = (BG, BG, SIDE);
            v.override_text_color = Some(FG);
            v.selection.bg_fill = ACC;
            v.slider_trailing_fill = true;
            for (w, fill) in [(&mut v.widgets.inactive, TILE), (&mut v.widgets.hovered, Color32::from_rgb(84, 42, 140)), (&mut v.widgets.active, ACC), (&mut v.widgets.open, TILE)] {
                (w.bg_fill, w.weak_bg_fill, w.corner_radius, w.bg_stroke, w.expansion) = (fill, fill, CornerRadius::same(12), Stroke::NONE, 0.);
            }
        });
        let (tx, rx) = mpsc::channel();
        let wanted = std::env::args().nth(1).unwrap_or_default();
        let page = PAGES.iter().find(|p| p.2.to_lowercase() == wanted).map_or(Page::Wifi, |p| p.0);
        let mut a = App { page, tx, rx, busy: None, note: None, loaded: None, slid: Instant::now(), wifi: (true, vec![]), join: None, password: String::new(), reveal: false, bluetooth: (true, vec![]), sound: [(0., false); 2], screen: None, bright: 0.5, power: Default::default(), walls: vec![], about: Default::default(), all: vec![], search: String::new() };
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
            Page::Look => self.work(ctx, || {
                let home = std::env::var("HOME").unwrap_or_default();
                let mut v: Vec<String> = ["/usr/share/aocsyslabs/wallpaper".to_string(), format!("{home}/Pictures/Wallpapers"), format!("{home}/Gambar")].iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()).map(|e| e.path().to_string_lossy().into_owned()).filter(|p| [".png", ".jpg", ".jpeg", ".webp"].iter().any(|x| p.to_lowercase().ends_with(x)) && !p.ends_with("/masuk.png")).collect();
                v.sort();
                v.dedup_by(|a, b| a.rsplit('/').next() == b.rsplit('/').next());
                News::Look(v)
            }),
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
                News::Screen(s, b) => { self.screen = s; self.bright = b } News::Power(a, b, c) => self.power = (a, b, c), News::Look(v) => self.walls = v, News::About(a, m) => self.about = (a, m), News::All(v) => self.all = v,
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
        ui.label(RichText::new("Wallpaper").color(DIM));
        for p in self.walls.clone() {
            let name = p.rsplit('/').next().unwrap_or(&p).rsplit_once('.').map_or("", |x| x.0).replace(['-', '_'], " ");
            if row(ui, &name, "ketuk untuk pasang", false) { self.change(&ctx, "Memasang wallpaper", move || attempt("plasma-apply-wallpaperimage", &[&p], None)) }
        }
        ui.horizontal_wrapped(|ui| { for (l, k) in [("Warna", "kcm_colors"), ("Ikon", "kcm_icons"), ("Font", "kcm_fonts"), ("Animasi", "kcm_animations"), ("Kursor", "kcm_cursortheme")] { if ui.button(l).clicked() { launch("systemsettings", &[k]) } } });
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

// --- building blocks

fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new().fill(CARD).corner_radius(16).inner_margin(Margin::symmetric(18, 14)).show(ui, |ui| { ui.set_min_width(ui.available_width()); ui.horizontal(body).inner }).inner
}
/// A full-width line that can be tapped anywhere.
fn row(ui: &mut Ui, title: &str, detail: &str, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.), Sense::click());
    if !ui.is_rect_visible(rect) { return false }
    ui.painter().rect_filled(rect, 14., if r.is_pointer_button_down_on() { TILE } else { CARD });
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(18., 0.))).layout(Layout::left_to_right(Align::Center)));
    inner.add(egui::Label::new(RichText::new(title).color(if on { GOOD } else { FG })).selectable(false).truncate());
    inner.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(egui::Label::new(RichText::new(detail).color(DIM).size(14.)).selectable(false).truncate()));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{title} {detail}")));
    r.clicked()
}
fn switch(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.), Sense::click());
    if r.clicked() { *on = !*on }
    let t = ui.ctx().animate_bool(r.id, *on);
    let knob = egui::Rect::from_center_size(egui::pos2(rect.right() - 30., rect.center().y), Vec2::new(52., 30.));
    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, label, FontId::proportional(18.), FG);
    ui.painter().rect_filled(knob, 15., if *on { ACC } else { TILE });
    ui.painter().circle_filled(egui::pos2(egui::lerp(knob.left() + 15.0..=knob.right() - 15., t), knob.center().y), 11., Color32::WHITE);
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
    r.clicked()
}
/// (label, chosen, value) buttons in a card.
fn choice(ui: &mut Ui, label: &str, options: &[(String, bool, String)], set: &mut Option<String>) {
    if options.is_empty() { return }
    card(ui, |ui| ui.vertical(|ui| {
        ui.label(label);
        ui.horizontal_wrapped(|ui| for (l, on, v) in options { if ui.add(egui::Button::new(l).fill(if *on { ACC } else { TILE })).clicked() && !on { *set = Some(v.clone()) } });
    }));
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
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
    fn rest() {
        assert_eq!((parse_volume("Volume: 0.70\n"), parse_volume("Volume: 0.35 [MUTED]")), ((0.7, false), (0.35, true)));
        let s = parse_screen(r#"{"outputs":[{"enabled":false,"name":"X","modes":[]},{"enabled":true,"name":"DSI-1","scale":2,"rotation":1,"currentModeId":"2","modes":[{"id":"1","refreshRate":60.0},{"id":"2","refreshRate":143.99}]}]}"#).unwrap();
        assert_eq!((s.output.as_str(), s.scale, s.modes.len(), s.modes[1].clone()), ("DSI-1", 2., 2, ("2".to_string(), 144, true)));
        assert_eq!(parse_pages("The following modules are available:\nkcm_b  - Zed\nkcm_a - Alpha - x\n"), [("kcm_a".to_string(), "Alpha - x".to_string()), ("kcm_b".to_string(), "Zed".to_string())]);
        assert_eq!(attempt("sh", &["-c", "read a; test \"$a\" = rahasia"], Some("rahasia")), Ok(()));
        assert_eq!(attempt("sh", &["-c", "echo salah >&2; exit 3"], None), Err("salah".into()));
    }
}
