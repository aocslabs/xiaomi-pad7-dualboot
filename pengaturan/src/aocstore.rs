//! AocStore: two catalogues that stay apart. "KDE & Fedora" installs signed Fedora packages through dnf; "Rustyard" installs
//! only through uke-pindai, which fetches into quarantine and checks first. Rustyard programs then run in a cage (`aocstore jalan`).
use eframe::egui::{self, Align, Color32, FontId, Layout, Margin, RichText, Sense, TextureHandle, Ui, Vec2};
use quick_xml::events::Event;
use std::{collections::{BTreeSet, HashMap, HashSet}, env, fs, io::{BufRead, BufReader}, os::unix::{fs::PermissionsExt, process::ExitStatusExt}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::mpsc, time::Duration};
use uke_pengaturan::*;

const RED: Color32 = Color32::from_rgb(255, 107, 139);
const YELLOW: Color32 = Color32::from_rgb(255, 203, 107);
const CATALOGUE: &str = "/usr/share/swcatalog/xml/fedora.xml.gz";
fn home() -> PathBuf { env::var_os("HOME").map(PathBuf::from).unwrap_or_default() }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Source { Kde, Rust }
#[derive(Clone, Default, Debug, PartialEq)]
struct Item { id: String, pkg: String, name: String, summary: String, about: String, icon: String, cats: Vec<String>, facts: String, gui: bool }
impl Item {
    fn matches(&self, q: &str) -> bool { q.split_whitespace().all(|w| [&self.name, &self.summary, &self.pkg, &self.id].iter().any(|f| f.to_lowercase().contains(w))) }
}
/// Names end up as arguments of dnf and file names: nothing but plain package names gets through.
fn plain(s: &str) -> bool { !s.is_empty() && !s.starts_with(['-', '.']) && s.len() < 120 && s.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c)) }

// --- catalogues

/// Desktop programs from Fedora's own AppStream catalogue.
fn parse_fedora(xml: impl BufRead) -> Vec<Item> {
    let mut r = quick_xml::Reader::from_reader(xml);
    let (mut v, mut buf, mut path, mut it, mut text, mut foreign) = (vec![], vec![], Vec::<Vec<u8>>::new(), None::<Item>, String::new(), None::<(usize, bool)>);
    while let Ok(e) = r.read_event_into(&mut buf) {
        match e {
            Event::Eof => break,
            Event::Start(t) => {
                let tag = t.name().as_ref().to_vec();
                let attr = |k: &str| t.try_get_attribute(k).ok().flatten().map(|a| String::from_utf8_lossy(&a.value).into_owned());
                if tag == b"component" { it = attr("type").filter(|x| x == "desktop" || x == "desktop-application").map(|_| Item { gui: true, ..Default::default() }) }
                path.push(tag);
                // Texts come in many languages: take Indonesian where there is one, otherwise the untranslated text.
                if let (None, Some(l)) = (&foreign, attr("xml:lang")) { foreign = Some((path.len(), l == "id")) }
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.unescape().unwrap_or_default()),
            Event::End(_) => {
                let depth = path.len();
                let tag = path.pop().unwrap_or_default();
                let up = path.last().map(Vec::as_slice).unwrap_or_default();
                let lang = foreign;
                if foreign.is_some_and(|f| f.0 == depth) { foreign = None }
                let value = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if let Some(i) = &mut it {
                    let put = |to: &mut String| match lang { Some((_, true)) => *to = value.clone(), None if to.is_empty() => *to = value.clone(), _ => {} };
                    match (up, tag.as_slice()) {
                        (b"component", b"id") => i.id = value.trim_end_matches(".desktop").into(),
                        (b"component", b"pkgname") => i.pkg = value,
                        (b"component", b"name") => put(&mut i.name),
                        (b"component", b"summary") => put(&mut i.summary),
                        (b"component", b"icon") if i.icon.is_empty() || value.ends_with(".png") => i.icon = value,
                        (b"component", b"project_license") => i.facts = value,
                        (b"categories", b"category") => i.cats.push(value),
                        (_, b"p" | b"li") if lang.is_none() && !value.is_empty() => { if !i.about.is_empty() { i.about.push('\n') } if tag == b"li" { i.about.push_str("- ") } i.about.push_str(&value) }
                        (_, b"component") => if let Some(i) = it.take().filter(|i| plain(&i.pkg) && !i.name.is_empty()) { v.push(i) },
                        _ => {}
                    }
                }
                text.clear();
            }
            _ => {}
        }
        buf.clear();
    }
    v.sort_by_key(|i| i.name.to_lowercase());
    v.dedup_by(|a, b| a.pkg == b.pkg && a.name == b.name);
    v
}
/// Unpacking and reading 60 MB of XML takes a moment, so the result is kept until Fedora ships a new catalogue.
fn fedora() -> Vec<Item> {
    let cache = home().join(".cache/aocstore/fedora-1.json");
    let newer = || Some(fs::metadata(&cache).ok()?.modified().ok()? > fs::metadata(CATALOGUE).ok()?.modified().ok()?);
    if newer() == Some(true) {
        if let Some(v) = fs::read(&cache).ok().and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok()) {
            let s = |x: &serde_json::Value, n: usize| x[n].as_str().unwrap_or("").to_string();
            let v: Vec<Item> = v.as_array().into_iter().flatten().map(|x| Item { id: s(x, 0), pkg: s(x, 1), name: s(x, 2), summary: s(x, 3), about: s(x, 4), icon: s(x, 5), cats: s(x, 6).split(';').map(String::from).collect(), facts: s(x, 7), gui: true }).filter(|i| plain(&i.pkg)).collect();
            if !v.is_empty() { return v }
        }
    }
    let Ok(f) = fs::File::open(CATALOGUE) else { return vec![] };
    let v = parse_fedora(BufReader::new(flate2::read::MultiGzDecoder::new(f)));
    let json = serde_json::Value::from(v.iter().map(|i| serde_json::json!([i.id, i.pkg, i.name, i.summary, i.about, i.icon, i.cats.join(";"), i.facts])).collect::<Vec<_>>());
    let _ = fs::create_dir_all(cache.parent().unwrap()).and_then(|_| fs::write(&cache, json.to_string()));
    v
}
fn for_this_tablet(asset: &str) -> bool {
    let a = asset.to_lowercase();
    (a.contains("aarch64") || a.contains("arm64")) && (a.contains("linux") || a.ends_with(".appimage")) && ![".deb", ".rpm", ".sha256", ".sig", ".asc", ".minisig", ".json", ".txt", ".apk"].iter().any(|x| a.ends_with(x))
}
/// Rustyard's catalogue; programs without a build for this tablet are left out and counted.
fn parse_rustyard(json: &str) -> (Vec<Item>, usize) {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let (mut items, mut other) = (vec![], 0);
    for a in v["apps"].as_array().into_iter().flatten() {
        let (m, d) = (&a["manifest"], &a["meta"]);
        let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
        let id = s(&m["id"]);
        if !plain(&id) { continue }
        if !d["assets"].as_array().into_iter().flatten().any(|x| for_this_tablet(x["name"].as_str().unwrap_or(""))) { other += 1; continue }
        let stars = d["stars"].as_u64().unwrap_or(0);
        items.push((stars, Item { pkg: id.clone(), name: s(&m["name"]), summary: s(&d["description"]), about: s(&m["repository"]), icon: String::new(), cats: vec![s(&m["category"])],
            facts: format!("{stars} bintang, versi {}, dirilis {}, lisensi {}", s(&d["latest_version"]), s(&d["released_at"]).get(..10).unwrap_or("tidak diketahui"), s(&d["license"])), gui: m["gui"].as_bool().unwrap_or(false), id }));
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    (items.into_iter().map(|i| i.1).collect(), other)
}

/// What dnf says it would do: (new, upgraded, removed, "12 MiB").
fn parse_plan(t: &str) -> (Vec<String>, Vec<String>, Vec<String>, String) {
    let (mut p, mut part) = ((vec![], vec![], vec![], String::new()), 0);
    for l in t.lines() {
        if !l.starts_with(' ') {
            part = if l.starts_with("Installing") { 1 } else if l.starts_with("Upgrading") || l.starts_with("Downgrading") { 2 } else if l.starts_with("Removing") { 3 } else { 0 };
            if let Some(x) = l.split("Need to download ").nth(1) { p.3 = x.trim_end_matches('.').into() }
            continue
        }
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 4 || w[0] == "replacing" { continue }
        match part { 1 => p.0.push(w[0].into()), 2 => p.1.push(w[0].into()), 3 => p.2.push(w[0].into()), _ => {} }
    }
    p
}
fn parse_upgrades(json: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    v["upgrades"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str().filter(|n| plain(n)).map(String::from)).collect::<BTreeSet<_>>().into_iter().collect()
}
/// (id, programs, newer version)
fn parse_installed(json: &str) -> Vec<(String, Vec<String>, Option<String>)> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    v["items"].as_array().into_iter().flatten().filter_map(|x| Some((x["id"].as_str().filter(|i| plain(i))?.to_string(), x["programs"].as_array().into_iter().flatten().filter_map(|p| p.as_str().filter(|p| plain(p)).map(String::from)).collect(), match &x["update"] { serde_json::Value::Null => None, serde_json::Value::String(s) => Some(s.clone()), o => Some(o["version"].as_str().unwrap_or("baru").into()) }))).collect()
}

// --- the cage for Rustyard programs

const PRIVATE_DIRS: [&str; 22] = [".ssh", ".gnupg", ".aws", ".kube", ".mozilla", ".password-store", ".electrum", ".thunderbird", ".config/mozilla", ".config/google-chrome", ".config/chromium", ".config/BraveSoftware", ".config/vivaldi", ".config/gh", ".config/rclone",
    ".config/kdeconnect", ".local/share/kwalletd", ".local/share/keyrings", ".local/share/TelegramDesktop", ".config/discord", ".var/app", ".cache/mozilla"];
const PRIVATE_FILES: [&str; 5] = [".netrc", ".git-credentials", ".bash_history", ".local/share/fish/fish_history", ".config/kwalletrc"];
/// Places from which a program could start itself again later, outside the cage.
const STARTUP: [&str; 13] = [".bashrc", ".bash_profile", ".profile", ".bashrc.d", ".config/fish", ".config/autostart", ".config/systemd", ".config/environment.d", ".config/plasma-workspace", ".config/hypr", ".local/bin", ".local/share/applications", ".local/share/rustyard"];
fn allowed_file() -> PathBuf { home().join(".config/aocsyslabs/izin-internet") }
fn allowed() -> HashSet<String> { fs::read_to_string(allowed_file()).unwrap_or_default().lines().map(String::from).collect() }
fn allow(id: &str, on: bool) {
    let mut a = allowed();
    if on { a.insert(id.into()); } else { a.remove(id); }
    let mut v: Vec<_> = a.into_iter().collect();
    v.sort();
    let _ = fs::create_dir_all(allowed_file().parent().unwrap()).and_then(|_| fs::write(allowed_file(), v.join("\n") + "\n"));
}
fn cage(home: &Path, runtime: &Path, exists: impl Fn(&Path) -> bool, internet: bool, gui: bool, bus: Option<&Path>, wayland: &str) -> Vec<String> {
    let s = |p: &Path| p.to_string_lossy().into_owned();
    let mut a: Vec<String> = ["--die-with-parent", "--unshare-pid", "--unshare-ipc", "--unshare-uts", "--ro-bind", "/", "/", "--dev-bind", "/dev", "/dev", "--proc", "/proc", "--tmpfs", "/tmp", "--tmpfs", "/run"].map(String::from).into();
    a.extend(["--bind".into(), s(home), s(home)]);
    for p in PRIVATE_DIRS.iter().map(|d| home.join(d)).filter(|p| exists(p)) { a.extend(["--tmpfs".into(), s(&p)]) }
    for p in PRIVATE_FILES.iter().map(|d| home.join(d)).filter(|p| exists(p)) { a.extend(["--ro-bind".into(), "/dev/null".into(), s(&p)]) }
    for p in STARTUP.iter().chain(&[".local/share/aocstore", ".config/aocsyslabs"]).map(|d| home.join(d)).filter(|p| exists(p)) { a.extend(["--ro-bind".into(), s(&p), s(&p)]) }
    if internet { for p in ["/run/systemd/resolve", "/run/NetworkManager"].map(Path::new) { if exists(p) { a.extend(["--ro-bind".into(), s(p), s(p)]) } } } else { a.push("--unshare-net".into()) }
    a.extend(["--unsetenv", "DBUS_SESSION_BUS_ADDRESS", "--unsetenv", "SSH_AUTH_SOCK", "--unsetenv", "DISPLAY"].map(String::from));
    if gui {
        for n in [wayland, "pipewire-0"] { let p = runtime.join(n); if exists(&p) { a.extend(["--ro-bind".into(), s(&p), s(&p)]) } }
        if let Some(b) = bus { let to = runtime.join("bus"); a.extend(["--ro-bind".into(), s(b), s(&to), "--setenv".into(), "DBUS_SESSION_BUS_ADDRESS".into(), format!("unix:path={}", s(&to))]) }
    }
    a
}
/// `aocstore jalan ID PROGRAM [ARGS]`: start an installed Rustyard program inside the cage.
fn run_caged(args: &[String]) -> i32 {
    let [id, program, rest @ ..] = args else { eprintln!("aocstore jalan ID PROGRAM [ARGUMEN]"); return 64 };
    if !plain(id) || !plain(program) { return 64 }
    let (home, runtime) = (home(), PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()));
    let wayland = env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    let gui = runtime.join(&wayland).exists();
    // Only the file chooser and the colour scheme of the desktop may be reached over D-Bus.
    let bus = runtime.join(format!("aocstore-{}.bus", std::process::id()));
    let mut proxy = env::var("DBUS_SESSION_BUS_ADDRESS").ok().filter(|_| gui).and_then(|address| {
        let rule = |i: &str| format!("--call=org.freedesktop.portal.Desktop=org.freedesktop.portal.{i}.*@/org/freedesktop/portal/desktop/*");
        Command::new("xdg-dbus-proxy").arg(address).arg(&bus).args(["--filter", "--talk=org.freedesktop.Notifications"]).args(["FileChooser", "Settings", "Request"].map(rule)).stdin(Stdio::null()).spawn().ok()
    });
    if proxy.is_some() { for _ in 0..50 { if bus.exists() { break } std::thread::sleep(Duration::from_millis(5)) } }
    let args = cage(&home, &runtime, |p| p.exists(), allowed().contains(id), gui, Some(&bus).filter(|b| b.exists()).map(PathBuf::as_path), &wayland);
    let status = Command::new("bwrap").args(args).arg("--").arg(home.join(".local/bin").join(program)).args(rest).status();
    if let Some(p) = &mut proxy { let _ = p.kill(); let _ = p.wait(); }
    let _ = fs::remove_file(bus);
    match status { Ok(s) => s.code().unwrap_or(128 + s.signal().unwrap_or(0)), Err(e) => { eprintln!("aocstore: {e}"); 127 } }
}
/// Every installed Rustyard program gets a caged starter that comes first on PATH, and its menu entry points there.
fn tidy() {
    let (dir, apps) = (home().join(".local/share/aocstore/bin"), home().join(".local/share/applications"));
    let _ = fs::create_dir_all(&dir);
    let list = parse_installed(&out("rustyard", &["list", "--json"]));
    let mut keep = HashSet::new();
    for (id, programs, _) in &list {
        for p in programs {
            let f = dir.join(p);
            let _ = fs::write(&f, format!("#!/bin/sh\nexec aocstore jalan {id} {p} \"$@\"\n")).and_then(|_| fs::set_permissions(&f, fs::Permissions::from_mode(0o755)));
            keep.insert(p.clone());
        }
    }
    for e in fs::read_dir(&dir).into_iter().flatten().flatten() { if !keep.contains(&*e.file_name().to_string_lossy()) { let _ = fs::remove_file(e.path()); } }
    for e in fs::read_dir(apps).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "desktop")) {
        let Ok(t) = fs::read_to_string(e.path()) else { continue };
        let new = caged_entry(&t, &keep, &dir);
        if new != t { let _ = fs::write(e.path(), new); }
    }
}
fn caged_entry(text: &str, programs: &HashSet<String>, dir: &Path) -> String {
    text.split_inclusive('\n').map(|l| {
        let Some(cmd) = l.strip_prefix("Exec=") else { return l.to_string() };
        let (first, rest) = cmd.trim_start_matches('"').split_once(['"', ' ', '\n']).unwrap_or((cmd, ""));
        let name = first.rsplit('/').next().unwrap_or("");
        if !first.contains("/rustyard/") && !first.contains("/.local/bin/") || !programs.contains(name) { return l.to_string() }
        format!("Exec={}{}{}", dir.join(name).display(), if rest.trim().is_empty() { "" } else { " " }, if rest.trim().is_empty() { "\n" } else { rest.trim_start() })
    }).collect()
}

// --- the window

#[derive(Clone, Copy, PartialEq, Debug)]
enum View { Browse, Installed, Updates }
enum News { Kde(Vec<Item>), Rust(Vec<Item>, usize), Packages(HashSet<String>), RustApps(Vec<(String, Vec<String>, Option<String>)>), Upgrades(Vec<String>), Plan(String), Line(String), Done(i32) }
#[derive(Clone, PartialEq, Debug)]
enum Task { Install(String), Remove(String), Upgrade(String), UpgradeAll, RustInstall(String, bool), RustRemove(String), RustUpgrade(String) }
impl Task {
    fn command(&self) -> Vec<String> {
        let v: Vec<&str> = match self {
            Task::Install(p) => vec!["pkexec", "dnf", "-y", "install", p], Task::Remove(p) => vec!["pkexec", "dnf", "-y", "remove", "--no-autoremove", p],
            Task::Upgrade(p) => vec!["pkexec", "dnf", "-y", "upgrade", p], Task::UpgradeAll => vec!["pkexec", "dnf", "-y", "upgrade"],
            Task::RustInstall(i, false) => vec!["uke-pindai", "pasang", i], Task::RustInstall(i, true) => vec!["uke-pindai", "pasang", i, "--yakin"],
            Task::RustRemove(i) => vec!["rustyard", "uninstall", i, "--yes"], Task::RustUpgrade(i) => vec!["uke-pindai", "perbarui", i],
        };
        v.into_iter().map(String::from).collect()
    }
    /// The same question to dnf, answered with "no": shows what would happen.
    fn preview(&self) -> Option<Vec<String>> { let mut c = self.command(); (c[0] == "pkexec").then(|| { c.remove(0); c[1] = "--assumeno".into(); c }) }
}
struct Job { title: String, task: Task, plan: Option<String>, log: Vec<String>, code: Option<i32>, started: bool }
struct Store {
    tx: mpsc::Sender<News>, rx: mpsc::Receiver<News>, source: Source, view: View, cat: usize, search: String, open: Option<(Source, usize)>, job: Option<Job>,
    kde: Vec<Item>, rust: Vec<Item>, hidden: usize, packages: HashSet<String>, rust_apps: Vec<(String, Vec<String>, Option<String>)>, upgrades: Option<Vec<String>>, checking: bool, shown: Vec<usize>, shown_for: Option<(Source, View, usize, String, usize)>, icons: HashMap<String, Option<TextureHandle>>, net: HashSet<String>,
}
const KDE_CATS: [(&str, &str); 11] = [("Semua", ""), ("Buatan KDE", "@kde"), ("Internet", "Network"), ("Grafis", "Graphics"), ("Musik dan video", "AudioVideo"), ("Perkantoran", "Office"), ("Permainan", "Game"), ("Pendidikan", "Education"), ("Pemrograman", "Development"), ("Sistem", "System"), ("Alat", "Utility")];

impl Store {
    fn new(cc: &eframe::CreationContext) -> Self {
        dress(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let s = Store { tx, rx, source: Source::Kde, view: View::Browse, cat: 0, search: String::new(), open: None, job: None, kde: vec![], rust: vec![], hidden: 0, packages: HashSet::new(), rust_apps: vec![], upgrades: None, checking: false, shown: vec![], shown_for: None, icons: HashMap::new(), net: allowed() };
        let mut s = s;
        match env::args().nth(1).as_deref() { Some("rustyard") => s.source = Source::Rust, Some("pembaruan") => s.view = View::Updates, _ => {} }
        s.work(&cc.egui_ctx, || News::Kde(fedora()));
        s.work(&cc.egui_ctx, || {
            let index = home().join(".cache/rustyard/index.json");
            let read = || fs::read_to_string(&index).unwrap_or_default();
            // Any search makes Rustyard fetch its catalogue when there is a newer one.
            let old = fs::metadata(&index).ok().and_then(|m| m.modified().ok()?.elapsed().ok()).is_none_or(|a| a > Duration::from_secs(6 * 3600));
            if old { out("rustyard", &["search", "rustyard", "--json"]); }
            let (v, n) = parse_rustyard(&read());
            News::Rust(v, n)
        });
        s.installed(&cc.egui_ctx);
        s
    }
    fn work(&self, ctx: &egui::Context, job: impl FnOnce() -> News + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || { let _ = tx.send(job()); ctx.request_repaint(); });
    }
    fn installed(&self, ctx: &egui::Context) {
        self.work(ctx, || News::Packages(out("rpm", &["-qa", "--qf", "%{NAME}\\n"]).lines().map(String::from).collect()));
        self.work(ctx, || { tidy(); News::RustApps(parse_installed(&out("rustyard", &["list", "--json"]))) });
    }
    fn check_updates(&mut self, ctx: &egui::Context) {
        self.checking = true;
        self.work(ctx, || News::Upgrades(parse_upgrades(&out("dnf", &["check-upgrade", "--json"]))));
    }
    /// dnf first shows its plan; nothing changes before the second tap. Rustyard goes straight to the scanner.
    fn start(&mut self, ctx: &egui::Context, title: String, task: Task) {
        let preview = task.preview();
        self.job = Some(Job { title, task, plan: None, log: vec![], code: None, started: preview.is_none() });
        match preview { Some(c) => self.work(ctx, move || News::Plan(out("sh", &[&["-c", "LC_ALL=C.UTF-8 exec \"$@\" 2>&1", "sh"][..], &c.iter().map(String::as_str).collect::<Vec<_>>()].concat()))), None => self.go(ctx) }
    }
    fn go(&mut self, ctx: &egui::Context) {
        let Some(j) = &mut self.job else { return };
        (j.started, j.log, j.code) = (true, vec![], None);
        let (c, tx, ctx) = (j.task.command(), self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let child = Command::new("sh").args(["-c", "exec \"$@\" 2>&1", "sh"]).args(&c).env("LC_ALL", "C.UTF-8").env("PYTHONUNBUFFERED", "1").stdin(Stdio::null()).stdout(Stdio::piped()).spawn();
            let code = child.ok().and_then(|mut p| {
                for l in BufReader::new(p.stdout.take()?).split(b'\n').map_while(Result::ok) { let l = String::from_utf8_lossy(&l).rsplit('\r').next().unwrap_or("").trim_end().to_string(); if !l.is_empty() { let _ = tx.send(News::Line(l)); ctx.request_repaint(); } }
                p.wait().ok()?.code()
            });
            let _ = tx.send(News::Done(code.unwrap_or(-1)));
            ctx.request_repaint();
        });
    }
    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(n) = self.rx.try_recv() {
            match n {
                News::Kde(v) => { self.kde = v; self.shown_for = None } News::Rust(v, n) => { (self.rust, self.hidden) = (v, n); self.shown_for = None }
                News::Packages(p) => { self.packages = p; self.shown_for = None } News::RustApps(a) => { self.rust_apps = a; self.shown_for = None } News::Upgrades(u) => { self.upgrades = Some(u); self.checking = false }
                News::Plan(p) => if let Some(j) = &mut self.job { j.plan = Some(p) }, News::Line(l) => if let Some(j) = &mut self.job { j.log.push(l) },
                News::Done(c) => { if let Some(j) = &mut self.job { j.code = Some(c) } self.upgrades = None; self.installed(ctx) }
            }
        }
    }
    fn items(&self, s: Source) -> &[Item] { if s == Source::Kde { &self.kde } else { &self.rust } }
    fn has(&self, s: Source, i: &Item) -> bool { if s == Source::Kde { self.packages.contains(&i.pkg) } else { self.rust_apps.iter().any(|a| a.0 == i.id) } }
    fn cats(&self) -> Vec<(String, String)> {
        if self.source == Source::Kde { return KDE_CATS.map(|(a, b)| (a.to_string(), b.to_string())).into() }
        let c: BTreeSet<&String> = self.rust.iter().flat_map(|i| &i.cats).filter(|c| !c.is_empty()).collect();
        std::iter::once(("Semua".to_string(), String::new())).chain(c.into_iter().map(|c| { let t = c.replace('-', " "); (t[..1].to_uppercase() + &t[1..], c.clone()) })).collect()
    }
    fn filter(&mut self) {
        let key = (self.source, self.view, self.cat, self.search.to_lowercase(), self.packages.len() + self.rust_apps.len());
        if self.shown_for.as_ref() == Some(&key) { return }
        let cat = self.cats().get(self.cat).map(|c| c.1.clone()).unwrap_or_default();
        let fits = |i: &Item| cat.is_empty() || (cat == "@kde" && i.id.starts_with("org.kde.")) || i.cats.contains(&cat);
        self.shown = self.items(self.source).iter().enumerate().filter(|(_, i)| if self.view == View::Installed { self.has(self.source, i) } else { fits(i) } && i.matches(&key.3)).map(|(n, _)| n).collect();
        self.shown_for = Some(key);
    }
    fn icon(&mut self, ui: &mut Ui, i: &Item, size: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let tex = if i.icon.is_empty() { None } else {
            self.icons.entry(i.icon.clone()).or_insert_with(|| {
                let img = ["128x128", "64x64"].iter().find_map(|z| image::open(format!("/usr/share/swcatalog/icons/fedora/{z}/{}", i.icon)).ok())?.to_rgba8();
                Some(ui.ctx().load_texture(&i.icon, egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img), egui::TextureOptions::LINEAR))
            }).clone()
        };
        match tex {
            Some(t) => { ui.painter().image(t.id(), rect, egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)), Color32::WHITE); }
            None => { ui.painter().rect_filled(rect, size * 0.26, ACC); ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, i.name.chars().next().unwrap_or('?').to_uppercase(), FontId::proportional(size * 0.5), Color32::WHITE); }
        }
    }
    fn list(&mut self, ui: &mut Ui) {
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(if self.source == Source::Kde { "Cari di KDE & Fedora" } else { "Cari di Rustyard" }).desired_width(f32::INFINITY).margin(Margin::symmetric(14, 11)));
        self.filter();
        let note = match (self.source, self.items(self.source).is_empty()) {
            (_, true) => "Memuat katalog...".to_string(),
            (Source::Kde, _) => format!("{} aplikasi. Paket resmi Fedora, tanda tangannya diperiksa.", self.shown.len()),
            (Source::Rust, _) => format!("{} aplikasi. Setiap aplikasi dipindai sebelum dipasang. {} lainnya tidak punya versi untuk tablet ini.", self.shown.len(), self.hidden),
        };
        ui.label(RichText::new(note).color(DIM).size(14.));
        let (source, shown) = (self.source, self.shown.clone());
        egui::ScrollArea::vertical().id_salt((source as u8, self.view as u8, self.cat)).auto_shrink(false).show_rows(ui, 72., shown.len(), |ui, range| for n in &shown[range] {
            let item = self.items(source)[*n].clone();
            let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.), Sense::click());
            ui.painter().rect_filled(rect, 14., if r.is_pointer_button_down_on() { TILE } else { CARD });
            let mut u = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(14., 10.))).layout(Layout::left_to_right(Align::Center)));
            self.icon(&mut u, &item, 48.);
            let has = self.has(source, &item);
            u.with_layout(Layout::right_to_left(Align::Center), |u| {
                if has { u.add(egui::Label::new(RichText::new("terpasang").color(GOOD).size(14.)).selectable(false)); }
                u.with_layout(Layout::top_down(Align::Min), |u| { u.add_space(4.); u.spacing_mut().item_spacing.y = 2.; u.add(egui::Label::new(RichText::new(&item.name).size(17.)).selectable(false).truncate()); u.add(egui::Label::new(RichText::new(&item.summary).color(DIM).size(14.)).selectable(false).truncate()); });
            });
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &item.name));
            if r.clicked() { self.open = Some((source, *n)) }
        });
    }
    fn detail(&mut self, ui: &mut Ui, source: Source, n: usize) {
        let ctx = ui.ctx().clone();
        let Some(i) = self.items(source).get(n).cloned() else { self.open = None; return };
        if ui.button("Kembali").clicked() { self.open = None }
        ui.horizontal(|ui| { self.icon(ui, &i, 84.); ui.vertical(|ui| { ui.heading(&i.name); ui.label(RichText::new(&i.summary).color(DIM)); ui.label(RichText::new(if source == Source::Kde { "KDE & Fedora" } else { "Rustyard" }).color(ACC).size(14.)); }); });
        let has = self.has(source, &i);
        ui.horizontal(|ui| match (source, has) {
            (Source::Kde, false) => if main_button(ui, "Pasang") { self.start(&ctx, format!("Pasang {}", i.name), Task::Install(i.pkg.clone())) },
            (Source::Kde, true) => { if main_button(ui, "Buka") { launch("gtk-launch", &[&i.id]) } if ui.button("Hapus").clicked() { self.start(&ctx, format!("Hapus {}", i.name), Task::Remove(i.pkg.clone())) } }
            (Source::Rust, false) => if main_button(ui, "Pindai lalu pasang") { self.start(&ctx, format!("Pasang {}", i.name), Task::RustInstall(i.id.clone(), false)) },
            (Source::Rust, true) => if ui.button("Hapus").clicked() { self.start(&ctx, format!("Hapus {}", i.name), Task::RustRemove(i.id.clone())) },
        });
        if source == Source::Rust {
            card(ui, |ui| ui.vertical(|ui| {
                let mut on = self.net.contains(&i.id);
                if switch(ui, "Izinkan internet", &mut on) { allow(&i.id, on); self.net = allowed() }
                ui.label(RichText::new("Mati sampai Anda menyalakannya. Kunci SSH, data browser, dan dompet sandi selalu disembunyikan dari aplikasi ini.").color(DIM).size(14.));
                if let Some(a) = self.rust_apps.iter().find(|a| a.0 == i.id) { ui.label(RichText::new(format!("Ketik di terminal: {}", a.1.join(", "))).size(14.)); }
            }));
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| { ui.label(&i.about); if !i.facts.is_empty() { ui.label(RichText::new(if source == Source::Kde { format!("Paket {}, lisensi {}", i.pkg, i.facts) } else { i.facts.clone() }).color(DIM).size(14.)); } });
    }
    fn updates(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.upgrades.is_none() && !self.checking { self.check_updates(&ctx) }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.label(RichText::new("KDE & Fedora").size(19.));
            match self.upgrades.clone() {
                None => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label(RichText::new("Mengecek pembaruan").color(DIM)); }); }
                Some(u) => {
                    let set: HashSet<&String> = u.iter().collect();
                    let apps: Vec<Item> = self.kde.iter().filter(|i| set.contains(&i.pkg)).cloned().collect();
                    let mut seen = HashSet::new();
                    for i in apps.iter().filter(|i| seen.insert(&i.pkg)) { if row(ui, &i.name, "Perbarui", false) { self.start(&ctx, format!("Perbarui {}", i.name), Task::Upgrade(i.pkg.clone())) } }
                    if u.is_empty() { ui.label(RichText::new("Semua sudah terbaru.").color(DIM)); } else {
                        card(ui, |ui| ui.vertical(|ui| {
                            ui.label(format!("{} paket sistem punya versi baru", u.len()));
                            ui.label(RichText::new("Versi sistem di tablet ini sengaja dikunci karena sudah diuji. Memperbarui semuanya bisa membuat desktop tidak jalan. Cadangkan dulu data Anda.").color(YELLOW).size(14.));
                            if ui.button("Lihat dan perbarui semua").clicked() { self.start(&ctx, "Perbarui seluruh sistem".into(), Task::UpgradeAll) }
                        }));
                    }
                }
            }
            ui.add_space(12.);
            ui.label(RichText::new("Rustyard").size(19.));
            let newer: Vec<_> = self.rust_apps.iter().filter(|a| a.2.is_some()).cloned().collect();
            for (id, _, v) in &newer { if row(ui, id, &format!("{}, pindai lalu perbarui", v.as_deref().unwrap_or("")), false) { self.start(&ctx, format!("Perbarui {id}"), Task::RustUpgrade(id.clone())) } }
            if newer.is_empty() { ui.label(RichText::new(if self.rust_apps.is_empty() { "Belum ada aplikasi Rustyard yang terpasang." } else { "Semua sudah terbaru." }).color(DIM)); }
        });
    }
    fn job(&mut self, ctx: &egui::Context) {
        let Some(j) = &self.job else { return };
        let (mut close, mut go, mut sure) = (false, false, None);
        egui::Modal::new("kerja".into()).frame(egui::Frame::new().fill(SIDE).corner_radius(20).inner_margin(22)).show(ctx, |ui| {
            ui.set_width((ctx.screen_rect().width() - 80.).min(620.));
            ui.heading(&j.title);
            if !j.started {
                match &j.plan {
                    None => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label("Menghitung perubahan"); }); }
                    Some(t) => {
                        let (new, up, gone, size) = parse_plan(t);
                        let wanted = if let Task::Remove(p) = &j.task { Some(p) } else { None };
                        let extra: Vec<&String> = gone.iter().filter(|g| Some(*g) != wanted).collect();
                        if new.is_empty() && up.is_empty() && gone.is_empty() { ui.label(RichText::new(t.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Tidak ada yang perlu diubah.")).color(YELLOW)); } else {
                            if !new.is_empty() { ui.label(format!("{} paket dipasang{}", new.len(), if size.is_empty() { String::new() } else { format!(", unduhan {size}") })); }
                            if !up.is_empty() { ui.label(RichText::new(format!("{} paket sistem ikut berganti versi: {}", up.len(), short(&up))).color(YELLOW)); }
                            if !extra.is_empty() { ui.label(RichText::new(format!("{} paket lain IKUT TERHAPUS: {}", extra.len(), short(&extra))).color(RED)); }
                            if main_button(ui, if extra.is_empty() && up.is_empty() { "Lanjutkan" } else { "Saya mengerti, lanjutkan" }) { go = true }
                        }
                    }
                }
            } else {
                egui::ScrollArea::vertical().max_height(300.).stick_to_bottom(true).show(ui, |ui| for l in &j.log { ui.label(RichText::new(l).size(14.).color(if l.contains('✗') || l.starts_with("DITOLAK") || l.starts_with("BAHAYA") { RED } else if l.trim_start().starts_with('!') { YELLOW } else if l.contains('✓') { GOOD } else { FG })); });
                match (j.code, &j.task) {
                    (None, _) => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label(if matches!(j.task, Task::RustInstall(..) | Task::RustUpgrade(_)) { "Memindai di karantina. Ini butuh sekitar setengah menit." } else { "Bekerja" }); }); }
                    (Some(0), _) => { ui.label(RichText::new("Selesai").color(GOOD).size(18.)); }
                    (Some(1), Task::RustInstall(id, false)) => { ui.label(RichText::new("Ada peringatan. Baca dulu sebelum memutuskan.").color(YELLOW)); if ui.button("Tetap pasang").clicked() { sure = Some(Task::RustInstall(id.clone(), true)) } }
                    (Some(2), Task::RustInstall(..) | Task::RustUpgrade(_)) => { ui.label(RichText::new("Ditolak pemindai. Tidak ada yang dipasang.").color(RED)); }
                    (Some(126 | 127), _) => { ui.label(RichText::new("Dibatalkan: izin admin tidak diberikan.").color(YELLOW)); }
                    (Some(c), _) => { ui.label(RichText::new(format!("Gagal (kode {c}).")).color(RED)); }
                }
            }
            // While something is being changed the window stays; closing it would not stop the work.
            if (!j.started || j.code.is_some()) && ui.button("Tutup").clicked() { close = true }
        });
        if close { self.job = None } else if go { self.go(ctx) } else if let Some(t) = sure { if let Some(j) = &mut self.job { j.task = t } self.go(ctx) }
    }
}
fn short<T: AsRef<str>>(v: &[T]) -> String { let mut s = v.iter().take(12).map(AsRef::as_ref).collect::<Vec<_>>().join(", "); if v.len() > 12 { s += &format!(", dan {} lagi", v.len() - 12) } s }
fn main_button(ui: &mut Ui, label: &str) -> bool { ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(ACC)).clicked() }

impl eframe::App for Store {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        egui::SidePanel::left("menu").exact_width(224.).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(SIDE).inner_margin(10)).show(ctx, |ui| {
            let entry = |ui: &mut Ui, label: &str, on: bool, tall: f32| {
                let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall), Sense::click());
                if on { ui.painter().rect_filled(rect, 13., ACC); } else if tall > 45. { ui.painter().rect_filled(rect, 13., CARD); }
                ui.painter().text(rect.left_center() + Vec2::new(16., 0.), egui::Align2::LEFT_CENTER, label, FontId::proportional(if tall > 45. { 17. } else { 15.5 }), Color32::WHITE);
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
                r.clicked()
            };
            let mut go = None;
            if entry(ui, "KDE & Fedora", self.source == Source::Kde && self.view != View::Updates, 50.) { go = Some((Source::Kde, View::Browse)) }
            if entry(ui, "Rustyard", self.source == Source::Rust && self.view != View::Updates, 50.) { go = Some((Source::Rust, View::Browse)) }
            if entry(ui, "Pembaruan", self.view == View::Updates, 50.) { go = Some((self.source, View::Updates)) }
            if let Some((s, v)) = go { if s != self.source { self.cat = 0; self.search.clear() } (self.source, self.view, self.open) = (s, v, None) }
            ui.add_space(6.);
            if self.view != View::Updates {
                if entry(ui, "Terpasang", self.view == View::Installed, 40.) { (self.view, self.open) = (View::Installed, None) }
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| for (n, (label, _)) in self.cats().iter().enumerate() { if entry(ui, label, self.view == View::Browse && self.cat == n, 40.) { (self.view, self.cat, self.open) = (View::Browse, n, None) } });
            }
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(22, 16))).show(ctx, |ui| match (self.view, self.open) {
            (View::Updates, _) => self.updates(ui), (_, Some((s, n))) => self.detail(ui, s, n), _ => self.list(ui),
        });
        self.job(ctx);
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) { Some("jalan") => std::process::exit(run_caged(&args[1..])), Some("rapikan") => return tidy(), _ => {} }
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_app_id("aocstore").with_title("AocStore").with_inner_size([1080., 740.]).with_min_inner_size([620., 420.]), ..Default::default() };
    if let Err(e) = eframe::run_native("aocstore", options, Box::new(|cc| Ok(Box::new(Store::new(cc))))) { eprintln!("aocstore: {e}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fedora_catalogue() {
        let x = r#"<components><component type="desktop"><id>org.kde.kate.desktop</id><pkgname>kate</pkgname><name>Kate</name><name xml:lang="de">Kate-de</name><summary>Text editor</summary><summary xml:lang="id">Penyunting teks</summary>
            <description><p>First &amp; best</p><ul><li>fast</li></ul><p xml:lang="de">Nein</p></description><description xml:lang="fr"><p>Non</p></description><icon type="cached">kate.png</icon><categories><category>Utility</category></categories><project_license>GPL</project_license></component>
            <component type="addon"><id>x</id><pkgname>y</pkgname><name>Z</name></component><component type="desktop"><id>b</id><pkgname>--evil</pkgname><name>B</name></component></components>"#;
        let v = parse_fedora(x.as_bytes());
        assert_eq!(v, [Item { id: "org.kde.kate".into(), pkg: "kate".into(), name: "Kate".into(), summary: "Penyunting teks".into(), about: "First & best\n- fast".into(), icon: "kate.png".into(), cats: vec!["Utility".into()], facts: "GPL".into(), gui: true }]);
    }
    #[test]
    fn rustyard_catalogue() {
        let j = r#"{"apps":[{"manifest":{"id":"a","name":"A","category":"cli"},"meta":{"stars":5,"assets":[{"name":"a-aarch64-unknown-linux-musl.tar.gz"}]}},{"manifest":{"id":"b","name":"B"},"meta":{"stars":9,"assets":[{"name":"b-aarch64-apple-darwin.zip"},{"name":"b_arm64.deb"}]}},{"manifest":{"id":"../x"},"meta":{}}]}"#;
        let (v, other) = parse_rustyard(j);
        assert_eq!((v.len(), v[0].id.as_str(), other), (1, "a", 1));
        assert_eq!(parse_installed(r#"{"items":[{"id":"a","programs":["a","../b"],"update":null},{"id":"c","programs":["c"],"update":"v2"}]}"#), [("a".into(), vec!["a".into()], None), ("c".into(), vec!["c".into()], Some("v2".into()))]);
    }
    #[test]
    fn dnf_plan() {
        let t = "Package   Arch  Version  Repository  Size\nInstalling:\n kcalc  aarch64 0:26 rawhide 2 MiB\nInstalling dependencies:\n gmp  aarch64 0:6 rawhide 1 MiB\nUpgrading:\n qt6  aarch64 0:6.9 rawhide 9 MiB\n   replacing qt6 aarch64 0:6.8 rawhide 9 MiB\nRemoving dependent packages:\n dolphin aarch64 0:26 rawhide 16 MiB\n\nTransaction Summary:\n Installing: 2 packages\n\nTotal size of inbound packages is 4 MiB. Need to download 4 MiB.\n";
        assert_eq!(parse_plan(t), (vec!["kcalc".into(), "gmp".into()], vec!["qt6".into()], vec!["dolphin".into()], "4 MiB".into()));
        assert_eq!(parse_upgrades(r#"{"upgrades":[{"name":"b"},{"name":"a"},{"name":"b"},{"name":"-x"}]}"#), ["a", "b"]);
        assert_eq!(Task::Remove("x".into()).preview().unwrap(), ["dnf", "--assumeno", "remove", "--no-autoremove", "x"]);
        assert!(Task::RustInstall("x".into(), false).preview().is_none() && Task::RustInstall("x".into(), false).command()[0] == "uke-pindai" && Task::RustUpgrade("x".into()).command()[0] == "uke-pindai");
    }
    #[test]
    fn cage_rules() {
        let (h, r) = (Path::new("/home/u"), Path::new("/run/user/1"));
        let a = cage(h, r, |_| true, false, false, None, "w").join(" ");
        assert!(a.contains("--unshare-net") && a.contains("--tmpfs /home/u/.ssh") && a.contains("--ro-bind /home/u/.config/autostart /home/u/.config/autostart") && a.contains("--ro-bind /dev/null /home/u/.netrc"));
        assert!(a.find("--bind /home/u /home/u").unwrap() < a.find("--tmpfs /home/u/.ssh").unwrap(), "hiding must come after the home is bound");
        assert!(!cage(h, r, |_| true, true, true, None, "w").join(" ").contains("--unshare-net"));
        let e = caged_entry("[Desktop Entry]\nExec=/home/u/.local/bin/zed %U\nExec=/usr/bin/zed\nName=Z\n", &HashSet::from(["zed".to_string()]), Path::new("/home/u/.local/share/aocstore/bin"));
        assert_eq!(e, "[Desktop Entry]\nExec=/home/u/.local/share/aocstore/bin/zed %U\nExec=/usr/bin/zed\nName=Z\n");
        assert!(plain("gtk3-devel.x") && !plain("-y") && !plain("a b") && !plain("a/b") && !plain(""));
    }
}
