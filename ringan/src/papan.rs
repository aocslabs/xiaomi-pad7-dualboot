//! What the keyboard looks like: which keys, where, and their picture as SVG. No Wayland in here, so all of it is tested on any computer.
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Style { #[default] Full, Left, Right, Small, Split }
pub const STYLES: [(Style, &str); 5] = [(Style::Full, "penuh"), (Style::Left, "kiri"), (Style::Right, "kanan"), (Style::Small, "kecil"), (Style::Split, "terbelah")];

/// ~/.config/aocsyslabs/keyboard: lines "gaya=penuh", "lebar=100", "tinggi=38", "lengkap=ya". Pengaturan > Keyboard writes it.
#[derive(Clone, PartialEq, Debug)]
pub struct Setup { pub style: Style, pub width: f32, pub height: f32, pub extra: bool }
impl Default for Setup { fn default() -> Self { Setup { style: Style::Full, width: 1., height: 0.38, extra: true } } }
impl Setup {
    pub fn parse(t: &str) -> Self {
        let get = |k: &str| t.lines().find_map(|l| l.split_once('=').filter(|x| x.0.trim() == k).map(|x| x.1.trim()));
        let part = |k: &str, d: f32, lo: f32, hi: f32| get(k).and_then(|v| v.parse::<f32>().ok()).map_or(d, |v| (v / 100.).clamp(lo, hi));
        Setup { style: STYLES.iter().find(|s| Some(s.1) == get("gaya")).map_or(Style::Full, |s| s.0), width: part("lebar", 1., 0.5, 1.), height: part("tinggi", 0.38, 0.24, 0.6), extra: get("lengkap") != Some("tidak") }
    }
    pub fn text(&self) -> String { format!("gaya={}\nlebar={:.0}\ntinggi={:.0}\nlengkap={}\n", STYLES.iter().find(|s| s.0 == self.style).unwrap().1, self.width * 100., self.height * 100., if self.extra { "ya" } else { "tidak" }) }
    pub fn next(&mut self) { let n = STYLES.iter().position(|s| s.0 == self.style).unwrap(); self.style = STYLES[(n + 1) % STYLES.len()].0 }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Layer { #[default] Letters, Signs, Function }
#[derive(Clone, Default, Debug)]
pub struct State { pub setup: Setup, pub layer: Layer, pub shift: u8, pub ctrl: bool, pub alt: bool, pub sup: bool, pub pressed: Vec<String> }

/// `name` is typed as it is; a leading ^ marks a key that does something.
#[derive(Clone, PartialEq, Debug)]
pub struct Key { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub name: &'static str }

pub const BAR: f32 = 42.; // the strip with style, grip and hide: tall enough for a finger
fn rows(s: &State) -> Vec<Vec<&'static str>> {
    let split = |s: &'static str| s.split(' ').collect::<Vec<_>>();
    let mut r = match s.layer {
        Layer::Letters => vec![split("q w e r t y u i o p"), split("a s d f g h j k l"), split("^Shift z x c v b n m ^Back"), split("^signs , / ^Space . ' ^Enter")],
        Layer::Signs => vec![split("1 2 3 4 5 6 7 8 9 0"), split("@ # $ % & - + ( ) ="), split("* \" : ; ! ? _ ~ ^Back"), split("^abc [ ] { } ^Space < > | \\ ` ^Enter")],
        Layer::Function => vec![split("^F1 ^F2 ^F3 ^F4 ^F5 ^F6"), split("^F7 ^F8 ^F9 ^F10 ^F11 ^F12"), split("^Home ^End ^PgUp ^PgDn ^Ins ^Del ^Back"), split("^abc ^Space ^Enter")],
    };
    if s.setup.extra { r.push(split("^Esc ^Tab ^Ctrl ^Super ^Alt ^fn ^Left ^Down ^Up ^Right")) }
    r
}
fn share(k: &str) -> f32 { match k { "^Space" => 4., "^Enter" | "^signs" | "^abc" | "^Shift" | "^Back" => 1.5, _ => 1. } }

/// Where the keys are drawn: one block, or two for thumbs. (left, width)
pub fn blocks(setup: &Setup, w: f32) -> Vec<(f32, f32)> {
    let one = (w * 0.44).clamp(330., 620.).min(w) * setup.width.max(0.7);
    match setup.style {
        Style::Full => { let z = w * setup.width; vec![((w - z) / 2., z)] }
        Style::Small => { let z = (w * 0.58).max(360.).min(w) * setup.width; vec![((w - z) / 2., z)] }
        Style::Left => vec![(0., one)],
        Style::Right => vec![(w - one, one)],
        Style::Split => { let z = (w * 0.36 * setup.width).clamp(170., w / 2.); vec![(0., z), (w - z, z)] }
    }
}
pub fn keys(s: &State, w: f32, h: f32) -> Vec<Key> {
    let (rows, blocks) = (rows(s), blocks(&s.setup, w));
    let rh = (h - BAR - 4.) / rows.len() as f32;
    let mut v = vec![];
    for (n, row) in rows.iter().enumerate() {
        let y = BAR + n as f32 * rh;
        let mut line = |keys: &[&'static str], (left, width): (f32, f32), full: f32| {
            let sum: f32 = keys.iter().map(|k| share(k)).sum();
            let unit = (width - 8.) / sum.max(full);
            let mut x = left + 4. + (sum.max(full) - sum) * unit / 2.;
            for k in keys { v.push(Key { x, y, w: share(k) * unit, h: rh, name: k }); x += share(k) * unit }
        };
        // Letter rows keep one key size, so the home row sits between the keys above it.
        let full = if n < 2 && s.layer != Layer::Function { 10. } else { 0. };
        if blocks.len() == 1 { line(row, blocks[0], full) } else {
            let total: f32 = row.iter().map(|k| share(k)).sum();
            // Both thumbs get the space bar.
            if let Some(sp) = row.iter().position(|k| *k == "^Space") { line(&row[..=sp], blocks[0], 0.); line(&row[sp..], blocks[1], 0.); continue }
            let (mut at, mut sum) = (0, 0.);
            while sum + share(row[at]) / 2. < total / 2. { sum += share(row[at]); at += 1 }
            line(&row[..at], blocks[0], 5.); line(&row[at..], blocks[1], 5.);
        }
    }
    // The bar on top: change style, drag to resize, hide.
    let (first, last) = (blocks[0], *blocks.last().unwrap());
    v.push(Key { x: first.0 + 4., y: 0., w: 88., h: BAR, name: "^style" });
    v.push(Key { x: last.0 + last.1 - 92., y: 0., w: 88., h: BAR, name: "^hide" });
    v.push(Key { x: first.0 + 96., y: 0., w: if blocks.len() == 1 { first.1 - 192. } else { first.1 - 100. }, h: BAR, name: "^grip" });
    v
}
pub fn find<'a>(keys: &'a [Key], x: f32, y: f32) -> Option<&'a Key> { keys.iter().find(|k| x >= k.x && x < k.x + k.w && y >= k.y && y < k.y + k.h) }
/// What a letter key types now.
pub fn typed(name: &str, shift: bool) -> String { if shift { match name { "," => "<".into(), "." => ">".into(), "/" => "?".into(), "'" => "\"".into(), n => n.to_uppercase() } } else { name.into() } }

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn glyph(k: &str, style: Style) -> Option<&'static str> {
    Some(match k {
        "^Left" => "M20 12H4M10 6l-6 6 6 6", "^Right" => "M4 12h16M14 6l6 6-6 6", "^Up" => "M12 20V4M6 10l6-6 6 6", "^Down" => "M12 4v16M6 14l6 6 6-6", "^hide" => "M5 9l7 7 7-7",
        "^Back" => "M9 5h12v14H9l-6-7ZM12 9.5l5 5M17 9.5l-5 5", "^Shift" => "M12 4l8 8h-4v7H8v-7H4Z", "^Enter" => "M20 5v8H5M10 8l-5 5 5 5",
        "^style" => match style { Style::Full => "M2 7h20v10H2Z", Style::Left => "M2 7h20v10H2ZM11 7v10", Style::Right => "M2 7h20v10H2ZM13 7v10", Style::Small => "M6 8h12v8H6Z", Style::Split => "M2 7h7v10H2ZM15 7h7v10h-7Z" },
        _ => return None,
    })
}
pub fn svg(s: &State, w: f32, h: f32, keys: &[Key]) -> String {
    let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\">");
    for (x, z) in blocks(&s.setup, w) {
        let _ = write!(o, "<rect x=\"{x}\" y=\"0\" width=\"{z}\" height=\"{}\" rx=\"16\" fill=\"#18121E\"/><rect x=\"{}\" y=\".75\" width=\"{}\" height=\"{}\" rx=\"15\" fill=\"none\" stroke=\"#7410D2\" stroke-width=\"1.5\"/>", h + 20., x + 0.75, z - 1.5, h + 20.);
    }
    let text = |o: &mut String, x: f32, y: f32, size: f32, color: &str, t: &str| { let _ = write!(o, "<text x=\"{x}\" y=\"{y}\" font-family=\"Nunito\" font-size=\"{size}\" font-weight=\"700\" text-anchor=\"middle\" fill=\"{color}\">{}</text>", esc(t)); };
    for k in keys {
        let (cx, cy) = (k.x + k.w / 2., k.y + k.h / 2.);
        if k.name == "^grip" { let _ = write!(o, "<rect x=\"{}\" y=\"{}\" width=\"52\" height=\"5\" rx=\"2.5\" fill=\"#8A6FB0\"/>", cx - 26., cy - 2.5); continue }
        let down = s.pressed.iter().any(|p| p == k.name);
        let on = down || match k.name { "^Shift" => s.shift > 0, "^Ctrl" => s.ctrl, "^Alt" => s.alt, "^Super" => s.sup, "^fn" => s.layer == Layer::Function, _ => false };
        let flat = matches!(k.name, "^style" | "^hide");
        let fill = if on { "#AE3DFB" } else if flat { "none" } else if k.name.starts_with('^') { "#2E164E" } else { "#3A2752" };
        let gap = if k.w < 40. { 1.5 } else { 2.5 };
        let _ = write!(o, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{fill}\"/>", k.x + gap, k.y + gap, k.w - gap * 2., k.h - gap * 2., (k.h * 0.2).min(11.));
        if let Some(d) = glyph(k.name, s.setup.style) {
            let z = (k.h * 0.46).min(k.w * 0.62).min(if flat { 20. } else { 25. });
            // a locked shift is filled
            let inside = if k.name == "^Shift" && s.shift == 2 { "#fff" } else { "none" };
            let _ = write!(o, "<path transform=\"translate({} {}) scale({})\" d=\"{d}\" fill=\"{inside}\" stroke=\"#ECE4F5\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>", cx - z / 2., cy - z / 2., z / 24.);
            continue;
        }
        let label = match k.name { "^signs" => "?123".into(), "^abc" => "abc".into(), "^Space" => String::new(), "^fn" => "Fn".into(), n if n.starts_with('^') => n[1..].to_string(), n => typed(n, s.shift > 0) };
        let room = k.w * if label.chars().count() > 2 { 0.8 } else { 1. };
        let size = (k.h * if k.name.starts_with('^') { 0.3 } else { 0.42 }).min(room / label.chars().count().max(1) as f32 * 1.55).clamp(9., if k.name.starts_with('^') { 16. } else { 23. });
        text(&mut o, cx, cy + size * 0.35, size, "#ECE4F5", &label);
    }
    o + "</svg>"
}

/// Linux key code of a key, and whether it needs Shift on a US layout. For shortcuts and for programs that take no text.
pub fn code(name: &str) -> Option<(u32, bool)> {
    let plain = [("`1234567890-=", [41, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13].as_slice()), ("qwertyuiop[]\\", &[16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 43]), ("asdfghjkl;'", &[30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40]), ("zxcvbnm,./", &[44, 45, 46, 47, 48, 49, 50, 51, 52, 53])];
    let shifted = ["~!@#$%^&*()_+", "QWERTYUIOP{}|", "ASDFGHJKL:\"", "ZXCVBNM<>?"];
    if let Some(n) = name.strip_prefix('^').filter(|n| !n.is_empty()) {
        let c = match n { "Esc" => 1, "Back" => 14, "Tab" => 15, "Enter" => 28, "Space" => 57, "Home" => 102, "Up" => 103, "PgUp" => 104, "Left" => 105, "Right" => 106, "End" => 107, "Down" => 108, "PgDn" => 109, "Ins" => 110, "Del" => 111, "Super" => 125, "F11" => 87, "F12" => 88, f => 58 + f.strip_prefix('F')?.parse::<u32>().ok().filter(|n| (1..=10).contains(n))? };
        return Some((c, false));
    }
    let c = name.chars().next()?;
    if c == ' ' { return Some((57, false)) }
    for (r, (keys, codes)) in plain.iter().enumerate() {
        if let Some(n) = keys.chars().position(|k| k == c) { return Some((codes[n], false)) }
        if let Some(n) = shifted[r].chars().position(|k| k == c) { return Some((codes[n], true)) }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    /// In every style, size and layer each key is on the keyboard, and none overlap.
    #[test]
    fn layouts() {
        for (w, h) in [(1600., 400.), (1068., 360.), (1208., 300.)] { for (style, _) in STYLES { for layer in [Layer::Letters, Layer::Signs, Layer::Function] { for extra in [true, false] { for width in [0.5, 0.75, 1.] {
            let s = State { setup: Setup { style, width, height: 0.38, extra }, layer, shift: 1, ..Default::default() };
            let k = keys(&s, w, h);
            for (n, a) in k.iter().enumerate() {
                assert!(a.x >= 0. && a.x + a.w <= w + 0.1 && a.y >= 0. && a.y + a.h <= h && a.w > 12. && a.h > 20., "{style:?} {layer:?} {a:?}");
                assert!(blocks(&s.setup, w).iter().any(|b| a.x >= b.0 - 0.1 && a.x + a.w <= b.0 + b.1 + 0.1), "{style:?}: {a:?} is outside the part that takes touches");
                for b in &k[..n] { assert!(a.x + a.w <= b.x + 0.1 || b.x + b.w <= a.x + 0.1 || a.y + a.h <= b.y + 0.1 || b.y + b.h <= a.y + 0.1, "{style:?} {layer:?}: {a:?} over {b:?}") }
            }
            assert!(!svg(&s, w, h, &k).contains("NaN"));
        } } } } }
    }
    #[test]
    fn all_keys_there() {
        let s = State::default();
        let names: Vec<&str> = keys(&s, 1600., 400.).iter().map(|k| k.name).collect();
        for n in ["^Esc", "^Tab", "^Ctrl", "^Super", "^Alt", "^Left", "^Down", "^Up", "^Right", "^Shift", "^Back", "^Enter", "^Space", "q", "m"] { assert!(names.contains(&n), "{n}") }
        for layer in [Layer::Letters, Layer::Signs, Layer::Function] {
            for k in keys(&State { layer, ..Default::default() }, 1600., 400.) { if !["^Shift", "^Ctrl", "^Alt", "^fn", "^signs", "^abc", "^style", "^hide", "^grip"].contains(&k.name) { assert!(code(k.name).is_some(), "{} has no key code", k.name) } }
        }
        assert_eq!((code("a"), code("A"), code("?"), code("^F12"), code("^F1"), code("^Up"), code("é")), (Some((30, false)), Some((30, true)), Some((53, true)), Some((88, false)), Some((59, false)), Some((103, false)), None));
    }
    #[test]
    fn setup() {
        let mut s = Setup { style: Style::Right, width: 0.8, height: 0.3, extra: false };
        assert_eq!(Setup::parse(&s.text()), s);
        assert_eq!(Setup::parse("tinggi=900\nlebar=1\ngaya=x"), Setup { height: 0.6, width: 0.5, ..Default::default() });
        for _ in 0..5 { s.next() }
        assert_eq!(s.style, Style::Right);
        assert_eq!((typed("a", true), typed(",", true), typed("a", false)), ("A".into(), "<".into(), "a".into()));
    }
}
