//! Sound effects by name: rendered on first use, then played by the browser.

use crate::env;
use haymaker_core::data::GameData;
use haymaker_forge::math::Rng;
use haymaker_synth::sfx::{render, Patch, RATE};
use std::collections::HashMap;

pub struct Snd {
    bank: HashMap<String, (Vec<u32>, Patch, u32)>,
    next: u32,
    now: u32,
    rng: Rng,
    /// How many blows the combo of the moment has.
    pub combo: u32,
}
impl Default for Snd {
    fn default() -> Self {
        Snd { bank: HashMap::new(), next: 0, now: 0, rng: Rng::new(3), combo: 0 }
    }
}
/// Renders of each sound, so a flurry never sounds like a machine gun.
const TAKES: u32 = 3;

impl Snd {
    pub fn load(&mut self, g: &GameData) {
        self.bank.clear();
        for (k, v) in g.sfx.as_object().into_iter().flatten() {
            match serde_json::from_value::<Patch>(v.clone()) {
                Ok(p) => {
                    self.bank.insert(k.clone(), (vec![], p, 0));
                }
                Err(e) => env::log(&format!("sounds: {k}: {e}")),
            }
        }
    }
    pub fn tick(&mut self) {
        self.now += 1;
    }
    /// Renders one waiting sound; called in idle moments.
    pub fn warm(&mut self) -> bool {
        let k = self.bank.iter().find(|(_, b)| (b.0.len() as u32) < if b.1.once { 1 } else { TAKES }).map(|(k, _)| k.clone());
        k.map(|k| self.take(&k)).is_some()
    }
    fn take(&mut self, n: &str) {
        let Some(b) = self.bank.get_mut(n) else { return };
        let (l, r) = render(&b.1, 11 + self.next * 7);
        env::sound_put(self.next, &l, &r, RATE as u32);
        b.0.push(self.next);
        self.next += 1;
    }
    pub fn play(&mut self, n: &str, gain: f32, pan: f32) {
        self.play_at(n, gain, pan, 1.0)
    }
    pub fn play_at(&mut self, n: &str, gain: f32, pan: f32, rate: f32) {
        match self.bank.get(n) {
            None => {
                env::log(&format!("no sound called \"{n}\""));
                self.bank.insert(n.into(), (vec![], Patch { once: true, ..Patch::default() }, 0));
                return;
            }
            Some(b) if b.0.is_empty() => self.take(n),
            _ => {}
        }
        let now = self.now;
        let b = self.bank.get_mut(n).unwrap();
        // Two of the same on one tick would only be louder.
        if b.2 == now && now > 0 {
            return;
        }
        b.2 = now;
        let id = b.0[self.rng.int(b.0.len() as u32) as usize];
        // A combo climbs: every blow a little higher than the last.
        let up = 2f32.powf(b.1.climb * self.combo.saturating_sub(1).min(8) as f32 / 12.0);
        let j = up * if b.1.once { 1.0 } else { self.rng.range(0.96, 1.04) };
        if b.1.duck > 0.0 {
            env::music_duck((b.1.duck * gain).min(0.95));
        }
        env::sound(id, gain * b.1.gain, pan, rate * j);
    }
    /// One syllable of somebody talking.
    pub fn voice(&mut self, pitch: f32) {
        let p = pitch * self.rng.range(0.9, 1.12);
        self.play_at("voice", 0.8, 0.0, p);
    }
}
