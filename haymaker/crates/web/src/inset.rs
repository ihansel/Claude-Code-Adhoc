//! Insets: the page finds room for one more picture. A slanted panel lands
//! next to the fight with a second camera on the same moment: the eyes behind
//! a deflected blow, a jaw meeting a fist, what a boss looks like just before
//! it hits. It is not a recording. It moves as they move, and it is gone
//! before it is in the way.

use crate::app::App;
use crate::hud::*;
use crate::render::*;
use crate::studio::Pic;
use crate::text::*;
use crate::view::trail_color;
use haymaker_core::data::Does;
use haymaker_core::sim::{St, World};
use haymaker_forge::color::{hex, lerp3, Rgb};
use haymaker_forge::math::*;

/// What is worth a picture, the least first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Somebody goes out on one good blow.
    Fell,
    /// A boss draws breath.
    Glare,
    /// Turned aside at the last instant.
    Eyes,
    /// Somebody of a trade nobody here has met before.
    Debut,
    /// A hero with next to nothing left.
    Brink,
    /// A boss at half strength, and not the same person any more.
    Turn,
}

#[derive(Clone, Copy, Debug)]
struct Inset {
    kind: Kind,
    who: u32,
    /// Whoever else belongs in it.
    by: u32,
    t: f32,
    long: f32,
    /// Where the lens stands, once it has been found.
    look: Option<[f32; 3]>,
    /// Over which cheek: 1 the near one, -1 the far one, 0 not yet known.
    way: f32,
    /// Its corner on the page, once there is one.
    spot: Option<[f32; 2]>,
}

#[derive(Default)]
pub struct Insets {
    now: Option<Inset>,
    /// Ticks since the last one of each kind, and since the last of any.
    since: [f32; 6],
    rest: f32,
    /// Everybody's health a tick ago, as a share.
    was: std::collections::HashMap<u32, f32>,
}

/// How long each stays, and how long before there may be another like it.
const STAY: [(f32, f32); 6] = [(34.0, 420.0), (44.0, 300.0), (36.0, 100.0), (40.0, 0.0), (54.0, 1500.0), (62.0, 0.0)];

/// Whoever has been about for longer than this has missed their entrance: the
/// next of their kind may have it.
const LATE: u32 = 200;

impl Insets {
    pub fn new() -> Insets {
        Insets { since: [1e6; 6], rest: 1e6, ..Insets::default() }
    }
    /// What is on the page, and for how long it has been.
    pub fn open(&self) -> Option<(String, f32)> {
        self.now.map(|n| (format!("{:?}", n.kind), n.t))
    }
    pub fn clear(&mut self) {
        self.now = None;
    }
    /// Something worth seeing. `k` stretches or shortens their stay; at 0
    /// there are none.
    pub fn see(&mut self, kind: Kind, who: u32, by: u32, k: f32) -> bool {
        let i = kind as usize;
        let (stay, again) = STAY[i];
        // A better picture may push out a worse one.
        let taken = self.now.is_some_and(|n| n.kind >= kind) || self.now.is_none() && self.rest < 40.0 && kind < Kind::Eyes;
        if k <= 0.0 || taken || self.since[i] < again {
            return false;
        }
        self.since[i] = 0.0;
        self.now = Some(Inset { kind, who, by, t: 0.0, long: stay * k, look: None, way: 0.0, spot: None });
        true
    }
    /// One tick on the page, whatever the street is doing. Says when it lands.
    pub fn tick(&mut self) -> bool {
        self.since.iter_mut().for_each(|s| *s += 1.0);
        self.rest += 1.0;
        if let Some(n) = &mut self.now {
            n.t += 1.0;
            self.rest = 0.0;
            let lands = n.t == 4.0 && n.spot.is_some();
            if n.t > n.long + 6.0 {
                self.now = None;
            }
            return lands;
        }
        false
    }
    /// Somebody nobody has met yet, once they are properly in the street: their
    /// face, their name and what is said about them. Says whose.
    pub fn newcomer(&mut self, w: &World, met: &[String], k: f32) -> Option<String> {
        // Not while somebody has the whole page to themselves.
        if self.now.is_some() || self.rest < 24.0 || w.finisher() {
            return None;
        }
        // Nor in the middle of a brawl: there is no corner of it that is empty.
        if w.foes().filter(|f| f.alive()).count() > 4 || w.heroes().any(|h| h.combo > 0) {
            return None;
        }
        let a = w.actors.iter().find(|a| {
            let kit = &w.kits[a.kit];
            // Nobody is introduced after the first punch.
            a.id != 0 && a.team == 1 && !a.boss && a.hp >= a.max_hp && a.mind.age < LATE && !kit.def.tag.is_empty() && !met.contains(&kit.id) && matches!(a.st, St::Idle | St::Walk | St::Run) && (w.cam + 70.0..w.cam + 570.0).contains(&a.x)
        })?;
        self.see(Kind::Debut, a.id, 0, k).then(|| w.kits[a.kit].id.clone())
    }
    /// Watches for the turns of a fight that nobody announces.
    pub fn watch(&mut self, w: &World, k: f32) {
        for a in &w.actors {
            let left = a.hp / a.max_hp.max(1.0);
            let was = self.was.insert(a.id, left).unwrap_or(left);
            if left <= 0.0 {
                continue;
            }
            if a.boss && a.team == 1 && was > 0.5 && left <= 0.5 {
                self.see(Kind::Turn, a.id, 0, k);
            } else if a.player.is_some() && was > 0.22 && left <= 0.22 {
                self.see(Kind::Brink, a.id, 0, k);
            }
        }
    }
}

/// How much two boxes share, against the smaller of them. Boxes are left, top,
/// right, bottom.
fn share(a: [f32; 4], b: [f32; 4]) -> f32 {
    let over = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let size = |r: [f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    over / size(a).min(size(b)).max(1.0)
}

impl App {
    /// Finds the emptiest corner of the page for a panel `w` by `h`, high up
    /// and on the side of the page where the fight is not. None if it would
    /// hide what the player has to see.
    fn nook(&self, v: &View, n: &Inset, w: f32, h: f32) -> Option<[f32; 2]> {
        let mut taken: Vec<([f32; 4], f32)> = vec![];
        let (mut mid, mut m) = (0.0, 0.0);
        for a in self.world.actors.iter().filter(|a| a.id != 0 && a.hp > 0.0 || a.id == n.who) {
            let foot = v.cam.project(world(a.x, a.y, a.z));
            let top = v.cam.project(world(a.x, a.y + self.world.kits[a.kit].tall, a.z));
            let half = (foot[1] - top[1]) * 0.26;
            let hero = a.player.is_some();
            if hero {
                taken.push(([foot[0] - half, top[1], foot[0] + half, foot[1] + 4.0], 1.5));
            }
            // The head and the hands matter, the boots less.
            let ahead = a.face * half * 0.8;
            taken.push(([foot[0] - half + ahead.min(0.0), top[1] - 6.0, foot[0] + half + ahead.max(0.0), top[1] + (foot[1] - top[1]) * if n.kind == Kind::Debut { 1.0 } else { 0.62 }], if hero { 5.0 } else if a.id == n.who || a.boss || self.world.heroes().any(|h| (h.x - a.x).abs() < 80.0) { 3.5 } else { 1.0 }));
            // What they are saying, or what is said about them, goes over them.
            let says = self.hud.barks.iter().any(|b| b.0 == a.id);
            if says || a.id == n.who && n.kind == Kind::Eyes {
                let half = if says { 90.0 } else { 56.0 };
                taken.push(([foot[0] - half, top[1] - 46.0, foot[0] + half, top[1]], 1.6));
            }
            if hero || a.id == n.who || a.id == n.by {
                (mid, m) = (mid + foot[0], m + 1.0);
            }
        }
        // The jaws of a press are somewhere to look, not somewhere to write.
        for h in self.world.run.def.hazards.iter().filter(|h| h.does == Does::Eats) {
            let (x, _) = self.world.hang(h, 1.0);
            let (p, q) = (v.cam.project(world(x - h.w * 0.6, 200.0, h.z)), v.cam.project(world(x + h.w * 0.6, 0.0, h.z)));
            taken.push(([p[0], p[1].max(0.0), q[0], q[1]], 3.0));
        }
        let mid = mid / f32::max(m, 1.0);
        let two = self.world.actors.iter().any(|a| a.player == Some(1));
        // The two counts of hits, and the bar of a boss that two are fighting.
        taken.extend((0..2).filter_map(|p| self.hud.count(p)).map(|b| (b, 3.0)));
        taken.extend(self.hud.words.iter().map(|q| (q.1, 9.0)));
        if two {
            taken.push(([160.0, 322.0, 480.0, H], 20.0));
        }
        let wide = w + h * 0.20;
        let far = if mid < W * 0.5 { W - 30.0 - wide } else { 30.0 };
        // A name can wait for an empty corner. The turn of a fight cannot.
        let mut best = (if n.kind == Kind::Debut { 0.62 } else { 1.1 }, None);
        // Under the bar of whoever is being hit is a corner that is nobody's, unless a boss or a
        // second player has it. A name never goes at the foot of the page:
        // that is where people are fighting.
        let corner = !two && !self.world.actors.iter().any(|a| a.boss && a.hp > 0.0);
        for (y, late) in [(46.0, 0.0), (60.0, 0.04), (76.0, 0.10), (92.0, 0.16), (H - h - 24.0, 0.45)] {
            if y < 60.0 && !corner || y > 200.0 && n.kind == Kind::Debut {
                continue;
            }
            for i in 0..=20 {
                let x = 18.0 + (W - 36.0 - wide) * i as f32 / 20.0;
                if y < 60.0 && x < 300.0 {
                    continue;
                }
                let me = [x - 6.0, y - 6.0, x + wide + 6.0, y + h + 8.0];
                let bad: f32 = taken.iter().map(|t| share(me, t.0) * t.1).sum();
                let bad = bad + (x - far).abs() / W * 0.35 + late;
                if bad < best.0 {
                    best = (bad, Some([x, y]));
                }
            }
        }
        best.1
    }
    /// Draws the panel that is open, if there is one.
    pub fn d_inset(&mut self, v: &View, pages: &mut Vec<Page>) {
        self.hud.inset = None;
        let Some(mut n) = self.insets.now else { return };
        let (Some(i), Some(at)) = (self.world.find(n.who), self.head(v, n.who)) else {
            return self.insets.clear();
        };
        let a = &self.world.actors[i];
        let kit = &self.world.kits[a.kit];
        let paint = self.world.run.def.mood.page.get(4).map(|c| hex(c)).unwrap_or(BLOOD);
        // Width, height, how many metres of them fill it, and the field.
        let (w, h, tall, hue) = match n.kind {
            Kind::Eyes => (206.0, 56.0, 0.150, trail_color(&kit.def)),
            Kind::Glare => (206.0, 56.0, 0.150, BLOOD),
            Kind::Brink => (206.0, 58.0, 0.160, BLOOD),
            Kind::Fell => (112.0, 104.0, 0.56, paint),
            Kind::Turn => (150.0, 122.0, 0.52, BLOOD),
            Kind::Debut => (92.0, 60.0, 0.46, paint),
        };
        let tall = tall * kit.def.look.build.head.max(0.9) * kit.def.look.build.height / 1.82;
        // A name and a line under the picture want room of their own.
        let under = if n.kind == Kind::Debut { 26.0 } else { 0.0 };
        let Some(spot) = n.spot.or_else(|| self.nook(v, &n, f32::max(w, under * 6.4), h + under)) else {
            self.insets.since[n.kind as usize] = 1e6;
            if n.kind == Kind::Debut {
                // Another time, then, when there is an empty corner.
                let id = &self.world.kits[self.world.actors[i].kit].id;
                self.camp.met.retain(|m| m != id);
                self.insets.rest = 0.0;
            }
            return self.insets.clear();
        };
        // Somebody has walked under it: it has said what it had to say.
        if n.kind == Kind::Debut && n.t > 26.0 && n.t < n.long {
            let me = [spot[0], spot[1], spot[0] + w, spot[1] + h + under];
            let under = self.world.actors.iter().any(|a| {
                let foot = v.cam.project(world(a.x, a.y, a.z));
                let top = v.cam.project(world(a.x, a.y + self.world.kits[a.kit].tall, a.z));
                let half = (foot[1] - top[1]) * 0.22;
                a.id != 0 && a.hp > 0.0 && share([foot[0] - half, top[1], foot[0] + half, foot[1]], me) > 0.12
            });
            if under {
                n.long = n.t;
            }
        }
        let side = if spot[0] + w * 0.5 > W * 0.5 { 1.0 } else { -1.0 };
        // The lens is mounted on the head: a face stays a face however the rest
        // of them is thrown about, and it is the street that turns.
        let Some(s) = self.crew.act(n.who) else { return };
        let turn = |v: V3| {
            let q = s.p.skel.rh.apply(v);
            v3(q.x * s.side, q.y, q.z)
        };
        // From over the cheek that no hand is in front of.
        let k = &s.sk;
        let fists = [&k.arm_r, &k.arm_l].map(|l| v3((l.c.x - k.head.x) * s.side, l.c.y - k.head.y, l.c.z - k.head.z) + v3(l.end.y.x * s.side, l.end.y.y, l.end.y.z) * 0.06);
        // Under a brim the eyes are only seen from below.
        let brim = h < 70.0 && matches!(kit.def.look.hat.as_str(), "souwester" | "bucket" | "bicorne" | "captain" | "drowned");
        let from = |z: f32| if brim { turn(v3(0.90, 0.02, 0.30 * z)).norm() } else if h < 70.0 { turn(v3(0.88, 0.03, 0.46 * z)).norm() } else { turn(v3(0.76, 0.03, 0.64 * z)).norm() };
        let hid = |to: V3| fists.iter().filter(|p| p.dot(to) > 0.0).map(|p| (0.30 - (*p - to * p.dot(to)).len()).max(0.0)).sum::<f32>();
        let way = if n.way != 0.0 { n.way } else if hid(from(-1.0)) + 0.04 < hid(from(1.0)) { -1.0 } else { 1.0 };
        let to = from(way);
        // An arm across it from either cheek is no picture of anybody: shut it.
        if h < 70.0 && n.t > 9.0 && n.t < n.long && (hid(to) > 0.13 || n.kind == Kind::Eyes && a.st == St::Attack) {
            n.long = n.t;
        }
        let (yaw, pitch) = (to.x.atan2(to.z), to.y.clamp(-0.95, 0.95).asin());
        let m = Cam { yaw, pitch, ..Cam::new(at, 6.0) }.turn();
        let up = turn(v3(0.0, 1.0, 0.0));
        let roll = -up.dot(m.x).atan2(up.dot(m.y));
        let look = n.look.map_or([yaw, pitch, roll], |l| {
            // As long as the way there is not the long way round.
            let near = |a: f32, b: f32| a + ((b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * 0.5;
            [near(l[0], yaw), near(l[1], pitch), near(l[2], roll)]
        });
        self.insets.now = Some(Inset { look: Some(look), way, spot: Some(spot), ..n });
        self.hud.inset = Some([spot[0] - 4.0, spot[1] - 4.0, spot[0] + w + h * 0.20 + 4.0, spot[1] + h + under + 4.0]);

        let lean = 0.20;
        let k = ease((n.t / 5.0).clamp(0.0, 1.0));
        let out = ease(((n.t - n.long) / 6.0).clamp(0.0, 1.0));
        // It lands with a knock, and leaves like a shutter.
        let knock = ((8.0 - n.t) / 3.0).clamp(0.0, 1.0) * k.floor() * 5.0;
        let y = spot[1];
        let x = spot[0] + side * ((1.0 - k) * (if side > 0.0 { W - spot[0] } else { spot[0] + w + 30.0 }) - knock);
        let open = h * (1.0 - out);
        if open < 1.0 && n.kind != Kind::Debut || out >= 1.0 {
            return;
        }
        let mut u = Ui::new(&self.ty);
        let c4 = |c: Rgb, a: f32| [c[0], c[1], c[2], a];
        u.grad(x + 5.0, y + 7.0, w, open, INK, INK, 1.0, lean);
        for (g, c) in [(5.2, INK), (3.8, PAPER), (1.5, INK)] {
            u.grad(x - g, y - g, w + g * 2.0, open + g * 2.0, c, c, 1.0, lean);
        }
        u.fill(Fin::Plain, x, y, w, open, c4(hue, 1.0), c4(lerp3(hue, INK, 0.34), 1.0), lean, 0.0);
        u.fill(Fin::Dots, x, y, w, open, c4(lerp3(hue, INK, 0.45), 0.9), c4(hue, 0.0), lean, 7.0);
        let run = if a.face > 0.0 { 0.0 } else { 1.0 };
        u.fill(Fin::Speed, x, y, w, open, c4(INK, 1.0), [run, 0.0, 0.0, if n.kind == Kind::Fell { 0.85 } else { 0.55 }], lean, 30.0);
        let mut cam = Cam::new(at, 6.0);
        [cam.yaw, cam.pitch, cam.roll] = look;
        cam.slope = 0.0;
        if brim {
            // The brim, both eyes, and where the beard starts.
            cam.at.y -= 0.018;
        }
        if n.kind == Kind::Debut {
            // Over their name.
            cam.at.y -= 0.075;
        }
        // Whatever is held up in front of a face is cut away.
        cam.near = 6.0 - if brim { 0.30 } else if h < 70.0 { 0.19 } else { 0.27 };
        // Always closing in.
        cam.zoom = 2.0 * 6.0 / (FOCAL * tall * if brim { 1.5 } else { 1.0 } * (1.0 - 0.0030 * n.t));
        let (who, by) = (n.who as f32, if n.kind == Kind::Fell { n.by as f32 } else { -1.0 });
        let pick = move |c: &Body| c.shadow && (c.smear[1] == who || c.smear[1] == by);
        let (fw, fh) = (w + h * lean, h);
        let pic = self.studio.close(v, pick, cam, hue, a.face, fw, fh);
        // Shut from below: the picture keeps its size.
        let part = Pic { uv: [pic.uv[0], pic.uv[1], pic.uv[2], pic.uv[3] * open / h] };
        u.pic_in(&part, x, y, w, open, lean, [1.0; 3], 1.0, [0.02, 0.02, 0.03, (1.0 - n.t / 8.0).clamp(0.0, 1.0)]);
        if n.kind == Kind::Debut {
            // The name is a strip of ink across their chest, and the line a
            // caption stuck on after it.
            let (name, tag) = (&kit.def.name, &kit.def.tag);
            let a = 1.0 - out;
            let slide = |from: f32| ease(((n.t - from) / 5.0).clamp(0.0, 1.0));
            let (p, q) = (slide(2.0), slide(7.0));
            let nw = self.ty.width(Face::Big, name) * 0.84 + 28.0;
            let nx = x - 12.0 - (1.0 - p) * 60.0 * side;
            if p > 0.0 {
                u.fill(Fin::Brush, nx, y + h - 23.0, nw, 28.0, c4(INK, a), c4(INK, a), 0.0, 0.0);
                u.scaled(Face::Big, nx + 13.0, y + h - 2.0, name, Al::L, WHITE.alpha(a * p), 0.84);
            }
            if q > 0.0 {
                let tw = self.ty.width(Face::Small, tag) + 14.0;
                // However much there is to say, it stays on the page.
                let (tx, ty) = ((x + 6.0).min(W - 10.0 - tw) + (1.0 - q) * 40.0 * side, y + h + 9.0);
                u.rect(tx - 1.5, ty - 1.5, tw + 3.0, 17.0, INK, a);
                u.rect(tx, ty, tw, 14.0, PAPER, a);
                u.text(Face::Small, tx + 7.0, ty + 10.5, tag, Al::L, ink(INK).bare().alpha(a * q));
            }
        }
        pages.push(Page::Flat(u.q));
    }
}
