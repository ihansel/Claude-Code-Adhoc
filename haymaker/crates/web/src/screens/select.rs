//! Who goes. One panel each, and whoever is picked hits the glass.

use super::*;
use std::rc::Rc;

pub const SCREEN: Screen = Screen { name: "select", tick, draw, ..BLANK };

pub fn enter(a: &mut App, two: bool, train: bool) {
    a.picture(house::scene("select"));
    a.scr = Scr::Select { cur: [0, 1], lock: [0; 2], two, train };
    a.moved = [a.clock; 2];
    a.music(house::song("select"));
}
fn tick(a: &mut App, press: [u16; 2], _: u16) {
    a.live(false);
    a.select_tick(press);
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    let Scr::Select { cur, lock, two, train } = a.scr else { return };
    a.d_select(cur, lock, two, train, v, out);
    bare(v);
}

/// Where the i-th of n stands on the select screen.
pub fn spot(i: usize, n: usize) -> f32 {
    let m = if n > 4 { 80.0 } else { 130.0 };
    if n < 2 { 320.0 } else { m + (640.0 - 2.0 * m) * i as f32 / (n - 1) as f32 }
}

/// Where the one who is picked has got to: the tick of their clip, how close the
/// lens has come, and how long ago the glass was hit, first and by the button.
struct Beat {
    ct: Option<f32>,
    lens: f32,
    hit: [f32; 2],
}
impl Beat {
    /// Colour runs into them first; then the blow, which stops where it lands.
    const FROM: f32 = 26.0;
    const STAY: f32 = 30.0;
    fn of(age: f32, locked: f32, at: f32) -> Beat {
        let land = Beat::FROM + at;
        let first = age - land;
        if locked >= 0.0 {
            // Straight at it, and there it stays.
            let hit = locked - 9.0;
            return Beat { ct: Some((at + hit).min(at)), lens: ease(clamp(locked / 9.0, 0.0, 1.0)), hit: [if first > locked { first } else { hit }, hit] };
        }
        let ct = if first < 0.0 { at + first } else { at + (first - Beat::STAY).max(0.0) };
        let lens = if first < 0.0 { ease(clamp((first + 12.0) / 12.0, 0.0, 1.0)) } else { 1.0 - ease(clamp((first - Beat::STAY) / 16.0, 0.0, 1.0)) };
        Beat { ct: (age > Beat::FROM).then_some(ct), lens, hit: [first, -1.0] }
    }
}

impl App {
    fn select_tick(&mut self, press: [u16; 2]) {
        let Scr::Select { cur, lock, two, train } = &mut self.scr else { return };
        let mut blip = false;
        let n = self.data.fighters.values().filter(|f| f.hero).count().max(1);
        let players = 1 + *two as usize;
        let mut back = false;
        for p in 0..players {
            // One pad can drive both picks, one after the other.
            let mut b = press[p];
            if p == 1 && lock[0] > 0 && self.t > lock[0] as f32 + 8.0 {
                b |= press[0];
            }
            if lock[p] == 0 {
                if step(&mut cur[p], n, b & btn::LEFT != 0, b & btn::RIGHT != 0) {
                    blip = true;
                    self.moved[p] = self.clock;
                }
                if b & OK != 0 && b & btn::ESC == 0 && self.t > 14.0 {
                    if p == 1 && cur[1] == cur[0] && lock[0] > 0 {
                        step(&mut cur[1], n, false, true);
                    }
                    lock[p] = self.t.max(1.0) as u32;
                }
            }
            back |= b & (btn::SPECIAL | btn::DODGE | btn::ESC) != 0;
        }
        let (cur, lock, two, train) = (*cur, *lock, *two, *train);
        if lock.contains(&(self.t.max(1.0) as u32)) {
            self.sfx("pick");
        }
        if back {
            if lock == [0, 0] {
                self.go(Go::Title);
            } else if self.wipe.is_none() {
                self.scr = Scr::Select { cur, lock: [0; 2], two, train };
            }
        }
        let ready = lock[0] > 0 && (!two || lock[1] > 0);
        if ready && self.t > lock[0].max(lock[1]) as f32 + 58.0 && self.wipe.is_none() {
            let ids = self.hero_ids();
            let h = |i: usize, tint: &str| Hero { e: haymaker_core::stage::Entry { fighter: ids[i].clone(), tint: tint.into(), lives: 3, meter: 30.0, ..Default::default() }, ..Hero::default() };
            self.camp = Camp { heroes: vec![h(cur[0], "")], credits: 0, kept: !train && !self.long, pal: self.pal, ..Camp::default() };
            if two {
                self.camp.heroes.push(h(cur[1], if cur[1] == cur[0] { "p2" } else { "" }));
            }
            let start = self.data.story.start.clone();
            if self.long && !train {
                self.midnight(self.clock as u32);
                self.go(Go::Cover(Box::new(Go::Night)));
                self.select_cast(cur, lock, two);
                return;
            }
            self.go(if train { Go::Train(self.data.story.nodes.iter().find(|n| n.kind == "stage").map(|n| n.stage.clone()).unwrap_or_default()) } else { Go::Cover(Box::new(Go::Node(start))) });
        }
        self.select_cast(cur, lock, two);
        if blip {
            self.sfx("blip");
        }
    }

    /// The heroes warm up while you make up your mind.
    fn select_cast(&mut self, cur: [usize; 2], lock: [u32; 2], two: bool) {
        self.wide.resize(self.world.actors.len(), 0.0);
        for (i, w) in self.wide.iter_mut().enumerate() {
            let on = (cur[0] == i || two && cur[1] == i) as i32 as f32;
            *w += (on - *w) * 0.2;
        }
        for (i, a) in self.world.actors.iter_mut().enumerate() {
            let kit = &self.kits[a.kit];
            let mine = cur[0] == i || two && cur[1] == i;
            let l = if cur[0] == i { lock[0] } else if two && cur[1] == i { lock[1] } else { 0 };
            // The chosen one hits the glass; the rest of the time they wait.
            let (want, t) = match (mine, self.data.story.picks.get(&kit.id).cloned().unwrap_or_default()) {
                (true, p) => {
                    let who = if cur[0] == i { 0 } else { 1 };
                    let beat = Beat::of(self.clock - self.moved[who], if l > 0 { self.t - l as f32 } else { -1.0 }, p.at);
                    if beat.hit.iter().any(|h| (0.0..1.0).contains(h)) {
                        self.snd.play(&p.sfx, 0.9, 0.0);
                    }
                    match (beat.ct, kit.clip(&p.clip)) {
                        (Some(t), c) if t < kit.clips[c].total as f32 => (p.clip, Some(t)),
                        _ => ("relax".to_string(), None),
                    }
                }
                _ => ("relax".to_string(), None),
            };
            let c = kit.clip(&want);
            if a.clip != c {
                a.clip = c;
                a.ct = 0.0;
            }
            if let Some(t) = t {
                a.ct = t;
            }
            if let Some(lamp) = Rc::make_mut(&mut self.world.run.def).lamps.get_mut(i) {
                lamp.power += (if mine { 1.7 } else { 0.22 } - lamp.power) * 0.14;
            }
        }
    }
    /// The line-up: a tall panel for each. Whoever is chosen gets the room and
    /// the colour, and may step out of it; the rest wait in black ink.
    fn d_select(&mut self, cur: [usize; 2], lock: [u32; 2], two: bool, train: bool, v: &View, out: &mut Vec<Page>) {
        let ids = self.hero_ids();
        let mut u = Ui::new(&self.ty);
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        let ask = say(if train { "WHO IS TRAINING?" } else if self.long { "WHO STAYS UP?" } else if self.pal && lock[0] > 0 { "AND WHO GOES ALONG?" } else { "WHO GOES?" });
        let aw = self.ty.width(Face::Head, ask) * 1.15 + 64.0;
        u.fill(Fin::Brush, -14.0, 7.0, aw * ease((self.t / 12.0).min(1.0)), 31.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
        u.scaled(Face::Head, 16.0, 28.6, ask, Al::L, WHITE.alpha((self.t / 12.0).min(1.0)), 1.15);

        const LEAN: f32 = 0.13;
        const GAP: f32 = 9.0;
        let (y, h) = (46.0, 236.0);
        let n = ids.len().min(self.world.actors.len());
        let grow = |g: f32| 1.0 + 0.95 * g;
        let wide: Vec<f32> = (0..n).map(|i| self.wide.get(i).copied().unwrap_or(0.0)).collect();
        let room = W - 30.0 - h * LEAN - GAP * (n.max(1) - 1) as f32;
        let sum: f32 = wide.iter().map(|g| grow(*g)).sum::<f32>().max(1.0);
        let mut x = 15.0;
        let mut at: Vec<(usize, f32, f32)> = vec![];
        for (i, g) in wide.iter().enumerate() {
            let w = room * grow(*g) / sum;
            at.push((i, x, w));
            x += w + GAP;
        }
        let mut glass: Vec<Prim> = vec![];
        let mut ready = vec![];
        // The one stepping out is drawn over the others.
        at.sort_by(|a, b| wide[a.0].total_cmp(&wide[b.0]));
        for (i, x, w) in at {
            let g = wide[i];
            let d = &self.data.fighters[&ids[i]];
            let c = trail_color(d);
            let id = self.world.actors[i].id;
            let Some(p) = self.crew.act(id).map(|a| a.at) else { continue };
            let face = self.head(v, id).unwrap_or(p + v3(0.0, d.look.build.height - 0.2, 0.0));
            let who = if cur[0] == i { 0 } else { 1 };
            let on = cur[0] == i || two && cur[1] == i;
            let pick = self.data.story.picks.get(&ids[i]).cloned().unwrap_or_default();
            let beat = if on { Beat::of(self.clock - self.moved[who], if lock[who] > 0 { self.t - lock[who] as f32 } else { -1.0 }, pick.at) } else { Beat { ct: None, lens: 0.0, hit: [-1.0; 2] } };
            // The whole panel takes it.
            let since = beat.hit.into_iter().filter(|h| *h >= 0.0).fold(99.0, f32::min);
            let jolt = (1.0 - since / 9.0).max(0.0) * 0.5 * self.opts.shake as f32 * if since as i32 % 4 < 2 { 1.0 } else { -1.0 };
            let (x, y) = (x + jolt, y + jolt.abs() * 0.5);
            panel(&mut u, x, y, w, h, lerp3([0.045, 0.040, 0.058], c, g), LEAN, 0.0);
            u.fill(Fin::Dots, x, y, w, h, al4(lerp3(c, INK, 0.42), 0.9 * g), al4(c, 0.0), LEAN, 8.0);
            u.fill(Fin::Speed, x, y, w, h, al4(INK, g), [0.0, 0.0, 0.0, 0.7 * g], LEAN, 30.0);
            let k = beat.lens;
            // They all look at us from as close as this; the one who is picked
            // comes closer, and the lens goes round to meet them.
            let see = mix(0.92, pick.lens[2], k);
            let mut cam = Cam::new(face - v3(0.02, 0.17, 0.0), mix(6.0, pick.lens[1], k));
            (cam.yaw, cam.slope, cam.near) = (mix(0.30, pick.lens[0] * std::f32::consts::PI / 180.0, k), mix(-0.02, 0.0, k), 0.25);
            cam.at = cam.at + (cam.turn().x * pick.aim[0] + v3(0.0, pick.aim[1] + 0.17, 0.0)) * k;
            cam.zoom = 2.0 * cam.dist / (FOCAL * see);
            let (fw, fh) = (w + h * LEAN, h);
            let pic = self.studio.close(v, move |b: &Body| b.shadow && (b.at - p).len() < 0.22, cam, lerp3([1.0, 0.96, 0.88], c, 0.5), 1.0, fw, fh);
            // The light goes round with the lens, or the face would be left in the dark.
            if let Some(t) = self.studio.takes.last_mut() {
                let turn = M3::rot_y((cam.yaw - 0.30) * 0.8);
                for d in [&mut t.v.tone.key_dir, &mut t.v.tone.rim_dir] {
                    let q = turn.apply(v3(d[0], d[1], d[2]));
                    *d = [q.x, q.y, q.z];
                }
            }
            u.pic_in(&pic, x, y, w, h, LEAN, [1.0; 3], 1.0, [0.0; 4]);
            u.inked(1.0 - clamp(g * 1.05, 0.0, 1.0));
            // What the blow has done to the glass; the second one goes further.
            for (n, hit) in beat.hit.into_iter().enumerate().filter(|b| b.1 >= 0.0) {
                let [px, py, size] = pick.on;
                let at = [x + px * w + (1.0 - py) * h * LEAN, y + py * h];
                let inside = |p: [f32; 2]| p[1] > y + 1.0 && p[1] < y + h - 1.0 && p[0] > x + (y + h - p[1]) * LEAN + 1.0 && p[0] < x + w + (y + h - p[1]) * LEAN - 1.0;
                crack(&mut glass, at, size * (1.0 + 0.5 * n as f32), i as u32 * 7 + n as u32 + 1, hit, inside);
            }
            if g < 0.6 {
                u.text(Face::Head, x + h * LEAN + 5.0, y + 19.0, &d.name, Al::L, ink(PAPER).alpha(1.0 - g / 0.6));
            }
            for p in (0..1 + two as usize).filter(|p| cur[*p] == i) {
                if two {
                    let tx = x + h * LEAN + 6.0 + if cur[0] == cur[1] { 30.0 * p as f32 } else { 0.0 };
                    u.rect(tx, y + 6.0, 26.0, 14.0, INK, 1.0);
                    u.text(Face::Small, tx + 13.0, y + 16.4, ["1P", if self.pal { "+1" } else { "2P" }][p], Al::C, WHITE);
                }
                if lock[p] > 0 {
                    ready.push((x + w * 0.5 + 6.0, y + h - 12.0, ((self.t - lock[p] as f32 - 9.0) / 7.0).clamp(0.0, 1.0)));
                }
            }
        }
        out.push(Page::Flat(std::mem::take(&mut u.q)));
        out.push(Page::Fx(glass));
        for (x, y, k) in ready.into_iter().filter(|r| r.2 > 0.0) {
            u.scaled(Face::Big, x, y, say("READY!"), Al::C, GOLD.alpha(k), 1.25 + 2.2 * (1.0 - ease(k)));
        }
        // What there is to say about them, on the bare paper.
        let dark = ink(INK).bare();
        for p in 0..1 + two as usize {
            let d = &self.data.fighters[&ids[cur[p]]];
            let c = trail_color(d);
            let k = ease(((self.clock - self.moved[p]) / 9.0).clamp(0.0, 1.0));
            let (px, py) = (14.0 + 312.0 * p as f32, 290.0);
            let z = if two { 1.15 } else { 1.6 };
            let nw = self.ty.width(Face::Big, &d.name) * z;
            let tag = if p == 1 && cur[0] == cur[1] { lerp3(c, INK, 0.35) } else { c };
            u.fill(Fin::Brush, px - 12.0, py + 1.0, (nw + 40.0) * k, if two { 29.0 } else { 38.0 }, al4(tag, 1.0), al4(tag, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, px + 4.0 + (1.0 - k) * 14.0, py + if two { 24.5 } else { 31.0 }, &d.name, Al::L, WHITE, z);
            let (sx, sy) = if two { (px + 208.0, py + 9.0) } else { (W - 132.0, py + 14.0) };
            if two {
                u.text(Face::Small, px + 4.0, py + 45.0, &d.title, Al::L, dark);
            } else {
                u.text(Face::Head, px + 6.0, py + 59.5, &d.title, Al::L, dark);
                let bx = (px + nw + 44.0).max(196.0);
                for (i, l) in self.ty.wrap(Face::Small, &d.bio, sx - bx - 18.0).iter().take(4).enumerate() {
                    u.text(Face::Small, bx, py + 14.0 + i as f32 * 13.0, l, Al::L, dark.alpha(k));
                }
            }
            for (i, (n, v)) in [(say("POWER"), d.power), (say("SPEED"), d.speed), (say("REACH"), d.reach)].iter().enumerate() {
                let y = sy + i as f32 * 14.0;
                u.text(Face::Small, sx, y, n, Al::L, dark);
                for b in 0..5 {
                    let on = b < *v as i32 && (b as f32) < k * 5.0;
                    let bx = sx + 45.0 + b as f32 * if two { 10.0 } else { 14.0 };
                    u.grad(bx, y - 7.4, if two { 8.0 } else { 12.0 }, 8.0, INK, INK, if on { 1.0 } else { 0.16 }, 0.3);
                }
            }
        }
        out.push(Page::Flat(u.q));
    }
}

/// A pane of glass, `t` ticks after something hit it: cracks run out from
/// there, and rings of them tie those together.
fn crack(out: &mut Vec<Prim>, at: [f32; 2], r: f32, seed: u32, t: f32, inside: impl Fn([f32; 2]) -> bool) {
    use haymaker_forge::math::hash2;
    const WAYS: i32 = 11;
    let grow = clamp((t + 1.0) / 4.0, 0.0, 1.0);
    let mut line = |a: [f32; 2], b: [f32; 2], w: f32| {
        if !inside(a) || !inside(b) {
            return;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        for (o, w, c) in [(0.0, w, [INK[0], INK[1], INK[2], 1.0]), (0.3 * w, w * 0.45, [1.0, 0.98, 0.92, 1.0])] {
            out.push(Prim { rot: -dy.atan2(dx), ..Prim::new(Sh::Box, (a[0] + b[0]) * 0.5 - o, (a[1] + b[1]) * 0.5 - o, dx.hypot(dy) * 0.5 + w * 0.4, w, c) });
        }
    };
    let mut ring: Vec<Vec<[f32; 2]>> = vec![];
    for i in 0..WAYS {
        let way = (i as f32 + 0.7 * hash2(i, 1, seed)) / WAYS as f32 * std::f32::consts::TAU;
        let far = r * (0.62 + 0.75 * hash2(i, 2, seed)) * grow;
        let mut p = at;
        let mut on = vec![];
        for j in 0..5 {
            let k = (j + 1) as f32 / 5.0;
            let a = way + (hash2(i * 5 + j, 3, seed) - 0.5) * 0.36;
            let q = [at[0] + a.cos() * far * k, at[1] + a.sin() * far * k];
            line(p, q, 2.3 * (1.0 - k).powf(1.3) + 0.45);
            on.push(q);
            p = q;
        }
        ring.push(on);
    }
    for (j, most) in [(0usize, 1.0), (1, 0.75), (2, 0.4)] {
        for i in 0..WAYS as usize {
            if hash2(i as i32, 4 + j as i32, seed) < most {
                line(ring[i][j], ring[(i + 1) % WAYS as usize][j], 0.9);
            }
        }
    }
    // Powder where it landed, and for a moment a flash.
    let big = if t < 5.0 { 0.8 } else { 0.15 };
    out.push(Prim { seed: seed as f32 * 0.17, ..Prim::new(Sh::Star, at[0], at[1], r * big, r * big, [1.0, 0.98, 0.90, 1.0]) });
}
