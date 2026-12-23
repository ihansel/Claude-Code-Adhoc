//! Everything drawn over a fight: bars, combos, cards, speech.

use crate::art::*;
use crate::render::*;
use crate::text::{Al, Face, Ui, DIM, GOLD, WHITE};
use crate::text::{duo, ink};
use crate::view::trail_color;
use haymaker_core::sim::*;
use haymaker_core::stage::Phase;
use haymaker_forge::color::{hex, lerp3, Rgb};
use haymaker_forge::math::*;

pub const NIGHT: Rgb = [0.035, 0.035, 0.09];
pub const RED: Rgb = [0.92, 0.22, 0.20];

#[derive(Default, Clone)]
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

#[derive(Default)]
pub struct Hud {
    lag: [Lag; 2],
    foe: Lag,
    foe_t: u32,
    boss: Lag,
    combo: [(u32, f32, f32); 2],
    hp: std::collections::HashMap<u32, f32>,
    pub cards: Vec<Card>,
    pub barks: Vec<(u32, String, f32)>,
    pub cutin: f32,
    pub cut_id: u32,
    meter_full: [f32; 2],
}

fn slab(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: Rgb, d: Rgb) {
    u.grad(x, y, w, h, c, d, 1.0, 0.45);
}

impl Hud {
    pub fn step(&mut self, w: &World) {
        for a in &w.actors {
            let old = self.hp.insert(a.id, a.hp).unwrap_or(a.hp);
            if a.team == 1 && a.hp < old && !a.boss {
                if self.foe.id != a.id {
                    self.foe = Lag { id: a.id, shown: old, hold: 0, t: 0 };
                }
                self.foe_t = 170;
            }
            if let Some(p) = a.player {
                let p = p.min(1);
                self.lag[p].step(a.id, a.hp);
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
        self.foe_t = self.foe_t.saturating_sub(1);
        if let Some(a) = w.find(self.foe.id).map(|i| &w.actors[i]) {
            self.foe.step(a.id, a.hp.max(0.0));
        }
        if let Some(b) = w.actors.iter().filter(|a| a.boss && a.team == 1).max_by(|a, b| a.hp.partial_cmp(&b.hp).unwrap()) {
            self.boss.step(b.id, b.hp.max(0.0));
        }
        self.barks.retain_mut(|b| {
            b.2 += 1.0;
            b.2 < 130.0
        });
        self.cutin = (self.cutin - 1.0).max(0.0);
    }
    /// Cards keep moving while the world holds its breath.
    pub fn tick(&mut self) {
        for c in &mut self.cards {
            c.t += 1.0;
        }
        self.cards.retain(|c| {
            c.t < match c.kind {
                CardKind::Stage(..) => 170.0,
                CardKind::Boss(_) => 120.0,
                CardKind::Clear => 190.0,
                CardKind::Go => 200.0,
            }
        });
    }
    pub fn card(&mut self, k: CardKind) {
        self.cards.push(Card { kind: k, t: 0.0 });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, w: &World, art: &mut Art, ty: &crate::text::Type, t: f32, solo: bool, prompt: bool, out: &mut Vec<Page>, pops: &[crate::fx::Pop]) {
        let mut u = Ui::new(ty);
        let mut heads: Vec<Quad> = vec![];
        let boss = w.actors.iter().find(|a| a.id == self.boss.id && a.boss && !a.gone);

        // Night above, so the bars read over any sign.
        for i in 0..11 {
            u.rect(0.0, i as f32 * 5.0, W, 5.0, NIGHT, 0.62 * (1.0 - i as f32 / 11.0));
        }
        // Numbers and shouts in the world.
        for p in pops {
            let (sx, sy) = (p.x - w.cam, FLOOR_Y + p.z - p.y);
            let k = (p.t / 7.0).min(1.0);
            let rise = 16.0 * (1.0 - (1.0 - (p.t / 30.0).min(1.0)).powi(2));
            let a = clamp((if p.kind >= 2 { 76.0 } else { 44.0 } - p.t) / 10.0, 0.0, 1.0);
            let (f, c, z) = match p.kind {
                1 => (Face::Head, duo([0.75, 1.0, 1.0], [0.25, 0.75, 1.0]), 1.8 - 0.8 * k),
                2 => (Face::Head, duo([1.0, 0.85, 0.7], [1.0, 0.3, 0.2]), 1.8 - 0.8 * k),
                3 => (Face::Head, duo([0.85, 1.0, 0.7], [0.3, 0.85, 0.4]), 1.0),
                _ => (Face::Small, GOLD, 1.0),
            };
            u.scaled(f, sx, sy - rise, &p.text, Al::C, c.alpha(a), z);
        }
        for (id, s, bt) in &self.barks {
            let Some(a) = w.actors.iter().find(|a| a.id == *id) else { continue };
            let lines = ty.wrap(Face::Small, s, 150.0);
            let bw = lines.iter().map(|l| ty.width(Face::Small, l)).fold(0.0, f32::max) + 14.0;
            let bh = lines.len() as f32 * 11.0 + 7.0;
            let x = clamp(a.x - w.cam - bw / 2.0, 6.0, W - bw - 6.0).round();
            let y = (FLOOR_Y + a.z - a.y - w.kits[a.kit].tall - bh - 16.0).max(50.0).round();
            let k = (bt / 6.0).min(1.0);
            u.rect(x - 1.0, y - 1.0, bw + 2.0, bh * k + 2.0, [0.03, 0.03, 0.07], 1.0);
            u.rect(x, y, bw, bh * k, [0.96, 0.95, 0.90], 1.0);
            if k >= 1.0 {
                let tx = clamp(a.x - w.cam, x + 8.0, x + bw - 8.0).round();
                for i in 0..5 {
                    u.rect(tx - 4.0 + i as f32, y + bh + i as f32, 8.0 - i as f32 * 2.0 + 1.0, 1.0, [0.96, 0.95, 0.90], 1.0);
                }
                for (i, l) in lines.iter().enumerate() {
                    u.text(Face::Small, x + 7.0, y + 12.0 + i as f32 * 11.0, l, Al::L, ink([0.12, 0.10, 0.18]).bare());
                }
            }
        }

        // Soft shade so the bars read over any sky.
        u.grad(0.0, 0.0, W, 54.0, [0.01, 0.01, 0.04], [0.01, 0.01, 0.04], 0.32, 0.0);

        for a in &w.actors {
            let Some(p) = a.player else { continue };
            let kit = &w.kits[a.kit];
            let c = trail_color(&kit.def);
            let r = p == 1;
            // Mirror helper: x grows inward from whichever edge owns the bar.
            let mx = |x: f32, wd: f32| if r { W - x - wd } else { x };
            let hurt = a.hp < a.max_hp * 0.25;
            slab(&mut u, mx(9.0, 36.0) + if r { -4.0 } else { 0.0 }, 7.0, 36.0, 34.0, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
            slab(&mut u, mx(11.0, 34.0) + if r { -4.0 } else { 0.0 }, 8.0, 34.0, 32.0, lerp3(c, [0.0; 3], 0.35), lerp3(c, NIGHT, 0.80));
            let set = art.need(&format!("mini/{}", kit.id));
            let pal = art.fighter_pal(&w.data, &kit.id, &a.tint);
            let s = art.slot(set, (hurt || matches!(a.st, St::Hit | St::Fly | St::Down | St::Thrown | St::Dead)) as usize);
            let jx = if a.stop > 0 && matches!(a.st, St::Hit | St::Fly) { a.stop as f32 % 3.0 - 1.0 } else { 0.0 };
            let s = Slot { ox: s.w / 2.0, oy: s.h, ..s };
            heads.push(Quad { flip: r, ..Quad::new(s, pal, mx(28.0, 0.0) + jx + if r { 2.0 } else { 0.0 }, 41.0) });
            // Name, lives, score.
            let al = if r { Al::R } else { Al::L };
            let nx = mx(56.0, 0.0);
            let nw = u.text(Face::Small, nx, 15.0, &kit.def.name, al, WHITE);
            let lx = mx(56.0 + nw + 6.0, 0.0);
            u.text(Face::Small, lx, 15.0, &format!("x{}", a.lives.max(0)), al, ink(c));
            u.text(Face::Small, mx(228.0, 0.0), 15.0, &format!("{:06}", a.score), if r { Al::L } else { Al::R }, DIM);
            // Health.
            let (bx, bw) = (50.0, 180.0);
            let full = bw - 4.0;
            let part = |v: f32| (full * clamp(v / a.max_hp, 0.0, 1.0)).round();
            slab(&mut u, mx(bx, bw), 19.0, bw, 11.0, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
            let mut fill = |v0: f32, v1: f32, top: Rgb, bot: Rgb| {
                if v1 > v0 {
                    slab(&mut u, mx(bx + 2.0 + v0, v1 - v0), 21.0, v1 - v0, 7.0, top, bot);
                }
            };
            fill(0.0, full, [0.17, 0.09, 0.16], [0.10, 0.06, 0.12]);
            fill(part(a.hp), part(self.lag[p.min(1)].shown), [1.0, 0.95, 0.85], [1.0, 0.75, 0.6]);
            fill(part(a.hp), part(a.hp + a.green), [0.35, 0.85, 0.45], [0.12, 0.50, 0.30]);
            let (top, bot) = if hurt && (t / 7.0) as i32 % 2 == 0 { ([1.0, 0.5, 0.4], RED) } else { ([1.0, 0.90, 0.35], [0.95, 0.55, 0.10]) };
            fill(0.0, part(a.hp), top, bot);
            // Super.
            let (mw, my) = (126.0, 32.0);
            slab(&mut u, mx(50.0, mw), my, mw, 7.0, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
            let mf = ((mw - 4.0) * clamp(a.meter / 100.0, 0.0, 1.0)).round();
            slab(&mut u, mx(52.0, mw - 4.0), my + 2.0, mw - 4.0, 3.0, [0.10, 0.10, 0.20], [0.10, 0.10, 0.20]);
            if a.meter >= 100.0 {
                let k = 0.5 + 0.5 * (t * 0.16).sin();
                slab(&mut u, mx(52.0, mf), my + 2.0, mf, 3.0, lerp3(c, [1.0; 3], k), c);
                let x = (self.meter_full[p.min(1)] * 3.0) % 220.0;
                if x < mf - 10.0 {
                    slab(&mut u, mx(52.0 + x, 10.0), my + 2.0, 10.0, 3.0, [1.0; 3], [1.0; 3]);
                }
                u.text(Face::Small, mx(182.0, 0.0), 40.0, "SUPER!", al, ink(lerp3(c, [1.0; 3], k)));
            } else {
                slab(&mut u, mx(52.0, mf), my + 2.0, mf, 3.0, lerp3(c, [1.0; 3], 0.35), lerp3(c, NIGHT, 0.2));
            }
            if let Some(h) = &a.item {
                let n = w.data.items.get(&h.item).map(|d| d.name.as_str()).unwrap_or("");
                let nw = u.text(Face::Small, mx(52.0, 0.0), 51.0, n, al, ink([0.75, 0.85, 1.0]));
                for i in 0..h.uses.min(16) {
                    u.rect(mx(52.0 + nw + 6.0 + i as f32 * 4.0, 3.0), 45.0, 3.0, 5.0, [0.75, 0.85, 1.0], 1.0);
                }
            } else if self.foe_t > 0 && p == 0 && !(boss.is_some_and(|b| b.id == self.foe.id)) {
                if let Some(f) = w.actors.iter().find(|f| f.id == self.foe.id) {
                    let y = 45.0;
                    slab(&mut u, 50.0, y, 112.0, 6.0, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
                    let q = |v: f32| (108.0 * clamp(v / f.max_hp, 0.0, 1.0)).round();
                    slab(&mut u, 52.0, y + 1.0, q(self.foe.shown), 4.0, [1.0, 0.95, 0.85], [1.0, 0.75, 0.6]);
                    slab(&mut u, 52.0, y + 1.0, q(f.hp), 4.0, [1.0, 0.45, 0.35], [0.75, 0.12, 0.20]);
                    u.text(Face::Small, 168.0, y + 6.0, &w.kits[f.kit].def.name, Al::L, WHITE);
                }
            }
            // Combo.
            let (n, bump, fade) = self.combo[p.min(1)];
            if n >= 2 && fade > 0.0 {
                let x = mx(16.0, 0.0) + if r { 1.0 } else { -1.0 } * (1.0 - fade) * 40.0;
                let word = match n {
                    0..=7 => "",
                    8..=14 => "NICE",
                    15..=24 => "SALTY",
                    25..=39 => "SAVAGE",
                    40..=59 => "TIDAL",
                    _ => "TIDEBREAKER",
                };
                let hot = clamp(n as f32 / 40.0, 0.0, 1.0);
                let c2 = duo(lerp3([1.0, 1.0, 0.9], [1.0, 0.95, 0.5], hot), lerp3([0.5, 0.8, 1.0], [1.0, 0.35, 0.15], hot));
                let z = 1.0 + bump * 0.6;
                let nw = u.scaled(Face::Big, x, 126.0 + bump * 5.0, &n.to_string(), al, c2.alpha(fade), z);
                let hx = if r { x - nw - 3.0 } else { x + nw + 3.0 };
                u.text(Face::Head, hx, 126.0, "HITS", al, WHITE.alpha(fade));
                if !word.is_empty() {
                    u.text(Face::Head, x, 143.0, word, al, c2.alpha(fade));
                }
                // How long the chain has left.
                let k = clamp(a.combo_t as f32 / w.data.tuning.combo_timeout.max(1) as f32, 0.0, 1.0);
                slab(&mut u, mx(16.0, 60.0 * k), if word.is_empty() { 130.0 } else { 147.0 }, 60.0 * k, 2.0, c2.top, c2.bot);
            }
        }
        // Boss: opposite corner when it is free, foot of the screen when not.
        if let Some(b) = boss {
            let kit = &w.kits[b.kit];
            let team: Vec<&Actor> = w.actors.iter().filter(|a| a.boss && a.team == 1 && !a.gone).collect();
            if solo {
                slab(&mut u, W - 49.0, 7.0, 36.0, 34.0, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
                slab(&mut u, W - 49.0, 8.0, 34.0, 32.0, [0.62, 0.12, 0.16], [0.16, 0.03, 0.09]);
                let set = art.need(&format!("mini/{}", kit.id));
                let pal = art.fighter_pal(&w.data, &kit.id, &b.tint);
                let s = art.slot(set, (b.hp < b.max_hp * 0.25) as usize);
                heads.push(Quad { flip: true, ..Quad::new(Slot { ox: s.w / 2.0, oy: s.h, ..s }, pal, W - 26.0, 41.0) });
            }
            let (bx, bw, y) = if solo { (W - 236.0, 184.0, 19.0) } else { (W / 2.0 - 150.0, 300.0, 344.0) };
            u.text(Face::Small, bx + bw - 4.0, y - 4.0, &kit.def.name, Al::R, WHITE);
            for (i, m) in team.iter().take(2).enumerate() {
                let h = if team.len() > 1 { 7.0 } else { 11.0 };
                let y = y + i as f32 * 8.0;
                slab(&mut u, bx, y, bw, h, [0.02, 0.02, 0.05], [0.02, 0.02, 0.05]);
                let q = |v: f32| ((bw - 4.0) * clamp(v / m.max_hp, 0.0, 1.0)).round();
                slab(&mut u, bx + 2.0, y + 2.0, bw - 4.0, h - 4.0, [0.17, 0.09, 0.16], [0.10, 0.06, 0.12]);
                if m.id == self.boss.id {
                    let s = q(self.boss.shown);
                    slab(&mut u, bx + bw - 2.0 - s, y + 2.0, s, h - 4.0, [1.0, 0.95, 0.85], [1.0, 0.75, 0.6]);
                }
                let s = q(m.hp);
                slab(&mut u, bx + bw - 2.0 - s, y + 2.0, s, h - 4.0, [1.0, 0.48, 0.36], [0.78, 0.10, 0.22]);
            }
        } else if solo && prompt && (t / 40.0) as i32 % 3 != 0 {
            u.text(Face::Small, W - 12.0, 15.0, "PLAYER 2 PRESS START", Al::R, DIM);
        }
        out.push(Page::Flat(u.q));
        out.push(Page::Art(heads, vec![]));
        self.cards(w, art, ty, t, out);
    }

    fn cards(&self, w: &World, art: &mut Art, ty: &crate::text::Type, t: f32, out: &mut Vec<Page>) {
        if self.cutin > 0.0 {
            if let Some(a) = w.actors.iter().find(|a| a.id == self.cut_id) {
                let kit = &w.kits[a.kit];
                let c = trail_color(&kit.def);
                let k = 1.0 - self.cutin / 38.0;
                let open = (k * 6.0).min(1.0) * ((1.0 - k) * 6.0).min(1.0);
                let h = (96.0 * open).round();
                let y = (184.0 - h / 2.0).round();
                let mut u = Ui::new(ty);
                u.grad(-20.0, y - 3.0, W + 40.0, h + 6.0, [1.0; 3], [1.0; 3], 1.0, 0.0);
                u.grad(-20.0, y, W + 40.0, h, lerp3(c, [0.0; 3], 0.25), lerp3(c, NIGHT, 0.85), 1.0, 0.0);
                for i in 0..22 {
                    let v = hash2(i, 3, 5);
                    let x = (hash2(i, 1, 5) * 900.0 - k * (900.0 + 900.0 * v)).rem_euclid(900.0) - 160.0;
                    u.grad(x, y + v * h, 90.0 + 80.0 * v, 2.0, lerp3(c, [1.0; 3], 0.6), lerp3(c, [1.0; 3], 0.6), 0.5, 0.0);
                }
                out.push(Page::Flat(u.q));
                if open >= 1.0 {
                    let set = art.need(&format!("faces/{}", kit.id));
                    let pal = art.fighter_pal(&w.data, &kit.id, &a.tint);
                    let s = art.slot(set, 1);
                    let s = Slot { ox: 0.0, oy: 0.0, ..s };
                    let y = y + 96.0 - s.h;
                    let slide = (1.0 - (k * 5.0 - 0.8).clamp(0.0, 1.0)).powi(2) * 200.0;
                    let x = if a.face > 0.0 { 200.0 - slide + k * 26.0 } else { 440.0 + slide - k * 26.0 };
                    let lights = vec![Light { at: [x + 200.0 * (k * 3.0 - 1.0), 96.0, 90.0], r: 260.0, c: mul([1.0, 0.9, 0.7], 1.6) }];
                    out.push(Page::Art(vec![Quad { flip: a.face < 0.0, h: 96.0, ..Quad::new(s, pal, x, y) }], lights));
                    let name = kit.def.moves.get(&kit.def.binds.superm).map(|m| m.name.clone()).unwrap_or_default();
                    let mut u = Ui::new(ty);
                    let nx = if a.face > 0.0 { 330.0 + slide } else { 300.0 - slide };
                    let al = if a.face > 0.0 { Al::L } else { Al::R };
                    let room = if a.face > 0.0 { W - 330.0 } else { 300.0 } - 40.0;
                    match name.rsplit_once(' ').filter(|_| ty.width(Face::Big, &name) > room) {
                        Some((top, end)) => {
                            u.text(Face::Big, nx, 180.0, top, al, GOLD);
                            u.text(Face::Big, nx + 22.0 * a.face, 210.0, end, al, GOLD);
                        }
                        None => {
                            u.text(Face::Big, nx, 194.0, &name, al, GOLD);
                        }
                    }
                    out.push(Page::Flat(u.q));
                }
            }
        }
        for c in &self.cards {
            let t0 = c.t;
            let mut u = Ui::new(ty);
            match &c.kind {
                CardKind::Stage(num, name, place, clock) => {
                    let k = ease((t0 / 16.0).min(1.0)) * ease(((170.0 - t0) / 14.0).clamp(0.0, 1.0));
                    let y = 150.0;
                    u.grad(0.0, 0.0, W, 34.0 * k, NIGHT, NIGHT, 1.0, 0.0);
                    u.grad(0.0, H - 34.0 * k, W, 34.0, NIGHT, NIGHT, 1.0, 0.0);
                    u.grad(W / 2.0 - 240.0 * k, y - 32.0, 480.0 * k, 62.0, NIGHT, [0.08, 0.10, 0.24], 0.88, 0.45);
                    u.grad(W / 2.0 - 240.0 * k + 12.0, y + 30.0, 480.0 * k, 2.0, [0.25, 0.88, 0.82], [0.25, 0.88, 0.82], 1.0, 0.45);
                    if k > 0.9 {
                        u.text(Face::Head, W / 2.0, y - 13.0, num, Al::C, ink([0.4, 0.92, 0.88]));
                        let n = ((t0 - 14.0).max(0.0) * 0.9) as usize;
                        let s: String = name.chars().take(n).collect();
                        let nw = ty.width(Face::Big, name);
                        u.text(Face::Big, W / 2.0 - nw / 2.0, y + 13.0, &s, Al::L, GOLD);
                        u.text(Face::Small, W / 2.0, y + 25.0, &format!("{place}   {clock}"), Al::C, WHITE);
                    }
                }
                CardKind::Boss(id) => {
                    let Some(a) = w.actors.iter().find(|a| a.id == *id) else { continue };
                    let kit = &w.kits[a.kit];
                    let k = ease((t0 / 10.0).min(1.0)) * ease(((120.0 - t0) / 10.0).clamp(0.0, 1.0));
                    u.grad(0.0, 0.0, W, 40.0 * k, NIGHT, NIGHT, 1.0, 0.0);
                    let y = 236.0;
                    u.grad(W - 470.0 * k, y, 520.0, 74.0, [0.70, 0.10, 0.16], [0.20, 0.02, 0.09], 0.96, 0.45);
                    u.grad(W - 474.0 * k, y - 3.0, 520.0, 3.0, [1.0, 0.85, 0.5], [1.0, 0.85, 0.5], 1.0, 0.45);
                    let x = W - 470.0 * k + 128.0;
                    u.text(Face::Big, x, y + 38.0, &kit.def.name, Al::L, WHITE);
                    u.text(Face::Head, x - 4.0, y + 58.0, &kit.def.title, Al::L, GOLD);
                    out.push(Page::Flat(std::mem::take(&mut u.q)));
                    let set = art.need(&format!("faces/{}", kit.id));
                    let pal = art.fighter_pal(&w.data, &kit.id, &a.tint);
                    let s = Slot { ox: 0.0, oy: 0.0, ..art.slot(set, 1) };
                    out.push(Page::Art(vec![Quad { h: 96.0, ..Quad::new(s, pal, W - 470.0 * k + 26.0, y - 22.0) }], vec![Light { at: [W - 330.0 + 60.0 * (t0 * 0.08).sin(), 110.0, 70.0], r: 200.0, c: [1.4, 0.5, 0.3] }]));
                }
                CardKind::Clear => {
                    let k = ease((t0 / 12.0).min(1.0));
                    u.scaled(Face::Big, W / 2.0, 120.0, "STAGE CLEAR", Al::C, GOLD.alpha(k), 1.6 + 1.6 * (1.0 - k));
                }
                CardKind::Go => {
                    if w.run.phase == Phase::Roam && (t0 / 14.0) as i32 % 3 != 2 {
                        let dx = (t * 0.25).sin() * 5.0;
                        u.scaled(Face::Big, W - 62.0 + dx, 88.0, "GO", Al::C, GOLD, 1.4);
                        for i in 0..3 {
                            let x = W - 78.0 + i as f32 * 14.0 + dx;
                            for r in 0..7 {
                                let d = if r < 4 { r } else { 6 - r } as f32;
                                u.rect(x + d * 2.0 - 1.0, 95.0 + r as f32 * 2.0, 8.0, 2.0, [0.03, 0.03, 0.07], 1.0);
                                u.rect(x + d * 2.0, 95.0 + r as f32 * 2.0, 6.0, 2.0, [1.0, 0.78 - 0.09 * r as f32, 0.25], 1.0);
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
pub fn hexa(s: &str) -> Rgb {
    hex(s)
}
