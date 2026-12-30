//! The crew behind the picture: puppeteers for the cast, a camera operator,
//! and whoever minds the lamps. They watch the simulation tick by tick and
//! can draw any instant between two ticks.

use crate::art::*;
use crate::bob::Bob;
use crate::fx::Fx;
use crate::gl::Geo;
use crate::render::*;
use crate::studio::pant;
use haymaker_core::data::*;
use haymaker_core::sim::*;
use haymaker_core::stage::Phase;
use haymaker_core::tether::Haul;
use haymaker_forge::anim::{Cue, Puppet};
use haymaker_forge::color::{hex, Rgb};
use haymaker_forge::look::PANTING;
use haymaker_forge::math::*;
use haymaker_forge::rig::Skel;
use haymaker_forge::skin::Mat;
use std::collections::HashMap;

/// How bright a lamp is this instant.
pub fn flicker(mode: &str, t: f32, seed: f32) -> f32 {
    match mode {
        "buzz" => {
            let k = noise2(t * 0.02 + seed * 7.0, seed, 3);
            if k > 0.72 && noise2(t * 0.45, seed, 5) > 0.42 {
                0.22
            } else {
                0.95 + 0.05 * (t * 0.9).sin()
            }
        }
        "flame" | "ember" => 0.72 + 0.4 * noise2(t * 0.13, seed * 3.0, 7),
        "pulse" => 0.62 + 0.38 * (t * 0.05 + seed).sin(),
        _ => 1.0,
    }
}

pub fn trail_color(f: &Fighter) -> Rgb {
    hex(if f.color.is_empty() { if f.hero { "#ff8a4a" } else { "#ff5a6a" } } else { &f.color })
}

pub fn held(w: &World, a: &Actor) -> Option<String> {
    if let Some(h) = &a.item {
        return Some(h.item.clone());
    }
    if a.st == St::Attack {
        // Something this move alone brings with it, until it is thrown.
        let t = w.tool(a);
        if w.kits[a.kit].moves.get(a.mv).is_some_and(|m| !m.with.is_empty() && m.with == t) {
            return Some(t.to_string());
        }
    }
    let k = &w.kits[a.kit].def;
    let d = w.wields(a);
    // A shield can be lost, and a hook on a line is in one place at a time.
    let bare = k.stats.guard > 0.0 && a.guard <= 0.0 || w.things.iter().any(|t| t.owner == a.id && t.team == a.team && t.item == d);
    (!d.is_empty() && (a.alive() || k.brain.exit.is_some()) && !bare).then(|| d.to_string())
}

/// How much of their line somebody has out, from 0 to 1.
pub fn paid(w: &World, a: &Actor) -> f32 {
    let line = |t: &&Thing| t.owner == a.id && t.team == a.team && w.data.items.get(&t.item).is_some_and(|d| d.reels);
    w.things.iter().find(line).map_or(0.0, |t| clamp((t.x - a.x).abs() / w.data.items[&t.item].line, 0.0, 1.0))
}

/// Matrices part of the way between two ticks, and how they were a tick before
/// that instant.
fn between(was: &[Mat], now: &[Mat], k: f32, a: &mut Vec<Mat>, b: &mut Vec<Mat>) {
    a.clear();
    b.clear();
    for (o, n) in was.iter().zip(now) {
        let mut x = *n;
        let mut y = *o;
        for r in 0..3 {
            for c in 0..4 {
                let d = n[r][c] - o[r][c];
                x[r][c] = o[r][c] + d * k;
                y[r][c] = x[r][c] - d;
            }
        }
        a.push(x);
        b.push(y);
    }
}

/// A rigid thing as one bone.
pub fn rigid(r: &M3, at: V3, k: f32) -> Mat {
    [[r.x.x * k, r.y.x * k, r.z.x * k, at.x], [r.x.y * k, r.y.y * k, r.z.y * k, at.y], [r.x.z * k, r.y.z * k, r.z.z * k, at.z]]
}

/// How far somebody's limbs are out of their hands.
fn slack(a: &Actor) -> f32 {
    match a.st {
        _ if a.hp <= 0.0 && matches!(a.st, St::Fly | St::Thrown | St::Down) => 1.0,
        St::Fly | St::Thrown => 0.90,
        St::Down => 0.85,
        St::Dead => 0.40,
        St::Hit | St::Reel => 0.30,
        _ => 0.0,
    }
}

/// Where a body has hold of things: the frame of whatever is in its hand, and
/// of whatever it carries on its back.
pub fn holds(k: &Skel) -> [Mat; 2] {
    let hand = match &k.rod {
        Some((at, m)) => rigid(m, *at, 1.0),
        None => {
            let spin = k.root.x.y.atan2(k.root.x.x);
            let m = M3::rot_z(k.weapon.0.to_radians() + spin).mul(&M3::rot_x(k.weapon.1.to_radians()));
            rigid(&m, k.arm_r.c + k.arm_r.end.y * (0.055 * k.s), 1.0)
        }
    };
    [hand, rigid(&k.rc, k.chest, k.s)]
}

/// A frame moved to where it is on a body drawn `k` times as large.
fn shift(m: &Mat, k: f32) -> Mat {
    m.map(|r| [r[0], r[1], r[2], r[3] * k])
}

/// Fire along a stretch of something carried: tongues that stand up whichever
/// way it is held, biggest in the middle.
fn alight(v: &mut View, g: &Mat, side: f32, at: V3, l: &[f32; 4], row: usize, t: f32) {
    let on = |x: f32, y: f32| at + v3((g[0][0] * x + g[0][1] * y + g[0][3]) * side, g[1][0] * x + g[1][1] * y + g[1][3], g[2][0] * x + g[2][1] * y + g[2][3]);
    let n = (((l[2] - l[0]).hypot(l[3] - l[1])) / 0.095).ceil().max(1.0) as i32;
    for j in 0..=n {
        let k = j as f32 / n as f32;
        let h = (0.13 + 0.11 * hash2(j, row as i32, 5) + 0.05 * noise2(t * 0.16, j as f32, 7)) * (0.65 + 0.5 * (k * std::f32::consts::PI).sin());
        let p = on(mix(l[0], l[2], k), mix(l[1], l[3], k)) + v3(0.0, h * 0.72, if j % 2 == 0 { 0.07 } else { -0.05 });
        v.fx.push(Prim { seed: (j as f32 * 0.37 + row as f32 * 0.21).fract(), glow: 0.9, ..glow(Sh::Flame, p, 0.085 + h * 0.18, h, [1.0, 0.46, 0.10], 1.0) });
    }
    let mid = on((l[0] + l[2]) * 0.5, (l[1] + l[3]) * 0.5);
    v.fx.push(glow(Sh::Halo, mid, 0.85, 0.85, [1.0, 0.42, 0.12], 0.34));
}

/// A place on a body that hands and ropes know by name.
fn part(k: &Skel, name: &str, side: f32) -> Option<V3> {
    Some(match name {
        "nape" => k.neck.lerp(k.head, 0.35) + k.rc.apply(v3(-0.07, 0.0, -0.05 * side) * k.s),
        "collar" => k.neck + k.rc.apply(v3(0.125, -0.115, 0.0) * k.s),
        "neck" => k.neck + k.rc.apply(v3(0.05, 0.02, 0.0) * k.s),
        "ear" => k.head + k.rh.apply(v3(-0.01, 0.10, 0.09 * side) * k.s),
        "chest" => k.chest + k.rc.apply(v3(0.10, 0.0, 0.07 * side) * k.s),
        "back" => k.chest + k.rc.apply(v3(-0.12, 0.0, 0.07 * side) * k.s),
        "belt" => k.pelvis + k.rp.apply(v3(0.10, 0.05, 0.06 * side) * k.s),
        "waist" => k.pelvis + k.rp.apply(v3(-0.10, 0.10, 0.06 * side) * k.s),
        "thigh" => k.leg_r.a.lerp(k.leg_r.b, 0.55),
        "ankle_r" => k.leg_r.c,
        "ankle_l" => k.leg_l.c,
        "wrist_r" => k.arm_r.c,
        "wrist_l" => k.arm_l.c,
        _ => return None,
    })
}

/// What a blow lands with, in the body's own space, and how thick it is.
fn knuckles(k: &Skel, j: Joint, fist: [f32; 2]) -> Option<(V3, f32)> {
    let hand = |l: &haymaker_forge::rig::Limb| l.c + l.end.y * (0.055 * k.s);
    let foot = |l: &haymaker_forge::rig::Limb| l.c + l.end.x * (0.10 * k.s);
    Some(match j {
        Joint::HandR => (hand(&k.arm_r), fist[0]),
        Joint::HandL => (hand(&k.arm_l), fist[1]),
        Joint::FootR => (foot(&k.leg_r), 0.075 * k.s),
        Joint::FootL => (foot(&k.leg_l), 0.075 * k.s),
        Joint::KneeR => (k.leg_r.b, 0.085 * k.s),
        Joint::ElbowR => (k.arm_r.b, 0.055 * k.s),
        Joint::Head => (k.head, 0.110 * k.s),
        _ => return None,
    })
}

/// One performer.
pub struct Act {
    pub p: Puppet,
    kit: usize,
    pub at: V3,
    old: V3,
    pub side: f32,
    hp: f32,
    /// The share of their health they have lost, as it shows: a breather does
    /// not take a plaster off, a square meal does.
    hurt: f32,
    /// The bones as they are on the page: `stature` times as long.
    pub sk: Skel,
    grip: [Mat; 2],
    /// What hangs on the back, a tick ago and now.
    pack: [Mat; 2],
    seen: u32,
    /// Ticks a loop has run on while the world held its breath, and which loop.
    /// They end with it: added to a blow they would show only how it finishes.
    idle: f32,
    clip: usize,
    /// How far through its stride a walking body is, in clip ticks.
    gait: f32,
    /// How far in front of where they stand they are drawn, in metres.
    lead: f32,
    /// How far they stand in the dark, waiting their turn.
    dusk: f32,
    /// How far they have gone into the crowd.
    frieze: f32,
    halo: f32,
    /// How far off their feet somebody's arm has them, in metres.
    up: f32,
    /// How far a blow has moved them out of the way of the fist that is on them,
    /// a tick ago and now: metres along the street and up.
    give: [V3; 2],
    /// What swings from the thing in their hand.
    pub bob: Bob,
}

impl Act {
    pub fn kit(&self) -> usize {
        self.kit
    }
}

/// What somebody was wearing until he was half beaten, on its way to the floor
/// in one stiff piece and then lying there.
struct Shed {
    kit: usize,
    tint: String,
    kin: u8,
    pose: Vec<Mat>,
    side: f32,
    /// Its middle, in the pose it left them in, and where that was.
    mid: V3,
    from: V3,
    way: f32,
    /// How high its middle lies when it lies, and how far it has turned over.
    low: f32,
    over: f32,
    t: f32,
}
impl Shed {
    /// Ticks in the air.
    const FLIGHT: f32 = 34.0;
    const STAYS: f32 = 900.0;
    fn at(&self, t: f32) -> (V3, f32) {
        let k = clamp(t / Shed::FLIGHT, 0.0, 1.0);
        // Up, over once and down, then one flop as a fish does.
        let hop = ((t - Shed::FLIGHT) / 13.0).clamp(0.0, 1.0);
        let y = mix(self.from.y, self.low, k * k) + 0.95 * (k * (1.0 - k)) * 4.0 * 0.62 + 0.16 * (hop * std::f32::consts::PI).sin();
        let slide = 1.0 - (1.0 - clamp((t - Shed::FLIGHT) / 26.0, 0.0, 1.0)).powi(2);
        let x = self.from.x + self.way * (1.35 * k + 0.35 * slide);
        (v3(x, y, self.from.z), -self.over * k + 0.22 * (hop * std::f32::consts::PI).sin())
    }
}

/// The camera operator's own idea of a good picture, relative to the
/// simulation's.
#[derive(Clone, Copy, Default)]
struct Shot {
    slide: f32,
    zoom: f32,
    up: f32,
    roll: f32,
    base: f32,
}

#[derive(Default)]
pub struct Crew {
    acts: HashMap<u32, Act>,
    shed: Vec<Shed>,
    now: Shot,
    was: Shot,
    /// The light behind a fight, now and a tick ago: its middle and half its
    /// width, metres, and how far it is open.
    slab: [[f32; 3]; 2],
    n: u32,
    /// Whoever was just sent flying, and when he was last in the air.
    chase: Option<(f32, u32)>,
    /// Where the last man fell.
    fell: Option<(f32, u32)>,
    /// A picture wants no cleverness.
    pub calm: bool,
    /// An angle asked for by a move: who, closeness, tilt, height.
    angle: Option<(u32, [f32; 3])>,
    /// Feet that came down with a sound of their own, and where.
    pub treads: Vec<(String, f32)>,
}

impl Crew {
    pub fn clear(&mut self) {
        *self = Crew::default();
    }
    /// Somebody's body has been sculpted anew; everyone stays where they are.
    pub fn redress(&mut self, w: &World, art: &mut Art, id: &str) {
        let who = art.who(&w.data, id);
        for a in self.acts.values_mut() {
            if w.kits.get(a.kit).is_some_and(|k| k.id == id) {
                a.p.dress(&who.bind);
            }
        }
    }
    /// A move asks for the camera.
    pub fn angle(&mut self, id: u32, s: [f32; 3]) {
        self.angle = Some((id, s));
    }
    /// Where somebody's head is in the scene.
    pub fn head(&self, id: u32) -> Option<V3> {
        self.acts.get(&id).map(|q| v3(q.sk.head.x * q.side, q.sk.head.y, q.sk.head.z) + q.at)
    }
    pub fn act(&self, id: u32) -> Option<&Act> {
        self.acts.get(&id)
    }

    /// How far in front of where they stand to draw everybody, in metres, and
    /// whether they are on their own two feet. A contour needs some depth behind
    /// it or it is lost in whoever stands there, so a heap is spread out along
    /// the line of sight, which nobody can see, until there is ink round every
    /// one of them.
    fn fronts(&self, w: &World) -> HashMap<u32, (f32, bool)> {
        const GAP: f32 = 0.86;
        struct One {
            id: u32,
            x: f32,
            z: f32,
            half: f32,
            /// What is inked last lies on top: first the hero, then whoever is
            /// there already.
            top: (bool, f32),
            shown: bool,
        }
        let apart = |a: &&Actor| !a.gone && a.id != 0 && !matches!(a.st, St::Held | St::Dead);
        let mut all: Vec<One> = w
            .actors
            .iter()
            .filter(apart)
            .map(|a| {
                // Never under a heap, whatever has been done to them: only whoever
                // they have their hands on stays where they are.
                let shown = !matches!(a.st, St::Thrown | St::Hold);
                let z = a.z * M;
                One { id: a.id, x: a.x, z, half: w.kits[a.kit].half * 1.2 + 5.0, top: (shown && a.player.is_some(), z + self.acts.get(&a.id).map_or(0.0, |q| q.lead * 0.25)), shown }
            })
            .collect();
        all.sort_by(|a, b| a.top.0.cmp(&b.top.0).then(a.top.1.total_cmp(&b.top.1)));
        let mut out: Vec<(f32, f32, f32)> = vec![];
        for o in &all {
            let least = if o.top.0 { GAP } else { 0.0 };
            let need = out.iter().filter(|q| (q.0 - o.x).abs() < q.1 + o.half).map(|q| q.2 + GAP - o.z).fold(least, f32::max).min(3.0);
            out.push((o.x, o.half, o.z + need));
        }
        let mut m: HashMap<u32, (f32, bool)> = all.iter().zip(&out).map(|(o, q)| (o.id, (q.2 - o.z, o.shown))).collect();
        // Nor is a hero ever hidden by scenery that is only hanging there. When
        // it comes down it comes down in front of whoever is under it.
        for h in w.run.def.hazards.iter().filter(|h| h.kind == "press") {
            let p = w.peril(h);
            for a in w.actors.iter().filter(|a| a.player.is_some() || a.st == St::Attack || matches!(a.st, St::Hit | St::Stun)) {
                let (dx, front) = ((a.x - p.x).abs(), p.z + p.d + 14.0);
                if dx < p.w + 46.0 && a.z < front && !(p.on >= 0.0 && dx < p.w + 6.0) {
                    if let Some(f) = m.get_mut(&a.id) {
                        f.0 = f.0.max((front - a.z) * M + if a.player.is_some() { 0.5 } else { 0.0 });
                    }
                }
            }
        }
        // A barrel may stand in front of a fight, but not in front of a blow.
        for p in w.props.iter().filter(|p| !p.gone && p.hp > 0.0 && w.data.items.get(&p.item).is_some_and(|d| d.half[0] <= 0.0)) {
            for a in w.actors.iter().filter(|a| a.stop > 0 || matches!(a.st, St::Hit | St::Stun | St::Attack | St::Reel)) {
                if (a.x - p.x).abs() < 44.0 && a.z <= p.z && p.z - a.z < 60.0 {
                    if let Some(f) = m.get_mut(&a.id) {
                        f.0 = f.0.max((p.z - a.z) * M + 0.34);
                    }
                }
            }
        }
        // Whoever is held goes where their holder goes.
        for a in w.actors.iter().filter(|a| a.st == St::Held) {
            if let Some(f) = m.get(&a.by).copied() {
                m.insert(a.id, f);
            }
        }
        m
    }

    /// Follows the world by one tick. `still` means the world is holding its
    /// breath: bodies stay put but cloth and lungs carry on.
    pub fn step(&mut self, w: &World, art: &mut Art, fx: &mut Fx, still: bool) {
        self.n += 1;
        let size = w.data.tuning.stature.clamp(0.6, 1.3);
        // Whoever is being carried moves first, so that hands find them.
        let carried = |a: &&Actor| matches!(a.st, St::Held | St::Thrown);
        let fronts = self.fronts(w);
        let crowd = if w.run.phase == haymaker_core::stage::Phase::Fight { w.foes().filter(|f| f.alive()).count() } else { 0 };
        for a in w.actors.iter().filter(carried).chain(w.actors.iter().filter(|a| !carried(a))) {
            if a.gone {
                continue;
            }
            let kit = &w.kits[a.kit];
            let at = world(a.x, a.y, a.z);
            let who = art.who(&w.data, &kit.id);
            let grab = self.grab(w, a, at);
            let new = self.acts.get(&a.id).is_none_or(|x| x.kit != a.kit || (x.at - at).len() > 1.6);
            if new {
                let p = Puppet::new(&who.bind);
                self.acts.insert(a.id, Act { sk: p.skel, p, kit: a.kit, at, old: at, side: a.face, hp: a.hp, hurt: 0.0, halo: 0.0, grip: [[[0.0; 4]; 3]; 2], pack: [[[0.0; 4]; 3]; 2], seen: 0, idle: 0.0, clip: 0, gait: 0.0, lead: 0.0, dusk: 0.0, frieze: 0.0, up: 0.0, give: [V3::ZERO; 2], bob: Bob::default() });
            }
            let act = self.acts.get_mut(&a.id).unwrap();
            act.seen = self.n;
            act.old = act.at;
            let hoist = if a.st == St::Held { w.find(a.by).map_or(0.0, |i| w.kits[w.actors[i].kit].def.binds.hoist) } else { 0.0 };
            act.up += (hoist * M - act.up) * if hoist > 0.0 { 0.22 } else { 0.35 };
            act.at = at + v3(0.0, act.up, 0.0);
            act.give = [act.give[1], act.give[1] * if a.stop > 0 { 1.0 } else { 0.88 }];
            let (front, shown) = fronts.get(&a.id).copied().unwrap_or_default();
            // Three is a crowd: then only those whose turn it is are in the light.
            let waits = crowd > 2 && a.team == 1 && !a.boss && !a.mind.slot && matches!(a.st, St::Idle | St::Walk);
            // And of two who overlap, the one behind goes down a value: that is
            // what keeps a heap of people a heap of people.
            let behind = a.team == 1 && !a.boss && a.stop == 0 && !matches!(a.st, St::Attack | St::Held | St::Thrown | St::Fly)
                && w.actors.iter().any(|o| o.id != a.id && !o.gone && o.st != St::Down && o.z > a.z + 2.0 && (o.x - a.x).abs() < 34.0 && (o.y - a.y).abs() < 60.0);
            // The beaten are part of the floor, once they have come to lie on it:
            // whoever is still falling, or still being hit, has all their colours.
            let settled = match a.st {
                St::Dead => true,
                St::Down => a.t > 12,
                St::Reel => a.t > haymaker_core::sim::ENDS[a.end as usize].2 + 8,
                _ => false,
            };
            let beaten = a.team == 1 && !a.boss && a.hp <= 0.0 && settled && a.stop == 0 && a.y <= 1.0;
            // And whoever is down for now is not who to look at either.
            let floored = a.team == 1 && !a.boss && a.st == St::Down && a.stop == 0 && a.y <= 1.0;
            let deep: f32 = if beaten { 1.7 } else if floored { 0.75 } else if waits { 0.5 } else if behind { 0.42 } else { 0.0 };
            act.dusk = if act.dusk < deep { (act.dusk + 0.07).min(deep) } else { (act.dusk - 0.20).max(deep) };
            // In at a stroll, out in two ticks: somebody whose turn it is lights up.
            act.frieze = if waits && a.stop == 0 { (act.frieze + 0.08).min(1.0) } else { (act.frieze - 0.45).max(0.0) };
            // Whoever matters is cut out of whoever does not.
            let near = |o: &&Actor| o.id != a.id && !o.gone && (o.x - a.x).abs() < 74.0 && (o.z - a.z).abs() < 70.0;
            let clear: f32 = if !beaten && crowd > 2 && a.st != St::Down && w.actors.iter().any(|o| near(&o)) { if a.player.is_some() { 1.5 } else if a.stop > 0 || a.st == St::Attack { 0.55 } else if deep == 0.0 { 0.30 } else { 0.0 } } else { 0.0 };
            // With the lights out, whoever is outside the lamp has an edge at least.
            let clear = if fx.dark.out() && a.team == 1 && !beaten { clear.max(0.55) } else { clear };
            act.halo += (clear - act.halo) * 0.18;
            act.lead += (front - act.lead) * if shown { 0.14 } else { 0.5 };
            // The blow, felt.
            if a.hp < act.hp - 0.01 {
                let name = kit.clips.get(a.clip).map(|c| c.name.as_str()).unwrap_or("");
                let k = clamp((act.hp - a.hp) / 7.0, 0.5, 3.2);
                let turn = if (a.id + self.n) % 2 == 0 { 0.8 } else { -0.8 };
                // Whoever stands a blow has no clip to show it with: all of it
                // goes into the lean, once the head and once the ribs.
                let stands = !matches!(a.st, St::Hit | St::Fly | St::Stun | St::Held | St::Thrown);
                let (k, up) = if stands { ((k * 1.9).max(1.7), true) } else { (k, false) };
                act.p.strike(k, up || matches!(name, "hit_high" | "hit_turn" | "hit_up" | "hit_out") || matches!(name, "tumble" | "blown" | "wound"), turn);
            }
            let lost = 1.0 - a.hp / a.max_hp.max(1.0);
            let was = act.hurt;
            act.hurt = if a.hp > act.hp + a.max_hp * 0.10 { lost } else { act.hurt.max(lost) };
            if was < 0.5 && act.hurt >= 0.5 && !new && kit.def.beaten.as_ref().is_some_and(|b| b.hat.is_some()) {
                let k = &act.sk;
                // A skin goes over on its back, a hat comes down on its brim.
                let fish = kit.def.look.headroom(None) > 0.1;
                let mid = k.chest.lerp(k.head, if fish { 0.80 } else { 1.18 });
                let (low, over) = if fish { (0.20, 7.78) } else { (0.10, 6.28 + k.rh.x.y.atan2(k.rh.x.x)) };
                let from = at + v3(mid.x * act.side, mid.y, mid.z);
                self.shed.push(Shed { kit: a.kit, tint: a.tint.clone(), kin: a.kin, pose: act.p.now.clone(), side: act.side, mid, from, way: -act.side, low, over, t: 0.0 });
            }
            act.hp = a.hp;
            // A floor that moves does the walking for them, or undoes it.
            let under = if a.y <= 0.5 && a.stop == 0 { w.belt(a.x, a.z) * M } else { 0.0 };
            let v = [(act.at.x - act.old.x - under) * a.face / size, (act.at.y - act.old.y) / size];
            let about = act.side != a.face;
            act.side = a.face;
            let clip = a.clip.min(kit.clips.len() - 1);
            let loops = kit.clips[clip].looped;
            if clip != act.clip {
                act.idle = 0.0;
                act.clip = clip;
            }
            if still && loops {
                act.idle += 1.0;
            }
            let join = match a.st {
                St::Attack if a.brace > 0.0 => 5.0,
                St::Attack => 3.0,
                St::Hit | St::Held | St::Thrown => 2.0,
                St::Fly => 3.0,
                St::Walk | St::Run => 7.0,
                St::Air | St::Dodge | St::Parry => 3.0,
                _ => 9.0,
            };
            // Feet are driven by the ground they cover.
            let tr = &kit.tracks[clip];
            if tr.stride > 0.0 && !still {
                let b = &who.bind.build;
                let legs = 0.90 * b.height / 1.82 * b.leg_len * tr.stride * size;
                let dz = (act.at.z - act.old.z).abs() * 1.1 / size;
                let way = if v[0] < -0.004 { -1.0 } else { 1.0 };
                let (was, n) = (act.gait, tr.p.len() as f32);
                act.gait += way * (v[0] * v[0] + dz * dz).sqrt() * size / legs * n;
                if !kit.def.tread.is_empty() && a.kin == 0 && (was / n).floor() != (act.gait / n).floor() {
                    self.treads.push((kit.def.tread.clone(), a.x));
                }
            } else if tr.stride == 0.0 {
                act.gait = 0.0;
            }
            let t = if tr.stride > 0.0 { act.gait } else { a.ct + act.idle };
            act.p.step(
                &who.bind,
                &kit.tracks,
                &Cue { clip, t, join, v, face: a.face, spin: a.spin, ground: a.y <= 0.0, stop: a.stop > 0 && !still, struck: a.stop > 0 && !still && matches!(a.st, St::Hit | St::Fly | St::Stun | St::Held), brace: if a.st == St::Attack { a.brace } else { 0.0 }, limp: matches!(a.st, St::Fly | St::Thrown), slack: slack(a) * w.data.tuning.limp, high: at.y / size, fall: w.data.tuning.gravity * M / size, side: act.at.z - act.old.z, grab, loose: if matches!(a.st, St::Idle | St::Walk | St::Run | St::Air | St::Land | St::Squat | St::Stun) { 1.0 } else { 0.0 }, bearing: kit.bearing(a.kin as usize) },
            );
            act.sk = act.p.skel.sized(size);
            let [m, q] = holds(&act.p.skel);
            let k = act.sk;
            let hand = k.arm_r.c + k.arm_r.end.y * (0.055 * k.s);
            act.grip = if new || about && k.rod.is_none() { [m, m] } else { [act.grip[1], m] };
            act.pack = if new || about { [q, q] } else { [act.pack[1], q] };
            if let Some(h) = held(w, a).and_then(|i| w.data.items.get(&i)).and_then(|d| d.hangs.as_ref()) {
                act.bob.step(h, &shift(&act.grip[1], size), act.at, act.side, a.stop > 0);
            }

            // Too fast to draw: the pen leaves lines instead.
            let rush = (act.at.x - act.old.x).abs();
            if a.st == St::Attack && a.stop == 0 && rush > 0.17 {
                fx.rush(act.old + v3(0.0, kit.tall * M * 0.5, 0.0), act.at.x - act.old.x, kit.tall * M * 0.42, trail_color(&kit.def));
            }
            // The mark a blow leaves on the air.
            if a.st == St::Attack && a.stop == 0 {
                let Some(m) = kit.moves.get(a.mv) else { continue };
                let Some(t) = m.trail else { continue };
                let live = m.hits.iter().any(|h| a.ct + 2.5 >= h.at as f32 && a.ct <= h.to as f32 + 1.5);
                if !live {
                    continue;
                }
                let foot = |l: &haymaker_forge::rig::Limb| l.c + l.end.x * (0.10 * k.s);
                let (piv, tip) = match t {
                    Joint::HandR => (k.arm_r.a, hand),
                    Joint::HandL => (k.arm_l.a, k.arm_l.c + k.arm_l.end.y * (0.055 * k.s)),
                    Joint::FootR => (k.leg_r.a, foot(&k.leg_r)),
                    Joint::FootL => (k.leg_l.a, foot(&k.leg_l)),
                    Joint::Item => {
                        let reach = held(w, a).and_then(|i| w.data.items.get(&i)).map(|d| d.reach.max(30.0) * M * 0.95).unwrap_or(0.45);
                        (hand, hand + v3(m_axis(&act.grip[1], 0), m_axis(&act.grip[1], 1), m_axis(&act.grip[1], 2)) * reach * size)
                    }
                    Joint::Butt => {
                        let back = held(w, a).and_then(|i| w.data.items.get(&i)).map_or(0.0, |d| d.butt) * M;
                        let g = &act.grip[1];
                        let at = v3(g[0][3], g[1][3], g[2][3]) * size;
                        (at, at - v3(g[0][0], g[1][0], g[2][0]) * back * size)
                    }
                    _ => continue,
                };
                let put = |q: V3| v3(q.x * a.face, q.y, q.z) + at;
                fx.trail(a.id, put(piv), put(tip), trail_color(&kit.def));
            }
        }
        self.meet(w, art);
        if !still {
            for s in &mut self.shed {
                s.t += 1.0;
                if s.t == Shed::FLIGHT && s.low > 0.15 {
                    let at = s.at(s.t).0;
                    fx.word(at + v3(0.0, 0.5, 0.0), "FLOP!".into(), [0.87, 0.93, 0.95], 0.9, 17.0);
                }
            }
            self.shed.retain(|s| s.t < Shed::STAYS);
        }
        let n = self.n;
        self.acts.retain(|_, a| a.seen == n);
        self.frame(w, still);
    }

    /// A fist stops at the near cheek. Rules of the game reach further than
    /// arms do, and a pose is drawn for one distance only, so whoever is hit
    /// is drawn where the knuckles are on them, not in them.
    fn meet(&mut self, w: &World, art: &mut Art) {
        let size = w.data.tuning.stature.clamp(0.6, 1.3);
        let mut moved: Vec<(u32, V3)> = vec![];
        for a in w.actors.iter().filter(|a| a.st == St::Attack && a.stop > 0 && !a.gone) {
            let (Some(act), kit) = (self.acts.get(&a.id), &w.kits[a.kit]) else { continue };
            let Some(m) = kit.moves.get(a.mv).filter(|m| m.throw.is_none()) else { continue };
            let bind = &art.who(&w.data, &kit.id).bind;
            for (hi, vid) in &a.done {
                let Some(h) = m.hits.get(*hi as usize) else { continue };
                let Some(o) = w.find(*vid).map(|i| &w.actors[i]).filter(|o| o.stop > 0 && o.by == a.id && !o.gone) else { continue };
                let Some(q) = self.acts.get(vid) else { continue };
                let Some((tip, r)) = knuckles(&act.sk, h.joint, [bind.fist[0] * size, bind.fist[1] * size]) else { continue };
                let tip = v3(tip.x * act.side, tip.y, tip.z) + act.at + act.give[1];
                let (k, b) = (&q.sk, &w.kits[o.kit].def.look.build);
                let s = k.s;
                let way = if (o.x - a.x) * a.face >= -4.0 { a.face } else { -a.face };
                if h.lift >= 6.0 && o.st == St::Fly {
                    // From below: the chin sits on the fist, and goes with it.
                    let chin = v3(k.head.x * q.side, k.head.y, k.head.z) + q.at;
                    let (r, to) = (0.105 * b.head * s + r * 0.72, tip);
                    let (x, y) = (to.x + way * r * 0.62 - chin.x, to.y + r * 0.40 - chin.y);
                    moved.push((*vid, v3(clamp(x * way, -0.16, 0.42) * way, clamp(y, 0.0, 0.62), 0.0)));
                    continue;
                }
                // Whatever of them is at the height of it.
                let parts = [(k.head, 0.112 * b.head), (k.neck.lerp(k.chest, 0.5), 0.150 * b.chest), (k.pelvis.lerp(k.chest, 0.45), 0.150 + 0.05 * b.belly), (k.pelvis, 0.150)];
                // Anything above the collar is for the head.
                let parts = if tip.y > k.neck.y + q.at.y { &parts[..1] } else { &parts[..] };
                let near = parts.iter().map(|(p, r)| (v3(p.x * q.side, p.y, p.z) + q.at, r * s)).min_by(|x, y| ((x.0.y - tip.y).abs() / x.1).total_cmp(&((y.0.y - tip.y).abs() / y.1)));
                let Some((at, pr)) = near else { continue };
                // Knuckles sink into a cheek a little.
                // A big one sends the head off the knuckles, a jab stays in it.
                let sink = if h.stop >= 8 { 0.95 } else { 0.72 };
                let (dy, all) = (at.y - tip.y, pr + r * sink);
                if dy.abs() < all {
                    // Then the blow goes on through, and takes them along.
                    let through = 0.009 * (h.stop as f32).min(14.0) * (1.0 - (-0.20 * act.p.frozen()).exp());
                    let want = tip.x + way * ((all * all - dy * dy).sqrt() + through);
                    moved.push((*vid, v3(clamp((want - at.x) * way, -0.10, 0.62) * way, 0.0, 0.0)));
                }
            }
        }
        for (id, x) in moved {
            if let Some(q) = self.acts.get_mut(&id) {
                q.give = [x, x];
            }
        }
    }

    /// What this fighter's hands are on: the neck of somebody clinched, the
    /// collar and belt of somebody in the air, the arm that has them.
    fn grab(&self, w: &World, a: &Actor, at: V3) -> [Option<V3>; 2] {
        let mut out = [None; 2];
        let on = |id: u32| w.find(id).map(|i| &w.actors[i]).and_then(|o| self.acts.get(&id).map(|q| (o, q)));
        // Seen from this body: forward is the way it faces.
        let mine = |q: &Act, o: &Actor, p: V3| {
            let b = world(o.x, o.y, o.z) + v3(p.x * q.side, p.y + q.up, p.z);
            v3((b.x - at.x) * a.face, b.y - at.y - self.acts.get(&a.id).map_or(0.0, |q| q.up), b.z - at.z) * (1.0 / w.data.tuning.stature.clamp(0.6, 1.3))
        };
        if a.st == St::Held {
            return out;
        }
        let mv = w.kits[a.kit].moves.get(a.mv).filter(|_| a.st == St::Attack);
        let Some((o, q)) = on(a.victim).filter(|(o, _)| o.by == a.id && matches!(o.st, St::Held | St::Thrown)) else { return out };
        let names = match mv.map(|m| &m.throw) {
            Some(Some(t)) if t.rope => return out,
            Some(Some(t)) => t.grip.clone(),
            // One hand will do: the other is for hitting them with.
            _ if matches!(a.st, St::Hold | St::Attack) => [String::new(), "collar".to_string()],
            _ => return out,
        };
        let k = &q.sk;
        for (i, n) in names.iter().enumerate() {
            let side = if i == 0 { 1.0 } else { -1.0 };
            let Some(p) = part(k, n, side) else { continue };
            out[i] = Some(mine(q, o, p));
        }
        out
    }

    // ---- the camera -----------------------------------------------------------

    /// Keeps the light behind a fight. It is slow to follow, as a lamp on a
    /// stand would be, and gives nobody away before the fight begins.
    fn shine(&mut self, w: &World) {
        self.slab[1] = self.slab[0];
        // Whoever makes an entrance worth a page makes it in the light.
        let star = w.foes().any(|a| a.alive() && a.boss && (a.x - w.cam - 320.0).abs() < 330.0);
        let here = |a: &&Actor| !a.gone && (a.st != St::Enter || a.boss) && (a.x - w.cam - 320.0).abs() < 400.0;
        // The heroes, whoever is at their elbow, and whoever has just been hit,
        // alive or not: nobody is struck in the dark.
        let heroes: Vec<f32> = w.actors.iter().filter(here).filter(|a| a.team == 0 && a.alive()).map(|a| a.x).collect();
        let by = |x: f32, d: f32| heroes.iter().any(|h| (h - x).abs() < d);
        let foe = |a: &&Actor| a.team == 1 && if matches!(a.st, St::Hit | St::Fly | St::Stun | St::Held | St::Thrown) { by(a.x, 330.0) } else { a.alive() && (a.boss || by(a.x, 200.0)) };
        let mut at: Vec<f32> = w.actors.iter().filter(here).filter(foe).map(|a| a.x).chain(heroes.iter().copied()).collect();
        let big = w.run.def.bonus.is_some();
        if big {
            at.extend(w.props.iter().filter(|p| p.hp > 0.0 && w.data.items.get(&p.item).is_some_and(|d| d.half[0] > 0.0)).map(|p| p.x));
        }
        let on = !heroes.is_empty() && !self.calm && (big || w.run.phase == Phase::Fight && (star || self.slab[0][2] > 0.0 || w.foes().any(|a| a.alive() && a.st != St::Enter))
            // It does not go out on somebody who is still in the air.
            || self.slab[0][2] > 0.0 && w.actors.iter().any(|a| a.team == 1 && !a.gone && matches!(a.st, St::Fly | St::Thrown | St::Reel | St::Hit)));
        let s = &mut self.slab[0];
        if on {
            let (lo, hi) = at.iter().fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(x * M), h.max(x * M)));
            let mid = (lo + hi) * 0.5;
            let wide = clamp((hi - lo) * 0.5 + 0.95, 1.6, 3.0);
            if s[2] <= 0.0 {
                (s[0], s[1]) = (mid, wide);
            }
            // It drifts, unless somebody is about to be left outside.
            let out = (lo - (s[0] - s[1])).min(s[0] + s[1] - hi);
            let k = if out < 0.35 { 0.11 } else { 0.035 };
            s[0] += clamp((mid - s[0]) * k, -0.10, 0.10);
            s[1] += (wide - s[1]) * if wide > s[1] { 0.10 } else { 0.02 };
            s[2] = (s[2] + 0.07).min(1.0);
        } else {
            s[2] = (s[2] - 0.05).max(0.0);
        }
    }

    fn frame(&mut self, w: &World, still: bool) {
        self.shine(w);
        let first = self.now.zoom == 0.0;
        self.was = self.now;
        let base = (w.cam + 320.0) * M;
        if self.calm {
            let l = w.run.def.lens;
            self.now = Shot { base, zoom: if l[0] > 0.0 { l[0] } else { 1.0 }, slide: l[1], up: l[2], ..Shot::default() };
            if first {
                self.was = self.now;
            }
            return;
        }
        let mut want = Shot { base, zoom: 1.13, slide: 0.0, up: -0.04, roll: 0.0 };
        let mut speed: f32 = 0.045;
        let on = |a: &&Actor| a.alive() && !a.gone && (a.x - w.cam - 320.0).abs() < 330.0;
        let heroes: Vec<&Actor> = w.actors.iter().filter(on).filter(|a| a.team == 0).collect();
        self.angle = self.angle.filter(|(id, _)| w.actors.iter().any(|a| a.id == *id && (a.st == St::Attack || a.st == St::Tinned && a.t < if a.hp <= 0.0 { 176 } else { 40 }) && !a.gone));
        let star = self.angle.and_then(|(id, s)| w.actors.iter().find(|a| a.id == id).map(|a| (a, s)));
        if let Some((a, s)) = star {
            // The move is its own director. Whoever is in it stays in it.
            let near = w.actors.iter().filter(on).filter(|f| f.id != a.id && f.team != a.team && (f.x - a.x).abs() < 230.0);
            let (sum, n, top) = near.fold((0.0, 0.0f32, a.y.min(200.0)), |(s, n, t), f| (s + f.x, n + 1.0, t.max(f.y.min(200.0))));
            let mid = if n > 0.0 { mix(a.x, sum / n, 0.45) } else { a.x + a.face * 30.0 };
            want.zoom = s[0] / (1.0 + top * 0.0016);
            want.slide = mid * M - base;
            want.up = s[2] + top * M * 0.36;
            want.roll = s[1].to_radians() * a.face;
            speed = 0.20;
        } else if let Some(a) = w.actors.iter().find(|a| w.hush > 0 && a.id == w.super_by) {
            // Everything stops for a finisher.
            want.zoom = 1.42;
            want.slide = a.x * M - base;
            // Ten steps to and fro are not worth ten looks: the page only goes
            // after somebody who is leaving it.
            if (want.slide - self.now.slide - self.now.base + base).abs() < 0.55 && self.now.zoom > 1.36 {
                want.slide = self.now.slide + self.now.base - base;
            }
            want.up = 0.12;
            want.roll = -0.012 * a.face;
            speed = 0.24;
        } else if let (Some(a), Some(h)) = (w.actors.iter().find(|a| a.lost && !a.gone && a.t < haymaker_core::sim::NOTICE + 50), heroes.first()) {
            // Somebody is standing on nothing. That is worth a look, and so is
            // the way down.
            want.zoom = clamp(700.0 / ((a.x - h.x).abs() + 330.0), 1.04, 1.42);
            // The fight goes on up here: half way down the eye is on its way back.
            want.slide = mix(h.x, a.x, if a.t > haymaker_core::sim::NOTICE + 24 { 0.26 } else { 0.56 }) * M - base;
            want.up = if a.t > haymaker_core::sim::NOTICE { -0.42 } else { -0.05 };
            speed = 0.13;
        } else if let (Some((x, n)), true) = (self.fell, w.slow > 4) {
            if self.n - n < 90 {
                want.zoom = 1.30;
                want.slide = (x * M - base) * 0.9;
                want.up = 0.05;
                speed = 0.16;
            }
        } else if !heroes.is_empty() && w.run.phase == Phase::Fight {
            let hx = heroes.iter().map(|a| a.x).sum::<f32>() / heroes.len() as f32;
            let near = w.actors.iter().filter(on).filter(|a| a.team == 0 || a.boss || (a.x - hx).abs() < 420.0);
            let (lo, hi) = near.fold((f32::MAX, f32::MIN), |(l, h), a| (l.min(a.x), h.max(a.x)));
            let span = hi - lo + 250.0;
            // Two or three people do not need a whole street: the page comes in.
            let few = w.foes().filter(|a| a.alive()).count() <= 2;
            want.zoom = if few { clamp(740.0 / span, 1.10, 1.46) } else { clamp(700.0 / span, 1.04, 1.34) };
            // A mob needs more page than there is: the eye steps back for it.
            let mob = w.wing() / w.data.tuning.mob.wing.max(1.0);
            if mob > 0.0 {
                want.zoom = want.zoom.min(mix(1.08, 0.95, mob));
                want.up += 0.10 * mob;
            }
            want.slide = ((lo + hi) * 0.5 * M - base) * clamp((want.zoom - 1.0) / 0.20, 0.0, 1.0) * 0.8;
            // A fight at the back of the street is no reason to look at the front of
            // it: the eye goes up and down with them, and the floor nobody is
            // using leaves the page.
            let deep = heroes.iter().map(|a| a.z).sum::<f32>() / heroes.len() as f32 / w.depth().max(1.0);
            want.up += clamp((0.62 - deep) * 0.62, -0.10, 0.30);
            // The eye goes with whoever is flying, and stays for the landing.
            let far = |a: &&&Actor| (a.x - hx).abs() as i32;
            if let Some(a) = w.actors.iter().filter(on).filter(|a| a.team == 1 && a.st == St::Fly && a.vx.abs() > 2.2).max_by_key(|a| far(&&a)) {
                self.chase = Some((a.x + a.vx * 10.0, self.n));
            }
            if let Some((x, n)) = self.chase.filter(|c| self.n - c.1 < 26) {
                let _ = n;
                want.slide = mix(hx, x, 0.58) * M - base;
                want.zoom = clamp(700.0 / ((x - hx).abs() + 290.0), 1.04, 1.30);
                speed = 0.085;
            }
        } else if !heroes.is_empty() {
            let hx = heroes.iter().map(|a| a.x + a.face * 46.0).sum::<f32>() / heroes.len() as f32;
            want.slide = (hx * M - base) * 0.6;
        }
        if let Some(l) = w.run.def.encounters.get(w.run.enc).and_then(|e| e.lens).filter(|_| speed < 0.1 && matches!(w.run.phase, Phase::Fight | Phase::Clear)) {
            want.zoom = want.zoom.min(l[0]);
            want.up += l[1];
        }
        // Two heroes are both the hero: whatever the shot is, they are both on
        // the page, with room to swing at either side of it.
        if heroes.len() > 1 {
            let (lo, hi) = heroes.iter().fold((f32::MAX, f32::MIN), |(l, h), a| (l.min(a.x * M), h.max(a.x * M)));
            let most = (8.0 / (hi - lo + 2.0 * EDGE)).max(0.84);
            if want.zoom > most {
                want.zoom = most;
                speed = speed.max(0.10);
            }
        }
        // Nobody may be cut off by a clever shot.
        let room = (4.34 * (1.0 - 1.0 / want.zoom)).max(0.0) + 0.05;
        // Where the page is at the end of its room, the eye goes on a little.
        let past = w.run.past.map(|p| p * M);
        if speed < 0.1 {
            want.slide = clamp(want.slide, -room - past[0], room + past[1]);
        }
        // And a hero never fights at the very edge of the page while there is
        // street to spare on the other side of it.
        if !heroes.is_empty() && w.run.phase == Phase::Fight {
            let half = 4.0 / want.zoom;
            // On a deck with a brink the corners are part of the fight.
            let edge = if w.run.def.brink[1] > w.run.def.brink[0] { EDGE + 0.6 } else { EDGE };
            let (lo, hi) = heroes.iter().fold((f32::MAX, f32::MIN), |(l, h), a| (l.min(a.x * M - base), h.max(a.x * M - base)));
            let (most, least) = (lo + half - edge, hi - half + edge);
            let to = if least > most { (lo + hi) * 0.5 } else { clamp(want.slide, least, most) };
            let to = clamp(to, -room - past[0].max(0.45), room + past[1].max(0.45));
            if (to - want.slide).abs() > 0.01 {
                want.slide = to;
                speed = speed.max(0.09);
            }
        }
        if let Some(a) = w.actors.iter().find(|a| a.team == 1 && a.hp <= 0.0 && a.stop > 0) {
            self.fell = Some((a.x, self.n));
        }
        if still && w.hush == 0 {
            speed = 0.03;
        }
        let s = &mut self.now;
        if first {
            *s = want;
            self.was = want;
            return;
        }
        s.base = base;
        s.zoom += (want.zoom - s.zoom) * speed;
        // However much there is to see, a page is not dragged past the eye.
        s.slide += clamp((want.slide - s.slide) * speed, -PAN, PAN);
        s.up += (want.up - s.up) * speed;
        s.roll += (want.roll - s.roll) * speed;
    }

    pub fn cam(&self, w: &World, alpha: f32) -> Cam {
        if self.now.zoom == 0.0 {
            // Painted before the first tick: stand where the world stands.
            return Cam::new(v3((w.cam + 320.0) * M, 1.1, 1.77), 16.0);
        }
        let m = |f: fn(&Shot) -> f32| mix(f(&self.was), f(&self.now), alpha);
        let mut c = Cam::new(v3(m(|s| s.base) + m(|s| s.slide), 1.1 + m(|s| s.up), 1.77), 16.0);
        c.zoom = m(|s| s.zoom).max(0.5);
        c.roll = m(|s| s.roll);
        c
    }
}
fn m_axis(m: &Mat, r: usize) -> f32 {
    m[r][0]
}

/// Loads whoever and whatever a stage will want.
pub fn preload(art: &mut Art, w: &World) {
    let mut ids: Vec<usize> = w.actors.iter().map(|a| a.kit).collect();
    for e in &w.run.def.encounters {
        for s in e.waves.iter().flatten() {
            ids.push(w.kit_of(&s.who));
        }
    }
    for k in w.kits.iter() {
        if ids.iter().any(|i| w.kits[*i].id == k.id) && !k.def.tin.is_empty() {
            for m in [&*k.def.tin, "bigtin", "tinlid", "redglove"] {
                art.thing(m);
            }
        }
        for (_, who, _) in &k.def.brain.calls {
            if ids.iter().any(|i| w.kits[*i].id == k.id) {
                ids.push(w.kit_of(who));
            }
        }
    }
    ids.sort();
    ids.dedup();
    for i in ids {
        art.who(&w.data, &w.kits[i].id);
        if let Some(d) = w.data.items.get(&w.kits[i].def.wields) {
            d.wears.iter().for_each(|m| {
                art.thing(m);
            });
        }
    }
    // What hangs from cranes is big, and only wanted where there are any.
    let slung = |k: &String| w.data.stages.values().flat_map(|s| &s.hoists).any(|h| [&h.item, &h.load, &h.heap, &h.bits].contains(&k));
    let here = |k: &String| w.run.def.hoists.iter().any(|h| [&h.item, &h.load, &h.heap, &h.bits].contains(&k));
    for (_, d) in w.data.items.iter().filter(|(k, d)| d.wears.is_empty() && (here(k) || !slung(k))) {
        art.thing(&d.model);
    }
    for d in w.props.iter().filter_map(|p| w.data.items.get(&p.item)) {
        d.wears.iter().for_each(|m| {
            art.thing(m);
        });
    }
    if !w.run.def.hoists.is_empty() {
        art.thing("drumwheel");
    }
    art.thing("plank");
    if w.run.def.bonus.is_some() {
        art.thing("hubcap");
        art.thing("fender");
    }
    art.thing("shard");
}

/// A shape in the scene.
pub fn glow(sh: Sh, at: V3, w: f32, h: f32, c: Rgb, a: f32) -> Prim {
    // Flames and sparks are drawn, with ink round them; only haze adds light.
    Prim { add: if matches!(sh, Sh::Flame | Sh::Zap) { 0.0 } else { 1.0 }, ..Prim::on(sh, at, w, h, [c[0], c[1], c[2], a]) }
}

/// The picture at `alpha` between the last tick and this one. `t` counts ticks
/// of real time.
pub fn build(w: &World, art: &mut Art, st: &StageArt, crew: &Crew, fx: &mut Fx, t: f32, alpha: f32) -> View {
    let def = &w.run.def;
    let m = &def.mood;
    let cam = crew.cam(w, alpha);
    let mut v = View { cam, t: t / 60.0, tone: Tone::of(m), far: st.far.clone(), floor: st.floor.clone(), ..View::default() };
    let mid = cam.at.x;
    let seen = |x: f32, r: f32| (x - mid).abs() < 5.2 + r;
    v.shake = fx.shake_xy();
    v.cam.roll += fx.roll;
    v.cam.at.x += fx.shove[0].x;
    v.cam.at.y += fx.shove[1].x;
    v.cam.zoom *= 1.0 + fx.shove[2].x;
    // Whatever goes by, comes and goes, or turns.
    let lens = def.hazards.iter().find(|h| h.kind == "glare" && (h.when.is_empty() || w.run.raised.contains(&h.when)));
    let now = w.tick as f32 + alpha - 1.0;
    // The deck leans and takes the eye with it. The tower does not.
    let lean = w.lean(alpha).to_radians();
    v.cam.roll += lean;
    v.cam.at.y -= lean.abs() * 2.3;
    v.cam.at.x += lean * 1.6;
    let mid = (def.brink[0] + def.brink[1]) * 0.5 * M;
    let hang = [lean.cos(), lean.sin(), mid, 0.0];
    let mut riding: Vec<(V3, [f32; 3])> = vec![];
    fx.lift.place(&st.walls, &st.tricks, w, fx.lift.at(alpha), lens.map(|h| h.turn(now)), hang, &mut v.sets, |at, c| riding.push((at, hex(c))));
    v.cam.at.y += fx.lift.sway(t);
    if fx.dip > 0.0 {
        // The name of a finisher comes down over the top of the page. The picture
        // makes way for it, as far as the feet in front allow, so that nobody
        // at the back of the street loses their head to it.
        let (mut top, mut foot, mut px) = (H, 0.0f32, 1.0f32);
        for a in w.actors.iter().filter(|a| a.id != 0 && !a.gone && a.y < 90.0 && (a.x - w.cam - 320.0).abs() < 330.0) {
            let p = v.cam.project(world(a.x, a.y + w.kits[a.kit].tall, a.z));
            let q = v.cam.project(world(a.x, a.y, a.z));
            (top, foot, px) = (top.min(p[1]), foot.max(q[1]), px.max((q[1] - p[1]) / (w.kits[a.kit].tall * M)));
        }
        v.cam.at.y += fx.dip * clamp(122.0 - top, 0.0, (H - 8.0 - foot).max(0.0)) / px;
    }
    for (at, c) in riding {
        v.lights.push(Light { at, r: 4.6, c: mul(linear(c), 3.0), cone: 0.0 });
        v.fx.push(glow(Sh::Halo, at, 0.8, 0.7, c, 0.16));
    }
    if let Some([x0, x1]) = lens.and_then(|h| h.lit(now)) {
        let page = |x: f32| v.cam.project(world(x, 70.0, def.depth * 0.5))[0] / W;
        v.sweep = [page(x0), page(x1), 1.0];
    }
    // Lightning turns the page into its own negative for a few frames.
    let bolt = fx.bolt > 0.60 && fx.flashy;
    // A finisher in ink goes black round its last blow and no longer: some ten
    // ticks of the clip, and however long the blow itself stands still. The rest
    // of it is in colour, or nobody would notice the difference.
    let inks = |a: &Actor| {
        let m = w.kits[a.kit].moves.get(a.mv).filter(|m| m.ink && a.st == St::Attack)?;
        let at = m.hits.iter().map(|h| h.at).max()? as f32;
        Some((at - 6.0..at + 4.0).contains(&a.ct))
    };
    let still = def.stark || fx.last || w.super_by != 0 && w.actors.iter().find(|a| a.id == w.super_by).and_then(inks).unwrap_or(w.hush > 0);
    v.stark = if bolt { [1.0, 1.0, 0.0] } else if still { [1.0, 0.0, 1.0] } else { [0.0; 3] };
    if still {
        // Black on white shakes twice as hard as colour does.
        v.shake = v.shake.map(|s| s * 0.45);
    }
    v.flash = if fx.flashy { 0.0 } else { fx.bolt * 0.3 };
    v.white = fx.white;
    v.kick = fx.kick;
    v.moon = [def.sky.num("moon", 0.0), def.sky.num("moon_y", 58.0) + def.sky.num("moon_rise", 0.0) * (-(w.tick as f32 + alpha) / 150.0).exp(), def.sky.num("moon_r", 21.0)];
    v.stars = def.sky.num("stars", 0.3);
    // A train that is behind time has come less far.
    let rode = t - w.late(alpha);
    v.drift = m.drift * rode * M;
    v.floor.drift = v.drift;
    if w.run.brink != def.brink {
        // A deck level with a floor is all one floor.
        v.floor.brink = [-1e6, 1e6];
    }
    v.sky_kind = match def.sky.kit.as_str() {
        "stormsky" => 1,
        "void" => 2,
        _ => 0,
    };
    v.sea = def.far.iter().find(|p| p.kit == "sea").map(|p| linear(hex(p.str("color", "#1f3a5a"))));
    let modes = ["buzz", "steady", "steady", "pulse", "steady", "buzz", "steady", "steady", "ember", "steady", "flame", "steady"];
    for (i, o) in modes.iter().enumerate() {
        v.lamp[i / 4][i % 4] = flicker(o, t, i as f32 * 2.3 + 0.7);
    }

    // Lamps.
    for (i, l) in def.lamps.iter().enumerate() {
        let at = world(l.x, l.y, l.z + 14.0);
        let r = l.r * M * 1.25;
        if !seen(at.x, r) {
            continue;
        }
        let k = flicker(&l.mode, t, i as f32 * 1.7) * l.power;
        let c = hex(&l.color);
        v.lights.push(Light { at, r, c: mul(linear(c), k * 2.4), cone: l.cone as i32 as f32 });
        if l.cone {
            // On the wall: whoever fights close to it must not stand behind it.
            v.fx.push(glow(Sh::Halo, at, 0.42, 0.42, c, 0.34 * k));
            let h = at.y;
            v.fx.push(Prim { p: 0.10, ..glow(Sh::Cone, v3(at.x, h * 0.5, at.z.min(world(0.0, 0.0, -9.0).z)), 1.25, h * 0.52, c, 0.13 * k) });
        } else {
            v.fx.push(glow(Sh::Halo, at, 1.1, 0.8, c, 0.13 * k));
        }
        if l.mode == "flame" {
            for q in 0..2 {
                let p = glow(Sh::Flame, at + v3(q as f32 * 0.03 - 0.015, 0.27, -0.12), 0.13, 0.30, [1.0, 0.50, 0.12], 1.0);
                v.fx.push(Prim { seed: (i as f32 * 0.37 + q as f32 * 0.4).fract(), glow: 1.0, ..p });
            }
        }
    }
    // Steam from the alleys, spray from the sea.
    for p in def.wall.iter().filter(|p| p.flag("steam")) {
        let x0 = (p.x + p.w * 0.5 - 8.0) * M;
        if !seen(x0, 1.5) {
            continue;
        }
        for i in 0..7 {
            let ph = (t * 0.011 + i as f32 / 7.0).fract();
            let x = x0 + (ph * 5.0 + i as f32).sin() * 0.12 * ph + ph * 0.2 * m.wind;
            let a = 0.42 * (1.0 - ph) * (ph * 6.0).min(1.0);
            let q = Prim::on(Sh::Puff, v3(x, 0.1 + ph * 1.7, -0.55), 0.14 + ph * 0.46, 0.12 + ph * 0.38, [0.80, 0.86, 0.96, a]);
            v.fx.push(Prim { life: ph * 0.6, seed: i as f32 * 0.14, ..q });
        }
    }
    if v.sea.is_some() && v.floor.kind != 3 && def.lift[1] <= 0.0 {
        for i in 0..4 {
            let per = 190.0 + i as f32 * 37.0;
            let c = (t / per + i as f32 * 0.31).floor();
            let ph = (t / per + i as f32 * 0.31).fract() * 3.4;
            let x = mid - 5.0 + hash2(c as i32, i, 3) * 10.0;
            if ph < 1.0 {
                let big = 0.8 + 0.6 * hash2(c as i32, i, 4);
                let q = Prim::on(Sh::Crest, v3(x, 0.76 + big * 0.80, WALL_Z - 0.62), 1.05 * big, 0.80 * big, [1.0; 4]);
                v.fx.push(Prim { life: ph, seed: hash2(c as i32, i, 5), ..q });
            }
        }
    }
    // Water from the storm drains.
    for p in def.wall.iter().filter(|p| p.kit == "tunnel" && p.flag("grate")) {
        let x = (p.x + p.w * 0.25) * M;
        if seen(x, 1.0) {
            v.fx.push(Prim { seed: 0.3, ..Prim::on(Sh::Fall, v3(x, 0.63, WALL_Z - 0.42), 0.24, 0.63, [1.0; 4]) });
            for k in 0..3 {
                let ph = (t * 0.045 + k as f32 / 3.0).fract();
                let q = Prim::on(Sh::Puff, v3(x + (k as f32 - 1.0) * 0.17 * (0.6 + ph), 0.06 + ph * 0.10, WALL_Z - 0.38), 0.10 + ph * 0.10, 0.08 + ph * 0.07, [0.86, 0.94, 1.0, 1.0]);
                v.fx.push(Prim { life: ph, seed: k as f32 * 0.3, ..q });
            }
        }
    }

    crate::peril::draw(&mut v, w, art, t, now);
    crate::wreck::draw(&mut v, w, art, now);
    for (i, f) in w.fires.iter().enumerate() {
        let k = (f.ttl as f32 / 24.0).min(1.0);
        let n = (f.r / 3.4) as i32;
        for j in 0..n {
            let a = j as f32 / n as f32 * 2.0 - 1.0;
            let row = (j * 7 % 5) as f32 * 0.5 - 1.0;
            let h = (0.20 + 0.16 * hash2(j, i as i32, 3)) * k;
            let at = world(f.x + a * f.r * 0.9, 0.0, f.z) + v3(0.0, h * 0.85, row * 0.12);
            v.fx.push(Prim { seed: (j as f32 * 0.37 + i as f32 * 0.21).fract(), glow: 0.9, ..glow(Sh::Flame, at, 0.13, h, [1.0, 0.48, 0.12], 1.0) });
        }
        v.fx.push(Prim { flat: true, ..glow(Sh::Halo, world(f.x, 0.0, f.z), f.r * M * 1.5, 0.35, [1.0, 0.42, 0.12], 0.5 * k) });
        v.lights.push(Light { at: world(f.x, 26.0, f.z + 6.0), r: 2.6, c: mul(linear([1.0, 0.55, 0.22]), (2.2 + 1.2 * noise2(t * 0.17, i as f32, 2)) * k), cone: 0.0 });
    }

    for a in w.actors.iter().filter(|a| a.id != 0 && a.st == St::Attack) {
        noose(&mut v, crew, w, a, t);
    }
    hose(&mut v, crew, w, t);

    // Props, pickups, missiles.
    for p in w.props.iter().chain(&w.things) {
        if p.gone || !seen(p.x * M, 0.6) {
            continue;
        }
        let d = w.data.items.get(&p.item);
        let geo = art.thing(d.map(|d| d.shape(p.hp)).unwrap_or(""));
        let big = d.is_some_and(|d| d.half[0] > 0.0);
        let mut pal = art.item_pal(&w.data, &p.item);
        let solid = d.is_some_and(|d| d.kind == "prop");
        let back = (1.0 - alpha) * if p.team == 9 && p.y <= 0.0 { 0.0 } else { 1.0 };
        let mut at = world(p.x - p.vx * back, p.y - p.vy * back, p.z);
        let mut rot = if big || w.run.winches.contains(&p.id) { M3::ID } else if solid { M3::rot_y(0.35 + (p.id as f32 * 1.7).sin() * 0.3) } else { M3::rot_y(0.25) };
        if p.spin != 0.0 {
            rot = M3::rot_z(p.spin.to_radians());
        }
        at.y += float(w, p.x, alpha, if p.team == 9 { 0.8 } else { 0.35 }, p.id, t) * (1.0 - (p.y / 20.0).clamp(0.0, 1.0)) * if solid { 0.0 } else { 1.0 };
        let fuse = d.map_or(0, |d| d.fuse);
        if fuse > 0 && p.team != 9 {
            at.y += 0.255;
        }
        if d.is_some_and(|d| d.reels) && p.team != 9 {
            if let Some(o) = w.find(p.owner) {
                // A rope from the thrower's hand, slack on the way out and
                // tight as a string with somebody on it.
                let o = &w.actors[o];
                let to = p.x >= o.x;
                let dir = if to { 1.0 } else { -1.0 };
                rot = if to { M3::ID } else { M3::rot_y(std::f32::consts::PI) };
                let d = d.unwrap();
                let hand = crew.acts.get(&o.id).map(|q| {
                    let g = &q.grip[1];
                    world(o.x, o.y, o.z) + v3(g[0][3] * o.face, g[1][3], g[2][3]) * w.data.tuning.stature
                }).unwrap_or(world(o.x, o.y + 70.0, o.z));
                let tight = p.hook != 0 && p.hook != haymaker_core::sim::BACK;
                if d.butt > 0.0 {
                    // A long one: its point is where the thing is, and the line
                    // is made fast to the head. Out it goes level; with somebody
                    // on it, it whips over and trails, shaft in the air, shivering.
                    let who = &w.kits[o.kit].id;
                    pal = art.own_pal(&w.data, who, &o.tint, &p.item);
                    let c = cord(w, o, &p.item);
                    let held = tight || p.load != 0;
                    let fists = crew.acts.get(&o.id).map(|q| {
                        let at = world(o.x, o.y, o.z);
                        [&q.sk.arm_r, &q.sk.arm_l].map(|a| at + v3(a.c.x * q.side, a.c.y, a.c.z) + v3(a.end.y.x * q.side, a.end.y.y, a.end.y.z) * (0.055 * q.sk.s))
                    });
                    let hum = if held { (-(p.age as f32) / 6.0).exp() } else { 0.0 };
                    if held {
                        let over = smoothstep(0.0, 7.0, p.age as f32 + alpha);
                        let lean = if p.pull { 0.5 } else if p.load != 0 { 2.75 } else { 2.45 } + 0.06 * (t * 0.35).sin() + 0.22 * hum * (t * 1.9).sin();
                        rot = rot.mul(&M3::rot_z(-lean * over));
                    }
                    let tip = at + v3(if held { dir * 0.07 } else { 0.0 }, 0.0, 0.03);
                    let end = if held { tip } else if p.hook == 0 { tip - rot.x * ((d.reach + d.butt) * M) } else { at - rot.x * (d.butt * M) };
                    if held || p.hook == 0 {
                        at = tip - rot.x * (d.reach * M);
                    }
                    // Through the back hand to the front one, whichever that is.
                    let [mut r, mut l] = fists.unwrap_or([hand; 2]);
                    if (r.x - l.x) * dir > 0.0 {
                        std::mem::swap(&mut r, &mut l);
                    }
                    line(&mut v, &[r, l], c, 0.0, 0.0, t);
                    line(&mut v, &[l, end], c, if held { 0.0 } else { 0.05 }, 0.07 * hum, t);
                } else {
                    rope(&mut v, hand, at, if tight { 0.01 } else { 0.10 }, t);
                }
            }
        }
        if big {
            crate::bonus::engine(p, d.unwrap(), t, &mut at, &mut rot, &mut v);
        } else if p.jolt > 0 {
            let k = p.jolt as f32 / 8.0;
            rot = M3::rot_z((p.jolt as f32 * 2.1).sin() * 0.16 * k).mul(&rot);
            at.x += (p.jolt as f32 * 2.7).sin() * 0.05 * k;
        }
        if let Some(d) = d {
            let slab = d.model == "hatch";
            if slab && !solid && p.team == 9 {
                // A door does not float. It lies where it fell, handle up.
                rot = M3::rot_y(0.35).mul(&M3::rot_x(-1.5708));
                at.y += 0.05;
                v.fx.push(Prim { flat: true, ..glow(Sh::Halo, v3(at.x, 0.0, at.z), 0.62, 0.42, [1.0, 0.86, 0.5], 0.20 + 0.06 * (t * 0.1).sin()) });
            } else if !solid && p.team == 9 {
                // Something worth having floats and turns.
                let food = d.kind != "weapon";
                at.y += if food { 0.16 } else { 0.08 } + (t * 0.06 + p.x).sin() * 0.045;
                rot = if food { M3::rot_y(t * 0.03 + p.x) } else { M3::rot_z(0.30).mul(&M3::rot_x(t * 0.02)) };
                let ph = (t + p.id as f32 * 13.0) % 50.0;
                if ph < 14.0 {
                    let k = (ph / 14.0 * std::f32::consts::PI).sin() * 0.17;
                    v.fx.push(Prim { glow: 0.8, ..glow(Sh::Star, at + v3(0.09, 0.22, 0.2), k, k, [1.0, 0.95, 0.7], 1.0) });
                }
                v.fx.push(Prim { flat: true, ..glow(Sh::Halo, v3(at.x, 0.0, at.z), 0.42, 0.30, [1.0, 0.86, 0.5], 0.20 + 0.06 * (t * 0.1).sin()) });
            }
            if let Some((c, r)) = &d.light {
                v.lights.push(Light { at: at + v3(0.0, 0.2, 0.08), r: *r * M * 1.8, c: mul(linear(hex(c)), 2.0), cone: 0.0 });
            }
        }
        let row = v.bones.rigid(&rot, V3::ZERO, 1.0);
        let mut b = Body::new(geo, pal, row, at);
        b.ink = 0.9;
        if p.jolt > 5 {
            b.tint = [1.0, 1.0, 1.0, 0.6];
        }
        if fuse > 0 && p.team != 9 {
            // It ticks, and it ticks faster.
            let left = fuse.saturating_sub(p.age) as f32;
            let k = (0.5 + 0.5 * (900.0 / (left + 34.0)).sin()).powi(2);
            b.glow = [2.2, 0.28, 0.12, k * clamp(1.4 - left / 150.0, 0.15, 0.95)];
            b.scale = 1.0 + 0.10 * k * clamp(1.2 - left / 90.0, 0.0, 1.0);
            b.ink = 1.1;
            v.fx.push(Prim { flat: true, ..Prim::on(Sh::Halo, v3(at.x, 0.0, at.z), 0.30, 0.18, [0.0, 0.0, 0.02, 0.6]) });
        }
        v.bodies.push(b);
    }
    if fx.bill.is_some() || !fx.road.is_empty() {
        // Paper faces, and sides in the one colour the stage has to spare.
        let side = m.page.get(4).cloned().unwrap_or_else(|| "#d3151c".into());
        // What is painted on the road has been driven over: chalk, and less of it.
        // Under a crowd it is only the road.
        let busy = w.run.phase == haymaker_core::stage::Phase::Fight && w.foes().filter(|f| f.alive()).count() > 2;
        let chalk = [false, true].map(|hot| {
            art.pal(&format!("road/{hot}/{busy}"), || {
                let face = if hot { "#d9cfb8" } else if busy { "#6c6f78" } else { "#a9a498" };
                haymaker_forge::color::Palette::build(|n| match n {
                    "top" | "accent" => Some(format!("{face} .0 .10")),
                    "ink" => Some("#0c0a12 .0".into()),
                    _ => None,
                })
            })
        });
        let pal = [false, true].map(|hot| {
            art.pal(&format!("bill/{side}/{hot}"), || {
                let (face, side) = if hot { (side.as_str(), "#efe2c6") } else { ("#efe2c6", side.as_str()) };
                haymaker_forge::color::Palette::build(|n| match n {
                    "top" => Some(format!("{face} .0 .36")),
                    "accent" => Some(format!("{side} .0 .2")),
                    "ink" => Some("#0c0a12 .0".into()),
                    _ => None,
                })
            })
        });
        let near = |x: f32| (x - (w.cam + 320.0) * M).abs() < 9.0;
        for (b, pal) in fx.bill.iter().map(|b| (b, pal)).chain(fx.road.iter().map(|b| (b, chalk))).filter(|(b, _)| b.x().is_none_or(near)) {
            b.draw(&mut v, pal, alpha, |c, pen| art.word(&c.to_string(), pen, 0.0, 2.2));
        }
    }
    for s in &fx.scraps {
        if v.bones.n > 70 {
            break;
        }
        let geo = art.thing(s.set);
        let pal = art.item_pal(&w.data, &s.pal);
        let r = M3::rot_z(s.rot).mul(&M3::rot_x(s.rot * 0.7 + 1.0)).mul(&M3::rot_y(s.rot * 0.4));
        let row = v.bones.rigid(&r, V3::ZERO, s.size);
        let mut b = Body::new(geo, pal, row, world(s.x, s.y + 1.5, s.z));
        b.fade = clamp((90.0 - s.t) / 24.0, 0.0, 1.0);
        b.ink = 0.8;
        v.bodies.push(b);
    }

    // What has been knocked off somebody's head.
    for s in &crew.shed {
        let kit = &w.kits[s.kit];
        let (at, turn) = s.at((s.t - 1.0 + alpha).max(0.0));
        if !seen(at.x, 1.0) {
            continue;
        }
        let who = art.who(&w.data, &kit.id);
        let pal = art.fighter_pal(&w.data, &kit.id, &s.tint, s.kin as usize);
        let r = M3::rot_z(turn);
        let pose: Vec<Mat> = s.pose.iter().map(|m| {
            let col = |c: usize| r.apply(v3(m[0][c], m[1][c], m[2][c]));
            let (x, y, z, t) = (col(0), col(1), col(2), r.apply(v3(m[0][3], m[1][3], m[2][3]) - s.mid));
            [[x.x, y.x, z.x, t.x], [x.y, y.y, z.y, t.y], [x.z, y.z, z.z, t.z]]
        }).collect();
        let row = v.bones.push(&pose, &pose);
        let mut b = who.body(s.kin as usize, pal, row, at);
        (b.geo, b.wear) = (b.wear, Geo::default());
        b.side = s.side;
        b.mood[3] = -1.0;
        b.fade = clamp((Shed::STAYS - s.t) / 40.0, 0.0, 1.0);
        v.bodies.push(b);
    }

    // The cast.
    let mut low = false;
    let (mut ma, mut mb) = (vec![], vec![]);
    for a in &w.actors {
        let Some(act) = crew.act(a.id) else { continue };
        let kit = &w.kits[a.kit];
        let mut at = act.old.lerp(act.at, alpha) + act.give[0].lerp(act.give[1], alpha);
        if matches!(a.st, St::Down | St::Dead) && a.y <= 0.5 {
            at.y += float(w, a.x, alpha, 0.75, a.id, t);
        }
        if a.gone || !seen(at.x, 1.2) {
            continue;
        }
        if a.st == St::Tinned {
            crate::peril::tinned(&mut v, w, art, a, at, alpha, act.side);
            continue;
        }
        // Down past the edge of the page there is a long way to go: they do not
        // leave it, they get smaller, turning over, until they are a dot.
        let sunk = if a.lost { crate::peril::sinking((-at.y).max(0.0)) } else { (0.0, 1.0) };
        if a.lost && at.y < 0.0 {
            at.y = -sunk.0;
        }
        let glass = a.st == St::Reel && a.end == GLASS;
        if glass {
            at = pasted(&mut v, at, a, if a.stop > 0 { a.t as f32 } else { a.t as f32 + alpha - 1.0 });
        }
        let who = art.who(&w.data, &kit.id);
        // How they have been treated so far: another drawing at half health,
        // and marks that stay until they have eaten something.
        let left = 1.0 - act.hurt;
        let now = art.shape(&kit.def, &kit.id, a.kin, left);
        if a.player.is_some() || a.boss {
            // Two players can be the same person in two colours.
            art.shown.insert(kit.id.clone(), now);
            art.shown.insert(format!("{}:{}", kit.id, a.tint), now);
        }
        let pal = art.fighter_pal(&w.data, &kit.id, &a.tint, now.guise);
        between(&act.p.was, &act.p.now, alpha, &mut ma, &mut mb);
        let lift = who.build(now.guise, [&mut ma, &mut mb]);
        let row = v.bones.push(&ma, &mb);
        if a.stop > 0 && a.jolt != 0.0 {
            at.x += if a.stop / 2 % 2 == 0 { a.jolt } else { -a.jolt } * M;
        }
        let mut b = who.body(now.guise, pal, row, at);
        b.hurt = now.hurt;
        b.side = act.side;
        let size = w.data.tuning.stature.clamp(0.6, 1.3);
        b.scale = sunk.1 * size;
        if sunk.1 < 1.0 {
            b.shadow = false;
        }
        b.lead = act.lead;
        b.halo = act.halo;
        b.ours = a.player.is_some();
        b.dusk = act.dusk * w.data.tuning.lurk.clamp(0.0, 1.0);
        b.frieze = act.frieze * w.data.tuning.frieze.clamp(0.0, 1.0);
        b.smear = [if matches!(a.st, St::Fly | St::Thrown | St::Down | St::Dead) { 0.30 } else { 0.85 }, a.id as f32];
        let e = act.p.pose.0;
        // Eyes shut now and then, at nobody's convenience.
        let blink = {
            let c = (t + a.id as f32 * 71.0) % (150.0 + (a.id % 5) as f32 * 37.0);
            if c < 7.0 { (c / 7.0 * std::f32::consts::PI).sin() } else { 0.0 }
        };
        // A pose says mouth, eyes, brow; the face is told eyes first.
        b.mood = [e[51].max(blink), e[50], e[52], 0.0];
        if now.hurt & PANTING != 0 && matches!(a.st, St::Idle | St::Walk | St::Enter) {
            b.mood[1] = b.mood[1].max(pant(t + a.id as f32 * 13.0));
        }
        let hue = trail_color(&kit.def);
        if let Some((_, c, _)) = &fx.plate {
            // Whoever is being hit is paper; everybody else is shadow.
            let c = linear(*c);
            // Whoever threw it keeps their own colours, and with a crowd about
            // whoever has nothing to do with it goes darker still.
            let many = w.foes().filter(|f| f.alive()).count() > 3;
            b.tint = if a.player.is_some() {
                [0.0; 4]
            } else if a.stop > 0 && a.st != St::Attack {
                [0.92, 0.85, 0.68, 1.0]
            } else if a.st == St::Attack && (a.stop > 0 || many) {
                [0.0; 4]
            } else {
                let k = if many { 0.55 } else { 1.0 };
                [c[0] * 0.55 * k, c[1] * 0.45 * k, c[2] * 0.45 * k, 1.0]
            };
        } else if a.flash > 2 && fx.flashy && fx.pale(a.id) {
            b.tint = [0.92, 0.85, 0.70, 0.9];
        }
        if a.tell > 0 {
            let k = 0.45 + 0.55 * (a.tell as f32 * 0.55).sin().abs();
            b.glow = [2.2, 0.28, 0.12, 0.85 * k];
            b.halo = b.halo.max(0.35 + 0.65 * k);
        } else if a.st == St::Attack && a.team == 1 && a.brace > 0.0 {
            // An ordinary blow on its way: one pale flash, gone before it lands.
            b.glow = [2.0, 1.7, 1.0, 0.9 * (1.0 - a.brace * 1.6).max(0.0)];
        }
        if a.st == St::Dead || a.st == St::Down && a.fade > 0.9 {
            b.fade = 1.0 - a.fade;
        } else if a.player.is_some() && a.inv > 24 && a.st != St::Attack {
            let k = 0.5 + 0.5 * (a.inv as f32 * 0.8).sin();
            b.glow = [1.2, 1.4, 1.8, 0.30 + 0.45 * k];
        }
        if a.player.is_some() {
            let c = linear(hue);
            let mut aura = |k: f32| {
                if b.glow[3] < k {
                    b.glow = [c[0] * 2.2, c[1] * 2.2, c[2] * 2.2, k];
                }
            };
            if a.meter >= 100.0 {
                aura(0.10 + 0.07 * (t * 0.10).sin());
            }
            if a.charge > 34 && a.charge < 900 {
                aura(0.45 + 0.35 * (t * 0.6).sin());
            }
            if w.hush > 0 && w.super_by == a.id {
                // Round them, never in them: on a page of black and white a glow
                // in the lines makes a photographic negative of a person.
                b.glow = [c[0] * 2.2, c[1] * 2.2, c[2] * 2.2, 0.24];
            }
            low |= a.hp > 0.0 && a.hp < a.max_hp * 0.25;
        }
        if fx.dark.out() && kit.def.look.blacks == "lamplit" && a.alive() {
            // With the lights out these are all there is of them, and they burn.
            let (k, s) = (&act.sk, act.sk.s * kit.def.look.build.head);
            for z in [-1.0f32, 1.0] {
                let way = k.rh.apply(v3(0.80, 0.0, 0.60 * z));
                if way.z < -0.10 {
                    continue;
                }
                let o = k.head + k.rh.apply(v3(0.085, 0.012, 0.036 * z) * s);
                let wide = 0.060 * (0.55 + 0.45 * way.z.max(0.0));
                let p = at + v3(o.x * b.side, o.y, o.z + 0.12);
                v.fx.push(Prim { rot: -0.20 * b.side * z, ..glow(Sh::Disc, p, wide, 0.024 * (1.0 - 0.8 * b.mood[0]), [1.0, 0.74, 0.07], 1.0) });
            }
        }
        let has = held(w, a);
        let it = has.clone().unwrap_or_else(|| w.wields(a).to_string());
        if !it.is_empty() {
            let d = w.data.items.get(&it);
            between(&act.grip[..1], &act.grip[1..], alpha, &mut ma, &mut mb);
            let g = ma[0];
            // Stuck in the floor a step behind them, point down, if both hands
            // are wanted for the rope.
            let stuck = kit.moves.get(a.mv).filter(|_| a.st == St::Attack).and_then(|m| m.throw.as_ref()).is_some_and(|t| t.plant[1] > 0.0 && a.ct >= t.plant[0] && a.ct < t.plant[1]);
            let hand = has.map(|_| if stuck { [rigid(&M3::rot_z(-1.42), v3(-0.44, d.map_or(0.0, |d| d.reach) * M * 0.93, -0.30), 1.0); 2] } else { [ma[0], mb[0]] });
            between(&act.pack[..1], &act.pack[1..], alpha, &mut ma, &mut mb);
            for mut q in art.carried(&w.data, &kit.id, &a.tint, &it, &mut v.bones, hand, [ma[0], mb[0]], paid(w, a), if kit.def.stats.guard > 0.0 { a.guard / kit.def.stats.guard } else { 0.0 }, at) {
                q.side = b.side;
                q.scale = b.scale;
                q.at.y += lift * b.scale;
                q.tint = b.tint;
                q.fade = b.fade;
                // As long as a person, and it whirls: smeared it would be a plank.
                q.smear = [if d.is_some_and(|d| d.butt > 0.0) { 0.22 } else { 0.9 }, 3.0];
                q.lead = b.lead;
                q.dusk = b.dusk;
                q.frieze = b.frieze;
                v.bodies.push(q);
            }
            if let Some(h) = d.filter(|_| hand.is_some()).and_then(|d| d.hangs.as_ref()) {
                between(&act.bob.mats[0], &act.bob.mats[1], alpha, &mut ma, &mut mb);
                let shut = fx.dark.out();
                for mut q in Bob::bodies(h, shut, art, &w.data, &mut v.bones, &ma, &mb, at + v3(0.0, lift * b.scale, 0.0)) {
                    (q.tint, q.fade, q.lead, q.ours) = (b.tint, b.fade, b.lead, b.ours);
                    v.bodies.push(q);
                }
                if let Some((c, r)) = w.data.items.get(&h.item).and_then(|d| d.light.as_ref()).filter(|_| !shut && !ma.is_empty()) {
                    let o = at + Bob::light(h, &ma[0]);
                    v.lights.push(Light { at: o + v3(0.0, 0.0, 0.25), r: *r * M * 1.9, c: mul(linear(hex(c)), 2.6 + 0.5 * noise2(t * 0.2, 3.0, 1)), cone: 0.0 });
                    v.fx.push(glow(Sh::Halo, o, 0.62, 0.62, hex(c), 0.42));
                    if let Some([x0, x1]) = w.beam(a, alpha) {
                        // What it lights is a wedge, from the glass to the ground.
                        let page = |p: V3| { let c = v.cam.project(p); [c[0] / W, 1.0 - c[1] / H] };
                        let foot = |x: f32| page(world(x, 0.0, def.depth * 0.5));
                        let (g, l, r) = (page(o), foot(x0), foot(x1));
                        (v.sweep, v.wedge) = ([l[0], r[0], 1.0], [g[0], g[1], l[1]]);
                    }
                }
            }
            for (i, l) in d.filter(|_| hand.is_some() && b.fade > 0.5).map_or(&[][..], |d| &d.alight).iter().enumerate() {
                alight(&mut v, &shift(&g, b.scale), b.side, at + v3(0.0, lift * b.scale, 0.0), l, i, t);
            }
            if let Some((c, r)) = d.filter(|_| hand.is_some()).and_then(|d| d.light.as_ref()) {
                let tip = at + v3((g[0][3] + g[0][0] * 0.55) * b.side, g[1][3] + g[1][0] * 0.55, g[2][3] + 0.1);
                let k = 2.4 + 1.2 * noise2(t * 0.5, 3.0, 1);
                v.lights.push(Light { at: tip, r: *r * M * 1.9, c: mul(linear(hex(c)), k), cone: 0.0 });
                v.fx.push(glow(Sh::Halo, tip, 0.34, 0.34, hex(c), 0.5));
            }
        }
        // Their own shadow is all they stand in: a blot under the feet, soft or
        // black, only ever cut through somebody's shoes.
        if glass {
            b.shadow = false;
        }
        v.bodies.push(b);
    }
    fx.draw(&mut v);
    if m.rain > 0.0 {
        fx.rain(&mut v, t, m.rain, m.wind);
    }
    if m.drift > 0.0 && fx.plate.is_none() {
        rush(&mut v, rode, m.drift, w.run.phase == Phase::Fight, w.pace_of_train());
        crate::peril::brakes(&mut v, w, t);
    }
    if def.sluice.is_some() {
        crate::peril::flood(&mut v, w, alpha, t);
    }
    if !w.run.rigs.is_empty() {
        crate::peril::hoists(&mut v, w, art, alpha, t);
    }
    if def.sling.is_some() {
        crate::peril::sling(&mut v, w, alpha, t);
    }
    if def.house.is_some() {
        crate::peril::bottles(&mut v, w, art, alpha, t);
    }
    // What stands in front of a fight gets down.
    let open = mix(crew.slab[1][2], crew.slab[0][2], alpha).clamp(0.0, 1.0);
    for s in v.sets.iter_mut().filter(|s| s.sinks > 0.0) {
        s.at.y -= s.sinks * smoothstep(0.0, 1.0, open);
    }
    // Nobody should lose their hero behind the scenery.
    if let Some(h) = w.actors.iter().find(|a| a.player.is_some() && a.alive()) {
        let p = v.cam.project(world(h.x, h.y + 60.0, h.z));
        v.cut = [p[0], p[1], 120.0];
        // Nor the man they just hit.
        let hurt = |f: &&Actor| f.id != 0 && f.team != h.team && (f.x - h.x).abs() < 260.0 && matches!(f.st, St::Hit | St::Fly | St::Stun | St::Held | St::Thrown);
        if let Some(f) = w.actors.iter().filter(hurt).min_by(|a, b| (a.x - h.x).abs().total_cmp(&(b.x - h.x).abs())) {
            let q = v.cam.project(world(f.x, f.y + 50.0, f.z));
            v.cut = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5, 120.0 + (p[0] - q[0]).abs() * 0.5];
        }
    }
    if w.hush > 0 {
        v.grey = 0.70;
        v.tint = [0.50, 0.52, 0.72];
    }
    if low {
        v.danger = 0.55 + 0.35 * (t * 0.12).sin();
    }
    let (s, o) = (crew.slab[0], crew.slab[1]);
    if s[2] > 0.0 && w.run.def.mood.slab > 0.0 {
        let k = mix(o[2], s[2], alpha);
        let q = v.cam.project(v3(mix(o[0], s[0], alpha), 0.0, w.depth() * 0.45 * DEPTH));
        // It opens like a shutter.
        let half = mix(o[1], s[1], alpha) * q[2] * (1.0 - (1.0 - k) * (1.0 - k));
        v.slab = [q[0] / W, 1.0 - q[1] / H, half / W, w.run.def.mood.slab.min(1.0) * if fx.flashy { 1.0 } else { 0.2 }];
        v.shape = haymaker_core::data::LIGHTS.iter().position(|l| *l == w.run.def.mood.light).unwrap_or(0) as f32;
    }
    fx.dark.light(m, &mut v, fx.flashy);
    if let Some((_, _, hot)) = w.follow_spot(alpha).filter(|_| w.run.def.house.is_some()) {
        // They lean in as it gets dark, and it is they who throw the bottles.
        let up = clamp((w.run.sea.night as f32 - 40.0) / 50.0, 0.0, 1.0);
        v.pit = [mix(-0.10, 0.052, up * up * (3.0 - 2.0 * up)), v.cam.at.x * 0.16, hot];
    }
    if v.stark[0] > 0.0 {
        // The hero whose page it is keeps the colour that is theirs, even a cold one.
        let who = w.find(w.super_by).map(|i| &w.actors[i]).filter(|a| a.team == 0).or_else(|| w.heroes().next());
        v.hot = who.map_or([0.0; 3], |a| linear(hex(&w.kits[a.kit].def.color)));
        v.tint = [1.0; 3];
        v.grey = 0.0;
    }
    v
}

/// Somebody knocked out of the street and into the page: where they are, and
/// what it does to the paper. They hit it, stick, and slide off the bottom.
fn pasted(v: &mut View, from: V3, a: &Actor, t: f32) -> V3 {
    let near = 8.0;
    let hit = SPLAT as f32;
    let k = clamp(t / hit, 0.0, 1.0);
    let s = (t - hit).max(0.0);
    let slip = 0.03 * s / 14.0 + ((s - 14.0).max(0.0) / 26.0).powi(2) * 2.1;
    let mid = v.cam.pane(a.face * 0.52, -0.02 - slip, near);
    let to = mid - v3(0.0, 0.95, 0.0);
    if s > 0.0 {
        // Cracks run out from the middle and stay where they are.
        let c = v.cam.pane(a.face * 0.52, 0.06, near + 0.35);
        let grow = (s / 3.0).min(1.0);
        let gone = 1.0 - clamp((s - 30.0) / 10.0, 0.0, 1.0);
        for i in 0..13 {
            let out = i as f32 * 0.483 + hash2(i, 3, 9) * 0.35;
            let mut p = c;
            for j in 0..4 {
                let l = (0.18 + 0.34 * hash2(i, j, 5)) * grow;
                let an = out + if (i + j) % 2 == 0 { 0.5 } else { -0.5 } * (0.25 + 0.6 * hash2(i, j, 7));
                let q = p + v3(an.cos(), an.sin(), 0.0) * l;
                for (w, c) in [(0.034, [0.01, 0.01, 0.015, gone]), (0.017, [0.95, 0.90, 0.78, gone])] {
                    let w = w * (1.0 - j as f32 * 0.24);
                    v.fx.push(Prim { rot: an, ..Prim::on(Sh::Box, p.lerp(q, 0.5), l * 0.52, w, c) });
                }
                p = q;
            }
        }
    }
    from.lerp(to, k) + v3(0.0, (k * std::f32::consts::PI).sin() * 0.7, 0.0)
}

/// A line between two points: ink outside, hemp inside, sagging.
fn rope(v: &mut View, a: V3, b: V3, sag: f32, t: f32) {
    let n = 14;
    let l = (b - a).len();
    let at = |i: i32| {
        let k = i as f32 / n as f32;
        a.lerp(b, k) + v3(0.0, -(k * (1.0 - k)) * 4.0 * sag * l + (k * 9.0 - t * 0.9).sin() * sag * 0.25 * (k * (1.0 - k) * 4.0), 0.04)
    };
    for (w, c) in [(0.024, [0.006, 0.005, 0.009, 1.0]), (0.012, [0.80, 0.70, 0.46, 1.0])] {
        for i in 0..n {
            let (p, q) = (at(i), at(i + 1));
            let d = q - p;
            let mut b = Prim::on(Sh::Box, p.lerp(q, 0.5), d.len() * 0.56, w, c);
            b.rot = d.y.atan2(d.x);
            v.fx.push(b);
        }
    }
}

/// Laid line, seen near to: two colours of twist, a hard edge, and as many
/// turns as it has length. `hum` shakes it like a string.
fn line(v: &mut View, pts: &[V3], c: [f32; 3], sag: f32, hum: f32, t: f32) {
    let c = linear(c);
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let l = (b - a).len();
        let n = ((l / 0.11) as i32).clamp(1, 60);
        let at = |i: i32| {
            let k = i as f32 / n as f32;
            let bow = k * (1.0 - k) * 4.0;
            a.lerp(b, k) + v3(0.0, -bow * sag * l + (k * 12.57).sin() * (t * 2.4).cos() * hum * bow, 0.05)
        };
        for (w, dark) in [(0.046, true), (0.029, false)] {
            for i in 0..n {
                let (p, q) = (at(i), at(i + 1));
                let d = q - p;
                let k = if i % 2 == 0 { 1.0 } else { 0.55 };
                let c = if dark { [0.006, 0.005, 0.009, 1.0] } else { [c[0] * k, c[1] * k, c[2] * k, 1.0] };
                let mut b = Prim::on(Sh::Box, p.lerp(q, 0.5) + v3(0.0, 0.0, if dark { 0.0 } else { 0.01 }), d.len() * 0.56, w, c);
                b.rot = d.y.atan2(d.x);
                v.fx.push(b);
            }
        }
    }
}

/// An air hose between two hats: slack it lies in the road in a loop, tight it
/// hums. Rubber, ink all round, a bead of air on its way along it.
fn hose(v: &mut View, crew: &Crew, w: &World, t: f32) {
    let Some(h) = &w.run.tether else { return };
    let end = |id: u32| {
        let a = &w.actors[w.find(id)?];
        let q = crew.acts.get(&id)?;
        let k = &q.sk;
        // The back of the hat, where the brass elbow is.
        let p = k.head + k.rh.apply(v3(-0.17, 0.10, 0.0) * k.s);
        Some((world(a.x, a.y, a.z) + v3(p.x * q.side, p.y, p.z), a.hp > 0.0))
    };
    let c = linear(hex(&h.def.color));
    let (a, b) = (end(h.ends[0]), end(h.ends[1]));
    let mut draw = |pts: &[V3], bead: f32| {
        let n = pts.len() - 1;
        for (r, dark) in [(0.058, true), (0.037, false)] {
            for i in 0..n {
                let (p, q) = (pts[i], pts[i + 1]);
                let d = q - p;
                let k = i as f32 / n as f32;
                let fat = 1.0 + 0.85 * (-((k - bead) * 13.0).powi(2)).exp();
                let rib = if i % 3 == 0 { 0.42 } else { 1.0 };
                let c = if dark { [0.006, 0.005, 0.009, 1.0] } else { [c[0] * rib, c[1] * rib, c[2] * rib, 1.0] };
                let mut s = Prim::on(Sh::Box, p.lerp(q, 0.5) + v3(0.0, 0.0, if dark { 0.05 } else { 0.06 }), d.len() * 0.60, r * fat, c);
                s.rot = d.y.atan2(d.x);
                v.fx.push(s);
            }
        }
    };
    match (a, b) {
        (Some((a, true)), Some((b, true))) => {
            let l = (b - a).len();
            let full = h.def.len * M;
            let loose = (full * full - l * l).max(0.0).sqrt() * 0.62 * (1.0 - h.taut);
            let hum = 0.07 * (-(h.hum as f32) / 9.0).exp() + if h.haul == Haul::Run { 0.018 } else { 0.0 };
            let pts: Vec<V3> = (0..=46).map(|i| {
                let k = i as f32 / 46.0;
                let bow = k * (1.0 - k) * 4.0;
                let mut p = a.lerp(b, k) + v3(0.0, -bow * loose + (k * 18.8).sin() * (t * 2.6).cos() * hum * bow, 0.0);
                if p.y < 0.05 {
                    // What the air has no room for lies in loops on the stones.
                    let deep = (0.05 - p.y).min(0.5);
                    p = v3(p.x + (k * 21.0).sin() * deep * 0.22, 0.05, p.z + (k * 17.0 + 1.0).cos() * deep * 0.34);
                }
                p
            }).collect();
            let bead = (t / 74.0).fract() * 1.3 - 0.15;
            draw(&pts, if (t / 74.0) as i32 % 2 == 0 { bead } else { 1.0 - bead });
        }
        (Some((p, true)), _) | (_, Some((p, true))) if h.cut > 0 => {
            // Let go at the other end: it thrashes, and then it hangs.
            let wild = (-(h.cut as f32) / 70.0).exp();
            let pts: Vec<V3> = (0..=22).map(|i| {
                let k = i as f32 / 22.0;
                let s = (k * 7.0 - t * 0.55).sin() * wild * k;
                let y = (p.y - k * (1.7 - 1.3 * wild) + s * 0.55 + wild * k * 0.5).max(0.05);
                v3(p.x + (k * 5.0 - t * 0.42).cos() * wild * k * 0.8 - 0.12 * k, y, p.z + 0.10 * k)
            }).collect();
            draw(&pts, -1.0);
        }
        _ => {}
    }
}

/// Whatever is thrown on a rope: from the fists to the one who is on it, and
/// round all of them if it is a net. Before that, the loop itself, out over
/// everybody's heads and down round them.
fn noose(v: &mut View, crew: &Crew, w: &World, a: &Actor, t: f32) {
    let kit = &w.kits[a.kit];
    let Some(th) = kit.moves.get(a.mv).filter(|_| a.st == St::Attack).and_then(|m| m.throw.as_ref()).filter(|t| t.rope) else { return };
    let Some(q) = crew.acts.get(&a.id) else { return };
    let c = cord(w, a, &kit.def.wields);
    let here = |a: &Actor, q: &Act, p: V3| world(a.x, a.y, a.z) + v3(p.x * q.side, p.y, p.z);
    let k = &q.sk;
    let [r, l] = [&k.arm_r, &k.arm_l].map(|f| here(a, q, f.c + f.end.y * (0.055 * k.s)));
    let ring = |v: &mut View, at: V3, rx: f32, ry: f32, rz: f32, tilt: f32, half: bool| {
        let n = if half { 9 } else { 26 };
        let p = |i: i32| {
            let u = if half { std::f32::consts::PI } else { std::f32::consts::TAU } * i as f32 / n as f32;
            at + v3(u.cos() * rx, u.cos() * tilt - if half { u.sin() * ry } else { 0.0 }, u.sin() * rz)
        };
        for i in 0..n {
            line(v, &[p(i), p(i + 1)], c, 0.0, 0.0, t);
        }
    };
    let on: Vec<(&Actor, &Act)> = w.actors.iter().filter(|o| o.st == St::Thrown && o.by == a.id).filter_map(|o| crew.acts.get(&o.id).map(|q| (o, q))).collect();
    let [net, far] = th.net;
    if far > 0.0 && a.ct < net {
        // Twice round over her head, wider each time, and down.
        let u = clamp((a.ct - net + 16.0) / 16.0, 0.0, 1.0);
        if u > 0.0 {
            let wide = far * M * (0.12 + 0.88 * u * u);
            let high = 2.5 - 1.5 * u * u * u;
            let at = world(a.x, 0.0, a.z) + v3((t * 0.5).cos() * 0.10 * (1.0 - u), high, 0.0);
            ring(v, at, wide, 0.0, wide * 0.34, (t * 0.5).sin() * 0.16 * (1.0 - u), false);
            line(v, &[r, l, at + v3(q.side * wide * 0.92, 0.0, wide * 0.13)], c, 0.03, 0.0, t);
        }
        return;
    }
    if on.is_empty() {
        return;
    }
    if far > 0.0 {
        let mid = on.iter().map(|(o, q)| here(o, q, q.sk.chest.lerp(q.sk.pelvis, 0.5))).collect::<Vec<_>>();
        let at = mid.iter().fold(V3::ZERO, |s, p| s + *p) * (1.0 / mid.len() as f32);
        let wide = mid.iter().map(|p| (p.x - at.x).abs()).fold(0.0, f32::max) + 0.34;
        let tall = mid.iter().map(|p| (p.y - at.y).abs()).fold(0.0, f32::max);
        for (dy, tilt) in [(0.18f32, 0.10f32), (0.02, -0.07), (-0.16, 0.05)] {
            ring(v, at + v3(0.0, dy * (1.0 + tall * 2.0), 0.42), wide * (1.0 - dy.abs() * 0.4), 0.10, 0.10, tilt, true);
        }
        // Up over their shoulder: a moon behind it, or nobody would see how
        // many are in there.
        let up = clamp((at.y - 1.35) / 0.8, 0.0, 1.0);
        if up > 0.0 {
            v.fx.push(Prim::on(Sh::Disc, at + v3(0.0, 0.0, -1.3), 1.55 * up, 1.55 * up, [c[0], c[1], c[2], 1.0]));
        }
        let near = at + v3(if r.x > at.x { wide } else { -wide } * 0.8, 0.10, 0.2);
        return line(v, &[r, l, near], c, 0.0, 0.02, t);
    }
    let (o, z) = on[0];
    if let Some(p) = part(&z.sk, &th.grip[0], 1.0) {
        let p = here(o, z, p);
        ring(v, p + v3(0.0, 0.0, 0.10), 0.10, 0.04, 0.02, 0.02, true);
        line(v, &[r, l, p], c, 0.0, 0.03, t);
    }
}

/// What colour somebody's line is: their own, if it is what they always carry.
fn cord(w: &World, a: &Actor, item: &str) -> Rgb {
    let f = &w.kits[a.kit].def;
    let own = f.tints.get(&a.tint).and_then(|t| t.get("accent")).or(f.look.palette.get("accent")).filter(|_| f.hero && f.wields == item);
    hex(own.or(w.data.items.get(item).and_then(|d| d.palette.get("accent"))).map_or("#ccb075", |c| c.as_str()))
}

/// The most the page moves sideways of its own accord in a tick, in metres.
const PAN: f32 = 0.055;
/// How far a hero is kept from the edge of the page, in metres.
const EDGE: f32 = 1.5;

/// Speed lines and signal gantries, seen from a moving train.
fn rush(v: &mut View, t: f32, drift: f32, busy: bool, pace: f32) {
    let mid = v.cam.at.x;
    for i in 0..16 {
        let sp = drift * M * (2.6 + hash2(i, 1, 4));
        let x = 9.0 - (t * sp + hash2(i, 2, 4) * 60.0) % (18.0 + 4.0 * hash2(i, 3, 4));
        let at = v3(mid + x, 0.6 + hash2(i, 4, 4) * 3.0, -1.6);
        v.fx.push(glow(Sh::Streak, at, 0.9 * pace, 0.010, [1.0, 0.82, 0.66], 0.22 * pace));
    }
    // A gantry whips past, but never between the reader and a fight.
    if busy {
        return;
    }
    let x = 12.0 - (t * drift * M * 6.5) % 130.0;
    for (dx, wd, a) in [(0.0, 0.13, 1.0), (0.26, 0.10, 0.45), (0.50, 0.07, 0.22), (0.95, 0.04, 0.9)] {
        v.fx.push(Prim::on(Sh::Box, v3(mid + x + dx, 2.0, 5.2), wd, 3.0, [0.02, 0.015, 0.03, a]));
    }
}

/// How far whatever lies on the ground is lifted by the water over it, `k` of
/// its depth, metres: it bobs.
fn float(w: &World, x: f32, alpha: f32, k: f32, id: u32, t: f32) -> f32 {
    let Some(s) = &w.run.def.sluice else { return 0.0 };
    let deep = w.water(x, alpha) * s.deep;
    if deep < 0.06 { 0.0 } else { deep * k + 0.022 * (t * 0.09 + id as f32 * 1.7).sin() }
}
