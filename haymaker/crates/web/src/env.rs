//! The few things asked of the page around us.

#[link(wasm_import_module = "env")]
extern "C" {
    fn env_log(p: *const u8, n: usize);
    fn env_reply(p: *const u8, n: usize);
    fn env_save(k: *const u8, kn: usize, v: *const u8, vn: usize);
    fn snd_put(id: u32, l: *const f32, r: *const f32, n: usize, rate: u32);
    fn snd_play(id: u32, gain: f32, pan: f32, rate: f32);
    fn mus_want(p: *const u8, n: usize, fade: f32);
    fn mus_soon(p: *const u8, n: usize);
    fn mus_level(battle: f32, muffle: f32);
    fn mus_duck(by: f32);
    fn pad_rumble(who: u32, strong: f32, weak: f32, ms: f32);
    fn keys_ask(tab: u32, act: u32);
    fn page_keep(k: *const u8, kn: usize, n: *const u8, nn: usize);
    fn snd_mix(sfx: f32, music: f32);
}
pub fn log(s: &str) {
    unsafe { env_log(s.as_ptr(), s.len()) }
}
pub fn reply(s: &[u8]) {
    unsafe { env_reply(s.as_ptr(), s.len()) }
}
pub fn save(k: &str, v: &str) {
    unsafe { env_save(k.as_ptr(), k.len(), v.as_ptr(), v.len()) }
}
pub fn sound_put(id: u32, l: &[f32], r: &[f32], rate: u32) {
    unsafe { snd_put(id, l.as_ptr(), r.as_ptr(), l.len(), rate) }
}
pub fn sound(id: u32, gain: f32, pan: f32, rate: f32) {
    unsafe { snd_play(id, gain, pan, rate) }
}
/// Fades over to a song by name; empty for silence.
pub fn song(name: &str, fade: f32) {
    unsafe { mus_want(name.as_ptr(), name.len(), fade) }
}
/// Songs that may be asked for before long, likeliest first, so they are ready.
pub fn songs_ahead(names: &str) {
    unsafe { mus_soon(names.as_ptr(), names.len()) }
}
/// A knock in a player's hands.
pub fn rumble(who: usize, strong: f32, weak: f32, ms: f32) {
    unsafe { pad_rumble(who as u32, strong, weak, ms) }
}
/// The next key or button pressed is to do `act`; past the last, the whole
/// page goes back to how it came.
pub fn ask_key(tab: usize, act: usize) {
    unsafe { keys_ask(tab as u32, act as u32) }
}
/// What is on the canvas right now is a page of the comic. "new" begins an issue.
pub fn page(kind: &str, name: &str) {
    unsafe { page_keep(kind.as_ptr(), kind.len(), name.as_ptr(), name.len()) }
}
/// The music makes room for a moment.
pub fn music_duck(by: f32) {
    unsafe { mus_duck(by) }
}
pub fn music_level(battle: f32, muffle: f32) {
    unsafe { mus_level(battle, muffle) }
}
pub fn mix(sfx: f32, music: f32) {
    unsafe { snd_mix(sfx, music) }
}
