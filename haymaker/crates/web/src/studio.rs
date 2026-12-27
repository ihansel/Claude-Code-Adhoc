//! The portrait studio: people, words and charms filmed live on a little set
//! of their own, then laid on the page. Nothing here is a still.

use crate::art::*;
use crate::render::*;
use crate::view::holds;
use haymaker_core::data::{GameData, Strike};
use haymaker_core::kit::Kit;
use haymaker_forge::anim::*;
use haymaker_forge::color::{lerp3, Rgb};
use haymaker_forge::look::PANTING;
use haymaker_forge::math::*;
use std::collections::HashMap;

/// A window onto the studio, in texels of its film.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pic {
    pub uv: [f32; 4],
}

/// One set-up: a camera, a light, somebody or something in front of them.
pub struct Take {
    pub win: [i32; 4],
    pub v: View,
}

/// How somebody feels about being filmed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm = 0,
    Angry = 1,
    Hurt = 2,
    Laugh = 3,
    /// Set jaw, for a fight.
    Grim = 4,
    /// One brow up, and pleased about it.
    Smug = 5,
    Shock = 6,
    Sad = 7,
    /// Whatever clip was asked for, untouched.
    Act = 8,
}
impl Mood {
    pub fn named(s: &str) -> Mood {
        match s {
            "angry" => Mood::Angry,
            "hurt" => Mood::Hurt,
            "laugh" => Mood::Laugh,
            "smug" => Mood::Smug,
            "shock" => Mood::Shock,
            "sad" => Mood::Sad,
            "grim" => Mood::Grim,
            _ => Mood::Calm,
        }
    }
}

/// How far open a mouth is, `t` ticks into saying something, or `None` once it
/// is said: wide on the vowels, shut on m, b and p and at every stop. Those who
/// shout open it further.
pub fn lips(text: &str, t: f32) -> Option<f32> {
    let mut left = t;
    let all: Vec<char> = text.chars().collect();
    for (i, c) in all.iter().enumerate() {
        let long = match c {
            '.' | '!' | '?' => 11.0,
            ',' | ':' | ';' => 7.0,
            'a' | 'o' | 'A' | 'O' => 2.7,
            _ => 1.9,
        };
        if left < long {
            let loud = if c.is_uppercase() && all.get(i + 1).is_some_and(|n| n.is_uppercase()) { 1.3 } else { 1.0 };
            return Some(loud * match c.to_ascii_lowercase() {
                'a' => 0.95,
                'o' => 0.78,
                'e' => 0.62,
                'i' | 'u' => 0.45,
                'y' | 'r' | 'l' | 'h' => 0.32,
                'm' | 'b' | 'p' => 0.0,
                c if c.is_alphabetic() => 0.20,
                _ => 0.03,
            });
        }
        left -= long;
    }
    None
}
/// How long it takes to say.
pub fn breath(text: &str) -> f32 {
    let mut t = 0.0;
    while lips(text, t).is_some() {
        t += 1.0;
    }
    t
}

/// Where the camera stands for somebody.
#[derive(Clone, Copy, Debug)]
pub struct Framing {
    /// Metres from the bottom of the window to the top.
    pub tall: f32,
    /// How far above the middle of the head the picture is centred.
    pub up: f32,
    pub across: f32,
    pub yaw: f32,
    /// Which way they look: 1 to the right.
    pub side: f32,
}
impl Framing {
    /// Head and shoulders.
    pub fn face(side: f32) -> Framing {
        Framing { tall: 0.44, up: -0.035, across: 0.0, yaw: 0.38 * side, side }
    }
    /// From the belt up.
    pub fn bust(side: f32) -> Framing {
        Framing { tall: 0.80, up: -0.17, across: 0.0, yaw: 0.36 * side, side }
    }
    /// The same picture with this many more metres of it at the top.
    pub fn under(self, room: f32) -> Framing {
        Framing { tall: self.tall + room, up: self.up + room * 0.5, ..self }
    }
}

struct Star {
    p: Puppet,
    tracks: Vec<Track>,
    at: f32,
    key: u32,
    talk: f32,
    /// 1 for somebody laughing, -1 for somebody hurt.
    mirth: f32,
}

#[derive(Default)]
pub struct Studio {
    stars: HashMap<String, Star>,
    pub bones: Bones,
    pub takes: Vec<Take>,
    clock: f32,
    /// Texels to a page pixel.
    k: f32,
    x: i32,
    y: i32,
    tall: i32,
    pub high: i32,
}

/// Page pixels across one strip of film.
pub const STRIP: f32 = 720.0;

/// A mouth that cannot get enough air: open longer than it is shut.
pub fn pant(t: f32) -> f32 {
    0.16 + 0.42 * (0.5 + 0.5 * (t * 0.17).sin()).powf(0.7)
}

fn tone(c: Rgb, power: f32) -> Tone {
    let c = linear(c);
    let dir = |x: f32, y: f32, z: f32| {
        let v = v3(x, y, z).norm();
        [v.x, v.y, v.z]
    };
    Tone {
        key: mul([1.0, 0.92, 0.82], 1.15 * power),
        key_dir: dir(-0.42, 0.62, 0.66),
        sky_light: plus([0.26, 0.29, 0.40], mul(c, 0.10)),
        ground_light: plus([0.16, 0.13, 0.20], mul(c, 0.14)),
        rim: plus(mul(c, 2.6), [0.35, 0.40, 0.50]),
        rim_dir: dir(0.86, 0.30, -0.42),
        sat: 1.0,
        con: 1.0,
        exposure: 1.0,
        ..Tone::default()
    }
}

/// How many pixels a unit of a take gets when the screen gives it `k`.
pub fn share(k: f32) -> f32 {
    clamp(k, 0.75, 3.0)
}

impl Studio {
    pub fn begin(&mut self, clock: f32, k: f32) {
        self.takes.clear();
        self.bones.clear();
        self.clock = clock;
        self.k = share(k);
        (self.x, self.y, self.tall, self.high) = (0, 0, 0, 0);
    }
    pub fn clear(&mut self) {
        self.stars.clear();
    }
    pub fn wide(&self) -> i32 {
        (STRIP * self.k).ceil() as i32
    }
    fn window(&mut self, w: f32, h: f32) -> ([i32; 4], Pic) {
        let (pw, ph) = ((w * self.k).ceil() as i32, (h * self.k).ceil() as i32);
        if self.x + pw > self.wide() {
            self.x = 0;
            self.y += self.tall + 2;
            self.tall = 0;
        }
        let r = [self.x, self.y, pw, ph];
        self.x += pw + 2;
        self.tall = self.tall.max(ph);
        self.high = self.high.max(self.y + ph);
        (r, Pic { uv: [r[0] as f32, (r[1] + ph) as f32, pw as f32, -ph as f32] })
    }

    /// Films a fighter. `slot` tells apart two pictures of the same person.
    #[allow(clippy::too_many_arguments)]
    pub fn star(&mut self, art: &mut Art, g: &GameData, kits: &[Kit], who: &str, tint: &str, slot: &str, mood: Mood, clip: &str, talk: Option<f32>, light: Rgb, f: Framing, w: f32, h: f32) -> Pic {
        let Some(kit) = kits.iter().find(|k| k.id == who) else { return Pic::default() };
        let body = art.who(g, who);
        // In the middle of a story they bring their bruises; a still is of
        // somebody rested.
        let now = match art.shown.get(&format!("{who}:{tint}")).or(art.shown.get(who)) {
            Some(s) if !slot.starts_with("still") && art.trial.is_none() => *s,
            _ => art.shape(&g.fighters[who], who, 0, 1.0),
        };
        // At the last blow it shows, all of it at once.
        let fell = slot == "fell";
        let now = if fell { crate::art::Shape { hurt: g.fighters[who].look.marks(0.0), ..now } } else { now };
        let pal = art.fighter_pal(g, who, tint, now.guise);
        let key = format!("{who}/{slot}");
        let act = kit.clip(clip);
        let fresh = self.stars.get(&key).is_none_or(|s| s.key != body.key ^ act as u32 || self.clock - s.at > 120.0 || self.clock < s.at);
        if fresh {
            let rest = &kit.tracks[kit.clip(if kit.def.hero { "relax" } else { "idle" })];
            // A portrait sits stiller than a fighter does, or long hair would
            // swing in and out of the picture behind them.
            let mut calm = rest.clone();
            let n = calm.p.len() as f32;
            let mut mean = calm.p[0];
            for (i, m) in mean.0.iter_mut().enumerate() {
                *m = calm.p.iter().map(|p| p.0[i]).sum::<f32>() / n;
            }
            for p in &mut calm.p {
                p.0.iter_mut().zip(&mean.0).for_each(|(v, m)| *v = m + (*v - m) * 0.18);
            }
            let with = |head: [f32; 3], face: [f32; 3]| {
                let mut t = calm.clone();
                for p in &mut t.p {
                    for (i, v) in head.iter().enumerate() {
                        p.0[15 + i] = *v + p.0[15 + i] * 0.15;
                    }
                    p.0[50..53].copy_from_slice(&face);
                }
                t
            };
            // Mouth, eyes, brow, as poses have them. Three-quarters to the lens:
            // a profile hides half of what a face can say.
            let tracks = vec![
                with([42.0, 0.0, 0.0], [0.0, 0.0, 0.40]),
                with([40.0, 9.0, 0.0], [0.62, 0.0, 1.0]),
                with([30.0, 10.0, -13.0], [0.42, 0.85, 0.0]),
                with([42.0, -10.0, 5.0], [1.0, 0.80, 0.10]),
                with([34.0, 3.0, 0.0], [0.0, 0.05, 0.95]),
                with([48.0, -8.0, -9.0], [0.05, 0.38, 0.15]),
                with([38.0, -5.0, 3.0], [0.55, 0.0, 0.0]),
                with([28.0, 17.0, -8.0], [0.0, 0.45, 0.0]),
                kit.tracks[act].clone(),
            ];
            let old = self.stars.remove(&key).filter(|s| s.key ^ body.key == act as u32 && self.clock >= s.at);
            let p = old.map(|s| s.p).unwrap_or_else(|| Puppet::new(&body.bind));
            self.stars.insert(key.clone(), Star { p, tracks, at: self.clock - 1.0, key: body.key ^ act as u32, talk: 0.0, mirth: 0.0 });
        }
        let s = self.stars.get_mut(&key).unwrap();
        let n = ((self.clock - s.at) as i32).clamp(0, 4);
        for i in 0..n {
            let t = self.clock - (n - 1 - i) as f32;
            s.mirth += (match mood { Mood::Laugh => 1.0, Mood::Smug => 0.62, Mood::Hurt => -1.0, Mood::Sad => -0.45, _ => 0.0 } - s.mirth) * 0.20;
            s.talk += (talk.unwrap_or(s.p.pose.0[50]) - s.talk) * 0.55;
            s.p.step(&body.bind, &s.tracks, &Cue { clip: mood as usize, t, join: 9.0, face: 1.0, ground: true, ..Cue::default() });
        }
        if n > 0 {
            s.at = self.clock;
        }
        let e = s.p.pose.0;
        let blink = {
            let c = (self.clock + who.len() as f32 * 37.0) % 380.0 % 149.0;
            if c < 7.0 { (c / 7.0 * std::f32::consts::PI).sin() } else { 0.0 }
        };
        let head = s.p.skel.head;
        let row = self.bones.push(&s.p.now, &s.p.was);
        let back = holds(&s.p.skel)[1];
        let mut b = body.body(now.guise, pal, row, V3::ZERO);
        // The camera stands where it stands for all of them.
        b.scale = 1.0;
        b.hurt = now.hurt;
        b.side = f.side;
        (b.gaze[0], b.gaze[1]) = (f.side * 0.15, 0.0);
        b.mood = [e[51].max(blink), s.talk, e[52], s.mirth];
        if now.hurt & PANTING != 0 {
            b.mood[1] = b.mood[1].max(pant(self.clock));
        }
        b.ink = 1.35;
        // Whoever talks gets a closer lens than the page asked for: it is the
        // face that is speaking, not the shirt.
        let worn = &g.fighters[who];
        let f = f.under(worn.look.headroom(now.guise.checked_sub(1).and_then(|i| worn.kin.iter().chain(&worn.beaten).nth(i))));
        let f = if slot.starts_with("talk") { Framing { tall: f.tall * 0.74, up: f.up * 0.55, ..f } } else { f };
        // What stands up over a head belongs to the face.
        let crest = if f.tall > 0.46 { kit.def.crest } else { 0.0 };
        let f = Framing { tall: f.tall + crest, up: f.up + crest * 0.55, ..f };
        let dist = 6.0;
        let mut cam = Cam::new(v3((head.x + f.across) * f.side, head.y + f.up, head.z), dist);
        cam.yaw = f.yaw;
        cam.slope = 0.02;
        cam.roll = if fell { 0.24 * f.side } else { 0.0 };
        cam.zoom = 2.0 * dist / (crate::render::FOCAL * f.tall);
        let mut t = tone(light, 1.0);
        if f.side < 0.0 {
            t.rim_dir[0] = -t.rim_dir[0];
            t.key_dir[0] = -t.key_dir[0];
        }
        let sway = (self.clock * 0.02).sin() * 0.12;
        let lamp = Light { at: v3(cam.at.x + f.side * (0.75 + sway), head.y - 0.25, head.z + 0.8), r: 2.2, c: mul(linear(lerp3(light, [1.0; 3], 0.15)), 0.9), cone: 0.0 };
        let mut lights = vec![lamp];
        if worn.look.headroom(None) > 0.0 && now.guise == 0 {
            // In there it is dark, and a face has something to say.
            lights.push(Light { at: head * 1.0 + v3(f.side * 0.55 * 1.0, -0.12, 0.42), r: 1.1, c: [2.6, 2.2, 1.8], cone: 0.0 });
        }
        let (win, pic) = self.window(w, h);
        // A thing in the hand would only get between us and the face. What
        // is behind it may stay.
        let mut bodies = art.carried(g, who, tint, &kit.def.wields, &mut self.bones, None, [back; 2], 0.0, 1.0, V3::ZERO);
        bodies.iter_mut().for_each(|q| q.side = f.side);
        bodies.push(b);
        self.takes.push(Take { win, v: View { cam, tone: t, t: self.clock / 60.0, bodies, lights, ..View::default() } });
        pic
    }

    /// Films somebody going through a clip, tick by tick. `cam` is aimed from
    /// the ground they stand on, and `side` is the way they face.
    #[allow(clippy::too_many_arguments)]
    pub fn act(&mut self, art: &mut Art, g: &GameData, kits: &[Kit], who: &str, tint: &str, slot: &str, clip: &str, t: f32, cam: Cam, side: f32, light: Rgb, w: f32, h: f32) -> Pic {
        let Some(kit) = kits.iter().find(|k| k.id == who) else { return Pic::default() };
        let body = art.who(g, who);
        let now = art.shape(&g.fighters[who], who, 0, 1.0);
        let pal = art.fighter_pal(g, who, tint, now.guise);
        let (rest, act) = (kit.clip("relax"), kit.clip(clip));
        let key = format!("{who}/{slot}");
        // `at` is where in the clip they had got to.
        if self.stars.get(&key).is_none_or(|s| s.key != body.key ^ act as u32 || t < s.at || t - s.at > 90.0) {
            self.stars.insert(key.clone(), Star { p: Puppet::new(&body.bind), tracks: vec![], at: t.min(0.0) - 24.0, key: body.key ^ act as u32, talk: 0.0, mirth: 0.0 });
        }
        let s = self.stars.get_mut(&key).unwrap();
        while s.at < t {
            s.at += 1.0;
            let on = s.at >= 0.0;
            s.p.step(&body.bind, &kit.tracks, &Cue { clip: if on { act } else { rest }, t: if on { s.at } else { s.at + 200.0 }, join: 5.0, face: 1.0, ground: true, bearing: kit.bearing(now.guise), loose: (!on || kit.clips[act].looped) as i32 as f32, ..Cue::default() });
        }
        let row = self.bones.push(&s.p.now, &s.p.was);
        let e = s.p.pose.0;
        let [hand, back] = holds(&s.p.skel);
        let mut b = body.body(now.guise, pal, row, V3::ZERO);
        b.hurt = now.hurt;
        b.mood = [e[51], e[50], e[52], 0.0];
        (b.side, b.ink) = (side, 1.35);
        let mut bodies = art.carried(g, who, tint, &kit.def.wields, &mut self.bones, Some([hand; 2]), [back; 2], 0.0, 1.0, V3::ZERO);
        bodies.iter_mut().for_each(|q| q.side = side);
        bodies.push(b);
        let (win, pic) = self.window(w, h);
        self.takes.push(Take { win, v: View { cam, tone: tone(light, 1.0), t: self.clock / 60.0, bodies, ..View::default() } });
        pic
    }

    /// Somebody in the middle of a blow, from right in front of it: whatever they
    /// strike with comes out of the page, and behind it there is a face.
    #[allow(clippy::too_many_arguments)]
    pub fn blow(&mut self, art: &mut Art, g: &GameData, kits: &[Kit], who: &str, tint: &str, d: &Strike, side: f32, creep: f32, light: Rgb, w: f32, h: f32) -> Pic {
        let Some(kit) = kits.iter().find(|k| k.id == who) else { return Pic::default() };
        let body = art.who(g, who);
        let now = art.shown.get(&format!("{who}:{tint}")).or(art.shown.get(who)).copied().unwrap_or_else(|| art.shape(&g.fighters[who], who, 0, 1.0));
        let pal = art.fighter_pal(g, who, tint, now.guise);
        let (act, t) = (kit.clip(&d.clip), d.t);
        let key = format!("{who}/blow{}", d.clip);
        if self.stars.get(&key).is_none_or(|s| s.key != body.key ^ act as u32 ^ t.to_bits() || t < s.at) {
            // Whoever draws it turns the face to the reader, whatever it was
            // looking at.
            let mut tracks = kit.tracks.to_vec();
            for p in &mut tracks[act].p {
                p.0[15] = d.turn;
                p.0[16] = p.0[16] * 0.4 - 4.0;
                p.0[17] *= 0.4;
            }
            self.stars.insert(key.clone(), Star { p: Puppet::new(&body.bind), tracks, at: (t.floor() - 40.0).max(-1.0), key: body.key ^ act as u32 ^ t.to_bits(), talk: 0.0, mirth: 0.0 });
        }
        let s = self.stars.get_mut(&key).unwrap();
        while s.at < t {
            s.at += 1.0;
            s.p.step(&body.bind, &s.tracks, &Cue { clip: act, t: s.at, join: 5.0, face: 1.0, ground: true, bearing: kit.bearing(now.guise), ..Cue::default() });
        }
        let row = self.bones.push(&s.p.now, &s.p.was);
        let k = &s.p.skel;
        let [hand, back] = holds(k);
        let mut b = body.body(now.guise, pal, row, V3::ZERO);
        b.hurt = now.hurt;
        // Teeth, a brow, and the eyes on whoever is getting it.
        b.mood = [0.0, 0.9, 1.0, 0.0];
        (b.side, b.ink) = (side, 1.35);
        let mut bodies = art.carried(g, who, tint, &kit.def.wields, &mut self.bones, Some([hand; 2]), [back; 2], 0.0, 1.0, V3::ZERO);
        bodies.iter_mut().for_each(|q| q.side = side);
        bodies.push(b);
        // At arm's length nobody's fist is smaller than their head.
        let mut cam = Cam::new(v3((k.head.x + d.at[0]) * side, k.head.y + d.at[1], k.head.z), d.dist);
        (cam.yaw, cam.pitch, cam.slope, cam.near) = (d.yaw * side, d.pitch, 0.0, 0.25);
        cam.roll = -0.08 * side;
        cam.zoom = 2.0 * d.dist / (crate::render::FOCAL * d.tall * creep);
        let mut tn = tone(light, 1.0);
        if side < 0.0 {
            tn.rim_dir[0] = -tn.rim_dir[0];
            tn.key_dir[0] = -tn.key_dir[0];
        }
        let (win, pic) = self.window(w, h);
        self.takes.push(Take { win, v: View { cam, tone: tn, t: self.clock / 60.0, bodies, ..View::default() } });
        pic
    }

    /// A second camera on the street itself: the same people in the same pose
    /// as in `v`, seen from wherever `cam` stands.
    #[allow(clippy::too_many_arguments)]
    pub fn close(&mut self, v: &View, pick: impl Fn(&Body) -> bool, cam: Cam, light: Rgb, side: f32, w: f32, h: f32) -> Pic {
        let mut bodies = vec![];
        for b in v.bodies.iter().filter(|b| pick(b)) {
            let mut q = b.clone();
            q.row = self.bones.copy(&v.bones, b.row);
            q.ink = 1.35;
            // From here everybody stands where they stand.
            q.lead = 0.0;
            (q.tint, q.glow, q.fade) = ([0.0; 4], [0.0; 4], 1.0);
            bodies.push(q);
        }
        let mut t = tone(light, 1.0);
        if side < 0.0 {
            t.rim_dir[0] = -t.rim_dir[0];
            t.key_dir[0] = -t.key_dir[0];
        }
        // Whoever takes the picture brings the lamps along, or a face seen from
        // round the corner would be in the dark.
        let far = cam.yaw - cam.yaw.clamp(-0.45, 0.45);
        if far != 0.0 {
            let r = M3::rot_y(far);
            for d in [&mut t.key_dir, &mut t.rim_dir] {
                let v = r.apply(v3(d[0], d[1], d[2]));
                *d = [v.x, v.y, v.z];
            }
        }
        let (win, pic) = self.window(w, h);
        self.takes.push(Take { win, v: View { cam, tone: t, t: self.clock / 60.0, bodies, ..View::default() } });
        pic
    }

    /// Films a thing or a word: `tall` is how many metres fill the window.
    #[allow(clippy::too_many_arguments)]
    pub fn thing(&mut self, geo: crate::gl::Geo, pal: f32, rot: &M3, at: V3, tall: f32, light: Rgb, lamps: Vec<Light>, flash: f32, w: f32, h: f32) -> Pic {
        let row = self.bones.rigid(rot, V3::ZERO, 1.0);
        let mut b = Body::new(geo, pal, row, V3::ZERO);
        b.ink = 1.3;
        b.tint = [1.0, 1.0, 1.0, flash];
        let dist = 7.0 * tall.max(0.6);
        let mut cam = Cam::new(at, dist);
        cam.slope = 0.03;
        cam.zoom = 2.0 * dist / (crate::render::FOCAL * tall);
        let (win, pic) = self.window(w, h);
        self.takes.push(Take { win, v: View { cam, tone: tone(light, 0.9), t: self.clock / 60.0, bodies: vec![b], lights: lamps, ..View::default() } });
        pic
    }

    /// Films a clip as a strip: the join from idle, the move, and the way
    /// back. Returns each frame's window and its tick.
    #[allow(clippy::too_many_arguments)]
    pub fn strip(&mut self, art: &mut Art, g: &GameData, kits: &[Kit], who: &str, tint: &str, clip: &str, from: i32, step: i32, n: usize, light: Rgb, w: f32, h: f32) -> Vec<(Pic, i32)> {
        let Some(kit) = kits.iter().find(|k| k.id == who) else { return vec![] };
        let body = art.who(g, who);
        let now = art.shape(&g.fighters[who], who, 0, 1.0);
        let pal = art.fighter_pal(g, who, tint, now.guise);
        let (idle, act) = (kit.clip("idle"), kit.clip(clip));
        let info = &kit.clips[act];
        let speed = kit.moves.iter().find(|m| m.clip == clip).map(|m| m.speed).unwrap_or(1.0);
        let end = if info.looped { i32::MAX } else { (info.total as f32 / speed) as i32 };
        let mut p = Puppet::new(&body.bind);
        let (own, mut had) = (kit.def.wields.clone(), holds(&p.skel));
        let (hung, mut bob) = (g.items.get(&own).and_then(|d| d.hangs.clone()), crate::bob::Bob::default());
        let mut out = vec![];
        let last = from + step * (n as i32 - 1);
        for t in -20..=last {
            let on = t >= 0 && t < end;
            let cue = Cue { clip: if on { act } else { idle }, t: if on { t as f32 * speed } else { (t + 20) as f32 }, join: if on { 3.0 } else { 9.0 }, face: 1.0, ground: true, spin: if on { t as f32 * 14.0 } else { 0.0 }, bearing: kit.bearing(now.guise), loose: (!on || info.looped) as i32 as f32, ..Cue::default() };
            p.step(&body.bind, &kit.tracks, &cue);
            let (was, now_at) = (had, holds(&p.skel));
            had = now_at;
            if let Some(h) = &hung {
                bob.step(h, &now_at[0], V3::ZERO, 1.0, false);
            }
            if t < from || (t - from) % step != 0 {
                continue;
            }
            let row = self.bones.push(&p.now, &p.was);
            let mut b = body.body(now.guise, pal, row, V3::ZERO);
            b.hurt = now.hurt;
            let e = p.pose.0;
            b.mood = [e[51], e[50], e[52], 0.0];
            b.smear = [0.8, 1.0];
            let tall = 3.05 * g.fighters[who].look.build.height / 1.82;
            let mut cam = Cam::new(v3(0.36, tall * 0.42, 0.0), 16.0);
            cam.slope = 0.2;
            cam.zoom = 2.0 * 16.0 / (crate::render::FOCAL * tall);
            let (win, pic) = self.window(w, h);
            let mut bodies = art.carried(g, who, tint, &own, &mut self.bones, Some([now_at[0], was[0]]), [now_at[1], was[1]], 0.0, 1.0, V3::ZERO);
            if let Some(h) = &hung {
                bodies.extend(crate::bob::Bob::bodies(h, false, art, g, &mut self.bones, &bob.mats[1], &bob.mats[0], V3::ZERO));
            }
            bodies.push(b);
            self.takes.push(Take { win, v: View { cam, tone: tone(light, 1.0), t: self.clock / 60.0, bodies, ..View::default() } });
            out.push((pic, t));
        }
        out
    }

    /// One frame of one clip, filmed from wherever `f` says. `up` counts from
    /// the ground in body heights when `f.tall` shows the whole figure.
    #[allow(clippy::too_many_arguments)]
    pub fn figure(&mut self, art: &mut Art, g: &GameData, kits: &[Kit], who: &str, tint: &str, clip: &str, t: i32, item: &str, light: Rgb, f: Framing, close: bool, w: f32, h: f32) -> Pic {
        let Some(kit) = kits.iter().find(|k| k.id == who) else { return Pic::default() };
        let body = art.who(g, who);
        let now = art.shape(&g.fighters[who], who, 0, 1.0);
        let pal = art.fighter_pal(g, who, tint, now.guise);
        let (idle, act) = (kit.clip("idle"), kit.clip(clip));
        let mut p = Puppet::new(&body.bind);
        let it = if kit.def.wields.is_empty() { item } else { &kit.def.wields };
        let (hung, mut bob) = (g.items.get(it).and_then(|d| d.hangs.clone()), crate::bob::Bob::default());
        for i in -20..=t {
            let on = i >= 0;
            p.step(&body.bind, &kit.tracks, &Cue { clip: if on { act } else { idle }, t: if on { i as f32 } else { (i + 20) as f32 }, join: 3.0, face: 1.0, ground: true, bearing: kit.bearing(now.guise), loose: (!on || kit.clips[act].looped) as i32 as f32, ..Cue::default() });
            if let Some(h) = &hung {
                bob.step(h, &holds(&p.skel)[0], V3::ZERO, f.side, false);
            }
        }
        let row = self.bones.push(&p.now, &p.now);
        let mut b = body.body(now.guise, pal, row, V3::ZERO);
        b.hurt = now.hurt;
        let e = p.pose.0;
        b.mood = [e[51], e[50], e[52], 0.0];
        b.side = f.side;
        let mut at = if close { p.skel.head } else { v3(0.0, g.fighters[who].look.build.height * 0.5, 0.0) } + v3(f.across, f.up, 0.0);
        at.x *= f.side;
        let mut cam = Cam::new(at, 7.0);
        cam.slope = 0.0;
        cam.yaw = f.yaw;
        cam.zoom = 2.0 * 7.0 / (crate::render::FOCAL * f.tall);
        let (win, pic) = self.window(w, h);
        let [hand, back] = holds(&p.skel);
        let mut bodies = art.carried(g, who, tint, it, &mut self.bones, Some([hand; 2]), [back; 2], 0.0, 1.0, V3::ZERO);
        bodies.iter_mut().for_each(|q| q.side = f.side);
        if let Some(h) = &hung {
            bodies.extend(crate::bob::Bob::bodies(h, false, art, g, &mut self.bones, &bob.mats[1], &bob.mats[1], V3::ZERO));
        }
        bodies.push(b);
        self.takes.push(Take { win, v: View { cam, tone: tone(light, 1.0), t: self.clock / 60.0, bodies, ..View::default() } });
        pic
    }
}
