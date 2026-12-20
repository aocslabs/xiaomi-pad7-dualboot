//! One process for wallpaper, clock, bar, dock, launcher, quick panel and on-screen keyboard.
//! Nothing is redrawn unless its SVG text changed, and closed surfaces keep no buffers.
mod system;
mod view;
use resvg::{tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform as Matrix}, usvg};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm, delegate_touch,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{generic::Generic, timer::{TimeoutAction, Timer}, EventLoop, Interest, Mode, PostAction},
        calloop_wayland_source::WaylandSource,
        client::{globals::registry_queue_init, protocol::{wl_output::{Transform, WlOutput}, wl_pointer::WlPointer, wl_seat::WlSeat, wl_shm::Format, wl_surface::WlSurface, wl_touch::WlTouch}, Connection, QueueHandle},
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{pointer::{PointerEvent, PointerEventKind, PointerHandler}, touch::TouchHandler, Capability, SeatHandler, SeatState},
    shell::{wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure}, WaylandSurface},
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use std::{io::{Read, Write}, os::unix::net::{UnixListener, UnixStream}, time::{Duration, SystemTime, UNIX_EPOCH}};
use system::{ask, output, run};
use view::{view, Hit, State};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Wall, Clock, Bar, Dock, Menu, Panel, Keys }
#[derive(Clone, PartialEq, Debug)]
pub enum Act { Menu, Panel, Keys, Dismiss, Close, Minimize, Maximize, Restore(String), Space(i32), Run(String), Page(usize), Volume, Bright, Wifi, Bluetooth, Full, Exit, Reboot, Off, Key(String) }

const WALLPAPER: &str = "/usr/share/aocsyslabs/wallpaper/aocsyslabs.png";
const LOGO: &str = "/usr/share/icons/Aocsyslabs/places/scalable/aocsyslabs-menu.svg";
const SCALE: f32 = 2.; // matches SCALE in hyprland.lua

struct Surf { kind: Kind, layer: LayerSurface, w: f32, h: f32, shown: String, hits: Vec<Hit> }
struct Touch { kind: Kind, start: (f32, f32), now: (f32, f32), act: Option<Act> }
struct Shell {
    registry: RegistryState, seats: SeatState, outputs: OutputState, compositor: CompositorState, shm: Shm, layers: LayerShell, qh: QueueHandle<Shell>,
    surfaces: Vec<Surf>, state: State, touch: Option<Touch>, opt: usvg::Options<'static>, has_touch: bool, quit: bool, timing: bool,
}

impl Shell {
    fn open(&mut self, kind: Kind) {
        if self.find(kind).is_some() { return }
        let all = Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT;
        // layer, anchor, size (0 = stretched), margins top/right/bottom/left, reserved space
        let (layer, anchor, size, margin, zone) = match kind {
            Kind::Wall => (Layer::Background, all, (0, 0), (0, 0, 0, 0), -1),
            Kind::Clock => (Layer::Bottom, Anchor::BOTTOM | Anchor::LEFT, (300, 140), (0, 0, 180, 50), -1),
            Kind::Bar => (Layer::Top, Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, (0, 46), (8, 8, 0, 8), 48),
            Kind::Dock => (Layer::Bottom, Anchor::BOTTOM, (472, 88), (0, 0, 12, 0), -1),
            Kind::Menu => (Layer::Top, Anchor::empty(), (1020, 660), (0, 0, 0, 0), 0),
            Kind::Panel => (Layer::Top, Anchor::TOP | Anchor::RIGHT, (400, 344), (8, 8, 0, 0), 0),
            Kind::Keys => (Layer::Overlay, Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, (0, 310), (0, 0, 0, 0), 310),
        };
        let surface = self.compositor.create_surface(&self.qh);
        let l = self.layers.create_layer_surface(&self.qh, surface, layer, Some(format!("uke-{kind:?}").to_lowercase()), None);
        l.set_anchor(anchor);
        l.set_size(size.0, size.1);
        l.set_margin(margin.0, margin.1, margin.2, margin.3);
        l.set_exclusive_zone(zone);
        l.set_keyboard_interactivity(KeyboardInteractivity::None);
        l.commit();
        self.surfaces.push(Surf { kind, layer: l, w: 0., h: 0., shown: String::new(), hits: vec![] });
    }
    fn close(&mut self, kind: Kind) {
        if self.find(kind).is_none() { return }
        self.surfaces.retain(|s| s.kind != kind);
        if kind == Kind::Menu { self.state.apps = vec![] }
        // SAFETY: plain libc call; hands the memory used for drawing back to the system.
        unsafe { libc::malloc_trim(0); }
    }
    fn find(&self, kind: Kind) -> Option<usize> { self.surfaces.iter().position(|s| s.kind == kind) }
    fn toggle(&mut self, kind: Kind) {
        if self.find(kind).is_some() { return self.close(kind) }
        if kind != Kind::Keys { self.close(Kind::Menu); self.close(Kind::Panel) }
        if kind == Kind::Menu { self.state.apps = system::apps(); self.state.page = 0 }
        if kind == Kind::Panel {
            let s = &mut self.state;
            s.volume = output("wpctl get-volume @DEFAULT_AUDIO_SINK@").split(' ').nth(1).and_then(|v| v.trim().parse().ok()).unwrap_or(0.);
            s.bright = output("brightnessctl -m").split(',').nth(3).and_then(|v| v.trim_end_matches('%').parse::<f32>().ok()).unwrap_or(0.) / 100.;
            s.bluetooth = output("bluetoothctl show").contains("Powered: yes");
        }
        self.open(kind)
    }

    fn wallpaper(w: f32, h: f32) -> Option<(Pixmap, f32)> {
        // ponytail: half resolution (7 MB instead of 27), fine for flat shapes; UKE_WALL_SCALE=2 for photos.
        let k: f32 = std::env::var("UKE_WALL_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.);
        let own = format!("{}/.config/aocsyslabs/wallpaper.png", std::env::var("HOME").unwrap_or_default());
        let img = Pixmap::load_png(own).or_else(|_| Pixmap::load_png(WALLPAPER)).ok()?;
        let (w, h, iw, ih) = (w * k, h * k, img.width() as f32, img.height() as f32);
        let mut p = Pixmap::new(w as u32, h as u32)?;
        let z = (w / iw).max(h / ih);
        let m = Matrix::from_scale(z, z).post_translate((w - iw * z) / 2., (h - ih * z) / 2.);
        p.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, m, None);
        Some((p, k))
    }
    fn pixels(&self, i: usize, svg: &str, images: &[view::Image]) -> Option<(Pixmap, f32)> {
        let s = &self.surfaces[i];
        if s.kind == Kind::Wall { return Self::wallpaper(s.w, s.h) }
        let tree = usvg::Tree::from_str(svg, &self.opt).map_err(|e| eprintln!("uke-ringan: {e}")).ok()?;
        let mut p = Pixmap::new((s.w * SCALE) as u32, (s.h * SCALE) as u32)?;
        resvg::render(&tree, Matrix::from_scale(SCALE, SCALE), &mut p.as_mut());
        for (x, y, size, file) in images {
            let at = |w: f32, h: f32| { let z = size * SCALE / w.max(h); Matrix::from_scale(z, z).post_translate(x * SCALE, y * SCALE) };
            if file.ends_with(".png") {
                let Ok(img) = Pixmap::load_png(file) else { continue };
                p.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() }, at(img.width() as f32, img.height() as f32), None);
            } else if let Some(tree) = std::fs::read(file).ok().and_then(|d| usvg::Tree::from_data(&d, &self.opt).ok()) {
                resvg::render(&tree, at(tree.size().width(), tree.size().height()), &mut p.as_mut());
            }
        }
        Some((p, SCALE))
    }
    fn draw(&mut self) {
        for i in 0..self.surfaces.len() {
            let s = &self.surfaces[i];
            if s.w == 0. { continue }
            let (svg, hits, images) = view(s.kind, s.w, s.h, &self.state, LOGO);
            if svg == s.shown { continue }
            let began = std::time::Instant::now();
            let Some((p, scale)) = self.pixels(i, &svg, &images) else { continue };
            if self.timing { eprintln!("{:?} {:.1} ms", self.surfaces[i].kind, began.elapsed().as_secs_f32() * 1000.) }
            let (w, h) = (p.width() as i32, p.height() as i32);
            let Ok(mut pool) = SlotPool::new((w * h * 4) as usize, &self.shm) else { continue };
            let Ok((buffer, canvas)) = pool.create_buffer(w, h, w * 4, Format::Argb8888) else { continue };
            for (o, c) in canvas.chunks_exact_mut(4).zip(p.data().chunks_exact(4)) { o.copy_from_slice(&[c[2], c[1], c[0], c[3]]) }
            let s = &mut self.surfaces[i];
            let surface = s.layer.wl_surface();
            surface.set_buffer_scale(scale as i32);
            surface.damage_buffer(0, 0, w, h);
            let _ = buffer.attach_to(surface);
            s.layer.commit();
            (s.shown, s.hits) = (svg, hits);
        }
    }

    /// Cheap reads only: files in /proc and /sys.
    fn tick(&mut self) {
        let s = &mut self.state;
        s.time = Some(system::time());
        s.battery = system::battery();
        s.wifi = system::wifi();
        s.memory = system::memory(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default());
        self.draw()
    }
    fn windows(&mut self) {
        let s = &mut self.state;
        s.spaces = system::workspace_ids(&ask("workspaces"));
        s.space = system::workspace_ids(&ask("activeworkspace")).first().copied().unwrap_or(1);
        s.small = system::minimized(&ask("clients"));
        s.title = ask("activewindow").lines().find_map(|l| l.trim().strip_prefix("title: ").map(String::from)).unwrap_or_default();
        self.draw()
    }

    fn act(&mut self, act: Act) {
        let armed = self.state.armed.take();
        match act {
            Act::Menu => self.toggle(Kind::Menu),
            Act::Panel => self.toggle(Kind::Panel),
            Act::Keys => self.toggle(Kind::Keys),
            Act::Dismiss => { self.close(Kind::Menu); self.close(Kind::Panel) }
            Act::Close => { ask("dispatch hl.dsp.window.close()"); }
            Act::Minimize => { ask("dispatch hl.dsp.window.move({ workspace = \"special:kecil\", follow = false })"); self.windows() }
            // "maximized" and not real fullscreen, so the bar with its way back stays on screen
            Act::Maximize => { ask("dispatch hl.dsp.window.fullscreen({ mode = \"maximized\" })"); }
            Act::Restore(address) => { ask(&format!("dispatch hl.dsp.window.move({{ workspace = {}, window = \"address:{address}\" }})", self.state.space)); self.windows() }
            Act::Space(n) => { ask(&format!("dispatch hl.dsp.focus({{ workspace = {n} }})")); }
            Act::Run(cmd) => { self.close(Kind::Menu); run(&cmd) }
            Act::Page(n) => self.state.page = n,
            Act::Volume | Act::Bright => {}
            Act::Wifi => { self.state.wifi = !self.state.wifi; run(if self.state.wifi { "nmcli radio wifi on" } else { "nmcli radio wifi off" }) }
            Act::Bluetooth => { self.state.bluetooth = !self.state.bluetooth; run(if self.state.bluetooth { "bluetoothctl power on" } else { "bluetoothctl power off" }) }
            Act::Full => { self.close(Kind::Panel); run("uke-shell penuh") }
            // These end the session, so they need a second tap.
            Act::Exit if armed == Some(Act::Exit) => { ask("dispatch hl.dsp.exit()"); }
            Act::Reboot if armed == Some(Act::Reboot) => run("systemctl reboot"),
            Act::Off if armed == Some(Act::Off) => run("systemctl poweroff"),
            Act::Exit | Act::Reboot | Act::Off => self.state.armed = Some(act),
            Act::Key(k) => self.key(&k),
        }
        self.draw()
    }
    fn key(&mut self, k: &str) {
        let s = &mut self.state;
        match k {
            "^Shift" => return s.shift = !s.shift,
            "^Ctrl" => return s.ctrl = !s.ctrl,
            "^abc" => return s.symbols = !s.symbols,
            "^hide" => return self.close(Kind::Keys),
            _ => {}
        }
        // ponytail: one wtype per tap; a virtual-keyboard client of our own if fast typing lags.
        let mut c = std::process::Command::new("wtype");
        if s.ctrl { c.args(["-M", "ctrl"]); }
        match k.strip_prefix('^') {
            Some(name) => { c.args(["-k", name]); }
            None if s.ctrl => { c.args(["-k", k]); }
            None => { c.arg("--").arg(if s.shift { k.to_uppercase() } else { k.into() }); }
        }
        if s.ctrl { c.args(["-m", "ctrl"]); }
        let _ = c.status(); // waiting keeps the letters in order
        (s.shift, s.ctrl) = (false, false);
    }

    fn down(&mut self, surface: &WlSurface, at: (f64, f64)) {
        let Some(s) = self.surfaces.iter().find(|s| s.layer.wl_surface() == surface) else { return };
        let at = (at.0 as f32, at.1 as f32);
        let act = s.hits.iter().find(|h| at.0 >= h.x && at.0 < h.x + h.w && at.1 >= h.y && at.1 < h.y + h.h).map(|h| h.act.clone());
        self.touch = Some(Touch { kind: s.kind, start: at, now: at, act: act.clone() });
        match act {
            Some(Act::Volume | Act::Bright) => self.slide(),
            // Keys answer on touch, not on release.
            Some(Act::Key(k)) => { self.state.pressed = Some(Act::Key(k.clone())); self.act(Act::Key(k)) }
            _ => {}
        }
    }
    fn slide(&mut self) {
        let Some(t) = &self.touch else { return };
        let (Some(act @ (Act::Volume | Act::Bright)), Some(i)) = (&t.act, self.find(Kind::Panel)) else { return };
        let v = (((t.now.0 - 20.) / (self.surfaces[i].w - 40.)).clamp(0., 1.) * 50.).round() / 50.;
        let (old, cmd) = if *act == Act::Volume { (&mut self.state.volume, format!("wpctl set-volume @DEFAULT_AUDIO_SINK@ {v}")) }
            else { (&mut self.state.bright, format!("brightnessctl -q set {}%", (v * 100.).max(2.))) };
        if *old != v { *old = v; run(&cmd); self.draw() }
    }
    fn moved(&mut self, at: (f64, f64)) { if let Some(t) = &mut self.touch { t.now = (at.0 as f32, at.1 as f32); self.slide() } }
    fn up(&mut self) {
        let Some(t) = self.touch.take() else { return };
        if self.state.pressed.take().is_some() { return self.draw() }
        let (dx, dy) = (t.now.0 - t.start.0, t.now.1 - t.start.1);
        if t.kind == Kind::Menu && dx.abs() > 60. && dx.abs() > dy.abs() {
            let last = view::pages(self.state.apps.len()) - 1;
            self.state.page = if dx < 0. { (self.state.page + 1).min(last) } else { self.state.page.saturating_sub(1) };
            return self.draw();
        }
        if dx.abs().max(dy.abs()) < 24. { if let Some(a) = t.act { self.act(a) } }
    }
}

impl CompositorHandler for Shell {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: &WlOutput) {}
}
impl LayerShellHandler for Shell {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface) {
        // The output went away for a moment: the permanent surfaces come back.
        let Some(i) = self.surfaces.iter().position(|s| s.layer == *l) else { return };
        let kind = self.surfaces.remove(i).kind;
        if matches!(kind, Kind::Wall | Kind::Clock | Kind::Bar | Kind::Dock) { self.open(kind) }
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        if let Some(s) = self.surfaces.iter_mut().find(|s| s.layer == *l) {
            let size = (c.new_size.0 as f32, c.new_size.1 as f32);
            if size != (s.w, s.h) { (s.w, s.h) = size; s.shown.clear() }
        }
        self.draw()
    }
}
impl OutputHandler for Shell {
    fn output_state(&mut self) -> &mut OutputState { &mut self.outputs }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}
impl SeatHandler for Shell {
    fn seat_state(&mut self) -> &mut SeatState { &mut self.seats }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: WlSeat, c: Capability) {
        if c == Capability::Touch && !self.has_touch { self.has_touch = self.seats.get_touch(qh, &seat).is_ok() }
        if c == Capability::Pointer { let _ = self.seats.get_pointer(qh, &seat); }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, c: Capability) { if c == Capability::Touch { self.has_touch = false } }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}
impl TouchHandler for Shell {
    fn down(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, _: u32, s: WlSurface, _: i32, at: (f64, f64)) { Shell::down(self, &s, at) }
    fn up(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, _: u32, _: i32) { Shell::up(self) }
    fn motion(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: u32, _: i32, at: (f64, f64)) { self.moved(at) }
    fn shape(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: i32, _: f64, _: f64) {}
    fn orientation(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch, _: i32, _: f64) {}
    fn cancel(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlTouch) { self.touch = None; self.state.pressed = None; self.draw() }
}
impl PointerHandler for Shell {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlPointer, events: &[PointerEvent]) {
        for e in events {
            match e.kind {
                PointerEventKind::Press { button: 0x110, .. } => Shell::down(self, &e.surface, e.position),
                PointerEventKind::Motion { .. } => self.moved(e.position),
                PointerEventKind::Release { button: 0x110, .. } => Shell::up(self),
                _ => {}
            }
        }
    }
}
impl ShmHandler for Shell { fn shm_state(&mut self) -> &mut Shm { &mut self.shm } }
impl ProvidesRegistryState for Shell {
    fn registry(&mut self) -> &mut RegistryState { &mut self.registry }
    registry_handlers![OutputState, SeatState];
}
delegate_compositor!(Shell);
delegate_output!(Shell);
delegate_shm!(Shell);
delegate_seat!(Shell);
delegate_touch!(Shell);
delegate_pointer!(Shell);
delegate_layer!(Shell);
delegate_registry!(Shell);

/// To the next multiple of five seconds, so the clock turns over on time.
fn next() -> Duration { Duration::from_millis(5020 - (SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() % 5000) as u64) }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `uke-ringan menu|panel|keyboard|quit` talks to the running instance.
    let control = std::path::Path::new(&std::env::var("XDG_RUNTIME_DIR")?).join("uke-ringan.sock");
    if let Some(word) = std::env::args().nth(1) { return Ok(UnixStream::connect(control)?.write_all(word.as_bytes())?) }
    let conn = Connection::connect_to_env()?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh = queue.handle();
    let mut events: EventLoop<Shell> = EventLoop::try_new()?;
    let handle = events.handle();
    WaylandSource::new(conn, queue).insert(handle.clone()).map_err(|e| e.error)?;

    let mut opt = usvg::Options::default();
    for w in ["SemiBold", "Bold", "ExtraBold"] {
        if let Ok(font) = std::fs::read(format!("/usr/share/fonts/vernnobile-nunito-fonts/Nunito-{w}.otf")) { opt.fontdb_mut().load_font_data(font) }
    }
    let mut shell = Shell {
        registry: RegistryState::new(&globals), seats: SeatState::new(&globals, &qh), outputs: OutputState::new(&globals, &qh), compositor: CompositorState::bind(&globals, &qh)?,
        shm: Shm::bind(&globals, &qh)?, layers: LayerShell::bind(&globals, &qh)?, qh, surfaces: vec![], state: State::default(), touch: None, opt, has_touch: false, quit: false, timing: std::env::var_os("UKE_TIMING").is_some(),
    };
    for k in [Kind::Wall, Kind::Clock, Kind::Dock, Kind::Bar] { shell.open(k) }
    shell.windows();
    shell.tick();

    handle.insert_source(Timer::from_duration(next()), |_, _, s: &mut Shell| { s.tick(); TimeoutAction::ToDuration(next()) }).map_err(|e| e.error)?;
    if let Some(sock) = system::hypr(".socket2.sock").and_then(|p| UnixStream::connect(p).ok()) {
        sock.set_nonblocking(true)?;
        handle.insert_source(Generic::new(sock, Interest::READ, Mode::Level), |_, sock, s: &mut Shell| {
            let mut buf = [0u8; 8192];
            let n = (&**sock).read(&mut buf)?;
            if n == 0 { s.quit = true; return Ok(PostAction::Remove) } // the compositor is gone
            let text = String::from_utf8_lossy(&buf[..n]);
            if ["activewindow>>", "workspace", "windowtitle>>", "closewindow>>", "movewindow>>"].iter().any(|k| text.contains(k)) { s.windows() }
            Ok(PostAction::Continue)
        }).map_err(|e| e.error)?;
    }
    let _ = std::fs::remove_file(&control);
    let listen = UnixListener::bind(&control)?;
    listen.set_nonblocking(true)?;
    handle.insert_source(Generic::new(listen, Interest::READ, Mode::Level), |_, l, s: &mut Shell| {
        let mut word = String::new();
        if let Ok((c, _)) = l.accept() {
            c.set_read_timeout(Some(Duration::from_millis(200)))?;
            let _ = c.take(32).read_to_string(&mut word);
        }
        match word.as_str() { "menu" => s.act(Act::Menu), "panel" => s.act(Act::Panel), "keyboard" => s.act(Act::Keys), "quit" => s.quit = true, _ => {} }
        Ok(PostAction::Continue)
    }).map_err(|e| e.error)?;
    while !shell.quit { events.dispatch(None, &mut shell)? }
    let _ = std::fs::remove_file(control);
    Ok(())
}
