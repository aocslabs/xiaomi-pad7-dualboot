//! Looks and small helpers shared by uke-pengaturan and AocStore.
use eframe::egui::{self, Align, Color32, CornerRadius, FontData, FontFamily, FontId, Layout, Margin, RichText, Sense, Stroke, TextStyle, Ui, Vec2};
use std::{io::Write, process::{Command, Stdio}, sync::Arc};

pub const BG: Color32 = Color32::from_rgb(24, 18, 30);
pub const SIDE: Color32 = Color32::from_rgb(33, 20, 50);
pub const CARD: Color32 = Color32::from_rgb(41, 28, 60);
pub const TILE: Color32 = Color32::from_rgb(58, 28, 98);
pub const ACC: Color32 = Color32::from_rgb(174, 61, 251);
pub const FG: Color32 = Color32::from_rgb(236, 228, 245);
pub const DIM: Color32 = Color32::from_rgb(166, 146, 190);
pub const GOOD: Color32 = Color32::from_rgb(98, 230, 168);

pub fn out(cmd: &str, args: &[&str]) -> String { Command::new(cmd).args(args).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
/// The last line of what a command said, as an error when it failed.
pub fn attempt(cmd: &str, args: &[&str], input: Option<&str>) -> Result<(), String> {
    let mut c = Command::new(cmd).args(args).env("LC_ALL", "C.UTF-8").stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{cmd}: {e}"))?;
    if let (Some(text), Some(mut i)) = (input, c.stdin.take()) { let _ = writeln!(i, "{text}"); }
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    if o.status.success() { return Ok(()) }
    let all = String::from_utf8_lossy(&o.stderr).into_owned() + &String::from_utf8_lossy(&o.stdout);
    Err(all.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("gagal tanpa keterangan").trim().to_string())
}
pub fn launch(cmd: &str, args: &[&str]) { let _ = Command::new("setsid").arg("-f").arg(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status(); }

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
