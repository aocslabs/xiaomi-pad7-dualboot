//! Every surface is one SVG string plus the areas that react to a finger. Sizes are logical pixels.
use crate::{system::{App, Time}, Act, Kind};
use std::fmt::Write;

pub struct Hit { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub act: Act }
#[derive(Default)]
pub struct State {
    pub time: Option<Time>, pub battery: Option<(u32, bool)>, pub wifi: bool, pub memory: (f32, f32), pub spaces: Vec<i32>, pub space: i32, pub title: String, pub small: Vec<(String, String)>,
    pub apps: Vec<App>, pub page: usize, pub volume: f32, pub bright: f32, pub bluetooth: bool, pub armed: Option<Act>,
    pub shift: bool, pub ctrl: bool, pub symbols: bool, pub pressed: Option<Act>,
}
pub const DOCK: [(&str, &str); 6] = [("system-file-manager", "dolphin"), ("internet-web-browser", "firefox"), ("utilities-terminal", "foot"), ("com.system76.CosmicStore", "cosmic-store"), ("preferences-system", "uke-pengaturan"), ("", "")];

const FG: &str = "#ECE4F5";
const ACC: &str = "#AE3DFB";
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn cut(s: &str, n: usize) -> String { if s.chars().count() <= n { s.into() } else { s.chars().take(n - 1).collect::<String>() + "..." } }

/// 24 x 24 line icons.
fn glyph(name: &str) -> &'static str {
    match name {
        "wifi" => "M2 9a15 15 0 0 1 20 0M5.5 13a10 10 0 0 1 13 0M9 16.5a5 5 0 0 1 6 0M12 20h.01",
        "bt" => "M7 7l10 10-5 5V2l5 5L7 17",
        "vol" => "M4 9v6h4l5 4V5L8 9ZM16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12",
        "sun" => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8ZM12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.4 1.4M17.6 17.6L19 19M5 19l1.4-1.4M17.6 6.4L19 5",
        "key" => "M3 6h18v12H3ZM7 10h.01M11 10h.01M15 10h.01M7 14h10M18 10h.01",
        "min" => "M6 17h12",
        "max" => "M6 6h12v12H6Z",
        "x" => "M6 6l12 12M18 6L6 18",
        "exit" => "M10 4H5v16h5M10 12h10M16 8l4 4-4 4",
        "restart" => "M20 12a8 8 0 1 1-2.5-5.8M20 3v5h-5",
        "off" => "M12 3v9M6.5 7a8 8 0 1 0 11 0",
        "full" => "M12 3l2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5Z",
        "left" => "M20 12H4M10 6l-6 6 6 6",
        "right" => "M4 12h16M14 6l6 6-6 6",
        "down" => "M5 9l7 7 7-7",
        "back" => "M9 5h12v14H9l-6-7ZM12 9.5l5 5M17 9.5l-5 5",
        "chip" => "M7 7h10v10H7ZM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
        _ => "M5 5h5v5H5ZM14 5h5v5h-5ZM5 14h5v5H5ZM14 14h5v5h-5Z",
    }
}

/// x, y, size, file. Drawn after the SVG: inside it, resvg would allocate a canvas of the whole surface for each one.
pub type Image = (f32, f32, f32, String);
struct Page { out: String, hits: Vec<Hit>, images: Vec<Image> }
impl Page {
    fn new(w: f32, h: f32) -> Self {
        let gradient = |id: &str, dir: &str, a: &str, b: &str| format!("<linearGradient id=\"{id}\"{dir}><stop offset=\"0\" stop-color=\"{a}\"/><stop offset=\"1\" stop-color=\"{b}\"/></linearGradient>");
        let defs = gradient("g", "", "#4B1E86", "#27113F") + &gradient("e", "", "#C264F4", "#7410D2") + &gradient("t", " x2=\"1\" y2=\"1\"", "#B14CF6", "#5B16A8");
        Page { out: format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\"><defs>{defs}</defs>"), hits: vec![], images: vec![] }
    }
    fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let _ = write!(self.out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{r}\" fill=\"url(#g)\" stroke=\"url(#e)\" stroke-width=\"1.5\"/>", x + 1., y + 1., w - 2., h - 2.);
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: &str) {
        let _ = write!(self.out, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{r}\" fill=\"{fill}\"/>");
    }
    fn text(&mut self, x: f32, y: f32, size: f32, weight: u32, anchor: &str, fill: &str, s: &str) {
        let _ = write!(self.out, "<text x=\"{x}\" y=\"{y}\" font-family=\"Nunito\" font-size=\"{size}\" font-weight=\"{weight}\" text-anchor=\"{anchor}\" fill=\"{fill}\">{}</text>", esc(s));
    }
    /// Icon of size `s` centred on x, y.
    fn glyph(&mut self, x: f32, y: f32, s: f32, color: &str, name: &str) {
        let _ = write!(self.out, "<path transform=\"translate({} {}) scale({})\" d=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", x - s / 2., y - s / 2., s / 24., glyph(name));
    }
    fn image(&mut self, x: f32, y: f32, s: f32, path: &str) {
        let _ = write!(self.out, "<desc>{}</desc>", esc(path)); // a changed icon must change the text
        self.images.push((x, y, s, path.into()));
    }
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, act: Act) { self.hits.push(Hit { x, y, w, h, act }) }
    fn app(&mut self, x: f32, y: f32, s: f32, app: &App) {
        match &app.icon {
            Some(p) => self.image(x, y, s, &p.to_string_lossy()),
            None => {
                self.rect(x + s * 0.06, y + s * 0.06, s * 0.88, s * 0.88, s * 0.25, "url(#t)");
                self.text(x + s / 2., y + s * 0.66, s * 0.45, 800, "middle", "#fff", &app.name.chars().take(1).collect::<String>().to_uppercase())
            }
        }
    }
    fn slider(&mut self, x: f32, y: f32, w: f32, icon: &str, v: f32, act: Act) {
        self.rect(x, y, w, 44., 22., "#3A1C62");
        self.rect(x, y, (w * v.min(1.)).max(44.), 44., 22., "url(#t)");
        self.glyph(x + 24., y + 22., 20., "#fff", icon);
        self.text(x + w - 18., y + 27.5, 14., 700, "end", "#fff", &format!("{}%", (v * 100.).round()));
        self.hit(x, y, w, 44., act);
    }
    fn button(&mut self, x: f32, y: f32, w: f32, icon: &str, label: &str, on: bool, act: Act) {
        self.rect(x, y, w, 64., 18., if on { "url(#t)" } else { "#3A1C62" });
        self.glyph(x + w / 2., y + 23., 20., "#fff", icon);
        self.text(x + w / 2., y + 53., 12.5, 700, "middle", "#fff", label);
        self.hit(x, y, w, 64., act);
    }
}

pub const PER_PAGE: (usize, usize) = (6, 4);
pub fn pages(n: usize) -> usize { n.div_ceil(PER_PAGE.0 * PER_PAGE.1).max(1) }

/// Keys are typed as they are; a leading ^ marks a named key.
fn key_rows(symbols: bool) -> [Vec<&'static str>; 4] {
    let split = |s: &'static str| s.split(' ').collect::<Vec<_>>();
    if symbols {
        [split("1 2 3 4 5 6 7 8 9 0"), split("@ # $ % & - + ( ) ="), split("^Shift * \" ' : ; ! ? ^BackSpace"), split("^abc ^Ctrl ^Escape ^Tab ~ ^space _ \\ | ^Return ^hide")]
    } else {
        [split("q w e r t y u i o p"), split("a s d f g h j k l"), split("^Shift z x c v b n m ^BackSpace"), split("^abc ^Ctrl ^Escape ^Tab / ^space . ^Left ^Right ^Return ^hide")]
    }
}

pub fn view(kind: Kind, w: f32, h: f32, s: &State, logo: &str) -> (String, Vec<Hit>, Vec<Image>) {
    let mut p = Page::new(w, h);
    let empty = Time { clock: String::new(), long: String::new(), short: String::new() };
    let t = s.time.as_ref().unwrap_or(&empty);
    match kind {
        Kind::Wall => p.hit(0., 0., w, h, Act::Dismiss),
        Kind::Clock => {
            p.text(w / 2., 78., 76., 800, "middle", "#fff", &t.clock);
            p.text(w / 2., 116., 23., 800, "middle", "#fff", &t.short);
        }
        Kind::Bar => {
            p.card(0., 0., w, h, h / 2. - 1.);
            let (m, b) = (h / 2., h / 2. + 5.5);
            p.image(16., m - 15., 30., logo);
            p.hit(0., 0., 60., h, Act::Menu);
            let mut x = 66.;
            for id in s.spaces.iter().take(9) {
                let on = *id == s.space;
                let width = if on { 26. } else { 10. };
                p.rect(x, m - 5., width, 10., 5., if on { ACC } else { "#8A6FB0" });
                p.hit(x - 8., 0., width + 16., h, Act::Space(*id));
                x += width + 10.;
            }
            if !s.title.is_empty() {
                for (icon, act) in [("min", Act::Minimize), ("max", Act::Maximize), ("x", Act::Close)] {
                    p.rect(x + 3., m - 15., 38., 30., 10., "#5A2C96");
                    p.glyph(x + 22., m, 17., "#fff", icon);
                    p.hit(x, 0., 44., h, act);
                    x += 44.;
                }
                p.text(x + 10., b, 14.5, 600, "start", FG, &cut(&s.title, if w > 1300. { 38 } else { 14 }));
            }
            p.text(w / 2., b, 16., 800, "middle", "#fff", &format!("{}   {}", t.long, t.clock));
            let mut x = w - 20.;
            if let Some((n, charging)) = s.battery {
                let low = n <= 15 && !charging;
                p.rect(x - 30., m - 7.5, 27., 15., 4.5, "#5A4278");
                p.rect(x - 30., m - 7.5, (27. * n as f32 / 100.).max(4.), 15., 4.5, if low { "#FF6B8B" } else if charging { "#62E6A8" } else { "#fff" });
                p.rect(x - 2., m - 3., 2.5, 6., 1.2, "#5A4278");
                p.text(x - 36., b, 14.5, 700, "end", "#fff", &format!("{n}%"));
                x -= 92.;
            }
            p.glyph(x - 10., m, 19., if s.wifi { "#fff" } else { "#7A6298" }, "wifi");
            x -= 36.;
            p.text(x, b, 14.5, 700, "end", "#fff", &format!("{:.1} GB", s.memory.0));
            p.glyph(x - 66., m, 18., "#fff", "chip");
            x -= 84.;
            p.hit(x, 0., w - x, h, Act::Panel);
            p.glyph(x - 18., m, 22., "#fff", "key");
            p.hit(x - 42., 0., 42., h, Act::Keys);
            // Minimised windows: tap to bring one back. ponytail: only as many as fit, the rest follow once those are open.
            let (mut from, to) = (w / 2. + 140., x - 48.);
            for (address, title) in &s.small {
                if from + 112. > to { break }
                p.rect(from, m - 15., 108., 30., 10., "url(#t)");
                p.text(from + 54., b, 13.5, 700, "middle", "#fff", &cut(title, 13));
                p.hit(from, 0., 112., h, Act::Restore(address.clone()));
                from += 114.;
            }
        }
        Kind::Dock => {
            p.card(0., 0., w, h, 26.);
            for (i, (icon, cmd)) in DOCK.iter().enumerate() {
                let x = 16. + i as f32 * 76.;
                if icon.is_empty() {
                    p.rect(x + 4., 18., 52., 52., 15., "url(#t)");
                    p.glyph(x + 30., 44., 27., "#fff", "grid");
                    p.hit(x - 8., 0., 76., h, Act::Menu)
                } else {
                    p.image(x, 14., 60., &format!("/usr/share/icons/Aocsyslabs/apps/scalable/{icon}.svg"));
                    p.hit(x - 8., 0., 76., h, Act::Run(cmd.to_string()))
                }
            }
        }
        Kind::Menu => {
            p.card(0., 0., w, h, 30.);
            let (cols, rows) = PER_PAGE;
            let (cw, ch) = ((w - 40.) / cols as f32, (h - 64.) / rows as f32);
            for (i, app) in s.apps.iter().skip(s.page * cols * rows).take(cols * rows).enumerate() {
                let (x, y) = (20. + (i % cols) as f32 * cw, 22. + (i / cols) as f32 * ch);
                let size = (ch - 52.).min(76.);
                p.app(x + (cw - size) / 2., y + 8., size, app);
                p.text(x + cw / 2., y + size + 30., 14., 600, "middle", FG, &cut(&app.name, (cw / 8.2) as usize));
                p.hit(x, y, cw, ch, Act::Run(app.exec.clone()));
            }
            let n = pages(s.apps.len());
            for i in 0..n {
                let x = w / 2. + (i as f32 - (n - 1) as f32 / 2.) * 26.;
                let half = if i == s.page { 10. } else { 5. };
                p.rect(x - half, h - 30., half * 2., 10., 5., if i == s.page { ACC } else { "#8A6FB0" });
                p.hit(x - 13., h - 44., 26., 44., Act::Page(i));
            }
        }
        Kind::Panel => {
            p.card(0., 0., w, h, 28.);
            let (x, iw) = (20., w - 40.);
            p.slider(x, 20., iw, "vol", s.volume, Act::Volume);
            p.slider(x, 76., iw, "sun", s.bright, Act::Bright);
            let bw = (iw - 20.) / 3.;
            let at = |i: usize| x + i as f32 * (bw + 10.);
            p.button(at(0), 136., bw, "wifi", "Wi-Fi", s.wifi, Act::Wifi);
            p.button(at(1), 136., bw, "bt", "Bluetooth", s.bluetooth, Act::Bluetooth);
            p.button(at(2), 136., bw, "full", "Mode penuh", false, Act::Full);
            let sure = |a: Act, label: &'static str| if s.armed.as_ref() == Some(&a) { "Yakin?" } else { label };
            // No lock button: neither lock screen has an on-screen keyboard yet (issue #25).
            p.button(at(0), 210., bw, "exit", sure(Act::Exit, "Keluar"), s.armed == Some(Act::Exit), Act::Exit);
            p.button(at(1), 210., bw, "restart", sure(Act::Reboot, "Mulai ulang"), s.armed == Some(Act::Reboot), Act::Reboot);
            p.button(at(2), 210., bw, "off", sure(Act::Off, "Matikan"), s.armed == Some(Act::Off), Act::Off);
            p.text(x + 4., 306., 14., 700, "start", FG, "RAM");
            p.text(w - x - 4., 306., 14., 700, "end", FG, &format!("{:.1} dari {:.1} GB", s.memory.0, s.memory.1));
            p.rect(x, 316., iw, 8., 4., "#3A1C62");
            p.rect(x, 316., iw * (s.memory.0 / s.memory.1.max(0.1)).min(1.), 8., 4., ACC);
        }
        Kind::Keys => {
            p.rect(0., 0., w, h, 0., "#18121E");
            p.rect(0., 0., w, 1.5, 0., "url(#e)");
            let rh = (h - 10.) / 4.;
            let size = |k: &str| match k { "^space" => 4., "^Return" | "^abc" | "^Shift" | "^BackSpace" => 1.6, _ => 1.0f32 };
            for (r, keys) in key_rows(s.symbols).iter().enumerate() {
                let total: f32 = if r < 2 { 10. } else { keys.iter().map(|k| size(k)).sum() };
                let unit = (w - 12.) / total;
                let mut x = 6. + if r < 2 { (total - keys.len() as f32) * unit / 2. } else { 0. };
                for k in keys {
                    let (kw, y) = (size(k) * unit, 6. + r as f32 * rh);
                    let act = Act::Key(k.to_string());
                    let named = k.strip_prefix('^');
                    let on = s.pressed.as_ref() == Some(&act) || (*k == "^Shift" && s.shift) || (*k == "^Ctrl" && s.ctrl) || (*k == "^abc" && s.symbols);
                    p.rect(x + 3., y + 3., kw - 6., rh - 6., 11., if on { ACC } else if named.is_some() { "#2E164E" } else { "#3A2752" });
                    let (cx, cy) = (x + kw / 2., y + rh / 2.);
                    if let Some(g) = match *k { "^Left" => Some("left"), "^Right" => Some("right"), "^hide" => Some("down"), "^BackSpace" => Some("back"), _ => None } {
                        p.glyph(cx, cy, 23., FG, g)
                    } else {
                        let label = match named {
                            Some("abc") => if s.symbols { "abc" } else { "?123" }.to_string(),
                            Some("Escape") => "Esc".into(), Some("Return") => "Enter".into(), Some("space") => "Spasi".into(),
                            Some(n) => n.into(),
                            None => if s.shift { k.to_uppercase() } else { k.to_string() },
                        };
                        p.text(cx, cy + 7., if named.is_some() { 16. } else { 21. }, 700, "middle", FG, &label)
                    }
                    p.hit(x, y, kw, rh, act);
                    x += kw;
                }
            }
        }
    }
    p.out.push_str("</svg>");
    (p.out, p.hits, p.images)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every surface must be valid SVG, also with hostile window titles, and every hit area must be on it.
    #[test]
    fn surfaces() {
        let mut s = State { title: "<b>&\"x".into(), small: vec![("0x1".into(), "<&".into()); 9], spaces: vec![1, 2], space: 2, battery: Some((7, false)), memory: (1., 7.), armed: Some(Act::Off), ..Default::default() };
        s.apps = (0..50).map(|i| App { name: format!("App <{i}>"), exec: "x".into(), icon: None }).collect();
        for (kind, w, h) in [(Kind::Wall, 1600., 1068.), (Kind::Clock, 300., 140.), (Kind::Bar, 1584., 46.), (Kind::Bar, 1052., 46.), (Kind::Dock, 472., 88.), (Kind::Menu, 1020., 660.), (Kind::Panel, 400., 344.), (Kind::Keys, 1600., 310.)] {
            for symbols in [false, true] {
                s.symbols = symbols;
                let (svg, hits, _) = view(kind, w, h, &s, "/none.svg");
                resvg::usvg::Tree::from_str(&svg, &Default::default()).unwrap_or_else(|e| panic!("{kind:?}: {e}"));
                assert!(hits.iter().all(|a| a.w > 0. && a.x >= -1. && a.x + a.w <= w + 9. && a.y + a.h <= h + 1.), "{kind:?}");
            }
        }
        assert_eq!((pages(0), pages(24), pages(25)), (1, 1, 2));
    }
}
