//! Haymaker in the browser. The page calls in through a handful of plain
//! functions; everything else happens on this side of the wall.
#![allow(clippy::missing_safety_doc)]

pub mod app;
pub mod art;
pub mod env;
pub mod fx;
pub mod gl;
pub mod hud;
pub mod lab;
pub mod render;
pub mod screens;
pub mod snd;
pub mod text;
pub mod view;

use app::App;
use haymaker_forge::pak::Pak;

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

/// Takes the art, the saved options and any saved edits.
#[no_mangle]
pub unsafe extern "C" fn boot(p: *mut u8, n: usize, o: *mut u8, on: usize) -> i32 {
    hook();
    let pak = match Pak::open(take(p, n)) {
        Ok(p) => p,
        Err(e) => {
            env::log(&format!("art: {e}"));
            Pak::default()
        }
    };
    let opts = String::from_utf8(take(o, on)).unwrap_or_default();
    APP = Some(App::new(pak, &opts));
    1
}
#[no_mangle]
pub extern "C" fn input(player: usize, held: u32) {
    if let Some(a) = app() {
        a.input(player, held as u16);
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
        a.draw();
        a.gfx.present();
    }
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
/// Sprites baked by the worker. Returns how many sets were swapped in.
#[no_mangle]
pub unsafe extern "C" fn sprites(p: *mut u8, n: usize) -> usize {
    let v = take(p, n);
    app().map(|a| lab::receive(a, v)).unwrap_or(0)
}
/// The Workshop's one door: JSON in, JSON out through `env_reply`.
#[no_mangle]
pub unsafe extern "C" fn cmd(p: *mut u8, n: usize) {
    let s = take(p, n);
    let v: serde_json::Value = serde_json::from_slice(&s).unwrap_or_default();
    let r = match app() {
        Some(a) => lab::run(a, &v),
        None => lab::job(&v),
    };
    env::reply(r.to_string().as_bytes());
}
