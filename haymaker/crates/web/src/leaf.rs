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
/// How fine it is kept, against the screen.
pub const FAR: f32 = 1.0;
/// How large the two it is about are in it; the rest is there for a panel of
/// another shape to show.
pub const BOX: [f32; 2] = [190.0, 156.0];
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
    /// The two it is about.
    pub ids: [u32; 2],
    /// Where they are in the picture, from its middle: the middle of the box
    /// round both of them, and half its size.
    pub cut: [f32; 4],
    /// Faces: where, how far they reach, and how much they matter. The two of
    /// them come first.
    pub faces: Vec<[f32; 4]>,
}
/// How a picture lies in a panel, and its words with it.
#[derive(Clone, Copy, Debug)]
pub struct Laid {
    /// How large it is, and what of it comes to lie in the middle.
    pub k: f32,
    pub mid: [f32; 2],
    /// The left top corner of the words.
    pub words: [f32; 2],
    /// How good that is.
    pub worth: f32,
}
impl Shot {
    /// Lays the picture and its words in a panel together: people as large as
    /// can be, nobody's head cut, and the words on nobody's face.
    pub fn lay(&self, p: &Pane, words: [f32; 2]) -> Laid {
        let [x, y, w, h] = p.at;
        let lean = [0, 1, 2, 3].map(|i| p.skew[i].abs() * 0.5);
        let (sx, sy) = (lean[0].max(lean[1]), lean[2].max(lean[3]));
        let half = [w * 0.5 - sx * 0.6 - 3.0, h * 0.5 - sy * 0.6 - 3.0];
        // The picture has to reach the border all round.
        let least = ((w + sx * 2.0) / CELL[0]).max((h + sy * 2.0) / CELL[1]);
        let wish = (half[0] / self.cut[2].max(1.0)).min(half[1] / self.cut[3].max(1.0)).min(1.5);
        let (l, r) = (x + lean[0] + 5.0, x + w - words[0] - lean[1] - 5.0);
        let (t, f) = (y + lean[2] + 5.0, y + h - words[1] - lean[3] - 5.0);
        let mut best = Laid { k: wish.max(least), mid: [0.0; 2], words: [l, t], worth: f32::MIN };
        for n in 0..6 {
            let k = (wish * (1.0 - n as f32 * 0.08)).max(least);
            for m in 0..25 {
                let mid = [(0, m % 5), (1, m / 5)].map(|(i, o)| {
                    let slack = (half[i] - self.cut[i + 2] * k).max(0.0) * (o as f32 * 0.5 - 1.0);
                    let room = ((CELL[i] - [w + sx * 2.0, h + sy * 2.0][i] / k) * 0.5).max(0.0);
                    clamp(self.cut[i] - slack / k, -room, room)
                });
                let on = |q: [f32; 2]| [(q[0] - mid[0]) * k, (q[1] - mid[1]) * k];
                let c = on([self.cut[0], self.cut[1]]);
                let past: f32 = [0, 1].map(|i| (c[i].abs() + self.cut[i + 2] * k - half[i]).max(0.0)).iter().sum();
                let heads: f32 = self.faces.iter().map(|q| {
                    let c = on([q[0], q[1]]);
                    // Somebody else may be out of it altogether, but not without a head.
                    let out = [0, 1].map(|i| (c[i].abs() + q[2] * k * 1.5 - half[i]).max(0.0)).iter().sum::<f32>();
                    q[3] * if q[3] < 1.0 { out.min(20.0) } else { out }
                }).sum();
                let v = 3.0 * k.ln() - 0.05 * past - 0.4 * heads;
                if v <= best.worth {
                    continue;
                }
                for b in [[l, f], [r, f], [l, t], [r, t]] {
                    let o = [b[0] - x - w * 0.5, b[1] - y - h * 0.5];
                    let hit: f32 = self.faces.iter().map(|q| {
                        let c = on([q[0], q[1]]);
                        q[3] * (5.0 + q[2] * k * 1.1 - (c[0] - clamp(c[0], o[0], o[0] + words[0])).hypot(c[1] - clamp(c[1], o[1], o[1] + words[1]))).max(0.0)
                    }).sum();
                    // What they cover of the two of them.
                    let over = [0, 1].map(|i| ((c[i] + self.cut[i + 2] * k).min(o[i] + words[i]) - (c[i] - self.cut[i + 2] * k).max(o[i])).max(0.0));
                    let over = over[0] * over[1] / (self.cut[2] * self.cut[3] * 4.0 * k * k).max(1.0);
                    let v = v - 0.4 * hit - 2.5 * over;
                    if v > best.worth {
                        best = Laid { k, mid, words: b, worth: v };
                    }
                }
            }
        }
        best
    }
}

/// Watches a fight for pictures.
#[derive(Clone, Debug, Default)]
pub struct Album {
    pub shots: Vec<Shot>,
    /// The next one, in how many ticks, and for how many it may be put off.
    want: Option<(Shot, u32, u32)>,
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
        let shot = |kind, score, who: u32, foe: u32, n| Shot { tick: w.tick, score, kind, who: name(who), foe: name(foe), n, ids: [who, foe], ..Shot::default() };
        let (s, wait, late) = match e {
            Ev::Hit { x, z, power, dmg, team: 0, fx, .. } if *power > 0.45 && *dmg > 0.0 && fx != "grab" => {
                let (Some(h), Some(f)) = (near(*x, *z, false), near(*x, *z, true)) else { return };
                let art = w.super_by == h.id && w.hush > 0 || w.kits[h.kit].move_ix.get(&w.kits[h.kit].def.binds.superm) == Some(&h.mv) && h.st == haymaker_core::sim::St::Attack;
                let (kind, score) = if art { ("super", 58.0) } else if f.hp <= 0.0 { ("down", 26.0) } else if h.combo >= 12 { ("combo", 22.0) } else { ("big", 14.0) };
                // Two people a little apart make a better picture than a knot.
                let apart = (h.x - f.x).abs();
                let score = score + power * 14.0 + (h.combo as f32).min(60.0) * 0.5 + if (26.0..90.0).contains(&apart) { 6.0 } else { 0.0 } + (f.y * 0.12).min(8.0);
                (shot(kind, score, h.id, f.id, h.combo), if art { 11 } else { 4 }, 12)
            }
            Ev::Break { x, z, item, .. } if w.data.items.get(item).is_some_and(|d| d.blast > 0.0) => {
                let (Some(h), Some(f)) = (near(*x, *z, false), near(*x, *z, true)) else { return };
                (shot("blast", 44.0, h.id, f.id, 0), 7, 14)
            }
            // Standing on nothing, and just about to know it.
            Ev::Overboard(id) => {
                let Some(i) = w.find(*id) else { return };
                (shot("over", 80.0, w.actors[i].by, *id, 0), 15, 10)
            }
            // Out of the street and into the page is one for the album.
            Ev::Splat(_) => {
                let Some(v) = w.actors.iter().find(|a| a.st == haymaker_core::sim::St::Reel && a.end == haymaker_core::sim::GLASS) else { return };
                (shot("splat", 90.0, v.by, v.id, 0), 8, 6)
            }
            Ev::BossIntro(id) => {
                let Some(b) = w.find(*id).map(|i| &w.actors[i]) else { return };
                let Some(h) = near(b.x, b.z, false) else { return };
                (shot("boss", 60.0, h.id, *id, 0), 40, 600)
            }
            // Every fight has a last blow, but only one of them ends the night.
            Ev::Last { by, who, boss, .. } => {
                let (kind, score) = if *boss { ("last", 200.0) } else { ("down", 48.0) };
                // Once the flash is over and the street stands still.
                (shot(kind, score, *by, *who, 0), 26, 8)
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
        self.want = Some((s, wait, late));
    }

    pub fn step(&mut self) {
        if let Some(w) = &mut self.want {
            if w.1 == 0 {
                w.2 = w.2.saturating_sub(1);
            }
            w.1 = w.1.saturating_sub(1);
        }
    }

    /// Whether the next picture has to be taken.
    pub fn ready(&self) -> bool {
        self.want.as_ref().is_some_and(|w| w.1 == 0)
    }
    /// The moment has come: what it is, who is in it, and whether it is now or
    /// never.
    pub fn due(&self) -> Option<(&'static str, [u32; 2], bool)> {
        self.want.as_ref().filter(|w| w.1 == 0).map(|w| (w.0.kind, w.0.ids, w.2 == 0))
    }
    /// It cannot be shown.
    pub fn drop_it(&mut self) {
        self.want = None;
    }
    /// It is taken, with the two of them here in it: which slot it goes into.
    pub fn take(&mut self, cut: [f32; 4], faces: Vec<[f32; 4]>, bad: f32) -> Option<usize> {
        let (mut s, wait, late) = self.want.take()?;
        // Somebody may start to talk over the blow that ends a night, so it is
        // kept at once, and again if it is to be had any better.
        if s.kind == "last" && bad > 0.35 && late > 0 {
            self.want = Some((s.clone(), wait, late));
        }
        (s.cut, s.faces) = (cut, faces);
        // A great moment badly seen is worth no more than a good one seen well.
        s.score -= 24.0 * bad;
        // It takes the place of a poorer one of the same scuffle, or of the
        // poorest once the album is full.
        let same = self.shots.iter().position(|q| q.kind == s.kind && s.tick.saturating_sub(q.tick) < 420).or_else(|| self.shots.iter().position(|q| s.tick.saturating_sub(q.tick) < 150));
        let out = same.or_else(|| (self.shots.len() >= SLOTS).then(|| (0..self.shots.len()).min_by(|a, b| self.shots[*a].score.total_cmp(&self.shots[*b].score)).unwrap()));
        if let Some(i) = out {
            if self.shots[i].score >= s.score {
                return None;
            }
            self.shots.remove(i);
        }
        s.slot = (0..SLOTS).find(|k| self.shots.iter().all(|q| q.slot != *k)).unwrap_or(0);
        let slot = s.slot;
        self.shots.push(s);
        Some(slot)
    }

    /// The best of the night in the order they happened, `n` at most.
    pub fn best(&self, n: usize) -> Vec<Shot> {
        let mut all = self.shots.clone();
        let mut v: Vec<Shot> = vec![];
        while v.len() < n && !all.is_empty() {
            // The more there are of one kind, the less another is wanted.
            let worth = |s: &Shot| s.score - 34.0 * v.iter().filter(|q| q.kind == s.kind).count() as f32;
            let i = (0..all.len()).max_by(|a, b| worth(&all[*a]).total_cmp(&worth(&all[*b]))).unwrap();
            v.push(all.remove(i));
        }
        v.sort_by_key(|s| (s.kind == "last", s.tick));
        v
    }
}

/// How the kept moments lie on the left of the page: of the ways there are to
/// cut it, the one that suits these pictures. The last is always the largest.
pub fn spread(shots: &[&Shot], words: impl Fn(usize, &Pane) -> [f32; 2]) -> Vec<(Pane, Laid)> {
    const L: f32 = 12.0;
    let p = Pane::new;
    let ways = match shots.len() {
        0..=2 => vec![vec![p(L, L, 390.0, 164.0, [0.0, 0.0, 0.0, 10.0]), p(L, 184.0, 390.0, 164.0, [0.0, 0.0, 10.0, 0.0])]],
        3 => vec![
            vec![p(L, L, 206.0, 146.0, [0.0, 22.0, 0.0, 8.0]), p(226.0, L, 176.0, 142.0, [22.0, 0.0, 0.0, 7.0]), p(L, 166.0, 390.0, 182.0, [0.0, 0.0, 15.0, 0.0])],
            vec![p(L, L, 176.0, 146.0, [0.0, -20.0, 0.0, 7.0]), p(196.0, L, 206.0, 141.0, [-20.0, 0.0, 0.0, 8.0]), p(L, 166.0, 390.0, 182.0, [0.0, 0.0, 15.0, 0.0])],
            vec![p(L, L, 156.0, 164.0, [0.0, 18.0, 0.0, 6.0]), p(L, 184.0, 156.0, 164.0, [0.0, -18.0, 6.0, 0.0]), p(176.0, L, 226.0, 336.0, [18.0, 0.0, 0.0, 0.0])],
        ],
        4 => vec![
            vec![p(L, L, 224.0, 132.0, [0.0, 24.0, 0.0, 8.0]), p(244.0, L, 158.0, 127.0, [24.0, 0.0, 0.0, 6.0]), p(L, 152.0, 134.0, 196.0, [0.0, -18.0, 5.0, 0.0]), p(154.0, 147.0, 248.0, 201.0, [-18.0, 0.0, 9.0, 0.0])],
            vec![p(L, L, 158.0, 132.0, [0.0, -22.0, 0.0, 6.0]), p(178.0, L, 224.0, 127.0, [-22.0, 0.0, 0.0, 8.0]), p(L, 152.0, 134.0, 196.0, [0.0, 18.0, 5.0, 0.0]), p(154.0, 147.0, 248.0, 201.0, [18.0, 0.0, 9.0, 0.0])],
            vec![p(L, L, 191.0, 104.0, [0.0, 16.0, 0.0, 5.0]), p(211.0, L, 191.0, 99.0, [16.0, 0.0, 0.0, 5.0]), p(L, 124.0, 160.0, 224.0, [0.0, -20.0, 5.0, 0.0]), p(180.0, 119.0, 222.0, 229.0, [-20.0, 0.0, 7.0, 0.0])],
            vec![p(L, L, 122.0, 150.0, [0.0, 14.0, 0.0, 4.0]), p(142.0, L, 122.0, 146.0, [14.0, -14.0, 0.0, 4.0]), p(272.0, L, 130.0, 142.0, [-14.0, 0.0, 0.0, 4.0]), p(L, 170.0, 390.0, 178.0, [0.0, 0.0, 12.0, 0.0])],
            vec![p(L, L, 146.0, 196.0, [0.0, 20.0, 0.0, 6.0]), p(166.0, L, 236.0, 124.0, [20.0, 0.0, 0.0, 8.0]), p(L, 216.0, 146.0, 132.0, [0.0, -16.0, 6.0, 0.0]), p(166.0, 144.0, 236.0, 204.0, [-16.0, 0.0, 8.0, 0.0])],
            vec![p(L, L, 236.0, 106.0, [0.0, 16.0, 0.0, 6.0]), p(256.0, L, 146.0, 150.0, [16.0, 0.0, 0.0, 4.0]), p(L, 126.0, 236.0, 222.0, [0.0, -22.0, 6.0, 0.0]), p(256.0, 170.0, 146.0, 178.0, [-22.0, 0.0, 4.0, 0.0])],
        ],
        _ => vec![vec![
            p(L, L, 178.0, 112.0, [0.0, 18.0, 0.0, 6.0]),
            p(198.0, L, 204.0, 107.0, [18.0, 0.0, 0.0, 6.0]),
            p(L, 132.0, 126.0, 104.0, [0.0, -10.0, 4.0, -4.0]),
            p(L, 244.0, 142.0, 104.0, [0.0, -10.0, -4.0, 0.0]),
            p(150.0, 127.0, 252.0, 221.0, [-24.0, 0.0, 9.0, 0.0]),
        ]],
    };
    // How large people come out, how much of each panel they fill, and whether
    // there is room for what is said.
    let ways = ways.into_iter().map(|way| way.into_iter().enumerate().take(shots.len()).map(|(i, p)| (p, shots[i].lay(&p, words(i, &p)))).collect::<Vec<_>>());
    let worth = |way: &Vec<(Pane, Laid)>| -> f32 {
        shots.iter().zip(way).map(|(s, (p, l))| {
            let full = (s.cut[2] * s.cut[3] * 4.0 * l.k * l.k / (p.at[2] * p.at[3]).max(1.0)).max(0.01);
            l.worth + full.min(1.0).ln()
        }).sum()
    };
    ways.max_by(|a, b| worth(a).total_cmp(&worth(b))).unwrap_or_default()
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
