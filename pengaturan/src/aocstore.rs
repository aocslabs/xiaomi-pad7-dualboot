//! AocStore: two catalogues that stay apart. "KDE & Fedora" installs signed Fedora packages through dnf; "Rustyard" installs
//! only through uke-pindai, which fetches into quarantine and checks first. Rustyard programs then run in a cage (`aocstore jalan`).
use eframe::egui::{self, Color32, FontId, Margin, RichText, Sense, Ui, Vec2};
use quick_xml::events::Event;
use std::{collections::{BTreeSet, HashMap, HashSet}, env, fs, io::{BufRead, BufReader}, os::unix::{fs::PermissionsExt, process::ExitStatusExt}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{mpsc, Arc}, time::{Duration, Instant}};
use uke_pengaturan::{bahasa::{self, fill, t}, *};

const RED: Color32 = Color32::from_rgb(255, 107, 139);
const YELLOW: Color32 = Color32::from_rgb(255, 203, 107);
const CATALOGUE: &str = "/usr/share/swcatalog/xml/fedora.xml.gz";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Source { Kde, Rust }
#[derive(Clone, Default, Debug, PartialEq)]
struct Item { id: String, pkg: String, name: String, summary: String, about: String, icon: String, cats: Vec<String>, facts: String, gui: bool, shots: Vec<String>, hay: String }
impl Item {
    fn ready(mut self) -> Arc<Item> { self.hay = format!("{}\n{}\n{}\n{}", self.name, self.pkg, self.id, self.summary).to_lowercase(); Arc::new(self) }
    fn matches(&self, q: &str) -> bool { q.split_whitespace().all(|w| self.hay.contains(w)) }
}
/// Names end up as arguments of dnf and file names: nothing but plain package names gets through.
fn plain(s: &str) -> bool { !s.is_empty() && !s.starts_with(['-', '.']) && s.len() < 120 && s.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c)) }

// --- catalogues

/// Desktop programs from Fedora's own AppStream catalogue.
fn parse_fedora(xml: impl BufRead) -> Vec<Item> {
    let mut r = quick_xml::Reader::from_reader(xml);
    let (mut v, mut buf, mut path, mut it, mut text, mut foreign) = (vec![], vec![], Vec::<Vec<u8>>::new(), None::<Item>, String::new(), None::<(usize, bool)>);
    let mut shot = (String::new(), 0u32);
    while let Ok(e) = r.read_event_into(&mut buf) {
        match e {
            Event::Eof => break,
            Event::Start(t) => {
                let tag = t.name().as_ref().to_vec();
                let attr = |k: &str| t.try_get_attribute(k).ok().flatten().map(|a| String::from_utf8_lossy(&a.value).into_owned());
                if tag == b"component" { it = attr("type").filter(|x| x == "desktop" || x == "desktop-application").map(|_| Item { gui: true, ..Default::default() }) }
                if tag == b"image" { shot = (attr("type").unwrap_or_default(), attr("width").and_then(|w| w.parse().ok()).unwrap_or(0)) }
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
                        (b"screenshot", b"image") if shot.1 >= 500 && shot.1 <= 800 => if i.shots.len() < 8 { i.shots.push(value.replacen("http://", "https://", 1)) },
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
    let cache = home().join(".cache/aocstore/fedora-2.json");
    let newer = || Some(fs::metadata(&cache).ok()?.modified().ok()? > fs::metadata(CATALOGUE).ok()?.modified().ok()?);
    if newer() == Some(true) {
        if let Some(v) = fs::read(&cache).ok().and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok()) {
            let s = |x: &serde_json::Value, n: usize| x[n].as_str().unwrap_or("").to_string();
            let v: Vec<Item> = v.as_array().into_iter().flatten().map(|x| Item { id: s(x, 0), pkg: s(x, 1), name: s(x, 2), summary: s(x, 3), about: s(x, 4), icon: s(x, 5), cats: s(x, 6).split(';').map(String::from).collect(), facts: s(x, 7), gui: true, shots: s(x, 8).split_whitespace().map(String::from).collect(), ..Default::default() }).filter(|i| plain(&i.pkg)).collect();
            if !v.is_empty() { return v }
        }
    }
    let Ok(f) = fs::File::open(CATALOGUE) else { return vec![] };
    let v = parse_fedora(BufReader::new(flate2::read::MultiGzDecoder::new(f)));
    let json = serde_json::Value::from(v.iter().map(|i| serde_json::json!([i.id, i.pkg, i.name, i.summary, i.about, i.icon, i.cats.join(";"), i.facts, i.shots.join(" ")])).collect::<Vec<_>>());
    let _ = fs::create_dir_all(cache.parent().unwrap()).and_then(|_| fs::write(&cache, json.to_string()));
    v
}
fn for_this_tablet(asset: &str) -> bool {
    let a = asset.to_lowercase();
    (a.contains("aarch64") || a.contains("arm64")) && (a.contains("linux") || a.ends_with(".appimage")) && ![".deb", ".rpm", ".sha256", ".sig", ".asc", ".minisig", ".json", ".txt", ".apk"].iter().any(|x| a.ends_with(x))
}
/// Rustyard installs and starts every release on a real Linux ARM64 machine. Having a file for it is not enough: some need a library or never start.
fn proven(meta: &serde_json::Value) -> bool {
    meta["tested"].as_array().into_iter().flatten().any(|t| t["platform"]["os"] == "linux" && t["platform"]["arch"] == "aarch64" && t["outcome"] == "starts")
}
/// The program's own picture, or that of the people behind it. Only plain https addresses.
fn logo(m: &serde_json::Value, d: &serde_json::Value) -> String {
    let given = [&m["icon"], &d["icon"]].iter().find_map(|i| i.as_str().filter(|u| u.starts_with("https://") && u.len() < 300 && !u.contains(['"', '\\', ' ', '\n'])).map(String::from));
    given.or_else(|| d["owner_id"].as_u64().map(|o| format!("https://avatars.githubusercontent.com/u/{o}?s=128&v=4"))).unwrap_or_default()
}
/// Rustyard's catalogue; what is not proven to run on this tablet is left out and counted.
fn parse_rustyard(json: &str) -> (Vec<Item>, usize) {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let (mut items, mut other) = (vec![], 0);
    for a in v["apps"].as_array().into_iter().flatten() {
        let (m, d) = (&a["manifest"], &a["meta"]);
        let s = |x: &serde_json::Value| x.as_str().unwrap_or("").to_string();
        let id = s(&m["id"]);
        if !plain(&id) { continue }
        if !proven(d) || !d["assets"].as_array().into_iter().flatten().any(|x| for_this_tablet(x["name"].as_str().unwrap_or(""))) { other += 1; continue }
        let stars = d["stars"].as_u64().unwrap_or(0);
        items.push((stars, Item { pkg: id.clone(), name: s(&m["name"]), summary: s(&d["description"]), about: s(&m["repository"]), icon: logo(m, d), cats: vec![s(&m["category"])],
            facts: fill(t("{} bintang, versi {}, dirilis {}, lisensi {}"), &[&stars, &s(&d["latest_version"]), &s(&d["released_at"]).get(..10).unwrap_or(t("tidak diketahui")), &s(&d["license"])]), gui: m["gui"].as_bool().unwrap_or(false), id, ..Default::default() }));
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

const PRIVATE_DIRS: [&str; 26] = [".claude", ".codex", ".gemini", ".config/github-copilot", ".ssh", ".gnupg", ".aws", ".kube", ".mozilla", ".password-store", ".electrum", ".thunderbird", ".config/mozilla", ".config/google-chrome", ".config/chromium", ".config/BraveSoftware", ".config/vivaldi", ".config/gh", ".config/rclone",
    ".config/kdeconnect", ".local/share/kwalletd", ".local/share/keyrings", ".local/share/TelegramDesktop", ".config/discord", ".var/app", ".cache/mozilla"];
const PRIVATE_FILES: [&str; 8] = [".claude.json", ".python_history", ".node_repl_history", ".netrc", ".git-credentials", ".bash_history", ".local/share/fish/fish_history", ".config/kwalletrc"];
/// Places from which a program could start itself again later, outside the cage.
const STARTUP: [&str; 14] = [".local/share/claude", ".bashrc", ".bash_profile", ".profile", ".bashrc.d", ".config/fish", ".config/autostart", ".config/systemd", ".config/environment.d", ".config/plasma-workspace", ".config/hypr", ".local/bin", ".local/share/applications", ".local/share/rustyard"];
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
/// Apps whose toolkit takes only a mouse on Wayland (GPUI: rokartur/rscode#22). Through XWayland a finger becomes a mouse.
const TOUCH_VIA_X11: [&str; 1] = ["rscode"];
/// Written by `aocstore rapikan` from uke-sentuh's verdict, one app id per line.
fn needs_x11(home: &Path, id: &str) -> bool { fs::read_to_string(home.join(".local/share/aocstore/x11")).unwrap_or_default().lines().any(|l| l == id) }
/// The X server to use: the desktop's own, or one started for this app alone (Hyprland's light mode has none, to save RAM).
fn x_server() -> Option<(String, Option<std::process::Child>)> {
    if let Ok(d) = env::var("DISPLAY") { if Path::new(&format!("/tmp/.X11-unix/X{}", d.trim_start_matches(':'))).exists() { return Some((d, None)) } }
    let n = (10..40).find(|n| !Path::new(&format!("/tmp/.X11-unix/X{n}")).exists())?;
    let child = Command::new("xwayland-satellite").arg(format!(":{n}")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?;
    for _ in 0..300 { if Path::new(&format!("/tmp/.X11-unix/X{n}")).exists() { return Some((format!(":{n}"), Some(child))) } std::thread::sleep(Duration::from_millis(10)) }
    let mut child = child; let _ = child.kill(); None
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
    let mut args = args;
    let mut satellite = None;
    if gui && (TOUCH_VIA_X11.contains(&id.as_str()) || needs_x11(&home, id)) {
        if let Some((display, child)) = x_server() {
            let socket = format!("/tmp/.X11-unix/X{}", display.trim_start_matches(':'));
            args.extend(["--ro-bind".into(), socket.clone(), socket, "--setenv".into(), "DISPLAY".into(), display, "--unsetenv".into(), "WAYLAND_DISPLAY".into()]);
            if let Ok(auth) = env::var("XAUTHORITY") { if Path::new(&auth).exists() { args.extend(["--ro-bind".into(), auth.clone(), auth]) } }
            satellite = child;
        }
    }
    let Some(file) = program_file(&home, id, program) else { eprintln!("aocstore: {program} tidak ada"); return 127 };
    let status = Command::new("bwrap").args(args).arg("--").arg(file).args(rest).status();
    if let Some(c) = &mut satellite { let _ = c.kill(); let _ = c.wait(); }
    if let Some(p) = &mut proxy { let _ = p.kill(); let _ = p.wait(); }
    let _ = fs::remove_file(bus);
    match status { Ok(s) => s.code().unwrap_or(128 + s.signal().unwrap_or(0)), Err(e) => { eprintln!("aocstore: {e}"); 127 } }
}
fn is_appimage(p: &Path) -> bool { use std::io::Read; let mut h = [0u8; 10]; fs::File::open(p).and_then(|mut f| f.read_exact(&mut h)).is_ok() && &h[..4] == b"\x7fELF" && &h[8..10] == b"AI" }
fn appimage(home: &Path, id: &str) -> Option<PathBuf> { fs::read_dir(home.join(".local/share/rustyard/apps").join(id)).ok()?.flatten().map(|e| e.path()).find(|p| p.is_file() && is_appimage(p)) }
/// Where a program really is. AppImages cannot mount themselves in the cage, so their unpacked copy is started.
fn program_file(home: &Path, id: &str, program: &str) -> Option<PathBuf> {
    if appimage(home, id).is_some() { return Some(home.join(".local/share/aocstore/isi").join(id).join("AppRun")).filter(|p| p.exists()) }
    Some(home.join(".local/bin").join(program)).filter(|p| p.exists())
}
/// Unpack an AppImage once per version, inside the cage and without internet.
fn unpack(home: &Path, id: &str, image: &Path) {
    let (to, part) = (home.join(".local/share/aocstore/isi").join(id), home.join(".cache/aocstore").join(format!("buka-{id}")));
    let when = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    if to.join("AppRun").exists() && when(&to) >= when(image) { return }
    let _ = fs::remove_dir_all(&part);
    let _ = fs::create_dir_all(&part);
    let args = cage(home, Path::new("/nonexistent"), |p| p.exists(), false, false, None, "");
    let done = Command::new("bwrap").args(args).args(["--chdir", &part.to_string_lossy(), "--"]).arg(image).arg("--appimage-extract").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    if done.is_ok_and(|s| s.success()) && part.join("squashfs-root/AppRun").exists() {
        let _ = fs::remove_dir_all(&to);
        let _ = fs::create_dir_all(to.parent().unwrap()).and_then(|_| fs::rename(part.join("squashfs-root"), &to)).and_then(|_| fs::File::open(&to)?.set_modified(std::time::SystemTime::now()));
    }
    let _ = fs::remove_dir_all(part);
}
/// What to offer these programs for in the file manager.
const OPENS: [(&str, &str); 2] = [("pdfcraft", "application/pdf;"), ("rscode", "text/plain;inode/directory;application/json;text/x-python;text/x-csrc;text/x-c++src;text/rust;")];
/// Every installed Rustyard program gets a caged starter that comes first on PATH, and its menu entry points there.
fn tidy() {
    let (dir, apps) = (home().join(".local/share/aocstore/bin"), home().join(".local/share/applications"));
    let _ = fs::create_dir_all(&dir);
    let list = parse_installed(&out("rustyard", &["list", "--json"]));
    let mut keep = HashSet::new();
    let logos: HashMap<String, String> = parse_rustyard(&fs::read_to_string(home().join(".cache/rustyard/index.json")).unwrap_or_default()).0.into_iter().map(|i| (i.id, i.icon)).collect();
    for (id, programs, _) in &list {
        let image = appimage(&home(), id);
        if let Some(i) = &image { unpack(&home(), id, i) }
        for p in programs.iter().chain(if programs.is_empty() && image.is_some() { Some(id) } else { None }) {
            let f = dir.join(p);
            let _ = fs::write(&f, format!("#!/bin/sh\nexec aocstore jalan {id} {p} \"$@\"\n")).and_then(|_| fs::set_permissions(&f, fs::Permissions::from_mode(0o755)));
            keep.insert(p.clone());
        }
    }
    // which caged apps get XWayland: their toolkit, as uke-sentuh sees it (GPUI, GLFW)
    let x11: Vec<String> = list.iter().map(|a| &a.0).filter(|id| {
        let folder = if appimage(&home(), id).is_some() { home().join(".local/share/aocstore/isi").join(id.as_str()) } else { home().join(".local/share/rustyard/apps").join(id.as_str()) };
        out("uke-sentuh", &["jenis", &folder.to_string_lossy()]).split('\t').nth(1) == Some("x11")
    }).cloned().collect();
    let _ = fs::write(home().join(".local/share/aocstore/x11"), x11.join("\n"));
    for e in fs::read_dir(home().join(".local/share/aocstore/isi")).into_iter().flatten().flatten() { if !list.iter().any(|a| *a.0 == *e.file_name().to_string_lossy()) { let _ = fs::remove_dir_all(e.path()); } }
    for e in fs::read_dir(&dir).into_iter().flatten().flatten() { if !keep.contains(&*e.file_name().to_string_lossy()) { let _ = fs::remove_file(e.path()); } }
    for e in fs::read_dir(apps).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "desktop")) {
        let Ok(t) = fs::read_to_string(e.path()) else { continue };
        let mut new = caged_entry(&t, &keep, &dir);
        // An entry of Rustyard whose program is not known by name must not start outside the cage either.
        if let Some(id) = list.iter().map(|a| &a.0).find(|id| e.file_name().to_string_lossy() == format!("rustyard-{id}.desktop")) {
            let starter = list.iter().find(|a| a.0 == *id).and_then(|a| a.1.first()).unwrap_or(id);
            new = new.lines().map(|l| if l.starts_with("Exec=") && l.contains("/.local/share/rustyard/") { format!("Exec={}", dir.join(starter).display()) } else if l.starts_with("TryExec=") { String::new() } else { l.into() }).collect::<Vec<String>>().join("\n") + "\n";
        }
        // Rustyard writes neither a picture nor the kinds of files a program opens.
        if let Some(id) = list.iter().map(|a| &a.0).find(|id| e.file_name().to_string_lossy() == format!("rustyard-{id}.desktop")) {
            let picture = logos.get(id).map(|u| cached(u)).filter(|p| p.exists());
            if let Some(p) = picture { if !new.contains("\nIcon=") { new = new.trim_end().to_string() + &format!("\nIcon={}\n", p.display()) } }
            if let Some((_, kinds)) = OPENS.iter().find(|o| o.0 == id) { if !new.contains("\nMimeType=") { new = new.lines().map(|l| if l.starts_with("Exec=") && !l.contains('%') { format!("{l} %f") } else { l.into() }).collect::<Vec<String>>().join("\n") + &format!("\nMimeType={kinds}\n") } }
        }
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
enum News { Kde(Vec<Arc<Item>>), Rust(Vec<Arc<Item>>, usize), Packages(HashSet<String>), RustApps(Vec<(String, Vec<String>, Option<String>)>), Upgrades(Vec<String>), Plan(String), Line(String), Done(i32), Shots(String, Vec<String>) }
#[derive(Clone, PartialEq, Debug)]
enum Task { Install(String), Remove(String), RemoveOnly(String), Upgrade(String), UpgradeAll, RustInstall(String, bool), RustRemove(String), RustUpgrade(String) }
impl Task {
    fn command(&self) -> Vec<String> {
        let v: Vec<&str> = match self {
            Task::Install(p) => vec!["pkexec", "dnf", "-y", "install", p], Task::Remove(p) => vec!["pkexec", "dnf", "-y", "remove", "--no-autoremove", p], Task::RemoveOnly(p) => vec!["pkexec", "rpm", "-e", "--nodeps", p],
            Task::Upgrade(p) => vec!["pkexec", "dnf", "-y", "upgrade", p], Task::UpgradeAll => vec!["pkexec", "dnf", "-y", "upgrade"],
            Task::RustInstall(i, false) => vec!["uke-pindai", "pasang", i], Task::RustInstall(i, true) => vec!["uke-pindai", "pasang", i, "--yakin"],
            Task::RustRemove(i) => vec!["rustyard", "uninstall", i, "--yes"], Task::RustUpgrade(i) => vec!["uke-pindai", "perbarui", i],
        };
        v.into_iter().map(String::from).collect()
    }
    /// The same question to dnf, answered with "no": shows what would happen.
    fn preview(&self) -> Option<Vec<String>> { let mut c = self.command(); (c[0] == "pkexec").then(|| { c.remove(0); c[1] = "--assumeno".into(); c }) }
}
/// Pictures in a project's README, without badges. Only from GitHub itself: opening a page must not tell strangers who looks.
fn readme_shots(text: &str, repo: &str) -> Vec<String> {
    let raw = format!("https://raw.githubusercontent.com/{repo}/HEAD/");
    let mut v: Vec<String> = vec![];
    for part in text.split("](").skip(1).map(|p| p.split([')', ' ', '\n']).next().unwrap_or("")).chain(text.split("src=").skip(1).map(|p| p.trim_start_matches(['"', '\'']).split(['"', '\'', ' ', '>', '\n']).next().unwrap_or(""))) {
        let plain = part.split(['?', '#']).next().unwrap_or("").to_lowercase();
        let asset = part.starts_with("https://github.com/user-attachments/assets/") || part.starts_with("https://user-images.githubusercontent.com/");
        if !asset && ![".png", ".jpg", ".jpeg", ".webp"].iter().any(|x| plain.ends_with(x)) || ["badge", "shield", "logo", "icon", "sponsor", "avatar", "banner"].iter().any(|x| plain.contains(x)) || part.contains(['\\', '<', '"']) { continue }
        let url = if part.starts_with(&format!("https://github.com/{repo}/")) && !asset { part.replacen("https://github.com/", "https://raw.githubusercontent.com/", 1).replacen("/blob/", "/", 1).replacen("/raw/", "/", 1) }
            else if part.starts_with("https://") { part.to_string() } else if part.contains("://") { continue } else { raw.clone() + part.trim_start_matches("./").trim_start_matches('/') };
        if ["https://raw.githubusercontent.com/", "https://user-images.githubusercontent.com/", "https://github.com/user-attachments/assets/"].iter().any(|h| url.starts_with(h)) && !v.contains(&url) { v.push(url) }
        if v.len() == 8 { break }
    }
    v
}
/// "https://github.com/a/b" -> "a/b"
fn github(url: &str) -> Option<String> {
    let r = url.strip_prefix("https://github.com/")?.trim_end_matches('/').trim_end_matches(".git");
    (r.split('/').count() == 2 && r.split('/').all(plain)).then(|| r.to_string())
}

struct Job { title: String, task: Task, plan: Option<String>, log: Vec<String>, code: Option<i32>, started: bool }
struct Store {
    tx: mpsc::Sender<News>, rx: mpsc::Receiver<News>, source: Source, view: View, cat: usize, search: String, open: Option<(Source, usize)>, job: Option<Job>,
    kde: Vec<Arc<Item>>, rust: Vec<Arc<Item>>, hidden: usize, packages: HashSet<String>, rust_apps: Vec<(String, Vec<String>, Option<String>)>, upgrades: Option<Vec<String>>, checking: bool, shown: Arc<Vec<usize>>, shown_for: Option<(Source, View, usize, String, usize)>, pics: Pictures, hand: Hand, net: HashSet<String>, trial: Option<Trial>, shots: HashMap<String, Vec<String>>, wanted: Option<String>,
}
const KDE_CATS: [(&str, &str); 11] = [("Semua", ""), ("Buatan KDE", "@kde"), ("Internet", "Network"), ("Grafis", "Graphics"), ("Musik dan video", "AudioVideo"), ("Perkantoran", "Office"), ("Permainan", "Game"), ("Pendidikan", "Education"), ("Pemrograman", "Development"), ("Sistem", "System"), ("Alat", "Utility")];

impl Store {
    fn new(cc: &eframe::CreationContext) -> Self {
        dress(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let s = Store { tx, rx, source: Source::Kde, view: View::Browse, cat: 0, search: String::new(), open: None, job: None, kde: vec![], rust: vec![], hidden: 0, packages: HashSet::new(), rust_apps: vec![], upgrades: None, checking: false, shown: Default::default(), shown_for: None, pics: Pictures::new(&cc.egui_ctx), hand: Hand::default(), net: allowed(), trial: env::var_os("AOC_UJI").map(|_| Trial::default()), shots: HashMap::new(), wanted: None };
        let mut s = s;
        match env::args().nth(1).as_deref() { Some("rustyard") => s.source = Source::Rust, Some("pembaruan") => s.view = View::Updates, Some(a) if a.starts_with("aplikasi:") => s.wanted = Some(a[9..].to_string()), _ => {} }
        s.work(&cc.egui_ctx, || News::Kde(fedora().into_iter().map(Item::ready).collect()));
        s.work(&cc.egui_ctx, || {
            let index = home().join(".cache/rustyard/index.json");
            let read = || fs::read_to_string(&index).unwrap_or_default();
            let old = fs::metadata(&index).ok().and_then(|m| m.modified().ok()?.elapsed().ok()).is_none_or(|a| a > Duration::from_secs(6 * 3600));
            if old { out("rustyard", &["sync"]); }
            let (v, n) = parse_rustyard(&read());
            News::Rust(v.into_iter().map(Item::ready).collect(), n)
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
        self.work(ctx, || { out("rustyard", &["sync"]); News::RustApps(parse_installed(&out("rustyard", &["list", "--json"]))) });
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
        self.pics.poll(ctx);
        // `aocstore aplikasi:ID` opens the page of one program, once its catalogue is there.
        if let Some(w) = &self.wanted {
            let hit = [Source::Rust, Source::Kde].into_iter().find_map(|s| self.items(s).iter().position(|i| i.id == *w || i.pkg == *w).map(|n| (s, n)));
            if let Some((s, n)) = hit { (self.source, self.open, self.wanted) = (s, Some((s, n)), None) }
        }
        while let Ok(n) = self.rx.try_recv() {
            match n {
                News::Kde(v) => { self.kde = v; self.shown_for = None } News::Rust(v, n) => { (self.rust, self.hidden) = (v, n); self.shown_for = None }
                News::Packages(p) => { self.packages = p; self.shown_for = None } News::RustApps(a) => { self.rust_apps = a; self.shown_for = None } News::Upgrades(u) => { self.upgrades = Some(u); self.checking = false }
                News::Plan(p) => {
                    // Nothing else is touched: no reason to ask again. Otherwise the plan waits for a tap.
                    let (new, up, gone, _) = parse_plan(&p);
                    let simple = !new.is_empty() && up.is_empty() && gone.is_empty();
                    if let Some(j) = &mut self.job {
                        // The list of the tablet's default programs "needs" each of them. Taking it along would remove the base of the desktop, so only the program goes.
                        let only = if let Task::Remove(pkg) = &j.task { without_base(pkg, &gone) } else { None };
                        if let Some(pkg) = only { j.plan = Some(format!("Removing:\n {pkg} x x x\n")); j.task = Task::RemoveOnly(pkg); continue }
                        j.plan = Some(p)
                    }
                    if simple && matches!(self.job.as_ref().map(|j| &j.task), Some(Task::Install(_))) { self.go(ctx) }
                } News::Shots(id, v) => { self.shots.insert(id, v); } News::Line(l) => if let Some(j) = &mut self.job { j.log.push(l) },
                News::Done(c) => { if let Some(j) = &mut self.job { j.code = Some(c) } self.upgrades = None; self.installed(ctx) }
            }
        }
    }
    fn items(&self, s: Source) -> &[Arc<Item>] { if s == Source::Kde { &self.kde } else { &self.rust } }
    fn has(&self, s: Source, i: &Item) -> bool { if s == Source::Kde { self.packages.contains(&i.pkg) } else { self.rust_apps.iter().any(|a| a.0 == i.id) } }
    fn cats(&self) -> Vec<(String, String)> {
        if self.source == Source::Kde { return KDE_CATS.map(|(a, b)| (t(a).to_string(), b.to_string())).into() }
        let c: BTreeSet<&String> = self.rust.iter().flat_map(|i| &i.cats).filter(|c| !c.is_empty()).collect();
        std::iter::once((t("Semua").to_string(), String::new())).chain(c.into_iter().map(|c| { let t = c.replace('-', " "); (t[..1].to_uppercase() + &t[1..], c.clone()) })).collect()
    }
    fn filter(&mut self) {
        let key = (self.source, self.view, self.cat, self.search.to_lowercase(), self.packages.len() + self.rust_apps.len());
        if self.shown_for.as_ref() == Some(&key) { return }
        let cat = self.cats().get(self.cat).map(|c| c.1.clone()).unwrap_or_default();
        let fits = |i: &Item| cat.is_empty() || (cat == "@kde" && i.id.starts_with("org.kde.")) || i.cats.contains(&cat);
        self.shown = self.items(self.source).iter().enumerate().filter(|(_, i)| if self.view == View::Installed { self.has(self.source, i) } else { fits(i) } && i.matches(&key.3)).map(|(n, _)| n).collect::<Vec<_>>().into();
        // Names that start with what was typed come first, then names that contain it.
        if !key.3.is_empty() {
            let (all, mut v) = (self.items(self.source), self.shown.to_vec());
            v.sort_by_key(|n| { let name = all[*n].hay.split('\n').next().unwrap_or(""); (!name.starts_with(&key.3), !name.contains(&key.3)) });
            self.shown = v.into();
        }
        self.shown_for = Some(key);
    }
    fn icon(&mut self, ui: &mut Ui, i: &Item, size: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        self.paint_icon(ui, i, rect);
    }
    fn paint_icon(&mut self, ui: &Ui, i: &Item, rect: egui::Rect) {
        match if i.icon.is_empty() { &Pic::None } else { self.pics.get(&i.icon) } {
            Pic::Ready(t) => { egui::Image::new((t.id(), rect.size())).corner_radius((rect.width() * 0.22) as u8).paint_at(ui, rect); }
            Pic::Wait => { ui.painter().rect_filled(rect, rect.width() * 0.26, TILE); }
            _ => { ui.painter().rect_filled(rect, rect.width() * 0.26, ACC); ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, i.name.chars().next().unwrap_or('?').to_uppercase(), FontId::proportional(rect.width() * 0.5), Color32::WHITE); }
        }
    }
    fn list(&mut self, ui: &mut Ui) {
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(if self.source == Source::Kde { t("Cari di KDE & Fedora") } else { t("Cari di Rustyard") }).desired_width(f32::INFINITY).margin(Margin::symmetric(14, 11)));
        self.filter();
        let note = match (self.source, self.items(self.source).is_empty()) {
            (_, true) => t("Memuat katalog...").to_string(),
            (Source::Kde, _) => fill(t("{} aplikasi. Paket resmi Fedora, tanda tangannya diperiksa."), &[&self.shown.len()]),
            (Source::Rust, _) => fill(t("{} aplikasi, semuanya terbukti menyala di Linux ARM64. Dipindai sebelum dipasang. {} lainnya disembunyikan."), &[&self.shown.len(), &self.hidden]),
        };
        ui.label(RichText::new(note).color(DIM).size(14.));
        let (source, shown) = (self.source, self.shown.clone());
        let area = egui::ScrollArea::vertical().id_salt((source as u8, self.view as u8, self.cat)).auto_shrink(false).show_rows(ui, 72., shown.len(), |ui, range| for n in &shown[range] {
            let item = self.items(source)[*n].clone();
            let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.), Sense::click());
            ui.painter().rect_filled(rect, 14., if r.is_pointer_button_down_on() { TILE } else { CARD });
            self.paint_icon(ui, &item, egui::Rect::from_min_size(rect.min + Vec2::new(14., 12.), Vec2::splat(48.)));
            let mut right = rect.right() - 16.;
            if self.has(source, &item) { right = ui.painter().text(egui::pos2(right, rect.center().y), egui::Align2::RIGHT_CENTER, t("terpasang"), FontId::proportional(14.), GOOD).left() - 12. }
            // Painted straight away, without nested layouts: the text itself is cached by egui between frames.
            let line = |text: &str, size: f32, color: Color32, y: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), color);
                job.wrap = egui::text::TextWrapping::truncate_at_width(right - rect.left() - 76.);
                ui.painter().galley(egui::pos2(rect.left() + 76., y), ui.fonts(|f| f.layout_job(job)), color);
            };
            line(&item.name, 17., FG, rect.top() + 13.);
            line(&item.summary, 14., DIM, rect.top() + 38.);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &item.name));
            if r.clicked() { self.open = Some((source, *n)) }
        });
        if self.trial.is_some() { ui.data_mut(|d| d.insert_temp(egui::Id::new("gulir"), area.state.offset.y)) }
    }
    fn detail(&mut self, ui: &mut Ui, source: Source, n: usize) {
        let ctx = ui.ctx().clone();
        let Some(i) = self.items(source).get(n).cloned() else { self.open = None; return };
        if ui.button(t("Kembali")).clicked() { self.open = None }
        ui.horizontal(|ui| { self.icon(ui, &i, 84.); ui.vertical(|ui| { ui.heading(&i.name); ui.label(RichText::new(&i.summary).color(DIM)); ui.label(RichText::new(if source == Source::Kde { "KDE & Fedora" } else { "Rustyard" }).color(ACC).size(14.)); }); });
        let has = self.has(source, &i);
        ui.horizontal(|ui| match (source, has) {
            (Source::Kde, false) => if main_button(ui, t("Pasang")) { self.start(&ctx, fill(t("Pasang {}"), &[&i.name]), Task::Install(i.pkg.clone())) },
            (Source::Kde, true) => { if main_button(ui, t("Buka")) { launch("gtk-launch", &[&i.id]) } if ui.button(t("Hapus")).clicked() { self.start(&ctx, fill(t("Hapus {}"), &[&i.name]), Task::Remove(i.pkg.clone())) } }
            (Source::Rust, false) => if main_button(ui, t("Pasang")) { self.start(&ctx, fill(t("Pasang {}"), &[&i.name]), Task::RustInstall(i.id.clone(), false)) },
            (Source::Rust, true) => if ui.button(t("Hapus")).clicked() { self.start(&ctx, fill(t("Hapus {}"), &[&i.name]), Task::RustRemove(i.id.clone())) },
        });
        if source == Source::Rust {
            card(ui, |ui| ui.vertical(|ui| {
                let mut on = self.net.contains(&i.id);
                if switch(ui, t("Izinkan internet"), &mut on) { allow(&i.id, on); self.net = allowed() }
                ui.label(RichText::new(t("Mati sampai Anda menyalakannya. Kunci SSH, data browser, dan dompet sandi selalu disembunyikan dari aplikasi ini.")).color(DIM).size(14.));
                if let Some(a) = self.rust_apps.iter().find(|a| a.0 == i.id) { ui.label(RichText::new(fill(t("Ketik di terminal: {}"), &[&a.1.join(", ")])).size(14.)); }
            }));
        }
        if source == Source::Rust && !self.shots.contains_key(&i.id) {
            self.shots.insert(i.id.clone(), vec![]);
            if let (Some(repo), id) = (github(&i.about), i.id.clone()) { self.work(&ctx, move || News::Shots(id, ["README.md", "readme.md", "Readme.md"].iter().map(|f| readme_shots(&out("curl", &["-sfL", "--proto", "=https", "--max-time", "12", "--max-filesize", "2000000", &format!("https://raw.githubusercontent.com/{repo}/HEAD/{f}")]), &repo)).find(|v| !v.is_empty()).unwrap_or_default())) }
        }
        let shots = if source == Source::Kde { i.shots.clone() } else { self.shots.get(&i.id).cloned().unwrap_or_default() };
        egui::ScrollArea::vertical().id_salt("isi").auto_shrink(false).show(ui, |ui| {
            self.slides(ui, &shots);
            ui.add(egui::Label::new(&i.about).selectable(false).wrap()); if !i.facts.is_empty() { ui.label(RichText::new(if source == Source::Kde { fill(t("Paket {}, lisensi {}"), &[&i.pkg, &i.facts]) } else { i.facts.clone() }).color(DIM).size(14.)); } });
    }
    /// Screenshots side by side, fetched when the page is opened; swipe to see the rest.
    fn slides(&mut self, ui: &mut Ui, shots: &[String]) {
        if shots.is_empty() { return }
        let tall = (ui.ctx().screen_rect().height() * 0.42).clamp(180., 340.);
        egui::ScrollArea::horizontal().id_salt("gambar").auto_shrink([false, true]).show(ui, |ui| ui.horizontal(|ui| for s in shots {
            match self.pics.get(s) {
                Pic::Ready(t) => { let z = t.size_vec2(); ui.add(egui::Image::new((t.id(), Vec2::new(z.x * tall / z.y, tall))).corner_radius(14)); }
                Pic::Wait => { let (r, _) = ui.allocate_exact_size(Vec2::new(tall * 1.6, tall), Sense::hover()); ui.painter().rect_filled(r, 14., CARD); ui.put(egui::Rect::from_center_size(r.center(), Vec2::splat(28.)), egui::Spinner::new().color(ACC)); }
                _ => {}
            }
        }));
        ui.add_space(6.);
    }
    fn updates(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.upgrades.is_none() && !self.checking { self.check_updates(&ctx) }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.label(RichText::new("KDE & Fedora").size(19.));
            match self.upgrades.clone() {
                None => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label(RichText::new(t("Mengecek pembaruan")).color(DIM)); }); }
                Some(u) => {
                    let set: HashSet<&String> = u.iter().collect();
                    let apps: Vec<Arc<Item>> = self.kde.iter().filter(|i| set.contains(&i.pkg)).cloned().collect();
                    let mut seen = HashSet::new();
                    for i in apps.iter().filter(|i| seen.insert(&i.pkg)) { if row(ui, &i.name, t("Perbarui"), false) { self.start(&ctx, fill(t("Perbarui {}"), &[&i.name]), Task::Upgrade(i.pkg.clone())) } }
                    if u.is_empty() { ui.label(RichText::new(t("Semua sudah terbaru.")).color(DIM)); } else {
                        card(ui, |ui| ui.vertical(|ui| {
                            ui.label(fill(t("{} paket sistem punya versi baru"), &[&u.len()]));
                            ui.label(RichText::new(t("Versi sistem di tablet ini sengaja dikunci karena sudah diuji. Memperbarui semuanya bisa membuat desktop tidak jalan. Cadangkan dulu data Anda.")).color(YELLOW).size(14.));
                            if ui.button(t("Lihat dan perbarui semua")).clicked() { self.start(&ctx, t("Perbarui seluruh sistem").into(), Task::UpgradeAll) }
                        }));
                    }
                }
            }
            ui.add_space(12.);
            ui.label(RichText::new("Rustyard").size(19.));
            let newer: Vec<_> = self.rust_apps.iter().filter(|a| a.2.is_some()).cloned().collect();
            for (id, _, v) in &newer { if row(ui, id, &fill(t("{}, pindai lalu perbarui"), &[&v.as_deref().unwrap_or("")]), false) { self.start(&ctx, fill(t("Perbarui {}"), &[id]), Task::RustUpgrade(id.clone())) } }
            if newer.is_empty() { ui.label(RichText::new(if self.rust_apps.is_empty() { t("Belum ada aplikasi Rustyard yang terpasang.") } else { t("Semua sudah terbaru.") }).color(DIM)); }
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
                    None => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label(t("Menghitung perubahan")); }); }
                    Some(plan) => {
                        let (new, up, gone, size) = parse_plan(plan);
                        let wanted = if let Task::Remove(p) | Task::RemoveOnly(p) = &j.task { Some(p) } else { None };
                        let extra: Vec<&String> = gone.iter().filter(|g| Some(*g) != wanted).collect();
                        if new.is_empty() && up.is_empty() && gone.is_empty() { ui.label(RichText::new(plan.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(t("Tidak ada yang perlu diubah."))).color(YELLOW)); } else {
                            if !new.is_empty() { ui.label(if size.is_empty() { fill(t("{} paket dipasang"), &[&new.len()]) } else { fill(t("{} paket dipasang, unduhan {}"), &[&new.len(), &size]) }); }
                            if !up.is_empty() { ui.label(RichText::new(fill(t("{} paket sistem ikut berganti versi: {}"), &[&up.len(), &short(&up)])).color(YELLOW)); }
                            if !extra.is_empty() { ui.label(RichText::new(fill(t("{} paket lain IKUT TERHAPUS: {}"), &[&extra.len(), &short(&extra)])).color(RED)); }
                            if main_button(ui, if extra.is_empty() && up.is_empty() { t("Lanjutkan") } else { t("Saya mengerti, lanjutkan") }) { go = true }
                        }
                    }
                }
            } else {
                egui::ScrollArea::vertical().max_height(300.).stick_to_bottom(true).show(ui, |ui| for l in &j.log { ui.label(RichText::new(bahasa::scanner(l)).size(14.).color(if l.contains('✗') || l.starts_with("DITOLAK") || l.starts_with("BAHAYA") { RED } else if l.trim_start().starts_with('!') { YELLOW } else if l.contains('✓') { GOOD } else { FG })); });
                match (j.code, &j.task) {
                    (None, _) => { ui.horizontal(|ui| { ui.add(egui::Spinner::new().color(ACC)); ui.label(if matches!(j.task, Task::RustInstall(..) | Task::RustUpgrade(_)) { t("Memindai di karantina, sekitar setengah menit. Kalau lolos langsung terpasang.") } else { t("Bekerja") }); }); }
                    (Some(0), _) => { ui.label(RichText::new(t("Selesai")).color(GOOD).size(18.)); }
                    (Some(1), Task::RustInstall(id, false)) => { ui.label(RichText::new(t("Isinya mencurigakan, jadi tidak dipasang otomatis. Baca dulu sebelum memutuskan.")).color(YELLOW)); if ui.button(t("Tetap pasang")).clicked() { sure = Some(Task::RustInstall(id.clone(), true)) } }
                    (Some(2), Task::RustInstall(..) | Task::RustUpgrade(_)) => { ui.label(RichText::new(t("Ditolak pemindai. Tidak ada yang dipasang.")).color(RED)); }
                    (Some(126 | 127), _) => { ui.label(RichText::new(t("Dibatalkan: izin admin tidak diberikan.")).color(YELLOW)); }
                    (Some(c), _) => { ui.label(RichText::new(fill(t("Gagal (kode {})."), &[&c])).color(RED)); }
                }
            }
            // While something is being changed the window stays; closing it would not stop the work.
            if (!j.started || j.code.is_some()) && ui.button(t("Tutup")).clicked() { close = true }
        });
        if close { self.job = None } else if go { self.go(ctx) } else if let Some(t) = sure { if let Some(j) = &mut self.job { j.task = t } self.go(ctx) }
    }
}
const BASE: &str = "uke-kde-plasma-meta";
fn without_base(pkg: &str, gone: &[String]) -> Option<String> { (pkg != BASE && gone.len() == 2 && gone.iter().any(|g| g == pkg) && gone.iter().any(|g| g == BASE)).then(|| pkg.into()) }
fn short<T: AsRef<str>>(v: &[T]) -> String { let mut s = v.iter().take(12).map(AsRef::as_ref).collect::<Vec<_>>().join(", "); if v.len() > 12 { s = fill(t("{}, dan {} lagi"), &[&s, &(v.len() - 12)]) } s }
fn main_button(ui: &mut Ui, label: &str) -> bool { ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(ACC)).clicked() }

impl eframe::App for Store {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        let began = Instant::now();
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
            if entry(ui, t("Pembaruan"), self.view == View::Updates, 50.) { go = Some((self.source, View::Updates)) }
            if let Some((s, v)) = go { if s != self.source { self.cat = 0; self.search.clear() } (self.source, self.view, self.open) = (s, v, None) }
            ui.add_space(6.);
            if self.view != View::Updates {
                if entry(ui, t("Terpasang"), self.view == View::Installed, 40.) { (self.view, self.open) = (View::Installed, None) }
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| for (n, (label, _)) in self.cats().iter().enumerate() { if entry(ui, label, self.view == View::Browse && self.cat == n, 40.) { (self.view, self.cat, self.open) = (View::Browse, n, None) } });
            }
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(22, 16))).show(ctx, |ui| match (self.view, self.open) {
            (View::Updates, _) => self.updates(ui), (_, Some((s, n))) => self.detail(ui, s, n), _ => self.list(ui),
        });
        self.job(ctx);
        if let Some(t) = &mut self.trial { t.frame(ctx, began.elapsed()) }
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) { if let Some(t) = &mut self.trial { t.finger(raw) } self.hand.input(ctx, raw) }
}

/// `AOC_UJI=1 aocstore`: a finger flings the list up and down, then the result is printed. Shows stalls that are hard to see by eye.
#[derive(Default)]
struct Trial { n: usize, log: Vec<(bool, f32, f32)> }
impl Trial {
    const SWIPE: usize = 90; // frames: 24 with the finger down, the rest coasting
    fn finger(&mut self, raw: &mut egui::RawInput) {
        if self.n < 240 { return }
        let (swipe, k) = ((self.n - 240) / Self::SWIPE, (self.n - 240) % Self::SWIPE);
        let down = swipe % 8 < 6;
        let y = if down { 640. - k as f32 * 16. } else { 250. + k as f32 * 16. };
        let pos = egui::pos2(700., y);
        let touch = |phase| egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None };
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        match k { 0 => raw.events.extend([touch(egui::TouchPhase::Start), egui::Event::PointerMoved(pos), button(true)]), 1..=23 => raw.events.extend([touch(egui::TouchPhase::Move), egui::Event::PointerMoved(pos)]), 24 => raw.events.extend([touch(egui::TouchPhase::End), button(false), egui::Event::PointerGone]), _ => {} }
    }
    fn frame(&mut self, ctx: &egui::Context, work: Duration) {
        if self.n >= 240 { self.log.push(((self.n - 240) % Self::SWIPE < 24, ctx.data(|d| d.get_temp(egui::Id::new("gulir")).unwrap_or(0.)), work.as_secs_f32() * 1000.)) }
        self.n += 1;
        ctx.request_repaint();
        if self.n == 240 + Self::SWIPE * 8 {
            let moves: Vec<(bool, f32)> = self.log.windows(2).map(|w| (w[1].0 && w[0].0, (w[1].1 - w[0].1).abs())).collect();
            let finger: Vec<f32> = moves.iter().filter(|m| m.0).map(|m| m.1).collect();
            let mut ms: Vec<f32> = self.log.iter().map(|l| l.2).collect();
            ms.sort_by(f32::total_cmp);
            let glide: f32 = moves.iter().filter(|m| !m.0).map(|m| m.1).sum::<f32>() / 8.;
            println!("meluncur {glide:.0} titik per usapan; jari bergerak {} frame, daftar diam {} kali; menyusun frame: tengah {:.2} ms, 99% {:.2} ms, terlama {:.2} ms, lebih dari 6,9 ms: {}", finger.len(), finger.iter().filter(|m| **m < 1.).count(), ms[ms.len() / 2], ms[ms.len() * 99 / 100], ms[ms.len() - 1], ms.iter().filter(|m| **m > 6.9).count());
            std::process::exit(0);
        }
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
            <description><p>First &amp; best</p><ul><li>fast</li></ul><p xml:lang="de">Nein</p></description><description xml:lang="fr"><p>Non</p></description><icon type="cached">kate.png</icon><screenshots><screenshot type="default"><image type="source">http://x/s.png</image><image type="thumbnail" height="351" width="624">http://x/t.png</image></screenshot></screenshots><categories><category>Utility</category></categories><project_license>GPL</project_license></component>
            <component type="addon"><id>x</id><pkgname>y</pkgname><name>Z</name></component><component type="desktop"><id>b</id><pkgname>--evil</pkgname><name>B</name></component></components>"#;
        let v = parse_fedora(x.as_bytes());
        assert_eq!(v, [Item { id: "org.kde.kate".into(), pkg: "kate".into(), name: "Kate".into(), summary: "Penyunting teks".into(), about: "First & best\n- fast".into(), icon: "kate.png".into(), cats: vec!["Utility".into()], facts: "GPL".into(), gui: true, shots: vec!["https://x/t.png".into()], hay: String::new() }]);
    }
    #[test]
    fn rustyard_catalogue() {
        let j = r#"{"apps":[{"manifest":{"id":"a","name":"A","category":"cli"},"meta":{"stars":5,"owner_id":7,"tested":[{"platform":{"os":"linux","arch":"aarch64"},"outcome":"starts"}],"assets":[{"name":"a-aarch64-unknown-linux-musl.tar.gz"}]}},{"manifest":{"id":"b","name":"B"},"meta":{"stars":9,"assets":[{"name":"b-aarch64-apple-darwin.zip"},{"name":"b_arm64.deb"}]}},{"manifest":{"id":"c","name":"C"},"meta":{"tested":[{"platform":{"os":"linux","arch":"aarch64"},"outcome":"missing_library"}],"assets":[{"name":"c-linux-arm64.zip"}]}},{"manifest":{"id":"../x"},"meta":{}}]}"#;
        let (v, other) = parse_rustyard(j);
        assert_eq!((v.len(), v[0].id.as_str(), v[0].icon.as_str(), other), (1, "a", "https://avatars.githubusercontent.com/u/7?s=128&v=4", 2));
        assert_eq!(parse_installed(r#"{"items":[{"id":"a","programs":["a","../b"],"update":null},{"id":"c","programs":["c"],"update":"v2"}]}"#), [("a".into(), vec!["a".into()], None), ("c".into(), vec!["c".into()], Some("v2".into()))]);
    }
    #[test]
    fn pictures_from_readme() {
        let t = "![b](https://img.shields.io/x.png) ![a](docs/a.png) <img width=3 src=\"./b.jpg\"> ![c](https://evil.example/c.png) ![d](https://github.com/o/r/blob/main/d.webp?raw=true) ![l](assets/logo.png) ![e](https://github.com/user-attachments/assets/12-ab)";
        let r = "https://raw.githubusercontent.com/o/r/";
        assert_eq!(readme_shots(t, "o/r"), [format!("{r}HEAD/docs/a.png"), format!("{r}main/d.webp?raw=true"), "https://github.com/user-attachments/assets/12-ab".into(), format!("{r}HEAD/b.jpg")]);
        assert_eq!((github("https://github.com/o/r.git"), github("https://gitlab.com/o/r"), github("https://github.com/o/r/x")), (Some("o/r".into()), None, None));
        let i = Item { name: "Firefox".into(), pkg: "firefox".into(), summary: "Web Browser".into(), ..Default::default() }.ready();
        assert!(i.matches("fire") && i.matches("web fire") && !i.matches("chrome"));
    }
    #[test]
    fn dnf_plan() {
        let t = "Package   Arch  Version  Repository  Size\nInstalling:\n kcalc  aarch64 0:26 rawhide 2 MiB\nInstalling dependencies:\n gmp  aarch64 0:6 rawhide 1 MiB\nUpgrading:\n qt6  aarch64 0:6.9 rawhide 9 MiB\n   replacing qt6 aarch64 0:6.8 rawhide 9 MiB\nRemoving dependent packages:\n dolphin aarch64 0:26 rawhide 16 MiB\n\nTransaction Summary:\n Installing: 2 packages\n\nTotal size of inbound packages is 4 MiB. Need to download 4 MiB.\n";
        assert_eq!(parse_plan(t), (vec!["kcalc".into(), "gmp".into()], vec!["qt6".into()], vec!["dolphin".into()], "4 MiB".into()));
        let gone = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!((without_base("okular", &gone(&["okular", BASE])), without_base("okular", &gone(&["okular", BASE, "dolphin"])), without_base(BASE, &gone(&[BASE, "x"]))), (Some("okular".into()), None, None));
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
