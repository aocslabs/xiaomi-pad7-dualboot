//! One on-screen keyboard for KDE and Hyprland. It opens by itself when a text field is touched, and takes its place at the bottom,
//! so the compositor moves the window up and what is typed stays in view.
//!   KDE       KWin starts it as its input method (zwp_input_method_v1, WAYLAND_SOCKET).
//!   Hyprland  a layer surface that reserves its height (zwp_input_method_v2 and zwp_virtual_keyboard_v1).
mod papan;
use papan::{keys, svg, Key, Layer as Page, Setup, State};
use resvg::{tiny_skia::{Pixmap, Transform as Matrix}, usvg};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm, delegate_touch,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{generic::Generic, timer::{TimeoutAction, Timer}, EventLoop, Interest, LoopHandle, Mode, PostAction},
        calloop_wayland_source::WaylandSource,
        client::{event_created_child, globals::{registry_queue_init, BindError}, protocol::{wl_output::{Transform, WlOutput}, wl_pointer::WlPointer, wl_seat::WlSeat, wl_shm::Format, wl_surface::WlSurface, wl_touch::WlTouch}, Connection, Dispatch, QueueHandle},
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{pointer::{PointerEvent, PointerEventKind, PointerHandler}, touch::TouchHandler, Capability, SeatHandler, SeatState},
    shell::{wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure}, WaylandSurface},
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use std::{collections::HashMap, env, fs, io::{Read, Write}, os::{fd::AsFd, unix::net::{UnixListener, UnixStream}}, path::PathBuf, time::{Duration, Instant}};
use wayland_protocols::wp::input_method::zv1::client::{zwp_input_method_context_v1::{self, ZwpInputMethodContextV1}, zwp_input_method_v1::{self, ZwpInputMethodV1}, zwp_input_panel_surface_v1::{self, ZwpInputPanelSurfaceV1}, zwp_input_panel_v1::{self, ZwpInputPanelV1}};
use wayland_protocols_misc::{
    zwp_input_method_v2::client::{zwp_input_method_manager_v2::{self, ZwpInputMethodManagerV2}, zwp_input_method_v2::{self, ZwpInputMethodV2}},
    zwp_virtual_keyboard_v1::client::{zwp_virtual_keyboard_manager_v1::{self, ZwpVirtualKeyboardManagerV1}, zwp_virtual_keyboard_v1::{self, ZwpVirtualKeyboardV1}},
};

use wayland_protocols_plasma::fake_input::client::org_kde_kwin_fake_input::{self, OrgKdeKwinFakeInput};

const SHIFT: u32 = 1;
const CTRL: u32 = 4;
const ALT: u32 = 8;
const SUPER: u32 = 64;
/// The compositor resolves the includes; US letters, as on the keys.
const KEYMAP: &str = "xkb_keymap { xkb_keycodes { include \"evdev+aliases(qwerty)\" }; xkb_types { include \"complete\" }; xkb_compat { include \"complete\" }; xkb_symbols { include \"pc+us+inet(evdev)\" }; };\0";

enum Link {
    // Text goes through the input method; keys and shortcuts through KWin's own keyboard path, so Super and Alt+Tab reach KWin as well.
    Kwin { panel: ZwpInputPanelV1, fake: Option<OrgKdeKwinFakeInput>, shown: Option<(WlSurface, ZwpInputPanelSurfaceV1)>, context: Option<ZwpInputMethodContextV1>, serial: u32 },
    Wlr { layers: LayerShell, shown: Option<LayerSurface>, im: Option<ZwpInputMethodV2>, vk: Option<ZwpVirtualKeyboardV1>, done: u32, active: bool, wanted: bool },
}
struct Board {
    registry: RegistryState, seats: SeatState, outputs: OutputState, compositor: CompositorState, shm: Shm, qh: QueueHandle<Board>, timers: LoopHandle<'static, Board>,
    link: Link, state: State, keys: Vec<Key>, size: (f32, f32), scale: i32, drawn: String, opt: usvg::Options<'static>,
    fingers: HashMap<i32, String>, round: u64, drag: Option<(i32, f32, f32)>, started: Instant, dismissed: Option<Instant>, has_touch: bool, quit: bool,
}
fn setup_file() -> PathBuf { PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config/aocsyslabs/keyboard") }
fn control() -> PathBuf { PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join("uke-keyboard.sock") }
/// Somebody who plugged in a real keyboard does not want this one to pop up. Looks for a device with letters and a space bar.
fn real_keyboard() -> bool {
    fs::read_dir("/sys/class/input").into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("event")).any(|e| {
        let t = fs::read_to_string(e.path().join("device/capabilities/key")).unwrap_or_default();
        has_letters(&t) && !fs::read_to_string(e.path().join("device/name")).unwrap_or_default().to_lowercase().contains("virtual")
    })
}
/// The last word holds keys 0 to 63: Q to P are bits 16 to 25, the space bar is bit 57.
fn has_letters(capabilities: &str) -> bool { capabilities.split_whitespace().last().and_then(|w| u64::from_str_radix(w, 16).ok()).is_some_and(|w| { let want = (0x3ffu64 << 16) | (1 << 57); w & want == want }) }

impl Board {
    fn time(&self) -> u32 { self.started.elapsed().as_millis() as u32 }
    fn surface(&self) -> Option<WlSurface> { match &self.link { Link::Kwin { shown, .. } => shown.as_ref().map(|s| s.0.clone()), Link::Wlr { shown, .. } => shown.as_ref().map(|s| s.wl_surface().clone()) } }
    /// Logical size and scale of the screen, as it is turned now.
    fn screen(&self) -> (f32, f32, i32) {
        let info = self.outputs.outputs().next().and_then(|o| self.outputs.info(&o));
        let (w, h) = info.as_ref().and_then(|i| i.logical_size).filter(|s| s.0 > 0).unwrap_or((1600, 1068));
        (w as f32, h as f32, info.map_or(2, |i| i.scale_factor).max(1))
    }
    fn measure(&mut self) { let (w, h, scale) = self.screen(); (self.size, self.scale) = ((w, (h * self.state.setup.height).clamp(190., h * 0.62).round()), scale) }

    fn show(&mut self) {
        if self.surface().is_some() { return }
        self.state = State { setup: Setup::parse(&fs::read_to_string(setup_file()).unwrap_or_default()), ..Default::default() };
        self.measure();
        self.drawn.clear();
        let surface = self.compositor.create_surface(&self.qh);
        match &mut self.link {
            Link::Kwin { panel, shown, .. } => {
                let p = panel.get_input_panel_surface(&surface, &self.qh, ());
                if let Some(o) = self.outputs.outputs().next() { p.set_toplevel(&o, zwp_input_panel_surface_v1::Position::CenterBottom as u32) }
                *shown = Some((surface, p));
                self.draw();
            }
            Link::Wlr { layers, shown, .. } => {
                let l = layers.create_layer_surface(&self.qh, surface, Layer::Overlay, Some("uke-keyboard"), None);
                l.set_anchor(Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
                l.set_size(0, self.size.1 as u32);
                l.set_exclusive_zone(self.size.1 as i32); // windows give way, as on KDE
                l.set_keyboard_interactivity(KeyboardInteractivity::None);
                l.commit();
                *shown = Some(l);
            }
        }
    }
    fn hide(&mut self) {
        self.fingers.clear(); self.round += 1; self.drag = None; self.state.pressed.clear();
        match &mut self.link { Link::Kwin { shown, .. } => if let Some((s, _)) = shown.take() { s.destroy() }, Link::Wlr { shown, .. } => *shown = None }
        // SAFETY: plain libc call; gives the memory used for drawing back.
        unsafe { libc::malloc_trim(0); }
    }
    fn draw(&mut self) {
        let Some(surface) = self.surface() else { return };
        let (w, h) = self.size;
        if w < 1. { return }
        self.keys = keys(&self.state, w, h);
        let picture = svg(&self.state, w, h, &self.keys);
        if picture == self.drawn { return }
        let Ok(tree) = usvg::Tree::from_str(&picture, &self.opt) else { return };
        let z = self.scale;
        let Some(mut p) = Pixmap::new(w as u32 * z as u32, h as u32 * z as u32) else { return };
        resvg::render(&tree, Matrix::from_scale(z as f32, z as f32), &mut p.as_mut());
        let (pw, ph) = (p.width() as i32, p.height() as i32);
        let Ok(mut pool) = SlotPool::new((pw * ph * 4) as usize, &self.shm) else { return };
        let Ok((buffer, canvas)) = pool.create_buffer(pw, ph, pw * 4, Format::Argb8888) else { return };
        for (o, c) in canvas.chunks_exact_mut(4).zip(p.data().chunks_exact(4)) { o.copy_from_slice(&[c[2], c[1], c[0], c[3]]) }
        // Beside a one-handed keyboard the window underneath can still be touched.
        if let Ok(r) = Region::new(&self.compositor) {
            for (x, width) in papan::blocks(&self.state.setup, w) { r.add(x as i32, 0, width.ceil() as i32, h as i32) }
            // KWin centres what takes touches; two single points in the corners keep the surface as wide as the screen.
            if matches!(self.link, Link::Kwin { .. }) { r.add(0, h as i32 - 1, 1, 1); r.add(w as i32 - 1, h as i32 - 1, 1, 1) }
            surface.set_input_region(Some(r.wl_region()));
        }
        surface.set_buffer_scale(z);
        surface.damage_buffer(0, 0, pw, ph);
        let _ = buffer.attach_to(&surface);
        surface.commit();
        self.drawn = picture;
    }
    /// A new height or style: the reserved space follows.
    fn reshape(&mut self) {
        self.measure();
        self.drawn.clear();
        if let Link::Wlr { shown: Some(l), .. } = &self.link { l.set_size(0, self.size.1 as u32); l.set_exclusive_zone(self.size.1 as i32); l.commit() } else { self.draw() }
    }
    fn save(&self) { let _ = fs::create_dir_all(setup_file().parent().unwrap()).and_then(|_| fs::write(setup_file(), self.state.setup.text())); }

    // --- sending

    fn text(&mut self, t: &str) {
        match &self.link {
            Link::Kwin { context: Some(c), serial, .. } => return c.commit_string(*serial, t.into()),
            Link::Wlr { im: Some(im), done, active: true, .. } => { im.commit_string(t.into()); return im.commit(*done) }
            _ => {}
        }
        for c in t.chars() { if let Some((code, shift)) = papan::code(&c.to_string()) { self.press(code, if shift { SHIFT } else { 0 }) } }
    }
    fn press(&mut self, code: u32, mods: u32) {
        let now = self.time();
        match &self.link {
            Link::Kwin { fake: Some(f), .. } => {
                let held: Vec<u32> = [(SHIFT, 42), (CTRL, 29), (ALT, 56), (SUPER, 125)].iter().filter(|m| mods & m.0 > 0).map(|m| m.1).collect();
                for m in &held { f.keyboard_key(*m, 1) }
                f.keyboard_key(code, 1);
                f.keyboard_key(code, 0);
                for m in held.iter().rev() { f.keyboard_key(*m, 0) }
            }
            Link::Wlr { vk: Some(v), .. } => {
                if mods > 0 { v.modifiers(mods, 0, 0, 0) }
                v.key(now, code, 1);
                v.key(now + 1, code, 0);
                if mods > 0 { v.modifiers(0, 0, 0, 0) }
            }
            _ => {}
        }
    }
    fn act(&mut self, name: &str) {
        let s = &mut self.state;
        match name {
            "^Shift" => return s.shift = (s.shift + 1) % 3,
            "^Ctrl" => return s.ctrl = !s.ctrl,
            "^Alt" => return s.alt = !s.alt,
            // On its own it opens the menu, like on a real keyboard; that happens on the second tap.
            "^Super" if !s.sup => return s.sup = true,
            "^signs" => return s.layer = Page::Signs,
            "^abc" => return s.layer = Page::Letters,
            "^fn" => return s.layer = if s.layer == Page::Function { Page::Letters } else { Page::Function },
            "^style" => { s.setup.next(); self.save(); return self.reshape() }
            "^hide" => {
                // KWin has to know, or it would not open the keyboard again for the same field.
                // ... and before the keyboard goes, or a text field that updates itself opens it again at once.
                if matches!(self.link, Link::Kwin { .. }) { let _ = std::process::Command::new("busctl").args(["--user", "set-property", "org.kde.KWin", "/VirtualKeyboard", "org.kde.kwin.VirtualKeyboard", "active", "b", "false"]).status(); }
                self.dismissed = Some(Instant::now());
                return self.hide();
            }
            "^grip" => return,
            _ => {}
        }
        let mods = if s.ctrl { CTRL } else { 0 } | if s.alt { ALT } else { 0 } | if s.sup && name != "^Super" { SUPER } else { 0 };
        let shift = s.shift > 0;
        // one tap on a modifier lasts for one key; a locked shift stays
        (s.ctrl, s.alt, s.sup) = (false, false, false);
        if s.shift == 1 { s.shift = 0 }
        if name == "^Space" && mods == 0 { return self.text(" ") }
        if !name.starts_with('^') && mods == 0 { let t = papan::typed(name, shift); return self.text(&t) }
        if let Some((code, needs)) = papan::code(name) { self.press(code, mods | if needs || shift { SHIFT } else { 0 }) }
    }

    // --- fingers

    fn down(&mut self, id: i32, at: (f64, f64)) {
        let Some(k) = papan::find(&self.keys, at.0 as f32, at.1 as f32) else { return };
        let name = k.name.to_string();
        if name == "^grip" { self.drag = Some((id, at.1 as f32, self.size.1)); return }
        self.fingers.insert(id, name.clone());
        self.state.pressed.push(name.clone());
        // Style and hide wait for the finger to leave, so it does not land on what comes next.
        if !matches!(name.as_str(), "^style" | "^hide") { self.act(&name) }
        self.draw();
        if matches!(name.as_str(), "^Back" | "^Left" | "^Right" | "^Up" | "^Down" | "^Del" | "^Space") {
            self.round += 1;
            let round = self.round;
            let _ = self.timers.insert_source(Timer::from_duration(Duration::from_millis(420)), move |_, _, b: &mut Board| {
                if b.round != round || b.fingers.get(&id) != Some(&name) { return TimeoutAction::Drop }
                b.act(&name);
                TimeoutAction::ToDuration(Duration::from_millis(45))
            });
        }
    }
    fn moved(&mut self, id: i32, at: (f64, f64)) {
        let Some((finger, from, height)) = self.drag else { return };
        if finger != id { return }
        // The surface grows upwards under the finger, so positions are measured from its own top edge.
        let (_, screen, _) = self.screen();
        let want = (height + from - at.1 as f32 + (self.size.1 - height)).clamp(screen * 0.24, screen * 0.6);
        if (want - self.size.1).abs() > 6. { self.state.setup.height = want / screen; self.reshape(); self.drag = Some((finger, from, self.size.1)) }
    }
    fn up(&mut self, id: i32) {
        if self.drag.is_some_and(|d| d.0 == id) { self.drag = None; return self.save() }
        let Some(name) = self.fingers.remove(&id) else { return };
        if let Some(n) = self.state.pressed.iter().position(|p| *p == name) { self.state.pressed.remove(n); }
        if matches!(name.as_str(), "^style" | "^hide") { self.act(&name) }
        self.draw()
    }
}

// --- KDE
impl Dispatch<ZwpInputMethodV1, ()> for Board {
    fn event(b: &mut Self, _: &ZwpInputMethodV1, e: zwp_input_method_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            zwp_input_method_v1::Event::Activate { id } => {
                if let Link::Kwin { context, serial, .. } = &mut b.link { if let Some(old) = context.replace(id) { old.destroy() } *serial = 0 }
                // right after the hide key, this is the app asking again, not the user
                if b.dismissed.is_some_and(|t| t.elapsed() < Duration::from_millis(800)) { return }
                if real_keyboard() { return } // typing on a keyboard of its own: the screen stays free
                b.show()
            }
            zwp_input_method_v1::Event::Deactivate { context: gone } => {
                let Link::Kwin { context, .. } = &mut b.link else { return };
                let current = context.as_ref() == Some(&gone);
                if current { *context = None }
                gone.destroy();
                if current { b.hide() }
            }
            _ => {}
        }
    }
    event_created_child!(Board, ZwpInputMethodV1, [zwp_input_method_v1::EVT_ACTIVATE_OPCODE => (ZwpInputMethodContextV1, ())]);
}
impl Dispatch<ZwpInputMethodContextV1, ()> for Board {
    fn event(b: &mut Self, _: &ZwpInputMethodContextV1, e: zwp_input_method_context_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            zwp_input_method_context_v1::Event::CommitState { serial: s } => if let Link::Kwin { serial, .. } = &mut b.link { *serial = s },
            // 2 digits, 3 number, 4 phone, 13 and up: date and time
            zwp_input_method_context_v1::Event::ContentType { purpose, .. } => { b.state.layer = if [2, 3, 4].contains(&purpose) { Page::Signs } else { Page::Letters }; b.draw() }
            _ => {}
        }
    }
}
impl Dispatch<ZwpInputPanelV1, ()> for Board { fn event(_: &mut Self, _: &ZwpInputPanelV1, _: zwp_input_panel_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<ZwpInputPanelSurfaceV1, ()> for Board { fn event(_: &mut Self, _: &ZwpInputPanelSurfaceV1, _: zwp_input_panel_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<OrgKdeKwinFakeInput, ()> for Board { fn event(_: &mut Self, _: &OrgKdeKwinFakeInput, _: org_kde_kwin_fake_input::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
// --- Hyprland
impl Dispatch<ZwpInputMethodV2, ()> for Board {
    fn event(b: &mut Self, _: &ZwpInputMethodV2, e: zwp_input_method_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let Link::Wlr { done, active, wanted, im, .. } = &mut b.link else { return };
        match e {
            zwp_input_method_v2::Event::Activate => *wanted = true,
            zwp_input_method_v2::Event::Deactivate => *wanted = false,
            zwp_input_method_v2::Event::Done => {
                *done += 1;
                if *wanted == *active { return }
                *active = *wanted;
                let asked_again = b.dismissed.is_some_and(|t| t.elapsed() < Duration::from_millis(800));
                if *active { if !real_keyboard() && !asked_again { b.show() } } else {
                    // Moving from one field to the next closes and opens again at once: wait a moment instead of flickering.
                    let _ = b.timers.insert_source(Timer::from_duration(Duration::from_millis(180)), |_, _, b: &mut Board| { if let Link::Wlr { active: false, .. } = b.link { b.hide() } TimeoutAction::Drop });
                }
            }
            zwp_input_method_v2::Event::Unavailable => *im = None, // another input method is running; keys still work
            _ => {}
        }
    }
}
impl Dispatch<ZwpInputMethodManagerV2, ()> for Board { fn event(_: &mut Self, _: &ZwpInputMethodManagerV2, _: zwp_input_method_manager_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<ZwpVirtualKeyboardManagerV1, ()> for Board { fn event(_: &mut Self, _: &ZwpVirtualKeyboardManagerV1, _: zwp_virtual_keyboard_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<ZwpVirtualKeyboardV1, ()> for Board { fn event(_: &mut Self, _: &ZwpVirtualKeyboardV1, _: zwp_virtual_keyboard_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }

impl CompositorHandler for Board {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
}
impl LayerShellHandler for Board {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) { self.hide() }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        self.size = (c.new_size.0 as f32, c.new_size.1 as f32);
        self.drawn.clear();
        self.draw()
    }
}
impl OutputHandler for Board {
    fn output_state(&mut self) -> &mut OutputState { &mut self.outputs }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    /// Turned, or another scale.
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) { if self.surface().is_some() { self.reshape() } }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}
impl SeatHandler for Board {
    fn seat_state(&mut self) -> &mut SeatState { &mut self.seats }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: WlSeat, c: Capability) {
        if c == Capability::Touch && !self.has_touch { self.has_touch = self.seats.get_touch(qh, &seat).is_ok() }
        if c == Capability::Pointer { let _ = self.seats.get_pointer(qh, &seat); }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, c: Capability) { if c == Capability::Touch { self.has_touch = false } }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}
impl TouchHandler for Board {
    fn down(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, _: u32, _: WlSurface, id: i32, at: (f64, f64)) { Board::down(self, id, at) }
    fn up(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, _: u32, id: i32) { Board::up(self, id) }
    fn motion(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, id: i32, at: (f64, f64)) { self.moved(id, at) }
    fn shape(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: i32, _: f64, _: f64) {}
    fn orientation(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: i32, _: f64) {}
    fn cancel(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch) { self.fingers.clear(); self.state.pressed.clear(); self.drag = None; self.draw() }
}
impl PointerHandler for Board {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlPointer, events: &[PointerEvent]) {
        for e in events { match e.kind { PointerEventKind::Press { button: 0x110, .. } => Board::down(self, -1, e.position), PointerEventKind::Motion { .. } => self.moved(-1, e.position), PointerEventKind::Release { button: 0x110, .. } => Board::up(self, -1), _ => {} } }
    }
}
impl ShmHandler for Board { fn shm_state(&mut self) -> &mut Shm { &mut self.shm } }
impl ProvidesRegistryState for Board { fn registry(&mut self) -> &mut RegistryState { &mut self.registry } registry_handlers![OutputState, SeatState]; }
delegate_compositor!(Board);
delegate_output!(Board);
delegate_shm!(Board);
delegate_seat!(Board);
delegate_touch!(Board);
delegate_pointer!(Board);
delegate_layer!(Board);
delegate_registry!(Board);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `uke-keyboard alih` opens or closes it by hand (Hyprland), `muat` reads the settings again
    let words: Vec<String> = env::args().skip(1).collect();
    if !words.is_empty() { return Ok(UnixStream::connect(control())?.write_all(words.join(" ").as_bytes())?) }
    let from_kwin = env::var_os("WAYLAND_SOCKET").is_some();
    let conn = Connection::connect_to_env()?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh: QueueHandle<Board> = queue.handle();
    let mut events: EventLoop<Board> = EventLoop::try_new()?;
    let handle = events.handle();
    WaylandSource::new(conn, queue).insert(handle.clone()).map_err(|e| e.error)?;
    let seats = SeatState::new(&globals, &qh);
    let link = if from_kwin {
        globals.bind::<ZwpInputMethodV1, _, _>(&qh, 1..=1, ())?;
        let fake = globals.bind::<OrgKdeKwinFakeInput, _, _>(&qh, 4..=4, ()).map_err(|e| eprintln!("uke-keyboard: {e}")).ok();
        if let Some(f) = &fake { f.authenticate("Keyboard TuxMetal".into(), "mengetik".into()) }
        Link::Kwin { panel: globals.bind(&qh, 1..=1, ())?, fake, shown: None, context: None, serial: 0 }
    } else {
        let seat = seats.seats().next().ok_or("no seat")?;
        let optional = |e: BindError| eprintln!("uke-keyboard: {e}");
        let im = globals.bind::<ZwpInputMethodManagerV2, _, _>(&qh, 1..=1, ()).map_err(optional).ok().map(|m| m.get_input_method(&seat, &qh, ()));
        let vk = globals.bind::<ZwpVirtualKeyboardManagerV1, _, _>(&qh, 1..=1, ()).map_err(optional).ok().map(|m| m.create_virtual_keyboard(&seat, &qh, ()));
        if let Some(v) = &vk {
            let path = control().with_extension("keymap");
            fs::write(&path, KEYMAP)?;
            v.keymap(1, fs::File::open(&path)?.as_fd(), KEYMAP.len() as u32);
            let _ = fs::remove_file(path);
        }
        Link::Wlr { layers: LayerShell::bind(&globals, &qh)?, shown: None, im, vk, done: 0, active: false, wanted: false }
    };
    let mut opt = usvg::Options::default();
    if let Ok(font) = fs::read("/usr/share/fonts/vernnobile-nunito-fonts/Nunito-Bold.otf") { opt.fontdb_mut().load_font_data(font) }
    let mut board = Board {
        registry: RegistryState::new(&globals), seats, outputs: OutputState::new(&globals, &qh), compositor: CompositorState::bind(&globals, &qh)?, shm: Shm::bind(&globals, &qh)?, qh, timers: handle.clone(),
        link, state: State::default(), keys: vec![], size: (0., 0.), scale: 2, drawn: String::new(), opt, fingers: HashMap::new(), round: 0, drag: None, started: Instant::now(), dismissed: None, has_touch: false, quit: false,
    };
    // A keyboard plugged in while this one is up: it goes down. Asking for it by hand still brings it back.
    let mut had = real_keyboard();
    let _ = handle.insert_source(Timer::from_duration(Duration::from_millis(1500)), move |_, _, b: &mut Board| {
        let has = real_keyboard();
        if has && !had && b.surface().is_some() { b.hide() }
        had = has;
        TimeoutAction::ToDuration(Duration::from_millis(1500))
    });
    let _ = fs::remove_file(control());
    let listen = UnixListener::bind(control())?;
    listen.set_nonblocking(true)?;
    handle.insert_source(Generic::new(listen, Interest::READ, Mode::Level), |_, l, b: &mut Board| {
        let mut word = String::new();
        if let Ok((c, _)) = l.accept() { c.set_read_timeout(Some(Duration::from_millis(200)))?; let _ = c.take(200).read_to_string(&mut word); }
        match word.as_str() {
            "alih" if matches!(b.link, Link::Wlr { .. }) => if b.surface().is_some() { b.hide() } else { b.show() },
            "muat" => { b.state.setup = Setup::parse(&fs::read_to_string(setup_file()).unwrap_or_default()); if b.surface().is_some() { b.reshape() } }
            "keluar" => b.quit = true,
            // for tests: presses keys by name, "ketik ^Ctrl c"
            w if w.starts_with("ketik ") => { for k in w[6..].split(' ') { b.act(k) } b.draw() }
            _ => {}
        }
        Ok(PostAction::Continue)
    }).map_err(|e| e.error)?;
    while !board.quit { events.dispatch(None, &mut board)? }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn pictures() {
        for (style, _) in super::papan::STYLES { for layer in [super::Page::Letters, super::Page::Signs, super::Page::Function] {
            let s = super::State { setup: super::Setup { style, ..Default::default() }, layer, shift: 1, ..Default::default() };
            super::usvg::Tree::from_str(&super::svg(&s, 1600., 400., &super::keys(&s, 1600., 400.)), &Default::default()).unwrap();
        } }
    }
    #[test]
    fn real_keyboards() {
        assert!(super::has_letters("3 0 0 0 0 0 1000000000007 ff9f207ac14057ff febeffdfffefffff fffffffffffffffe"));
        assert!(!super::has_letters("8000 10000000000000 0") && !super::has_letters("") && !super::has_letters("c000000000000 0"));
    }
}
