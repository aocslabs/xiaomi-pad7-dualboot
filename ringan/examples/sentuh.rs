//! Test tool: touch the screen like a finger, through KWin's fake input. Only for test sessions
//! (KWIN_WAYLAND_NO_PERMISSION_CHECKS=1); a normal KWin asks the user first.
//!   sentuh X Y             tap
//!   sentuh X Y X2 Y2       swipe from the first point to the second
//!   sentuh klik X Y        the same spot with the mouse, to compare
//! Coordinates are in logical pixels of the whole desktop.
use smithay_client_toolkit::reexports::client::{globals::{registry_queue_init, GlobalListContents}, protocol::wl_registry::WlRegistry, Connection, Dispatch, QueueHandle};
use std::{thread::sleep, time::Duration};
use wayland_protocols_plasma::fake_input::client::org_kde_kwin_fake_input::{self, OrgKdeKwinFakeInput};

struct S;
impl Dispatch<WlRegistry, GlobalListContents> for S { fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as smithay_client_toolkit::reexports::client::Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<OrgKdeKwinFakeInput, ()> for S { fn event(_: &mut Self, _: &OrgKdeKwinFakeInput, _: org_kde_kwin_fake_input::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }

fn main() {
    let mouse = std::env::args().nth(1).as_deref() == Some("klik");
    let n: Vec<f64> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    assert!(n.len() == 2 || n.len() == 4, "sentuh X Y [X2 Y2]");
    let conn = Connection::connect_to_env().expect("no Wayland");
    let (globals, mut queue) = registry_queue_init::<S>(&conn).unwrap();
    let qh = queue.handle();
    let fake: OrgKdeKwinFakeInput = globals.bind(&qh, 4..=4, ()).expect("no fake input: not KWin, or permission refused");
    fake.authenticate("sentuh".into(), "test".into());
    let flush = |q: &mut smithay_client_toolkit::reexports::client::EventQueue<S>| { q.roundtrip(&mut S).unwrap(); };
    if mouse {
        fake.pointer_motion_absolute(n[0], n[1]); flush(&mut queue); sleep(Duration::from_millis(80));
        for state in [1, 0] { fake.button(0x110, state); flush(&mut queue); sleep(Duration::from_millis(60)); }
        return;
    }
    fake.touch_down(0, n[0], n[1]); fake.touch_frame(); flush(&mut queue);
    if n.len() == 4 {
        for k in 1..=12 { let t = k as f64 / 12.; fake.touch_motion(0, n[0] + (n[2] - n[0]) * t, n[1] + (n[3] - n[1]) * t); fake.touch_frame(); flush(&mut queue); sleep(Duration::from_millis(16)); }
    } else { sleep(Duration::from_millis(60)) }
    fake.touch_up(0); fake.touch_frame(); flush(&mut queue);
}
