//! Looks and small helpers shared by uke-pengaturan and AocStore.
pub mod bahasa;
use eframe::egui::{self, Align, Color32, CornerRadius, FontData, FontFamily, FontId, Layout, Margin, RichText, Sense, Stroke, TextStyle, TextureHandle, Ui, Vec2};
use std::{collections::{HashMap, VecDeque}, env, fs, io::Write, path::PathBuf, process::{Command, Stdio}, sync::{mpsc, Arc}, time::Instant};

pub const BG: Color32 = Color32::from_rgb(24, 18, 30);
pub const SIDE: Color32 = Color32::from_rgb(33, 20, 50);
pub const CARD: Color32 = Color32::from_rgb(41, 28, 60);
pub const TILE: Color32 = Color32::from_rgb(58, 28, 98);
pub const ACC: Color32 = Color32::from_rgb(174, 61, 251);
pub const FG: Color32 = Color32::from_rgb(236, 228, 245);
pub const DIM: Color32 = Color32::from_rgb(166, 146, 190);
pub const GOOD: Color32 = Color32::from_rgb(98, 230, 168);

pub fn home() -> PathBuf { env::var_os("HOME").map(PathBuf::from).unwrap_or_default() }
pub fn out(cmd: &str, args: &[&str]) -> String { Command::new(cmd).args(args).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
/// The last line of what a command said, as an error when it failed.
pub fn attempt(cmd: &str, args: &[&str], input: Option<&str>) -> Result<(), String> {
    let mut c = Command::new(cmd).args(args).env("LC_ALL", "C.UTF-8").stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{cmd}: {e}"))?;
    if let (Some(text), Some(mut i)) = (input, c.stdin.take()) { let _ = writeln!(i, "{text}"); }
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    if o.status.success() { return Ok(()) }
    let all = String::from_utf8_lossy(&o.stderr).into_owned() + &String::from_utf8_lossy(&o.stdout);
    Err(all.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(bahasa::t("gagal tanpa keterangan")).trim().to_string())
}
pub fn launch(cmd: &str, args: &[&str]) { let _ = Command::new("setsid").arg("-f").arg(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status(); }

// --- pictures: read, fetched and scaled on their own thread, so scrolling never waits for one

pub enum Pic { Wait, Ready(TextureHandle), None }
/// Decoding untrusted pictures is done by Rust code with limits on size.
fn decode(bytes: &[u8], size: u32) -> Option<egui::ColorImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(8192), Some(8192), Some(160 << 20));
    r.limits(limits);
    let i = r.decode().ok()?;
    // never enlarged; a screenshot is limited by its height
    let i = if i.height() > size || i.width() > size * 2 { i.resize(size * 2, size, image::imageops::FilterType::Triangle) } else { i }.to_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i))
}
pub fn cached(url: &str) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut h);
    home().join(".cache/aocstore/logo").join(format!("{:016x}", h.finish()))
}
fn pictures(wanted: mpsc::Receiver<String>, ready: mpsc::Sender<(String, Option<egui::ColorImage>)>, ctx: egui::Context) {
    let _ = fs::create_dir_all(home().join(".cache/aocstore/logo"));
    while let Ok(first) = wanted.recv() {
        // Newest first: what is on screen now matters more than what was scrolled past.
        let mut batch: Vec<String> = std::iter::once(first).chain(wanted.try_iter()).collect();
        batch.reverse();
        for part in batch.chunks(12) {
            let missing: Vec<&String> = part.iter().filter(|n| n.starts_with("https://") && !cached(n).exists()).collect();
            if !missing.is_empty() {
                let mut c = Command::new("curl");
                c.args(["-sfL", "--proto", "=https", "--proto-redir", "=https", "--max-time", "12", "--max-filesize", "6000000", "--parallel"]);
                for u in &missing { c.arg("-o").arg(cached(u)).arg("--url").arg(u); }
                let _ = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
            }
            for n in part {
                let bytes = if n.starts_with("https://") { fs::read(cached(n)).ok() } else if n.starts_with('/') { fs::read(n).ok() } else { ["128x128", "64x64"].iter().find_map(|z| fs::read(format!("/usr/share/swcatalog/icons/fedora/{z}/{n}")).ok()) };
                if ready.send((n.clone(), bytes.and_then(|b| decode(&b, if n.starts_with('/') { 300 } else if n.starts_with("https://") && !n.contains("avatars.") { 560 } else { 112 })))).is_err() { return }
            }
            ctx.request_repaint();
        }
    }
}
/// Pictures by name: a file, an https address, or an icon of Fedora's catalogue. Asking for one that is not there yet fetches it.
pub struct Pictures { map: HashMap<String, Pic>, want: mpsc::Sender<String>, ready: mpsc::Receiver<(String, Option<egui::ColorImage>)>, late: VecDeque<(String, Option<egui::ColorImage>)> }
impl Pictures {
    pub fn new(ctx: &egui::Context) -> Self {
        let ((want, wanted), (tx, ready), ctx) = (mpsc::channel(), mpsc::channel(), ctx.clone());
        std::thread::spawn(move || pictures(wanted, tx, ctx));
        Pictures { map: HashMap::new(), want, ready, late: VecDeque::new() }
    }
    /// Once per frame; at most two pictures go to the GPU each time.
    pub fn poll(&mut self, ctx: &egui::Context) {
        self.late.extend(self.ready.try_iter());
        for _ in 0..2 {
            let Some((name, img)) = self.late.pop_front() else { return };
            let pic = img.map_or(Pic::None, |i| Pic::Ready(ctx.load_texture(&name, i, egui::TextureOptions::LINEAR)));
            self.map.insert(name, pic);
        }
        if !self.late.is_empty() { ctx.request_repaint() }
    }
    pub fn get(&mut self, name: &str) -> &Pic {
        if !self.map.contains_key(name) { self.map.insert(name.into(), Pic::Wait); let _ = self.want.send(name.into()); }
        &self.map[name]
    }
}

/// What reaches egui from the screen, put right for a tablet. Call it from `raw_input_hook`.
#[derive(Default)]
pub struct Hand { trail: VecDeque<(Instant, egui::Pos2)>, coast: Option<(egui::Pos2, Vec2, Instant)> }
impl Hand {
    /// Seconds in which a fling loses about two thirds of its speed. Higher glides further.
    const GLIDE: f32 = 0.8;
    pub fn input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) { self.input_at(ctx, raw, Instant::now()) }
    fn input_at(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput, now: Instant) {
        typed(raw);
        for e in &raw.events {
            let egui::Event::Touch { phase, pos, .. } = e else { continue };
            match phase {
                egui::TouchPhase::Start => { self.coast = None; self.trail = VecDeque::from([(now, *pos)]) }
                egui::TouchPhase::Move => { self.trail.push_back((now, *pos)); while self.trail.len() > 2 && now - self.trail[0].0 > std::time::Duration::from_millis(90) { self.trail.pop_front(); } }
                egui::TouchPhase::Cancel => self.trail.clear(),
                egui::TouchPhase::End => {
                    // egui itself forgets the speed the moment the finger leaves, so the list would stop dead.
                    let (Some(a), Some(b)) = (self.trail.front().copied(), self.trail.back().copied()) else { continue };
                    let t = (b.0 - a.0).as_secs_f32();
                    if t > 0.004 && now - b.0 < std::time::Duration::from_millis(60) {
                        let mut v = (b.1 - a.1) / t;
                        // a list moves along one axis; the other is only an unsteady hand
                        if v.x.abs() > v.y.abs() { v.y = 0. } else { v.x = 0. }
                        if v.length() > 120. { self.coast = Some((b.1, v.clamp(Vec2::splat(-7000.), Vec2::splat(7000.)), now)) }
                    }
                    self.trail.clear();
                }
            }
        }
        let Some((pos, v, last)) = self.coast else { return };
        let dt = (now - last).as_secs_f32().min(0.05);
        if dt > 0. {
            let slower = v * (-dt / Self::GLIDE).exp();
            let way = (v + slower) * 0.5 * dt;
            raw.events.push(egui::Event::PointerMoved(pos));
            // Steps under 8 points are taken as they are; egui would smear larger ones over several frames.
            let n = (way.length() / 7.).ceil().max(1.);
            for _ in 0..n as usize { raw.events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: way / n, modifiers: Default::default() }) }
            self.coast = Some((pos, slower, now));
            if slower.length() < 25. { self.coast = None; raw.events.push(egui::Event::PointerGone) }
        }
        ctx.request_repaint();
    }
}
/// On-screen keyboards commit each letter through the input method. egui only takes the first of those, because it expects a new
/// composition before every commit; as plain text all of them arrive.
fn typed(raw: &mut egui::RawInput) {
    raw.events = std::mem::take(&mut raw.events).into_iter().filter_map(|e| match e {
        egui::Event::Ime(egui::ImeEvent::Commit(t)) => Some(if t == "\n" || t == "\r" { egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() } } else { egui::Event::Text(t) }),
        egui::Event::Ime(_) => None,
        e => Some(e),
    }).collect();
}
/// Violet colours, Nunito, and controls sized for a finger.
pub fn dress(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(d) = std::fs::read("/usr/share/fonts/vernnobile-nunito-fonts/Nunito-SemiBold.otf") {
        fonts.font_data.insert("nunito".into(), Arc::new(FontData::from_owned(d)));
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "nunito".into());
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut(|s| {
        s.text_styles = [(TextStyle::Heading, 25.), (TextStyle::Body, 16.), (TextStyle::Button, 16.), (TextStyle::Monospace, 14.), (TextStyle::Small, 13.)].map(|(t, z)| (t, FontId::proportional(z))).into();
        s.interaction.selectable_labels = false; // a finger on text means scrolling, not selecting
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
}

// --- building blocks

pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new().fill(CARD).corner_radius(16).inner_margin(Margin::symmetric(18, 14)).show(ui, |ui| { ui.set_min_width(ui.available_width()); ui.horizontal(body).inner }).inner
}
/// A full-width line that can be tapped anywhere.
pub fn row(ui: &mut Ui, title: &str, detail: &str, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.), Sense::click());
    if !ui.is_rect_visible(rect) { return false }
    ui.painter().rect_filled(rect, 14., if r.is_pointer_button_down_on() { TILE } else { CARD });
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(18., 0.))).layout(Layout::left_to_right(Align::Center)));
    inner.add(egui::Label::new(RichText::new(title).color(if on { GOOD } else { FG })).selectable(false).truncate());
    inner.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add(egui::Label::new(RichText::new(detail).color(DIM).size(14.)).selectable(false).truncate()));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{title} {detail}")));
    r.clicked()
}
pub fn switch(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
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
pub fn choice(ui: &mut Ui, label: &str, options: &[(String, bool, String)], set: &mut Option<String>) {
    if options.is_empty() { return }
    card(ui, |ui| ui.vertical(|ui| {
        ui.label(label);
        ui.horizontal_wrapped(|ui| for (l, on, v) in options { if ui.add(egui::Button::new(l).fill(if *on { ACC } else { TILE })).clicked() && !on { *set = Some(v.clone()) } });
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A short flick must carry the list on after the finger has left, ever slower, and then end.
    #[test]
    fn fling() {
        let (ctx, mut hand, start) = (egui::Context::default(), Hand::default(), Instant::now());
        let (mut offset, mut seen) = (0., vec![]);
        for n in 0..600u64 {
            let k = n as i64 - 5;
            let pos = egui::pos2(200., 400. - k.clamp(0, 12) as f32 * 8.);
            let touch = |phase| egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos, force: None };
            let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            let events = match k { 0 => vec![touch(egui::TouchPhase::Start), egui::Event::PointerMoved(pos), button(true)], 1..=12 => vec![touch(egui::TouchPhase::Move), egui::Event::PointerMoved(pos)], 13 => vec![touch(egui::TouchPhase::End), button(false), egui::Event::PointerGone], _ => vec![] };
            let mut raw = egui::RawInput { events, time: Some(n as f64 / 144.), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400., 600.))), ..Default::default() };
            hand.input_at(&ctx, &mut raw, start + std::time::Duration::from_micros(n * 6944));
            let _ = ctx.run(raw, |ctx| { egui::CentralPanel::default().show(ctx, |ui| offset = egui::ScrollArea::vertical().show_rows(ui, 50., 1000, |ui, r| for _ in r { let _ = ui.allocate_exact_size(Vec2::new(300., 50.), Sense::click()); }).state.offset.y); });
            seen.push(offset);
        }
        let (left, end) = (seen[18], *seen.last().unwrap());
        assert!(left > 60., "the finger moved 96 points, the list {left}");
        assert!(end - left > 500., "glided only {}", end - left);
        assert!(seen.windows(2).all(|w| w[1] >= w[0] - 0.01), "the list jumped back");
        assert!(seen[599] - seen[560] < 1., "never came to rest");
        let step: Vec<f32> = seen[21..300].windows(2).map(|w| w[1] - w[0]).collect();
        assert!(step.windows(2).all(|w| w[1] <= w[0] + 0.6), "uneven: {:?}", &step[..30]);
    }
    /// Types a word the way the tablet's keyboard does: one commit per letter.
    #[test]
    fn keyboard_letters() {
        let (ctx, mut text) = (egui::Context::default(), String::new());
        let id = egui::Id::new("cari");
        for letter in ["", "f", "i", "r", "e", "\n"] {
            let mut raw = egui::RawInput { focused: true, ..Default::default() };
            if letter.is_empty() { raw.events.push(egui::Event::Ime(egui::ImeEvent::Enabled)) } else { raw.events.push(egui::Event::Ime(egui::ImeEvent::Commit(letter.into()))) }
            typed(&mut raw);
            let _ = ctx.run(raw, |ctx| { egui::CentralPanel::default().show(ctx, |ui| { ui.memory_mut(|m| m.request_focus(id)); ui.add(egui::TextEdit::singleline(&mut text).id(id)); }); });
        }
        assert_eq!(text, "fire");
    }
}
