//! Everything drawn over a fight: bars, combos, cards, speech.

use crate::art::*;
use crate::render::*;
use crate::studio::{Framing, Mood, Pic, Studio};
use crate::text::{BLOOD, INK, PAPER, Al, Face, Ui, DIM, GOLD, WHITE};
use crate::text::{duo, ink};
use crate::view::trail_color;
use haymaker_core::sim::*;
use haymaker_core::stage::Phase;
use haymaker_forge::color::{lerp3, Rgb};
use haymaker_forge::math::*;

pub const NIGHT: Rgb = [0.045, 0.038, 0.060];
pub const RED: Rgb = [0.92, 0.22, 0.20];

#[derive(Default, Clone, Copy)]
struct Lag {
    id: u32,
    shown: f32,
    hold: u32,
    t: u32,
}
impl Lag {
    fn step(&mut self, id: u32, hp: f32) {
        if self.id != id {
            *self = Lag { id, shown: hp, hold: 0, t: 0 };
        }
        self.t += 1;
        if hp < self.shown {
            self.hold += 1;
            if self.hold > 26 {
                self.shown = (self.shown - (self.shown - hp) * 0.12 - 0.2).max(hp);
            }
        } else {
            self.shown = hp;
            self.hold = 0;
        }
    }
}

pub struct Card {
    pub kind: CardKind,
    pub t: f32,
}
pub enum CardKind {
    Stage(String, String, String, String),
    Boss(u32),
    Clear,
    Go,
}

/// The blow that ends a fight, given a page of its own.
#[derive(Clone, Copy)]
pub struct Last {
    pub by: u32,
    pub who: u32,
    pub at: V3,
    pub boss: bool,
    /// How many there have been: no two in a row are drawn the same.
    pub n: usize,
    pub t: f32,
}
impl Last {
    pub fn long(&self) -> f32 {
        if self.boss { 50.0 } else { 27.0 }
    }
}

#[derive(Default)]
pub struct Hud {
    /// Drawings to choose from: whose, and which.
    pub proofs: Option<(String, Vec<haymaker_core::data::Strike>)>,
    /// How many fights have had a last page.
    pub lasts: usize,
    pub last: Option<Last>,
    lag: [Lag; 2],
    foe: Lag,
    foe_t: u32,
    /// With two of them at it, what the second one is hitting.
    foe2: (Lag, u32),
    boss: Lag,
    combo: [(u32, f32, f32); 2],
    /// How far each count has moved over to the other side of the page, out of
    /// the way of whoever fights where it stood: 0 to 1.
    over: [f32; 2],
    /// How far a count of hits has stepped back for whoever stands under it.
    shy: [f32; 2],
    hp: std::collections::HashMap<u32, f32>,
    pub cards: Vec<Card>,
    pub barks: Vec<(u32, String, f32)>,
    pub cutin: f32,
    pub cut_id: u32,
    meter_full: [f32; 2],
    /// How hard each hero was just hit, for the bar to flinch.
    ouch: [f32; 2],
    was: [f32; 2],
    /// Where each word on the page was put, and the panel it keeps clear of.
    spots: Vec<(u32, [f32; 2])>,
    /// The boxes they fill, and whose they are.
    pub words: Vec<(u32, [f32; 4])>,
    pub inset: Option<[f32; 4]>,
    /// Whose head is where in the scene, metres, as they are drawn.
    pub heads: Vec<(u32, V3)>,
    /// How far across the page each head was in the last picture.
    seen: Vec<f32>,
    /// How many heads the lettering lies over, and how many boxes of it there are.
    pub hid: [u32; 2],
}

fn al(c: Rgb, a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}
const LEAN: f32 = 0.42;
const DARK: Rgb = [0.02, 0.02, 0.05];
const WHITE_: Rgb = [1.0; 3];
/// A slanted trough with a hair of light along its lip.
fn trough(u: &mut Ui, x: f32, y: f32, w: f32, h: f32) {
    u.grad(x - 1.6, y - 1.6, w + 3.2, h + 3.2, DARK, DARK, 0.92, LEAN);
    u.grad(x, y, w, h, [0.16, 0.10, 0.18], [0.09, 0.06, 0.13], 1.0, LEAN);
}
fn bar(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, top: Rgb, bot: Rgb, lit: f32) {
    if w > 0.3 {
        u.fill(Fin::Bar, x, y, w, h, al(top, 1.0), al(bot, 1.0), LEAN, lit);
    }
}

/// The place for a word `half` wide on either side and `tall` high that hides
/// the least, not far from where it was meant to be. Boxes are x, y, x, y and
/// what covering them costs.
fn settle(want: [f32; 2], half: f32, tall: f32, not: &[([f32; 4], f32)]) -> [f32; 2] {
    let mut best = (f32::MAX, want);
    for j in -15..=6 {
        for i in -16..=16 {
            let x = clamp(want[0] + i as f32 * 13.0, half + 6.0, (W - half - 6.0).max(half + 6.0));
            // Never up into the bars, which are drawn over it.
            let y = clamp(want[1] + j as f32 * 9.0, tall.max(28.0) + 50.0, H - 16.0);
            let me = [x - half, y - tall, x + half, y + 4.0];
            let hid: f32 = not
                .iter()
                .map(|(b, k)| {
                    let (dx, dy) = (me[2].min(b[2]) - me[0].max(b[0]), me[3].min(b[3]) - me[1].max(b[1]));
                    if dx > 0.0 && dy > 0.0 { k * (0.25 + dx * dy / ((b[2] - b[0]) * (b[3] - b[1]))) } else { 0.0 }
                })
                .sum();
            let cost = hid * 4.0 + ((x - want[0]).abs() + (y - want[1]).abs() * 1.2) / 90.0;
            if cost < best.0 {
                best = (cost, [x, y]);
            }
        }
    }
    best.1
}

impl Hud {
    /// Everything on the page that a word should not be written over.
    fn busy(&self, w: &World, cam: &Cam, boss: bool) -> Vec<([f32; 4], f32)> {
        let two = w.actors.iter().any(|a| a.player == Some(1));
        // Under each of two players hangs the bar of whoever they are hitting.
        let mut not = vec![([0.0, 0.0, 266.0, if two { 80.0 } else { 62.0 }], 30.0)];
        if boss || two || self.foe_t > 0 {
            not.push(([W - 254.0, 0.0, W, if two { 80.0 } else { 44.0 }], 30.0));
        }
        if boss && two {
            not.push(([160.0, 322.0, 480.0, H], 30.0));
        }
        not.extend((0..2).filter_map(|p| self.count(p)).map(|b| (b, 10.0)));
        if two {
            // With two of them a count is never far away: its place is kept.
            not.extend([[0.0, 84.0, 124.0, 150.0], [W - 124.0, 84.0, W, 150.0]].map(|b| (b, 8.0)));
        }
        not.extend(self.inset.map(|b| (b, 20.0)));
        // Whoever has just been struck counts for as long as they can be seen, beaten
        // or not: the word is about them.
        for a in w.actors.iter().filter(|a| a.id != 0 && !a.gone && (a.hp > 0.0 || matches!(a.st, St::Fly | St::Hit | St::Reel) && a.t < 20)) {
            let tall = w.kits[a.kit].tall;
            let (foot, top) = (cam.project(world(a.x, a.y, a.z)), cam.project(world(a.x, a.y + tall, a.z)));
            let h = foot[1] - top[1];
            if a.st == St::Fly && a.vy > 0.0 && a.team == 1 {
                // On the way up: where they are going is taken as well.
                let c = cam.project(world(a.x + a.vx * 6.0, a.y + tall * 0.5 + a.vy * 9.0, a.z));
                not.push(([c[0] - h * 0.30, c[1] - h * 0.24, c[0] + h * 0.30, c[1] + h * 0.24], 3.0));
            }
            let k = if a.player.is_some() || a.stop > 0 || a.boss { 1.0 } else { 0.4 };
            // Few of them stand up straight in a brawl: it is where the head is.
            if let Some(q) = self.heads.iter().find(|q| q.0 == a.id) {
                let c = cam.project(q.1);
                let r = h * if a.boss { 0.15 } else { 0.12 };
                // The two it is about most of all.
                let k = if a.player.is_some() || a.stop > 0 { 3.0 } else { k };
                not.push(([c[0] - r, c[1] - r * 1.1, c[0] + r, c[1] + r], if a.st == St::Down { 0.6 } else { 3.2 } * k));
            }
            // The face, and what the arms are doing under it.
            not.push(([foot[0] - h * 0.15 + a.face * h * 0.06, top[1] - 2.0, foot[0] + h * 0.15 + a.face * h * 0.06, top[1] + h * 0.24], 2.4 * k));
            not.push(([foot[0] - h * 0.22, top[1] + h * 0.24, foot[0] + h * 0.22, top[1] + h * 0.60], 1.0 * k));
        }
        not
    }

    pub fn step(&mut self, w: &World) {
        for a in &w.actors {
            let old = self.hp.insert(a.id, a.hp).unwrap_or(a.hp);
            if a.team == 1 && a.hp < old && !a.boss {
                let second = w.actors.iter().any(|h| h.id == a.by && h.player == Some(1));
                if second {
                    if self.foe2.0.id != a.id {
                        self.foe2.0 = Lag { id: a.id, shown: old, hold: 0, t: 0 };
                    }
                    self.foe2.1 = 120;
                    continue;
                }
                if self.foe.id != a.id {
                    self.foe = Lag { id: a.id, shown: old, hold: 0, t: 0 };
                }
                self.foe_t = 120;
            }
            // Whoever has just hit the hero is who it is about now.
            if a.player == Some(0) && a.hp < old {
                if let Some(f) = w.actors.iter().find(|f| f.id == a.by && f.id != 0 && f.team == 1 && !f.boss && f.hp > 0.0) {
                    if self.foe.id != f.id {
                        self.foe = Lag { id: f.id, shown: f.hp, hold: 0, t: 0 };
                    }
                    self.foe_t = 120;
                }
            }
            if let Some(p) = a.player {
                let p = p.min(1);
                self.lag[p].step(a.id, a.hp);
                if a.hp < self.was[p] - 0.5 {
                    self.ouch[p] = 1.0;
                }
                self.was[p] = a.hp;
                self.ouch[p] *= 0.86;
                let c = &mut self.combo[p];
                if a.combo > c.0 {
                    c.1 = 1.0;
                }
                if a.combo >= 2 {
                    c.0 = a.combo;
                    c.2 = 1.0;
                } else {
                    c.2 = (c.2 - 0.04).max(0.0);
                    if c.2 == 0.0 {
                        c.0 = 0;
                    }
                }
                c.1 *= 0.82;
                self.meter_full[p] = if a.meter >= 100.0 { self.meter_full[p] + 1.0 } else { 0.0 };
            }
        }
        // A number is not to be written over a fight.
        let crowd = |lo: f32, hi: f32| self.seen.iter().filter(|x| (lo..hi).contains(*x)).count();
        let (l, r) = (crowd(-10.0, 136.0), crowd(W - 136.0, W + 10.0));
        let two = w.actors.iter().any(|a| a.player == Some(1));
        for p in 0..2 {
            let (home, away) = if p == 0 { (l, r) } else { (r, l) };
            let there = self.over[p] > 0.5;
            let (here, other) = if there { (away, home) } else { (home, away) };
            // Chosen while there is nothing to read, and kept to: a number that
            // changes sides is a number nobody reads.
            let go = if self.combo[p].0 < 2 { !two && home > 0 && away == 0 } else { there };
            // Somebody at both edges: then it is the number that gives way.
            let under = if go { other } else { here };
            self.shy[p] += (if under > 0 { 1.0 } else { 0.0 } - self.shy[p]) * 0.14;
            self.over[p] = go as i32 as f32;
        }
        self.foe_t = self.foe_t.saturating_sub(1);
        self.foe2.1 = self.foe2.1.saturating_sub(1);
        // The bar of somebody who is done with has nothing more to tell.
        let done = |id: u32| w.find(id).is_none_or(|i| w.actors[i].hp <= 0.0);
        if done(self.foe.id) {
            self.foe_t = self.foe_t.min(30);
        }
        if done(self.foe2.0.id) {
            self.foe2.1 = self.foe2.1.min(30);
        }
        if let Some(a) = w.find(self.foe2.0.id).map(|i| &w.actors[i]) {
            self.foe2.0.step(a.id, a.hp.max(0.0));
        }
        if let Some(a) = w.find(self.foe.id).map(|i| &w.actors[i]) {
            self.foe.step(a.id, a.hp.max(0.0));
        }
        if let Some(b) = w.actors.iter().filter(|a| a.boss && a.team == 1).max_by(|a, b| a.hp.partial_cmp(&b.hp).unwrap()) {
            self.boss.step(b.id, b.hp.max(0.0));
        }
        self.barks.retain_mut(|b| {
            b.2 += 1.0;
            // As long as it takes to read, and not a moment longer.
            b.2 < 46.0 + b.1.len() as f32 * 1.7
        });
        self.cutin = (self.cutin - 1.0).max(0.0);
    }
    /// Where a count of hits is on the page, if it is.
    pub fn count(&self, p: usize) -> Option<[f32; 4]> {
        let right = (p == 1) != (self.over[p] > 0.5);
        (self.combo[p].0 >= 2 && self.combo[p].2 > 0.0).then_some(if right { [W - 124.0, 84.0, W, 150.0] } else { [0.0, 84.0, 124.0, 150.0] })
    }
    /// Cards keep moving while the world holds its breath.
    pub fn tick(&mut self) {
        if let Some(l) = &mut self.last {
            l.t += 1.0;
            if l.t > l.long() + 8.0 {
                self.last = None;
            }
        }
        for c in &mut self.cards {
            c.t += 1.0;
        }
        self.cards.retain(|c| {
            c.t < match c.kind {
                CardKind::Stage(..) => 170.0,
                CardKind::Boss(_) => 80.0,
                CardKind::Clear => 190.0,
                CardKind::Go => 200.0,
            }
        });
    }
    pub fn card(&mut self, k: CardKind) {
        if matches!(k, CardKind::Boss(_)) {
            // An entrance with the last fight's score over it is no entrance.
            self.combo = Default::default();
        }
        self.cards.push(Card { kind: k, t: 0.0 });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, w: &World, cam: &Cam, art: &mut Art, st: &mut Studio, ty: &crate::text::Type, t: f32, solo: bool, prompt: bool, out: &mut Vec<Page>, fx: &crate::fx::Fx) {
        let pops = &fx.pops;
        let mut u = Ui::new(ty);
        // The name of a finisher is wider than any picture of it.
        let mut loud = vec![];
        let boss = w.actors.iter().find(|a| a.id == self.boss.id && a.boss && !a.gone);

        // Night above, so the bars read over any sky.
        // Lettering: slams in oversize, holds, and is cut.
        let not = self.busy(w, cam, boss.is_some());
        let was = std::mem::take(&mut self.words);
        self.spots.retain(|(id, _)| fx.shouts.iter().any(|s| s.id == *id) || pops.iter().any(|p| p.id == *id) || self.barks.iter().any(|b| u32::MAX - b.0 == *id));
        for s in &fx.shouts {
            let at = cam.project(s.at);
            let z = s.size * 1.55 * [1.55, 1.28, 1.08, 1.0][(s.t as usize).min(3)];
            // Between two faces there is less room for it: it shrinks to fit.
            let wide = ty.width(Face::Big, &s.text) * 0.53;
            let z = if fx.last { z.min(92.0 / wide.max(1.0)) } else { z };
            let half = wide * z + 9.0;
            let x = clamp(at[0], half, W - half);
            // Over nobody's face, not over the bars, and once put there it stays.
            let tall = 26.0 * s.size * 1.55;
            // Over the heads, where the gutters leave the middle of the strip.
            let top = [354.0, 24.0 + 17.0 * z.min(1.8)];
            let [x, y] = match self.spots.iter().find(|q| q.0 == s.id).filter(|_| !fx.last) {
                Some(q) => q.1,
                None if fx.last => top,
                None => {
                    let all: Vec<_> = not.iter().copied().chain(was.iter().filter(|q| q.0 != s.id).map(|q| (q.1, 12.0))).collect();
                    let p = settle([x, at[1]], half, tall, &all);
                    self.spots.push((s.id, p));
                    p
                }
            };
            self.words.push((s.id, [x - half, y - tall, x + half, y + 6.0]));
            let n = s.text.chars().count() as f32;
            let from = u.q.len();
            // Each letter sits on a tilted, uneven line.
            let mut cx = x - half + 8.0;
            for (i, ch) in s.text.chars().enumerate() {
                let q = ch.to_string();
                let cw = ty.width(Face::Big, &q) * z;
                let up = (i as f32 - (n - 1.0) * 0.5) * cw * s.lean + if i % 2 == 0 { 1.5 } else { -1.5 };
                let big = z * (1.0 + 0.13 * ((i * 7 + 3) % 5) as f32 * 0.25);
                u.scaled(Face::Big, cx + cw * 0.5 + 2.4, y + up + 3.0, &q, Al::C, ink(DARK).edge(DARK), big * 1.05);
                u.scaled(Face::Big, cx + cw * 0.5, y + up, &q, Al::C, duo(lerp3(s.c, WHITE_, 0.35), s.c), big);
                cx += cw;
            }
            if half > 90.0 {
                loud.extend(u.q.split_off(from));
            }
        }
        // Pictures for the album are taken here: lettering belongs in them,
        // numbers and bars do not.
        out.push(Page::Flat(std::mem::take(&mut u.q)));
        if fx.last {
            // Nothing to read while the last blow has the page.
            out.push(Page::Flat(loud));
            return;
        }
        // Numbers and shouts in the world.
        for p in pops {
            let at = cam.project(world(p.x, p.y, p.z));
            let k = (p.t / 6.0).min(1.0);
            let pop = 1.0 + (1.0 - k) * 1.1 - (k * std::f32::consts::PI).sin() * 0.12;
            let rise = 20.0 * (1.0 - (1.0 - (p.t / 30.0).min(1.0)).powi(3));
            let a = clamp((p.life() - p.t) / 10.0, 0.0, 1.0);
            let (f, c, z) = match p.kind {
                1 => (Face::Big, duo([0.80, 1.0, 1.0], [0.20, 0.72, 1.0]), 0.85),
                2 => (Face::Big, duo([1.0, 0.88, 0.7], [1.0, 0.26, 0.16]), 0.85),
                3 => (Face::Head, duo([0.85, 1.0, 0.7], [0.3, 0.85, 0.4]), 1.0),
                _ => (Face::Head, GOLD, 0.62),
            };
            let half = ty.width(f, &p.text) * z * 0.5;
            let (x, y) = if p.kind == 1 || p.kind == 2 {
                // These have something to say: where it can be read.
                let faces: Vec<_> = self.heads.iter().map(|h| cam.project(h.1)).collect();
                let q = match self.spots.iter_mut().find(|q| q.0 == p.id) {
                    Some(q) => {
                        let o = q.1;
                        if faces.iter().any(|c| (c[0] - o[0]).abs() < half + 9.0 && c[1] > o[1] - 33.0 && c[1] < o[1] + 14.0) {
                            let all: Vec<_> = not.iter().copied().chain(self.words.iter().map(|q| (q.1, 12.0))).collect();
                            let to = settle(o, half + 4.0, 24.0, &all);
                            q.1 = [o[0] + (to[0] - o[0]) * 0.34, o[1] + (to[1] - o[1]) * 0.34];
                        }
                        q.1
                    }
                    None => {
                        let all: Vec<_> = not.iter().copied().chain(self.words.iter().map(|q| (q.1, 12.0))).collect();
                        let q = settle([at[0], at[1] - 14.0], half + 4.0, 24.0, &all);
                        self.spots.push((p.id, q));
                        q
                    }
                };
                if p.t < 56.0 {
                    self.words.push((p.id, [q[0] - half, q[1] - 24.0, q[0] + half, q[1] + 6.0]));
                }
                (q[0], q[1] - rise * 0.3 + 6.0)
            } else {
                (at[0], at[1] - rise)
            };
            // One word shouts at a time.
            let z = if p.kind >= 1 && !fx.shouts.is_empty() { z * 0.55 } else { z };
            // Born large, but not larger than the page.
            let wide = ty.width(f, &p.text) * z * pop * 0.5 + 8.0;
            let x = if p.kind >= 1 { clamp(x, wide, (W - wide).max(wide)) } else { x };
            u.scaled(f, x, y, &p.text, Al::C, c.alpha(a), z * pop);
        }
        for (id, s, bt) in &self.barks {
            let Some(a) = w.actors.iter().find(|a| a.id == *id) else { continue };
            let lines = ty.wrap(Face::Small, s, 150.0);
            let bw = lines.iter().map(|l| ty.width(Face::Small, l)).fold(0.0, f32::max) + 16.0;
            let bh = lines.len() as f32 * 11.0 + 9.0;
            let q = cam.project(world(a.x, a.y + w.kits[a.kit].tall, a.z));
            let x = clamp(q[0] - bw / 2.0, 6.0, W - bw - 6.0);
            // Beside one hero's bars there is room up to the top of the page, and the
            // hit counter is not to be written over.
            let mut y = (q[1] - bh - 18.0).max(if x > 270.0 && (boss.is_none() || x + bw < W - 258.0) && w.actors.iter().all(|a| a.player.unwrap_or(0) == 0) { 10.0 } else { 59.0 });
            if y + bh > 88.0 && (0..2).filter_map(|p| self.count(p)).any(|b| x < b[2] && x + bw > b[0]) {
                y = 59.0;
            }
            // Over nobody's face, and once it is said it stays where it was said.
            let key = u32::MAX - *id;
            // Somebody's head has come up under it: it slides off.
            let shy = self.spots.iter().find(|q| q.0 == key).map(|q| q.1).filter(|p| {
                self.heads.iter().map(|h| cam.project(h.1)).any(|c| (c[0] - p[0]).abs() < bw / 2.0 + 9.0 && c[1] > p[1] - bh - 24.0 && c[1] < p[1] + 11.0)
            });
            if let Some(p) = shy {
                let all: Vec<_> = not.iter().copied().chain(self.words.iter().map(|q| (q.1, 12.0))).collect();
                let to = settle(p, bw / 2.0, bh, &all);
                if let Some(q) = self.spots.iter_mut().find(|q| q.0 == key) {
                    q.1 = [p[0] + (to[0] - p[0]) * 0.34, p[1] + (to[1] - p[1]) * 0.34];
                }
            }
            let (x, y) = match self.spots.iter_mut().find(|q| q.0 == key) {
                // Unless they walk away from it: then it goes with them.
                Some(q_) => {
                    let p = &mut q_.1;
                    p[0] = clamp(clamp(p[0], q[0] - bw / 2.0 - 4.0, q[0] + bw / 2.0 + 4.0), 6.0 + bw / 2.0, W - 6.0 - bw / 2.0);
                    p[1] = clamp(p[1], (q[1] - 84.0).max(bh + 10.0), (q[1] + 40.0).max(bh + 10.0));
                    (p[0] - bw / 2.0, p[1] - bh)
                }
                None => {
                    let all: Vec<_> = not.iter().copied().chain(self.words.iter().map(|q| (q.1, 12.0))).collect();
                    let p = settle([x + bw / 2.0, y + bh], bw / 2.0, bh, &all);
                    self.spots.push((key, p));
                    (p[0] - bw / 2.0, p[1] - bh)
                }
            };
            self.words.push((key, [x, y, x + bw, y + bh]));
            let k = ease((bt / 4.0).min(1.0));
            let (cx, cy) = (x + bw / 2.0, y + bh);
            let (sw, sh) = (bw * k, bh * k);
            let paper = [0.97, 0.96, 0.91];
            u.grad(cx - sw / 2.0 - 1.4, cy - sh - 1.4, sw + 2.8, sh + 2.8, DARK, DARK, 1.0, 0.05);
            let tx = clamp(q[0], x + 10.0, x + bw - 10.0);
            for i in 0..14 {
                let v = i as f32 * 0.5;
                u.rect(tx - 5.4 + v * 0.75, cy + v, 10.8 - v * 1.5, 0.6, DARK, 1.0);
            }
            u.grad(cx - sw / 2.0, cy - sh, sw, sh, paper, [0.86, 0.85, 0.82], 1.0, 0.05);
            for i in 0..11 {
                let v = i as f32 * 0.5;
                u.rect(tx - 4.0 + v * 0.75, cy - 0.2 + v, 8.0 - v * 1.5, 0.6, [0.86, 0.85, 0.82], 1.0);
            }
            {
                for (i, l) in lines.iter().enumerate() {
                    u.text(Face::Small, x + 8.0, y + 12.6 + i as f32 * 11.0, l, Al::L, ink([0.12, 0.10, 0.18]).bare());
                }
            }
        }

        let heads: Vec<_> = self.heads.iter().map(|h| cam.project(h.1)).collect();
        self.seen = heads.iter().filter(|c| (40.0..230.0).contains(&c[1])).map(|c| c[0]).collect();
        self.hid = [self.words.iter().filter(|b| heads.iter().any(|c| c[0] > b.1[0] && c[0] < b.1[2] && c[1] > b.1[1] && c[1] < b.1[3])).count() as u32, self.words.len() as u32];

        let first = u.q.len();
        for a in &w.actors {
            let Some(p) = a.player else { continue };
            let p = p.min(1);
            let kit = &w.kits[a.kit];
            let c = trail_color(&kit.def);
            let r = p == 1;
            // x grows inward from whichever edge owns the bar.
            let mx = |x: f32, wd: f32| if r { W - x - wd } else { x };
            let hurt = a.hp < a.max_hp * 0.25;
            let shy = (t * 1.9).sin() * 3.0 * self.ouch[p];
            // Portrait, live.
            let (fx, fy, fw, fh) = (mx(12.0, 46.0) - LEAN * 9.0 + shy, 6.0, 46.0, 40.0);
            let glow = if a.meter >= 100.0 { 0.55 + 0.45 * (t * 0.16).sin() } else { 0.0 };
            u.grad(fx - 2.4, fy - 2.0, fw + 4.8, fh + 4.0, DARK, DARK, 1.0, LEAN);
            u.grad(fx - 1.0, fy - 0.9, fw + 2.0, fh + 1.8, lerp3(c, [1.0; 3], 0.35 + 0.65 * glow), c, 1.0, LEAN);
            u.grad(fx, fy, fw, fh, lerp3(c, [0.0; 3], 0.30), lerp3(c, NIGHT, 0.88), 1.0, LEAN);
            u.fill(Fin::Dots, fx, fy, fw, fh, al(lerp3(c, [1.0; 3], 0.4), 0.35), al(c, 0.0), LEAN, 3.4);
            let pain = matches!(a.st, St::Hit | St::Fly | St::Down | St::Thrown | St::Dead);
            let mood = if pain || a.hp <= 0.0 { Mood::Hurt } else if a.st == St::Attack || hurt { Mood::Angry } else { Mood::Grim };
            let side = if r { -1.0 } else { 1.0 };
            let f = Framing { tall: 0.36, up: -0.012, across: 0.02, ..Framing::face(side) };
            let pic = st.star(art, &w.data, &w.kits, &kit.id, &a.tint, if r { "hud2" } else { "hud1" }, mood, "idle", None, c, f, fw + fh * LEAN, fh);
            u.pic_in(&pic, fx, fy, fw, fh, LEAN, [1.0; 3], 1.0, [1.0, 0.25, 0.2, 0.55 * self.ouch[p]]);
            // Name, lives, score.
            let side = if r { Al::R } else { Al::L };
            // On a stroke of ink: signs and neon go past behind it.
            u.fill(Fin::Brush, mx(50.0, 0.0), 3.6, if r { -226.0 } else { 226.0 }, 17.0, al(DARK, 0.94), al(DARK, 0.94), 0.0, 0.0);
            let nx = mx(70.0, 0.0);
            let nw = u.scaled(Face::Head, nx, 15.6, &kit.def.name, side, WHITE, 0.82);
            u.scaled(Face::Head, mx(70.0 + nw + 7.0, 0.0), 15.6, &format!("x{}", a.lives.max(0)), side, ink([1.0, 0.77, 0.19]), 0.66);
            u.scaled(Face::Head, mx(246.0, 0.0), 15.6, &format!("{:06}", a.score), if r { Al::L } else { Al::R }, ink(PAPER), 0.66);
            // Health.
            let (bx, bw, by, bh) = (64.0 + shy.abs() * 0.0, 184.0, 20.0, 9.0);
            let part = |v: f32| bw * clamp(v / a.max_hp, 0.0, 1.0);
            trough(&mut u, mx(bx, bw) + shy, by, bw, bh);
            let mut fill = |v0: f32, v1: f32, top: Rgb, bot: Rgb, lit: f32| bar(&mut u, mx(bx + v0, v1 - v0) + shy, by, v1 - v0, bh, top, bot, lit);
            fill(part(a.hp), part(self.lag[p].shown), [1.0, 0.95, 0.85], [1.0, 0.60, 0.45], 0.0);
            fill(part(a.hp), part(a.hp + a.green), [0.40, 0.92, 0.50], [0.10, 0.45, 0.28], 0.0);
            let (top, bot) = if hurt && (t / 7.0) as i32 % 2 == 0 { ([1.0, 0.55, 0.42], RED) } else { ([1.0, 0.91, 0.38], [0.96, 0.46, 0.08]) };
            fill(0.0, part(a.hp), top, bot, 0.5);
            // Super.
            let (mw, my) = (136.0, 32.6);
            trough(&mut u, mx(60.0, mw) + shy, my, mw, 4.4);
            let mf = mw * clamp(a.meter / 100.0, 0.0, 1.0);
            if a.meter >= 100.0 {
                let k = 0.5 + 0.5 * (t * 0.16).sin();
                bar(&mut u, mx(60.0, mf) + shy, my, mf, 4.4, lerp3(c, [1.0; 3], 0.4 + 0.6 * k), c, 0.0);
                let x = (self.meter_full[p] * 3.4) % 260.0;
                if x < mf - 16.0 {
                    u.grad(mx(60.0 + x, 16.0) + shy, my, 16.0, 4.4, [1.0; 3], [1.0; 3], 0.85, LEAN);
                }
                u.scaled(Face::Head, mx(204.0, 0.0), 40.4, "SUPER!", side, ink(lerp3([0.97, 0.93, 0.84], c, k)), 0.82);
            } else {
                bar(&mut u, mx(60.0, mf) + shy, my, mf, 4.4, lerp3(c, [1.0; 3], 0.35), lerp3(c, NIGHT, 0.2), 0.7);
            }
            let ny = 51.0;
            if let Some(h) = &a.item {
                let n = w.data.items.get(&h.item).map(|d| d.name.as_str()).unwrap_or("");
                let nw = u.text(Face::Small, mx(62.0, 0.0), ny, n, side, ink([0.75, 0.85, 1.0]));
                for i in 0..h.uses.min(16) {
                    u.grad(mx(62.0 + nw + 7.0 + i as f32 * 5.0, 3.4), ny - 6.6, 3.4, 6.6, [0.85, 0.93, 1.0], [0.45, 0.60, 0.95], 1.0, 0.3);
                }
            }
            let (foe, foe_t) = if p == 1 { self.foe2 } else { (self.foe, self.foe_t) };
            if foe_t > 0 && (solo || a.item.is_none()) && boss.is_none_or(|b| b.id != foe.id) {
                if let Some(f) = w.actors.iter().find(|f| f.id == foe.id) {
                    let k = clamp(foe_t as f32 / 12.0, 0.0, 1.0);
                    let y = 47.0;
                    if k > 0.5 && solo {
                        // Across the page from whoever is hitting them, where
                        // the boss will be: it is theirs, not one more of ours.
                        let (long, y, end) = if boss.is_some() { (118.0, 36.0, W - 79.0) } else { (158.0, 21.0, W - 48.0) };
                        let y_tall = if boss.is_some() { 7.5 } else { 9.0 };
                        let x = end - long;
                        if boss.is_none() {
                            // The same slab of ink as the hero has, with the
                            // same kind of face on it: neon goes past behind.
                            let c = trail_color(&w.kits[f.kit].def);
                            u.grad(x - 7.0, 2.0, long + 16.0, 31.5, DARK, DARK, 0.96, LEAN);
                            let (fx, fy, fw, fh) = (end + 6.0 - LEAN * 6.0, 6.0, 30.0, 27.0);
                            u.grad(fx - 2.2, fy - 1.8, fw + 4.4, fh + 3.6, DARK, DARK, 1.0, LEAN);
                            u.grad(fx, fy, fw, fh, lerp3(c, [0.0; 3], 0.30), lerp3(c, NIGHT, 0.85), 1.0, LEAN);
                            let g = Framing { tall: 0.38, up: -0.012, across: 0.02, ..Framing::face(-1.0) };
                            let mood = if matches!(f.st, St::Hit | St::Fly | St::Down | St::Thrown | St::Dead) { Mood::Hurt } else { Mood::Angry };
                            let pic = st.star(art, &w.data, &w.kits, &w.kits[f.kit].id, &f.tint, "foe", mood, "idle", None, c, g, fw + fh * LEAN, fh);
                            u.pic_in(&pic, fx, fy, fw, fh, LEAN, [1.0; 3], 1.0, [1.0, 0.25, 0.2, 0.0]);
                        }
                        trough(&mut u, x, y, long, y_tall);
                        let q = |v: f32| long * clamp(v / f.max_hp, 0.0, 1.0);
                        let (s, h) = (q(foe.shown), q(f.hp));
                        bar(&mut u, end - s, y, s, y_tall, [1.0, 0.95, 0.85], [1.0, 0.7, 0.55], 0.0);
                        bar(&mut u, end - h, y, h, y_tall, [1.0, 0.45, 0.35], [0.78, 0.10, 0.20], 0.5);
                        let name = &w.kits[f.kit].def.name;
                        if boss.is_some() {
                            u.scaled(Face::Head, x - 8.0, y + 8.0, name, Al::R, WHITE, 0.62);
                        } else {
                            u.scaled(Face::Head, end, 15.6, name, Al::R, WHITE, 0.82);
                        }
                    } else if k > 0.5 {
                        // Whoever was hit last, under whoever hit them: each of
                        // the two has a fight of their own.
                        let (long, y) = (128.0, y + 1.0);
                        u.grad(mx(53.0, long + 10.0), y - 4.0, long + 10.0, 23.0, DARK, DARK, 0.94, LEAN);
                        trough(&mut u, mx(58.0, long), y, long, 7.0);
                        let q = |v: f32| long * clamp(v / f.max_hp, 0.0, 1.0);
                        bar(&mut u, mx(58.0, q(foe.shown)), y, q(foe.shown), 7.0, [1.0, 0.95, 0.85], [1.0, 0.7, 0.55], 0.0);
                        bar(&mut u, mx(58.0, q(f.hp)), y, q(f.hp), 7.0, [1.0, 0.45, 0.35], [0.78, 0.10, 0.20], 0.5);
                        u.scaled(Face::Head, mx(193.0, 0.0), y + 8.2, &w.kits[f.kit].def.name, side, WHITE, 0.66);
                    }
                }
            }
            // Combo.
            let (n, bump, fade) = self.combo[p];
            let shy = self.shy[p];
            // And thin enough to see who is behind it.
            // A finisher keeps its own count, and the page is not big enough for two.
            let fade = if w.finisher() { 0.0 } else { fade * (1.0 - 0.5 * shy) };
            if n >= 2 && fade > 0.0 {
                // Out at one side and in at the other.
                let slip = 1.0 - (2.0 * self.over[p] - 1.0).abs();
                let (r, out) = (r != (self.over[p] > 0.5), (1.0 - fade / (1.0 - 0.5 * shy)) * 60.0 + slip * 130.0);
                let mx = |x: f32, wd: f32| if r { W - x - wd } else { x };
                let side = if r { Al::R } else { Al::L };
                let x = mx(18.0, 0.0) + if r { out } else { -out };
                let word = match n {
                    0..=7 => "",
                    8..=14 => "NICE",
                    15..=24 => "SALTY",
                    25..=39 => "SAVAGE",
                    40..=59 => "TIDAL",
                    _ => "TIDEBREAKER",
                };
                let word = w.data.story.word(word);
                let hot = clamp(n as f32 / 40.0, 0.0, 1.0);
                let c2 = ink(if hot < 0.35 { PAPER } else if hot < 0.8 { [1.0, 0.77, 0.19] } else { [0.95, 0.20, 0.14] });
                // Up out of the way, under the bars, and small.
                let y = 128.0 - 34.0 * shy;
                let num = n.to_string();
                let z = (1.5 + bump * 0.9) * (1.0 - 0.42 * shy);
                let nw = ty.width(Face::Big, &num) * 1.5 * (1.0 - 0.42 * shy);
                let bw = nw + 74.0;
                u.fill(Fin::Brush, if r { x + 22.0 } else { x - 22.0 }, y - 34.0 * (1.0 - 0.36 * shy), if r { -bw } else { bw }, 40.0 * (1.0 - 0.34 * shy), al(DARK, fade), al(DARK, fade), 0.0, 0.0);
                let side2 = side;
                u.scaled(Face::Big, x, y + bump * 6.0, &num, side2, c2.alpha(fade), z);
                let hx = if r { x - nw - 6.0 } else { x + nw + 6.0 };
                u.text(Face::Head, hx, y, "HITS", side2, WHITE.alpha(fade));
                if !word.is_empty() {
                    u.scaled(Face::Head, x, y + 18.0 - 3.0 * shy, word, side2, c2.alpha(fade), (1.15 + bump * 0.2) * (1.0 - 0.25 * shy));
                }
                // How long the chain has left.
                let k = clamp(a.combo_t as f32 / w.data.tuning.combo_timeout.max(1) as f32, 0.0, 1.0);
                let y = if word.is_empty() { y + 6.0 } else { y + 23.0 };
                u.grad(mx(18.0, 70.0 * k) + if r { out } else { -out }, y, 70.0 * k, 2.2, c2.top, c2.bot, fade, LEAN);
            }
        }
        // Boss: opposite corner when it is free, foot of the screen when not.
        if let Some(b) = boss {
            let kit = &w.kits[b.kit];
            let team: Vec<&Actor> = w.actors.iter().filter(|a| a.boss && a.team == 1 && !a.gone).collect();
            let red = [1.0, 0.20, 0.20];
            if solo {
                // The same slab as everybody else: a net of fish is no place for a name.
                u.grad(W - 276.0, 1.5, 216.0, 33.0, DARK, DARK, 0.96, LEAN);
                let (fx, fy, fw, fh) = (W - 67.0, 6.0, 46.0, 40.0);
                u.grad(fx - 2.4, fy - 2.0, fw + 4.8, fh + 4.0, DARK, DARK, 1.0, LEAN);
                u.grad(fx - 1.0, fy - 0.9, fw + 2.0, fh + 1.8, [1.0, 0.65, 0.5], red, 1.0, LEAN);
                u.grad(fx, fy, fw, fh, [0.55, 0.10, 0.14], [0.10, 0.02, 0.06], 1.0, LEAN);
                u.fill(Fin::Dots, fx, fy, fw, fh, [1.0, 0.45, 0.35, 0.35], [1.0, 0.2, 0.2, 0.0], LEAN, 3.4);
                let pain = matches!(b.st, St::Hit | St::Fly | St::Down | St::Thrown | St::Dead);
                let f = Framing { tall: 0.38, up: -0.005, across: 0.02, ..Framing::face(-1.0) };
                let pic = st.star(art, &w.data, &w.kits, &kit.id, &b.tint, "hudb", if pain { Mood::Hurt } else { Mood::Angry }, "idle", None, red, f, fw + fh * LEAN, fh);
                u.pic_in(&pic, fx, fy, fw, fh, LEAN, [1.0; 3], 1.0, [1.0, 1.0, 1.0, clamp(b.flash as f32 / 4.0, 0.0, 0.7)]);
            }
            let (bx, bw, y) = if solo { (W - 267.0, 188.0, 20.0) } else { (W / 2.0 - 150.0, 300.0, 342.0) };
            u.scaled(Face::Head, bx + bw, y - 4.0, pair(w, b.id).map_or(&kit.def.name, |t| &t.name), Al::R, WHITE, 0.82);
            for (i, m) in team.iter().take(2).enumerate() {
                let h = if team.len() > 1 { 6.0 } else { 10.0 };
                let y = y + i as f32 * 9.6;
                trough(&mut u, bx, y, bw, h);
                let q = |v: f32| bw * clamp(v / m.max_hp, 0.0, 1.0);
                if m.id == self.boss.id {
                    let s = q(self.boss.shown);
                    bar(&mut u, bx + bw - s, y, s, h, [1.0, 0.95, 0.85], [1.0, 0.7, 0.55], 0.0);
                }
                let s = q(m.hp);
                bar(&mut u, bx + bw - s, y, s, h, [1.0, 0.45, 0.33], [0.72, 0.06, 0.20], 0.0);
            }
        } else if solo && prompt && self.foe_t == 0 && (t / 40.0) as i32 % 3 != 0 {
            u.text(Face::Small, W - 14.0, 16.0, "PLAYER 2 PRESS START", Al::R, DIM);
        }
        // The gauges leave the page to a card.
        let away = self.cards.iter().fold(0.0f32, |m, c| match c.kind {
            CardKind::Stage(..) => m.max(ease((c.t / 10.0).min(1.0)) * ease(((170.0 - c.t) / 14.0).clamp(0.0, 1.0))),
            CardKind::Boss(_) => m.max(ease((c.t / 8.0).min(1.0)) * ease(((80.0 - c.t) / 10.0).clamp(0.0, 1.0))),
            _ => m,
        });
        for q in &mut u.q[first..] {
            q.at[1] += if q.at[1] > H * 0.5 { 70.0 } else { -70.0 } * away + if q.at[1] > H * 0.5 { 0.0 } else { 3.5 };
        }
        // The lettering belongs to the picture, the gauges do not.
        let gauges = u.q.split_off(first);
        out.push(Page::Flat(u.q));
        loud.extend(gauges);
        out.push(Page::Flat(loud));
        self.cards(w, art, st, ty, t, out);
    }

    /// How far the name of a finisher has come down over the page, 0 to 1.
    pub fn drop(&self, alpha: f32) -> f32 {
        let k = 1.0 - (self.cutin - alpha).max(0.0) / 27.0;
        ease((k * 5.0).clamp(0.0, 1.0)) * ease(((1.0 - k) * 4.0).clamp(0.0, 1.0))
    }

    fn cards(&self, w: &World, art: &mut Art, st: &mut Studio, ty: &crate::text::Type, t: f32, out: &mut Vec<Page>) {
        if let (true, Some(a)) = (self.cutin > 0.0, w.actors.iter().find(|a| a.id == self.cut_id)) {
            // A finisher announces itself: a blade of colour, a face, a name.
            let kit = &w.kits[a.kit];
            let c = trail_color(&kit.def);
            let k = 1.0 - self.cutin / 27.0;
            let open = ease((k * 7.0).min(1.0)) * ease(((1.0 - k) * 7.0).min(1.0));
            let h = 84.0 * open;
            // Across the top: whoever it is winds up in the picture below.
            let y = 62.0 - h / 2.0;
            let right = a.face > 0.0;
            let mut u = Ui::new(ty);
            for (g, q) in [(7.0, INK), (5.0, PAPER), (1.6, INK)] {
                u.grad(-60.0, y - g * open, W + 120.0, h + g * 2.0 * open, q, q, 1.0, 0.0);
            }
            u.fill(Fin::Plain, -60.0, y, W + 120.0, h, al(c, 1.0), al(lerp3(c, INK, 0.25), 1.0), 0.0, 0.0);
            u.fill(Fin::Dots, 0.0, y, W, h, al(lerp3(c, INK, 0.35), 0.8), al(c, 0.0), 0.0, 9.0);
            u.fill(Fin::Speed, 0.0, y, W, h, al(INK, 1.0), [if right { 0.0 } else { 1.0 }, 0.0, 0.0, 0.75], 0.0, 26.0);
            if open > 0.02 {
                let slide = (1.0 - ease((k * 4.5).clamp(0.0, 1.0))) * 260.0;
                let drift = k * 34.0;
                let (pw, ph) = (203.0, 130.0);
                let side = a.face;
                let f = Framing { tall: 0.62 - 0.05 * k, up: -0.02, across: 0.0, yaw: (0.50 - 0.12 * k) * side, side };
                let pic = st.star(art, &w.data, &w.kits, &kit.id, &a.tint, "cut", Mood::Angry, "idle", (k > 0.25).then(|| 0.5 + 0.5 * (t * 0.55).sin() * (t * 0.23).cos()), c, f, pw, ph);
                let x = if right { 60.0 - slide + drift } else { W - 60.0 - pw + slide - drift };
                // Head above the blade, shoulders cut by it.
                let foot = y + h;
                let top = foot - ph * open;
                let part = Pic { uv: [pic.uv[0], pic.uv[1], pic.uv[2], pic.uv[3] * open] };
                u.pic(&part, x, top, pw, ph * open, [1.0; 3], 1.0, [1.0, 1.0, 1.0, (1.0 - k * 9.0).clamp(0.0, 1.0)]);
                let name = kit.def.moves.get(&kit.def.binds.superm).map(|m| m.name.clone()).unwrap_or_default();
                let nx = if right { 300.0 + slide * 1.4 - drift * 0.4 } else { 340.0 - slide * 1.4 + drift * 0.4 };
                let al2 = if right { Al::L } else { Al::R };
                let z = 1.2;
                let room = 300.0;
                match name.rsplit_once(' ').filter(|_| ty.width(Face::Big, &name) * z > room) {
                    Some((a1, b1)) => {
                        u.scaled(Face::Big, nx, 59.0, a1, al2, GOLD.alpha(open), z);
                        u.scaled(Face::Big, nx + 22.0 * a.face, 91.0, b1, al2, GOLD.alpha(open), z);
                    }
                    None => {
                        u.scaled(Face::Big, nx, 75.0, &name, al2, GOLD.alpha(open), z);
                    }
                }
            }
            out.push(Page::Flat(u.q));
        }
        for c in &self.cards {
            let t0 = c.t;
            let mut u = Ui::new(ty);
            match &c.kind {
                CardKind::Stage(num, name, place, clock) => {
                    let k = ease((t0 / 16.0).min(1.0)) * ease(((170.0 - t0) / 14.0).clamp(0.0, 1.0));
                    crate::screens::gutter(&mut u, 30.0 * k, 30.0 * k);
                    if !name.is_empty() {
                    let y = 108.0;
                    let nw = ty.width(Face::Big, name) * 1.7;
                    let bw = (nw + 150.0).max(420.0);
                    u.fill(Fin::Brush, W / 2.0 - bw / 2.0, y - 58.0, bw * k, 98.0, al(DARK, 1.0), al(DARK, 1.0), 0.0, 0.0);
                    u.fill(Fin::Brush, W / 2.0 - bw / 2.0 + 40.0, y + 26.0, (bw - 60.0) * k, 7.0, al(BLOOD, 1.0), al(BLOOD, 1.0), 0.0, 0.0);
                    if k > 0.6 {
                        let a = (k - 0.6) / 0.4;
                        u.text(Face::Head, W / 2.0 - nw / 2.0 + 4.0, y - 31.0, num, Al::L, ink([1.0, 0.77, 0.19]).alpha(a));
                        // Letters land one at a time.
                        let mut x = W / 2.0 - nw / 2.0;
                        for (i, ch) in name.chars().enumerate() {
                            let q = ((t0 - 12.0 - i as f32 * 1.6) / 7.0).clamp(0.0, 1.0);
                            let s = ch.to_string();
                            let cw = ty.width(Face::Big, &s) * 1.7;
                            if q > 0.0 {
                                let z = 1.7 + 1.3 * (1.0 - ease(q));
                                u.scaled(Face::Big, x + cw / 2.0, y + 16.0 + (z - 1.7) * 9.0, &s, Al::C, ink(PAPER).alpha(q * a), z);
                            }
                            x += cw;
                        }
                        let s = format!("{place}    {clock}");
                        let sw = ty.width(Face::Small, &s) + 20.0;
                        crate::screens::caption(&mut u, W / 2.0 + nw / 2.0 - sw, y + 42.0, sw, 15.0, 0.1);
                        u.text(Face::Small, W / 2.0 + nw / 2.0 - sw * 0.5, y + 52.8, &s, Al::C, ink(INK).bare());
                    }
                    out.push(Page::Flat(u.q));
                    continue;
                    }
                    // The name itself stands in the street. This is the rest.
                    let nw = ty.width(Face::Head, num) * 1.2;
                    let s = format!("{place}    {clock}");
                    let sw = ty.width(Face::Small, &s) + 22.0;
                    let x = W - 30.0 - (nw + sw + 26.0) * k;
                    let y = H - 66.0;
                    u.fill(Fin::Brush, x - 12.0, y - 6.0, nw + 40.0, 27.0, al(BLOOD, 1.0), al(BLOOD, 1.0), 0.0, 0.0);
                    u.scaled(Face::Head, x + 4.0, y + 13.4, num, Al::L, WHITE, 1.2);
                    crate::screens::caption(&mut u, x + nw + 22.0, y - 1.0, sw, 17.0, 0.1);
                    u.text(Face::Small, x + nw + 22.0 + sw * 0.5, y + 11.2, &s, Al::C, ink(INK).bare());
                }
                CardKind::Boss(id) => {
                    let Some(a) = w.actors.iter().find(|a| a.id == *id) else { continue };
                    let kit = &w.kits[a.kit];
                    let k = ease((t0 / 11.0).min(1.0)) * ease(((80.0 - t0) / 9.0).clamp(0.0, 1.0));
                    let red = [1.0, 0.18, 0.18];
                    crate::screens::gutter(&mut u, 30.0 * k, 30.0 * k);
                    let y = 204.0;
                    let x0 = W - 660.0 * k;
                    u.fill(Fin::Brush, x0 + 760.0, y - 6.0, -760.0, 104.0, al(DARK, 1.0), al(DARK, 1.0), 0.0, 0.0);
                    let slide = (1.0 - ease((t0 / 16.0).min(1.0))) * 320.0;
                    let (pw, ph) = (250.0, 236.0);
                    // The eyes first, then all of them, then slowly nearer again.
                    let near = 1.0 - ease(((t0 - 9.0) / 8.0).clamp(0.0, 1.0));
                    let push = t0 * 0.0016 + 0.46 * near;
                    let mood = if t0 > 36.0 { Mood::Laugh } else { Mood::Angry };
                    let f = Framing { tall: 0.92 - push, up: -0.24 + 0.10 * near, across: 0.0, yaw: -0.42 + t0 * 0.0012, side: -1.0 };
                    let pic = st.star(art, &w.data, &w.kits, &kit.id, &a.tint, "boss", mood, "idle", None, red, f, pw, ph);
                    // A panel of its own, laid across the page.
                    let (fw, fh, sl) = (pw - ph * 0.12, ph, 0.12);
                    let (fx, fy) = (W - pw - 14.0 + slide + (1.0 - k) * 60.0, H - 46.0 - ph);
                    for (g, c) in [(7.0, DARK), (4.6, [0.965, 0.93, 0.845]), (1.6, DARK)] {
                        u.grad(fx - g, fy - g, fw + g * 2.0, fh + g * 2.0, c, c, k, sl);
                    }
                    u.fill(Fin::Plain, fx, fy, fw, fh, al([0.86, 0.12, 0.10], k), al([0.50, 0.03, 0.07], k), sl, 0.0);
                    u.fill(Fin::Dots, fx, fy, fw, fh, al([1.0, 0.45, 0.22], 0.55 * k), al([1.0, 0.3, 0.2], 0.0), sl, 7.0);
                    let mate = w.mate(a.id).map(|i| &w.actors[i]);
                    if let Some(m) = mate {
                        // The other one, over the shoulder of the first.
                        let f = Framing { tall: 0.92 - push, up: -0.33, across: 0.41, yaw: -0.10 + t0 * 0.0012, side: -1.0 };
                        let back = st.star(art, &w.data, &w.kits, &w.kits[m.kit].id, &m.tint, "bossb", mood, "idle", None, red, f, pw, ph);
                        u.pic_in(&back, fx, fy, fw, fh, sl, [1.0; 3], k, [0.0; 4]);
                    }
                    let f = if mate.is_some() { Framing { across: -0.22, ..f } } else { f };
                    let pic = if mate.is_some() { st.star(art, &w.data, &w.kits, &kit.id, &a.tint, "bossa", mood, "idle", None, red, f, pw, ph) } else { pic };
                    u.pic_in(&pic, fx, fy, fw, fh, sl, [1.0; 3], k, [0.0; 4]);
                    let nx = 46.0 - (1.0 - k) * 300.0;
                    let tie = pair(w, a.id);
                    let (name, title) = tie.map_or((&kit.def.name, &kit.def.title), |t| (&t.name, &t.title));
                    let z = (330.0 / ty.width(Face::Big, name)).min(2.3);
                    let hit = 1.0 + 0.8 * (1.0 - ease(((t0 - 6.0) / 9.0).clamp(0.0, 1.0)));
                    u.scaled(Face::Big, nx, y + 54.0, name, Al::L, WHITE.alpha(k), z * hit);
                    u.scaled(Face::Head, nx + 2.0, y + 78.0, title, Al::L, GOLD.alpha(k), 1.2);
                }
                CardKind::Clear => {
                    let k = (t0 / 11.0).min(1.0);
                    let e = ease(((190.0 - t0) / 12.0).clamp(0.0, 1.0));
                    let bw = 560.0 * ease((t0 / 14.0).min(1.0));
                    u.fill(Fin::Brush, W / 2.0 - 280.0, 84.0, bw, 66.0, al([0.04, 0.10, 0.24], 0.9 * e), al([0.10, 0.45, 0.62], 0.75 * e), 0.0, 0.0);
                    let sh = if t0 > 11.0 { (t0 * 2.4).sin() * 3.0 * (1.0 - ((t0 - 11.0) / 12.0).min(1.0)) } else { 0.0 };
                    u.scaled(Face::Big, W / 2.0 + sh, 134.0, "STAGE CLEAR", Al::C, GOLD.alpha(k * e), 2.0 + 3.0 * (1.0 - ease(k)));
                }
                CardKind::Go => {
                    if w.run.phase == Phase::Roam && (t0 / 14.0) as i32 % 3 != 2 {
                        let dx = (t * 0.25).sin() * 6.0;
                        u.fill(Fin::Brush, W - 146.0 + dx, 96.0, 128.0, 40.0, al(DARK, 0.75), al([0.55, 0.20, 0.02], 0.6), 0.0, 0.0);
                        u.scaled(Face::Big, W - 128.0 + dx, 127.0, "GO", Al::L, GOLD, 1.35);
                        for i in 0..2 {
                            let x = W - 66.0 + i as f32 * 15.0 + dx * 1.3;
                            for r in 0..24 {
                                let v = r as f32;
                                let d = if v < 12.0 { v } else { 23.0 - v };
                                u.rect(x + d * 0.95 - 1.2, 101.4 + v * 1.2, 11.6, 1.3, DARK, 1.0);
                                u.rect(x + d * 0.95, 101.4 + v * 1.2, 9.0, 1.3, [1.0, 0.86 - 0.02 * v, 0.30], 1.0);
                            }
                        }
                    }
                }
            }
            if !u.q.is_empty() {
                out.push(Page::Flat(u.q));
            }
        }
    }
}
pub fn ease(k: f32) -> f32 {
    1.0 - (1.0 - k).powi(3)
}

/// What two people on one line are called, if this is one of them.
fn pair(w: &World, id: u32) -> Option<&haymaker_core::data::Tie> {
    w.run.tether.as_ref().filter(|t| t.ends.contains(&id) && !t.def.name.is_empty()).map(|t| &t.def)
}
