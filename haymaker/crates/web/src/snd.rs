//! Sound effects by name: rendered by the helpers before anybody needs them,
//! here if one is wanted sooner, and played by the browser.

use crate::env;
use haymaker_core::data::GameData;
use haymaker_forge::math::Rng;
use haymaker_synth::sfx::{render, render_cry, Patch, RATE, VOICE_RATE};
use haymaker_synth::vox::Throat;
use std::collections::HashMap;

pub struct Snd {
    bank: HashMap<String, (Vec<u32>, Patch, u32)>,
    throats: HashMap<String, Throat>,
    /// When the last few people cried out, and what about.
    cries: Vec<(u32, u8)>,
    next: u32,
    now: u32,
    rng: Rng,
    /// How many blows the combo of the moment has.
    pub combo: u32,
    /// How loud everything is just now, for what is only shown.
    pub soft: f32,
}
impl Default for Snd {
    fn default() -> Self {
        Snd { bank: HashMap::new(), throats: HashMap::new(), cries: vec![], next: 0, now: 0, rng: Rng::new(3), combo: 0, soft: 1.0 }
    }
}
/// Renders of each sound, so a flurry never sounds like a machine gun.
const TAKES: u32 = 3;
/// Wanted before the first fight, in this order.
const SOON: [&str; 16] = ["blip", "tick", "page", "turn", "start", "pick", "voice", "whoosh_s", "whoosh", "hit_light", "hit_mid", "hit_heavy", "grab", "thud", "jump", "land"];

/// How many renders this sound gets.
fn takes(p: &Patch) -> u32 {
    if !p.say.is_empty() {
        p.say.len() as u32
    } else if p.once { 1 } else { TAKES }
}

/// Whose throat a sound comes out of, if its name says so: `cry_pain@grit`.
fn throat(g: &GameData, name: &str) -> Option<Throat> {
    let f = g.fighters.get(name.split_once('@')?.1)?;
    Some(Throat::of(f.voice, f.mask))
}
/// Renders take `k` and hands it to the page.
fn put(id: u32, p: &Patch, who: Option<Throat>, k: u32, seed: u32) {
    match who {
        Some(who) => {
            let x = render_cry(p, who, k as usize, seed);
            env::sound_put(id, &x, &x, VOICE_RATE as u32);
        }
        None => {
            let (l, r) = render(p, seed);
            env::sound_put(id, &l, &r, RATE as u32);
        }
    }
}

/// Everything a helper renders in one go: name, how many and at what rate, and
/// the sound itself handed over in that order.
pub fn batch(g: &GameData, names: &[String]) -> Vec<(String, u32, f32)> {
    let mut id = 0;
    names
        .iter()
        .filter_map(|n| {
            let p = serde_json::from_value::<Patch>(g.sfx.get(n.split('@').next()?)?.clone()).ok()?;
            let who = throat(g, n);
            for k in 0..takes(&p) {
                let seed = n.bytes().fold(11u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 9973;
                put(id, &p, who, k, seed + k * 7);
                id += 1;
            }
            Some((n.clone(), takes(&p), if who.is_some() { VOICE_RATE } else { RATE }))
        })
        .collect()
}

impl Snd {
    pub fn load(&mut self, g: &GameData) {
        self.bank.clear();
        for (k, v) in g.sfx.as_object().into_iter().flatten() {
            match serde_json::from_value::<Patch>(v.clone()) {
                Ok(p) if !p.say.is_empty() => {
                    for f in g.fighters.keys() {
                        let n = format!("{k}@{f}");
                        if let Some(t) = throat(g, &n) {
                            self.throats.insert(n.clone(), t);
                            self.bank.insert(n, (vec![], p.clone(), 0));
                        }
                    }
                }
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
    /// Renders one waiting sound; called in idle moments when there are no helpers.
    pub fn warm(&mut self) -> bool {
        let k = self.bank.iter().find(|(_, b)| (b.0.len() as u32) < takes(&b.1)).map(|(k, _)| k.clone());
        k.map(|k| self.take(&k)).is_some()
    }
    /// The sounds still to be rendered, the soonest wanted first.
    pub fn waiting(&self) -> Vec<String> {
        let mut v: Vec<String> = self.bank.iter().filter(|(_, b)| (b.0.len() as u32) < takes(&b.1)).map(|(k, _)| k.clone()).collect();
        v.sort_by_key(|k| (SOON.iter().position(|s| s == k).unwrap_or(SOON.len() + k.contains('@') as usize), k.clone()));
        v
    }
    /// Somebody else has rendered `n` of these: the number the first goes by.
    pub fn heard(&mut self, name: &str, n: u32) -> Option<u32> {
        let b = self.bank.get_mut(name)?;
        let first = self.next;
        b.0.extend(first..first + n);
        self.next += n;
        Some(first)
    }
    fn take(&mut self, n: &str) {
        let Some(b) = self.bank.get_mut(n) else { return };
        put(self.next, &b.1, self.throats.get(n).copied(), b.0.len() as u32, 11 + self.next * 7);
        b.0.push(self.next);
        self.next += 1;
    }
    pub fn play(&mut self, n: &str, gain: f32, pan: f32) {
        self.play_at(n, gain * self.soft, pan, 1.0)
    }
    pub fn play_at(&mut self, n: &str, gain: f32, pan: f32, rate: f32) {
        match self.bank.get(n) {
            None => {
                env::log(&format!("no sound called \"{n}\""));
                self.bank.insert(n.into(), (vec![], Patch { once: true, ..Patch::default() }, 0));
                return;
            }
            // A throat that is not ready keeps quiet: half a second late is worse.
            Some(b) if b.0.is_empty() && !b.1.say.is_empty() => return,
            Some(b) if b.0.is_empty() => self.take(n),
            _ => {}
        }
        let now = self.now;
        let Some(b) = self.bank.get_mut(n) else { return };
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
    /// Somebody cries out. A fight has room for two voices at a time: the
    /// loudest thing that can happen to people always gets one of them.
    pub fn cry(&mut self, what: &str, who: &str, gain: f32, pan: f32) {
        let now = self.now;
        let rank = match what {
            "cry_roar" => 4,
            "cry_ko" => 3,
            "cry_pain" => 2,
            "cry_hup" => 1,
            _ => 0,
        };
        self.cries.retain(|c| now.saturating_sub(c.0) < 16);
        let louder = self.cries.iter().filter(|c| c.1 >= rank).count();
        if louder >= if rank > 2 { 2 } else { 1 } {
            return;
        }
        self.cries.push((now, rank));
        self.play(&format!("{what}@{who}"), gain, pan);
    }
    /// A sound asked for by hand: a cry out of the throat named, or
    /// without one the first hero's.
    pub fn hear(&mut self, name: &str, who: &str, lead: &str) {
        let whose = [who, lead].iter().map(|w| format!("{name}@{w}")).find(|n| self.throats.contains_key(n));
        let Some(n) = whose else { return self.play(name, 1.0, 0.0) };
        while self.bank.get(&n).is_some_and(|b| (b.0.len() as u32) < takes(&b.1)) {
            self.take(&n);
        }
        self.play(&n, 1.0, 0.0);
    }
    /// One syllable of somebody talking.
    pub fn voice(&mut self, pitch: f32) {
        let p = pitch * self.rng.range(0.9, 1.12);
        self.play_at("voice", 0.8, 0.0, p);
    }
}
