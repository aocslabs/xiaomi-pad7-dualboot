//! What the shell reads from the system, without any daemon of its own.
use std::{env, fs, io::{Read, Write}, os::unix::net::UnixStream, path::{Path, PathBuf}, process::{Command, Stdio}};

/// Start a program detached from the shell; `setsid -f` returns at once, so nothing is left to reap.
pub fn run(cmd: &str) {
    let _ = Command::new("setsid").args(["-f", "sh", "-c", cmd]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
pub fn output(cmd: &str) -> String {
    Command::new("sh").args(["-c", cmd]).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

pub fn hypr(name: &str) -> Option<PathBuf> {
    Some(Path::new(&env::var_os("XDG_RUNTIME_DIR")?).join("hypr").join(env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?).join(name))
}
pub fn ask(request: &str) -> String {
    let go = || -> Option<String> {
        let mut s = UnixStream::connect(hypr(".socket.sock")?).ok()?;
        s.set_read_timeout(Some(std::time::Duration::from_millis(500))).ok()?;
        s.write_all(request.as_bytes()).ok()?;
        let mut r = Vec::new();
        let _ = s.read_to_end(&mut r);
        Some(String::from_utf8_lossy(&r).into_owned())
    };
    go().unwrap_or_default()
}
/// "workspace 3 (3) on monitor ..." -> 3; older Hyprland says "workspace ID 3"
pub fn workspace_ids(text: &str) -> Vec<i32> {
    let mut v: Vec<i32> = text.lines().filter_map(|l| l.strip_prefix("workspace ")?.trim_start_matches("ID ").split(' ').next()?.parse().ok()).filter(|n| *n > 0).collect();
    v.sort();
    v
}

/// Address and title of the windows put aside on special:kecil, from Hyprland's `clients` text.
pub fn minimized(text: &str) -> Vec<(String, String)> {
    let mut v = vec![];
    let mut window = None;
    for l in text.lines() {
        if let Some((address, title)) = l.strip_prefix("Window ").and_then(|r| r.split_once(" -> ")) { window = Some((format!("0x{address}"), title.trim_end_matches(':').to_string())) }
        if l.starts_with("\tworkspace: ") && l.ends_with("(special:kecil)") { v.extend(window.take()) }
    }
    v
}

/// Same rule as in pengaturan/src/bahasa.rs: the own choice, then the system.
pub fn english() -> bool {
    let home = env::var("HOME").unwrap_or_default();
    let chosen = fs::read_to_string(format!("{home}/.config/aocsyslabs/bahasa")).unwrap_or_default();
    if ["id", "en"].contains(&chosen.trim()) { return chosen.trim() == "en" }
    let file = fs::read_to_string(format!("{home}/.config/plasma-localerc")).unwrap_or_default();
    let kde = ["LANGUAGE=", "LANG="].iter().find_map(|k| file.lines().find_map(|l| l.strip_prefix(k)).filter(|v| !v.is_empty())).map(String::from);
    !kde.or_else(|| ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|v| env::var(v).ok()).find(|v| !v.is_empty())).unwrap_or_default().starts_with("id")
}

pub struct Time { pub clock: String, pub long: String, pub short: String }
pub fn time(english: bool) -> Time {
    const DAY_EN: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const MONTH_EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    const DAY: [&str; 7] = ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"];
    const MONTH: [&str; 12] = ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"];
    // SAFETY: both calls only write to the two locals passed by pointer.
    let t = unsafe { let now = libc::time(std::ptr::null_mut()); let mut t: libc::tm = std::mem::zeroed(); libc::localtime_r(&now, &mut t); t };
    let (d, m) = if english { (DAY_EN[t.tm_wday as usize % 7], MONTH_EN[t.tm_mon as usize % 12]) } else { (DAY[t.tm_wday as usize % 7], MONTH[t.tm_mon as usize % 12]) };
    let dot = if english { ':' } else { '.' };
    Time { clock: format!("{:02}{dot}{:02}", t.tm_hour, t.tm_min), long: format!("{d}, {} {m}", t.tm_mday), short: format!("{d}, {} {}", t.tm_mday, &m[..3]) }
}

fn first(dir: &str, test: impl Fn(&Path) -> bool) -> Option<PathBuf> { fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| test(p)) }
fn word(p: PathBuf) -> String { fs::read_to_string(p).unwrap_or_default().trim().to_string() }
pub fn battery() -> Option<(u32, bool)> {
    let p = first("/sys/class/power_supply", |p| p.join("capacity").exists())?;
    Some((word(p.join("capacity")).parse().ok()?, word(p.join("status")) == "Charging"))
}
pub fn wifi() -> bool { first("/sys/class/net", |p| p.join("phy80211").exists()).is_some_and(|p| word(p.join("operstate")) == "up") }
/// Used and total memory in GiB, the way `free` counts it.
pub fn memory(meminfo: &str) -> (f32, f32) {
    let get = |k: &str| meminfo.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<f32>().ok()).unwrap_or(0.) / 1048576.;
    (get("MemTotal:") - get("MemAvailable:"), get("MemTotal:"))
}

#[derive(Clone)]
pub struct App { pub name: String, pub exec: String, pub icon: Option<PathBuf> }
pub fn icon(name: &str) -> Option<PathBuf> {
    if name.starts_with('/') { return Some(name.into()).filter(|p: &PathBuf| p.exists()) }
    const DIRS: [&str; 10] = ["icons/Aocsyslabs/apps/scalable", "icons/Papirus/64x64/apps", "icons/Papirus/64x64/devices", "icons/Papirus/64x64/categories",
        "icons/hicolor/scalable/apps", "icons/hicolor/128x128/apps", "icons/hicolor/256x256/apps", "icons/hicolor/64x64/apps", "icons/hicolor/48x48/apps", "pixmaps"];
    DIRS.iter().flat_map(|d| ["svg", "png"].map(|x| PathBuf::from(format!("/usr/share/{d}/{name}.{x}")))).find(|p| p.exists())
}
/// None for entries a launcher must not show.
pub fn parse_app(text: &str) -> Option<App> {
    let body = text.split("[Desktop Entry]").nth(1)?.split("\n[").next()?;
    let get = |k: &str| body.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(|v| v.trim().to_string()));
    let lists = |k: &str| get(k).map(|v| v.split(';').any(|d| d == "Hyprland"));
    if get("Type").as_deref() != Some("Application") || ["NoDisplay", "Hidden"].iter().any(|k| get(k).as_deref() == Some("true")) || lists("OnlyShowIn") == Some(false) || lists("NotShowIn") == Some(true) { return None }
    // Field codes (%u, %F ...) stand for files we never pass; "%%" is a literal percent sign.
    let exec = get("Exec")?.split(' ').filter(|w| !(w.len() == 2 && w.starts_with('%') && *w != "%%")).collect::<Vec<_>>().join(" ").replace("%%", "%");
    let exec = if get("Terminal").as_deref() == Some("true") { format!("foot {exec}") } else { exec };
    Some(App { name: get("Name[id]").or_else(|| get("Name"))?, exec, icon: get("Icon").and_then(|i| icon(&i)) })
}
pub fn apps() -> Vec<App> {
    let home = env::var("HOME").unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<App> = [format!("{home}/.local/share/applications"), format!("{home}/.local/share/flatpak/exports/share/applications"), "/var/lib/flatpak/exports/share/applications".into(), "/usr/share/applications".into()]
        .iter().filter_map(|d| fs::read_dir(d).ok()).flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "desktop") && !e.file_name().to_string_lossy().starts_with("foot-server") && !e.file_name().to_string_lossy().starts_with("footclient") && seen.insert(e.file_name()))
        .filter_map(|e| parse_app(&fs::read_to_string(e.path()).ok()?)).collect();
    v.sort_by_key(|a| a.name.to_lowercase());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_entries() {
        let a = parse_app("[Desktop Entry]\nType=Application\nName=Files\nName[id]=Berkas\nExec=dolphin %u --x 5%%\nIcon=none-such\n[Desktop Action a]\nName=Other\nExec=bad\n").unwrap();
        assert_eq!((a.name.as_str(), a.exec.as_str()), ("Berkas", "dolphin --x 5%"));
        assert_eq!(parse_app("[Desktop Entry]\nType=Application\nName=T\nExec=htop\nTerminal=true\n").unwrap().exec, "foot htop");
        for hide in ["NoDisplay=true", "OnlyShowIn=KDE;", "NotShowIn=GNOME;Hyprland;"] { assert!(parse_app(&format!("[Desktop Entry]\nType=Application\nName=T\nExec=t\n{hide}\n")).is_none(), "{hide}"); }
        assert!(parse_app("[Desktop Entry]\nType=Application\nName=T\nExec=t\nNotShowIn=KDE;\n").is_some());
    }
    #[test]
    fn numbers() {
        assert_eq!(workspace_ids("workspace ID 3 (3) on monitor X:\n\twindows: 1\nworkspace -98 (special) on\nworkspace 1 (1) on monitor X:\n"), [1, 3]);
        assert_eq!(minimized("Window 5a -> a: b:\n\tmapped: 1\n\tworkspace: -98 (special:kecil)\n\nWindow 6b -> c:\n\tworkspace: 1 (1)\n"), [("0x5a".to_string(), "a: b".to_string())]);
        let (used, total) = memory("MemTotal: 2097152 kB\nMemFree: 1 kB\nMemAvailable: 1048576 kB\n");
        assert_eq!((used, total), (1., 2.));
    }
}
