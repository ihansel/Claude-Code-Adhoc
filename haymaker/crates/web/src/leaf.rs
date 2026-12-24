//! Paper. Panels laid out on a page, and the best moments of a fight, kept
//! while they happen and printed as a page of their own when it is over.

use crate::render::{H, W};
use haymaker_core::data::GameData;
use haymaker_core::sim::{Ev, World};
use haymaker_forge::math::*;

/// Where a panel lies on the page, in page units from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    /// Left, top, width, height.
    pub at: [f32; 4],
    /// How much further right the left and right sides lie at the top than at
    /// the foot, and how much higher the top and the foot lie at the right.
    pub skew: [f32; 4],
}
impl Pane {
    pub const fn new(x: f32, y: f32, w: f32, h: f32, skew: [f32; 4]) -> Pane {
        Pane { at: [x, y, w, h], skew }
    }
    /// As the shaders want it: the middle and half the size, y up.
    pub fn cut(&self) -> ([f32; 4], [f32; 4]) {
        let [x, y, w, h] = self.at;
        let s = self.skew;
        ([(x + w / 2.0) / W, 1.0 - (y + h / 2.0) / H, w / 2.0 / W, h / 2.0 / H], [s[0] / W, s[1] / W, s[2] / H, s[3] / H])
    }
    /// The same panel, `k` times its size about its middle.
    pub fn grown(&self, k: f32) -> Pane {
        let [x, y, w, h] = self.at;
        Pane { at: [x - w * (k - 1.0) / 2.0, y - h * (k - 1.0) / 2.0, w * k, h * k], skew: self.skew.map(|s| s * k) }
    }
}

/// A way to lay `n` panels on a whole page, for a story that does not say.
/// Gutters are shared, so what one side leans its neighbour leans as well.
pub fn layout(n: usize) -> Vec<Pane> {
    const L: f32 = 12.0;
    match n {
        0 | 1 => vec![Pane::new(L, L, 616.0, 336.0, [0.0; 4])],
        2 => vec![Pane::new(L, L, 330.0, 336.0, [0.0, 44.0, 0.0, 0.0]), Pane::new(350.0, L, 278.0, 336.0, [44.0, 0.0, 0.0, 0.0])],
        3 => vec![
            Pane::new(L, L, 616.0, 150.0, [0.0, 0.0, 0.0, 12.0]),
            Pane::new(L, 170.0, 300.0, 178.0, [0.0, 26.0, 6.0, 0.0]),
            Pane::new(320.0, 170.0, 308.0, 178.0, [26.0, 0.0, 6.0, 0.0]),
        ],
        4 => vec![
            Pane::new(L, L, 376.0, 150.0, [0.0, 26.0, 0.0, 10.0]),
            Pane::new(396.0, L, 232.0, 150.0, [26.0, 0.0, 0.0, 6.0]),
            Pane::new(L, 170.0, 226.0, 178.0, [0.0, -26.0, 6.0, 0.0]),
            Pane::new(246.0, 170.0, 382.0, 178.0, [-26.0, 0.0, 10.0, 0.0]),
        ],
        _ => vec![
            Pane::new(L, L, 250.0, 150.0, [0.0, 22.0, 0.0, 6.0]),
            Pane::new(270.0, L, 358.0, 150.0, [22.0, 0.0, 0.0, 9.0]),
            Pane::new(L, 170.0, 190.0, 178.0, [0.0, -20.0, 5.0, 0.0]),
            Pane::new(210.0, 170.0, 190.0, 178.0, [-20.0, 20.0, 5.0, 0.0]),
            Pane::new(408.0, 170.0, 220.0, 178.0, [20.0, 0.0, 5.0, 0.0]),
        ],
    }
}

/// The part of the page a kept moment shows, and how many there is room for.
pub const CELL: [f32; 2] = [420.0, 320.0];
/// Its size on the page it ends up on: a step back shows who was hitting whom.
pub const FAR: f32 = 0.66;
pub const SLOTS: usize = 8;

/// A moment worth a panel.
#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub slot: usize,
    pub tick: u64,
    score: f32,
    /// What it was, for finding something to say about it: big, combo, super,
    /// blast, splat, over, boss, down or last.
    pub kind: &'static str,
    pub who: String,
    pub foe: String,
    pub n: u32,
}

/// Watches a fight for pictures.
#[derive(Clone, Debug, Default)]
pub struct Album {
    pub shots: Vec<Shot>,
    /// The next one: where it is on the street, and in how many ticks.
    want: Option<(Shot, [f32; 3], u32)>,
}
impl Album {
    /// Looks at something that has just happened.
    pub fn see(&mut self, e: &Ev, w: &World) {
        let name = |id: u32| w.find(id).map(|i| w.kits[w.actors[i].kit].def.name.clone()).unwrap_or_default();
        // Whoever of a team is nearest to where it happened.
        let near = |x: f32, z: f32, foe: bool| {
            let d = |a: &&haymaker_core::sim::Actor| (a.x - x).abs() + (a.z - z).abs() * 0.6;
            w.actors.iter().filter(|a| (a.team == 1) == foe && !a.gone).min_by(|a, b| d(a).total_cmp(&d(b)))
        };
        let shot = |kind, score, who: String, foe: String, n| Shot { slot: 0, tick: w.tick, score, kind, who, foe, n };
        let (s, at, wait) = match e {
            Ev::Hit { x, y, z, power, dmg, team: 0, fx, .. } if *power > 0.45 && *dmg > 0.0 && fx != "grab" => {
                let (Some(h), Some(f)) = (near(*x, *z, false), near(*x, *z, true)) else { return };
                let art = w.super_by == h.id && w.hush > 0 || w.kits[h.kit].move_ix.get(&w.kits[h.kit].def.binds.superm) == Some(&h.mv) && h.st == haymaker_core::sim::St::Attack;
                let (kind, score) = if art { ("super", 58.0) } else if f.hp <= 0.0 { ("down", 26.0) } else if h.combo >= 12 { ("combo", 22.0) } else { ("big", 14.0) };
                // Two people a little apart make a better picture than a knot.
                let apart = (h.x - f.x).abs();
                let score = score + power * 14.0 + (h.combo as f32).min(60.0) * 0.5 + if (26.0..90.0).contains(&apart) { 6.0 } else { 0.0 } + (f.y * 0.12).min(8.0);
                (shot(kind, score, w.kits[h.kit].def.name.clone(), w.kits[f.kit].def.name.clone(), h.combo), [(h.x + f.x) * 0.5, 74.0 + f.y * 0.4, *z], if art { 11 } else { 5 })
            }
            Ev::Break { x, y, z, item } if w.data.items.get(item).is_some_and(|d| d.blast > 0.0) => {
                let h = near(*x, *z, false).map(|a| w.kits[a.kit].def.name.clone()).unwrap_or_default();
                let f = near(*x, *z, true).map(|a| w.kits[a.kit].def.name.clone()).unwrap_or_default();
                (shot("blast", 44.0, h, f, 0), [*x, y + 60.0, *z], 7)
            }
            // Standing on nothing, and just about to know it.
            Ev::Overboard(id) => {
                let Some(i) = w.find(*id) else { return };
                let v = &w.actors[i];
                let h = w.find(v.by).map(|i| w.kits[w.actors[i].kit].def.name.clone()).unwrap_or_default();
                (shot("over", 80.0, h, name(v.id), 0), [v.x, 74.0, v.z], 15)
            }
            // Out of the street and into the page is one for the album.
            Ev::Splat(x) => {
                let Some(v) = w.actors.iter().find(|a| a.st == haymaker_core::sim::St::Reel && a.end == haymaker_core::sim::GLASS) else { return };
                let h = w.find(v.by).map(|i| w.kits[w.actors[i].kit].def.name.clone()).unwrap_or_default();
                (shot("splat", 90.0, h, name(v.id), 0), [*x, 128.0, 70.0], 8)
            }
            Ev::BossIntro(id) => {
                let Some(i) = w.find(*id) else { return };
                let a = &w.actors[i];
                (shot("boss", 60.0, String::new(), name(*id), 0), [a.x, 74.0, a.z], 40)
            }
            // Every fight has a last blow, but only one of them ends the night.
            Ev::Last { by, who, x, y, z, boss } => {
                let (kind, score) = if *boss { ("last", 200.0) } else { ("down", 48.0) };
                // Once the flash is over and the street stands still.
                (shot(kind, score, name(*by), name(*who), 0), [*x, y.max(70.0), *z], 26)
            }
            _ => return,
        };
        // One picture of a kind in a while, and the better of the two.
        if self.want.as_ref().is_some_and(|q| q.0.score >= s.score) {
            return;
        }
        if self.shots.iter().any(|q| s.tick.saturating_sub(q.tick) < if q.kind == s.kind { 420 } else { 150 } && q.score >= s.score) {
            return;
        }
        if self.shots.len() + 1 >= SLOTS && self.shots.iter().all(|q| q.score >= s.score) {
            return;
        }
        self.want = Some((s, at, wait));
    }

    pub fn step(&mut self) {
        if let Some(w) = &mut self.want {
            w.2 = w.2.saturating_sub(1);
        }
    }

    /// Whether the next picture has to be taken.
    pub fn ready(&self) -> bool {
        self.want.as_ref().is_some_and(|w| w.2 == 0)
    }
    /// The moment has come: which slot it goes into, and what its middle is.
    /// `across` says how far across the screen a place in the street is.
    pub fn due(&mut self, w: &World, across: impl Fn([f32; 3]) -> f32) -> Option<(usize, [f32; 3], &'static str)> {
        let q = self.want.as_mut()?;
        if q.2 > 0 {
            return None;
        }
        // Somebody still on the way in is waited for, but not for ever.
        if let Some(b) = w.actors.iter().find(|a| a.boss && q.0.kind == "boss") {
            q.1 = [b.x, 74.0, b.z];
            if !(0.22..0.78).contains(&across(q.1)) && w.tick < q.0.tick + 260 {
                return None;
            }
        }
        let (mut s, at, _) = self.want.take()?;
        // It takes the place of a poorer one of the same scuffle, or of the
        // poorest once the album is full.
        let same = self.shots.iter().position(|q| s.tick.saturating_sub(q.tick) < if q.kind == s.kind { 420 } else { 150 });
        let out = same.or_else(|| (self.shots.len() >= SLOTS).then(|| (0..self.shots.len()).min_by(|a, b| self.shots[*a].score.total_cmp(&self.shots[*b].score)).unwrap()));
        if let Some(i) = out {
            self.shots.remove(i);
        }
        s.slot = (0..SLOTS).find(|k| self.shots.iter().all(|q| q.slot != *k)).unwrap_or(0);
        let (slot, kind) = (s.slot, s.kind);
        self.shots.push(s);
        Some((slot, at, kind))
    }

    /// The best of the night in the order they happened, `n` at most.
    pub fn best(&self, n: usize) -> Vec<Shot> {
        let mut all = self.shots.clone();
        let mut v: Vec<Shot> = vec![];
        while v.len() < n && !all.is_empty() {
            // The more there are of one kind, the less another is wanted.
            let worth = |s: &Shot| s.score - 24.0 * v.iter().filter(|q| q.kind == s.kind).count() as f32;
            let i = (0..all.len()).max_by(|a, b| worth(&all[*a]).total_cmp(&worth(&all[*b]))).unwrap();
            v.push(all.remove(i));
        }
        v.sort_by_key(|s| (s.kind == "last", s.tick));
        v
    }
}

/// How the kept moments lie on the left of the page; the last is the largest.
pub fn spread(n: usize) -> Vec<Pane> {
    const L: f32 = 12.0;
    match n {
        0..=2 => vec![Pane::new(L, L, 330.0, 158.0, [0.0, 0.0, 0.0, 8.0]), Pane::new(L + 40.0, 182.0, 340.0, 166.0, [0.0, 0.0, 8.0, 0.0])],
        3 => vec![
            Pane::new(L, L, 206.0, 146.0, [0.0, 22.0, 0.0, 8.0]),
            Pane::new(226.0, L, 176.0, 142.0, [22.0, 0.0, 0.0, 7.0]),
            Pane::new(L, 166.0, 390.0, 182.0, [0.0, 0.0, 15.0, 0.0]),
        ],
        4 => vec![
            Pane::new(L, L, 224.0, 132.0, [0.0, 24.0, 0.0, 8.0]),
            Pane::new(244.0, L, 158.0, 127.0, [24.0, 0.0, 0.0, 6.0]),
            Pane::new(L, 152.0, 134.0, 196.0, [0.0, -18.0, 5.0, 0.0]),
            Pane::new(154.0, 147.0, 248.0, 201.0, [-18.0, 0.0, 9.0, 0.0]),
        ],
        _ => vec![
            Pane::new(L, L, 178.0, 112.0, [0.0, 18.0, 0.0, 6.0]),
            Pane::new(198.0, L, 204.0, 107.0, [18.0, 0.0, 0.0, 6.0]),
            Pane::new(L, 132.0, 126.0, 104.0, [0.0, -10.0, 4.0, -4.0]),
            Pane::new(L, 244.0, 142.0, 104.0, [0.0, -10.0, -4.0, 0.0]),
            Pane::new(150.0, 127.0, 252.0, 221.0, [-24.0, 0.0, 9.0, 0.0]),
        ],
    }
}

/// What the narrator has to say about a moment. Each line is used once a night
/// before any comes round again.
pub fn aside(g: &GameData, s: &Shot, used: &mut Vec<String>) -> String {
    let Some(all) = g.story.asides.get(s.kind) else { return String::new() };
    let fresh: Vec<&String> = all.iter().filter(|l| !used.contains(l)).collect();
    if fresh.is_empty() {
        used.retain(|l| !all.contains(l));
    }
    let from: Vec<&String> = if fresh.is_empty() { all.iter().collect() } else { fresh };
    if from.is_empty() {
        return String::new();
    }
    let l = from[Rng::new(s.tick as u32 * 7 + s.slot as u32).int(from.len() as u32) as usize].clone();
    used.push(l.clone());
    l.replace("{who}", &title(&s.who)).replace("{foe}", &title(&s.foe)).replace("{n}", &s.n.to_string())
}
/// ROOK as he would be written in a sentence.
fn title(s: &str) -> String {
    s.split(' ').map(|w| w.chars().enumerate().map(|(i, c)| if i == 0 { c } else { c.to_ascii_lowercase() }).collect::<String>()).collect::<Vec<_>>().join(" ")
}

/// Fast at first, and soft at both ends.
pub fn swing(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
