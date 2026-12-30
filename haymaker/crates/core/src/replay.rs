//! A fight on paper. The simulation is the same to the bit for the same
//! buttons, so a stage, a seed, who walks in and what they press is all of it:
//! three minutes with two players come to a few kilobytes of text that can go
//! in a bug report. On the way it leaves marks, so that whoever plays it on
//! another build, machine or set of data hears at which tick it goes its own way.

use crate::data::GameData;
use crate::kit::Kit;
use crate::sim::{Input, World};
use crate::stage::{Entry, Run};
use serde::{Deserialize, Serialize};
use std::fmt::Write;
use std::rc::Rc;

/// Ticks from one mark to the next.
pub const MARK: u64 = 300;

/// FNV-1a, fed by `write!`: no string is ever built.
pub struct Fnv(pub u64);
impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}
impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Ok(())
    }
}

impl World {
    /// Everything that can make a difference to what happens next, in one
    /// number. [`World::hash`] is quick and sees what a player could; this one
    /// goes through every field by way of `Debug`, which prints a float so that
    /// it reads back exactly. Both lists are complete on purpose: whoever adds a
    /// field to `World` or `Run` is asked here, by the compiler, whether it counts.
    pub fn digest(&self) -> u64 {
        // Not the files, nor what is only for whoever looks on.
        let World { data: _, kits: _, events: _, slow: _, paused: _, tick, rng, actors, things, props, fires, run, next_id, cam, hush, super_by, ringed, swung, awe, lately, calm, still, tough } = self;
        // The stage itself is the same for both unless a workshop has been at it.
        let Run { def: _, told, enc, turns, phase, wave, queue, left, right, t, time, over, waves_run, begun, clock, after, won, brink, raised, works, tether, sea, train, crowd, gate, hung, rigs, winches, shelf, hinted, hint, speak, past, falls, held } = run;
        let mut h = Fnv::default();
        let _ = write!(h, "{:?}", (tick, rng, next_id, cam, hush, super_by, ringed, swung, awe, lately, (calm, still, tough)));
        let _ = write!(h, "{actors:?}{things:?}{props:?}{fires:?}");
        let _ = write!(h, "{:?}", (told, enc, turns, phase, wave, queue, left, right, t, time, over, waves_run));
        let _ = write!(h, "{:?}", (begun, clock, after, won, brink, raised, works, tether, sea, train, crowd, gate));
        let _ = write!(h, "{:?}", (hung, rigs, winches, shelf, hinted, hint, speak, past, falls, held));
        h.0
    }
}

/// The same buttons for so many ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    held: u16,
    /// What counts as pressed on every tick of it. None is the ordinary case:
    /// whatever has just gone down, on the first.
    pressed: Option<u16>,
    ticks: u32,
}

/// One pair of hands from beginning to end. Written down it is a line of words,
/// `held*ticks`, in hexadecimal and in tens: `0*48 10*3 2*31`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Hands(Vec<Press>);
impl Hands {
    pub fn push(&mut self, i: Input) {
        let was = self.0.last().map_or(0, |p| p.held);
        if let Some(p) = self.0.last_mut() {
            if p.held == i.held && p.pressed.unwrap_or(0) == i.pressed {
                p.ticks += 1;
                return;
            }
        }
        let plain = i.held & !was == i.pressed;
        self.0.push(Press { held: i.held, pressed: (!plain).then_some(i.pressed), ticks: 1 });
    }
    pub fn iter(&self) -> impl Iterator<Item = Input> + '_ {
        let mut was = 0;
        self.0.iter().flat_map(move |p| {
            let first = p.held & !std::mem::replace(&mut was, p.held);
            let p = *p;
            (0..p.ticks).map(move |n| Input { held: p.held, pressed: p.pressed.unwrap_or(if n == 0 { first } else { 0 }) })
        })
    }
}
impl From<Hands> for String {
    fn from(h: Hands) -> String {
        let mut s = String::new();
        for p in h.0 {
            let _ = write!(s, "{}{:x}", if s.is_empty() { "" } else { " " }, p.held);
            if let Some(q) = p.pressed {
                let _ = write!(s, "!{q:x}");
            }
            if p.ticks != 1 {
                let _ = write!(s, "*{}", p.ticks);
            }
        }
        s
    }
}
impl TryFrom<String> for Hands {
    type Error = String;
    fn try_from(s: String) -> Result<Hands, String> {
        let one = |w: &str| {
            let (keys, n) = w.split_once('*').unwrap_or((w, "1"));
            let (held, pressed) = keys.split_once('!').map_or((keys, None), |(a, b)| (a, Some(b)));
            let hex = |s: &str| u16::from_str_radix(s, 16).ok();
            Some(Press { held: hex(held)?, pressed: pressed.map(hex).map_or(Some(None), |p| p.map(Some))?, ticks: n.parse().ok()? })
        };
        s.split_whitespace().map(|w| one(w).ok_or_else(|| format!("\"{w}\" is no button for any time"))).collect::<Result<_, _>>().map(Hands)
    }
}

/// What can happen to a fight from outside besides buttons.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Another coin: everybody back in, with so many lives.
    Revive(i32),
    /// A second player drops in.
    Join(usize, Entry),
    /// It begins part of the way along: see [`World::open`].
    Open(f32),
}
impl Act {
    pub fn on(&self, w: &mut World) {
        match self {
            Act::Revive(n) => w.revive(*n),
            Act::Join(i, e) => w.add_hero(*i, e, true),
            Act::Open(x) => w.open(*x),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Replay {
    pub stage: String,
    pub seed: u32,
    pub who: Vec<Entry>,
    /// Ticks played.
    pub ticks: u64,
    pub hands: Vec<Hands>,
    /// After how many ticks what was done to it.
    pub acts: Vec<(u64, Act)>,
    /// Half of [`World::digest`], every [`MARK`] ticks and at the end.
    pub marks: Vec<u32>,
}

impl Replay {
    /// A clean sheet, and the world to go with it.
    pub fn begin(data: &Rc<GameData>, kits: &Rc<Vec<Kit>>, stage: &str, who: &[Entry], seed: u32) -> (Replay, World) {
        let r = Replay { stage: stage.into(), seed, who: who.to_vec(), ..Replay::default() };
        let w = r.world(data, kits);
        (r, w)
    }
    fn world(&self, data: &Rc<GameData>, kits: &Rc<Vec<Kit>>) -> World {
        World::new(data.clone(), kits.clone(), &self.stage, &self.who, self.seed)
    }

    /// Steps a world and writes down what was pressed. A world that is paused
    /// does not move, and nothing is written.
    pub fn step(&mut self, w: &mut World, inputs: &[Input]) {
        if w.paused {
            return;
        }
        for (n, i) in inputs.iter().enumerate() {
            if n == self.hands.len() {
                // Somebody new: they have not touched anything so far.
                self.hands.push(Hands(if self.ticks > 0 { vec![Press { held: 0, pressed: None, ticks: self.ticks as u32 }] } else { vec![] }));
            }
            self.hands[n].push(*i);
        }
        for h in self.hands.iter_mut().skip(inputs.len()) {
            h.push(Input::default());
        }
        w.step(inputs);
        self.ticks += 1;
        if self.ticks % MARK == 0 {
            self.marks.push(w.digest() as u32);
        }
    }
    /// Does something else to it, and writes that down.
    pub fn act(&mut self, w: &mut World, a: Act) {
        a.on(w);
        self.acts.push((self.ticks, a));
    }
    /// The last mark, wherever it is.
    pub fn end(&mut self, w: &World) {
        if self.ticks % MARK != 0 {
            self.marks.push(w.digest() as u32);
        }
    }

    /// Plays it, with a look at the world after every tick, and hands back how
    /// it ended; or the tick by which it was not the same fight any more.
    pub fn play(&self, data: &Rc<GameData>, kits: &Rc<Vec<Kit>>, mut each: impl FnMut(&World)) -> Result<World, u64> {
        let mut w = self.world(data, kits);
        let mut hands: Vec<_> = self.hands.iter().map(|h| h.iter()).collect();
        let mut acts = self.acts.iter().peekable();
        let mut marks = self.marks.iter();
        let mut now = vec![Input::default(); hands.len()];
        for t in 0..=self.ticks {
            while let Some((_, a)) = acts.next_if(|a| a.0 <= t) {
                a.on(&mut w);
            }
            if t == self.ticks {
                break;
            }
            for (i, h) in now.iter_mut().zip(&mut hands) {
                *i = h.next().unwrap_or_default();
            }
            // Whatever it stopped for has been read.
            w.paused = false;
            w.events.clear();
            w.step(&now);
            each(&w);
            if ((t + 1) % MARK == 0 || t + 1 == self.ticks) && marks.next().is_some_and(|m| *m != w.digest() as u32) {
                return Err(t + 1);
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_are_written_down_as_they_were() {
        let i = |held, pressed| Input { held, pressed };
        // An ordinary press, one held down, one again without letting go, and
        // one that was over before the tick was.
        let all = [i(0, 0), i(0, 0), i(16, 16), i(16, 0), i(18, 2), i(18, 16), i(18, 16), i(18, 0), i(0, 32), i(0, 0)];
        let mut h = Hands::default();
        all.iter().for_each(|i| h.push(*i));
        let s = String::from(h.clone());
        assert_eq!(s, "0*2 10*2 12 12!10*2 12 0!20 0");
        let back = Hands::try_from(s).unwrap();
        assert_eq!(back, h);
        assert_eq!(back.iter().map(|i| (i.held, i.pressed)).collect::<Vec<_>>(), all.map(|i| (i.held, i.pressed)));
        assert!(Hands::try_from("0*2 zz".to_string()).is_err());
    }
}
