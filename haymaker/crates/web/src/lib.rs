//! Haymaker in the browser. The page calls in through a handful of plain
//! functions; everything else happens on this side of the wall.
#![allow(clippy::missing_safety_doc)]

pub mod app;
pub mod art;
pub mod bob;
pub mod bill;
pub mod bonus;
pub mod env;
pub mod fx;
pub mod gl;
pub mod house;
pub mod hud;
pub mod lab;
mod events;
mod inset;
pub mod leaf;
pub mod cover;
pub mod dark;
mod door;
pub mod lift;
mod peril;
pub mod ray;
pub mod render;
mod run;
pub mod screens;
pub mod snd;
mod stats;
pub mod studio;
pub mod text;
pub mod view;
mod wreck;

use app::App;

static mut APP: Option<App> = None;
#[allow(static_mut_refs)]
fn app() -> Option<&'static mut App> {
    // One thread, one app, and no call re-enters another.
    unsafe { APP.as_mut() }
}

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
unsafe fn take(p: *mut u8, n: usize) -> Vec<u8> {
    Vec::from_raw_parts(p, n, n)
}
fn hook() {
    std::panic::set_hook(Box::new(|i| env::log(&format!("panic: {i}"))));
}

/// Takes the saved options. The picture comes later, with `open`.
#[no_mangle]
pub unsafe extern "C" fn boot(o: *mut u8, on: usize) -> i32 {
    hook();
    let opts = String::from_utf8(take(o, on)).unwrap_or_default();
    APP = Some(App::new(&opts));
    1
}
/// The page has been put behind another, or a pad has gone.
#[no_mangle]
pub extern "C" fn away() {
    if let Some(a) = app() {
        a.away();
    }
}
/// There is a new graphics card, or the old one has come to: see `App::restored`.
#[no_mangle]
pub extern "C" fn restored() {
    if let Some(a) = app() {
        a.restored();
    }
}
#[no_mangle]
pub extern "C" fn refit() {
    if let Some(a) = app() {
        a.refit();
    }
}
/// Raises the curtain.
#[no_mangle]
pub extern "C" fn open() {
    if let Some(a) = app() {
        a.gfx.ready();
        a.enter(app::Go::Title);
    }
}
/// What a player's hands are doing: held down in the lower half of `keys`, and
/// in the upper what was pressed since the last call.
#[no_mangle]
pub extern "C" fn input(player: usize, keys: u32) {
    if let Some(a) = app() {
        a.input(player, keys);
    }
}
#[no_mangle]
pub extern "C" fn frame(dt: f64, w: f32, h: f32) {
    if let Some(a) = app() {
        a.frame(dt, w, h);
    }
}
/// Exact stepping, for tests and for the frame-by-frame button.
#[no_mangle]
pub extern "C" fn tick(n: u32) {
    if let Some(a) = app() {
        for _ in 0..n {
            a.tick();
        }
    }
}
#[no_mangle]
pub extern "C" fn paint(w: f32, h: f32) {
    if let Some(a) = app() {
        a.gfx.out = [w, h];
        a.draw(1.0);
    }
}
/// How much of the full picture is being drawn, along each side.
#[no_mangle]
pub extern "C" fn share() -> f32 {
    app().map(|a| a.gfx.scale).unwrap_or(1.0)
}
/// How many players' controls the page should listen for.
#[no_mangle]
pub extern "C" fn players() -> u32 {
    app().map(|a| a.players()).unwrap_or(1)
}
/// Renders one waiting sound effect; false when there are none left.
#[no_mangle]
pub extern "C" fn warm() -> u32 {
    app().map(|a| a.snd.warm() as u32).unwrap_or(0)
}
/// A body sculpted by a helper. Returns 1 if it was put to use.
#[no_mangle]
pub unsafe extern "C" fn body(p: *mut u8, n: usize) -> usize {
    let v = take(p, n);
    app().map(|a| lab::receive(a, v)).unwrap_or(0)
}
/// The Workshop's one door: JSON in, JSON out through `env_reply`.
#[no_mangle]
pub unsafe extern "C" fn cmd(p: *mut u8, n: usize) {
    let s = take(p, n);
    let r = match (serde_json::from_slice(&s), app()) {
        (Ok(v), Some(a)) => lab::run(a, &v),
        (Ok(v), None) => lab::job(&v),
        (Err(e), _) => serde_json::json!({ "err": format!("that is not JSON: {e}") }),
    };
    env::reply(r.to_string().as_bytes());
}

/// Plays a fight that was written down by the bench. 0 if it is the same one to
/// the bit, else the tick by which it was not; -1 if it cannot be read. For
/// `web/same.mjs`, which is how we know the page plays what the bench measures.
#[no_mangle]
pub unsafe extern "C" fn replay(p: *mut u8, n: usize) -> i32 {
    use haymaker_core::{data::{Files, GameData}, kit::Kit, replay::Replay};
    let Ok(r) = serde_json::from_slice::<Replay>(&take(p, n)) else { return -1 };
    let Ok(g) = GameData::load(&Files::default()) else { return -1 };
    let kits: Option<Vec<Kit>> = g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).ok()).collect();
    let Some(kits) = kits else { return -1 };
    r.play(&std::rc::Rc::new(g), &std::rc::Rc::new(kits), |_| {}).map_or_else(|t| t as i32, |_| 0)
}
