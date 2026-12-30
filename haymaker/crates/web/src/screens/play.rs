//! A fight: what the buttons do to it, and everything drawn over it.

use super::*;
use haymaker_core::stage::{Entry, Phase};

pub const SCREEN: Screen = Screen { name: "play", tick, view, draw, ..BLANK };

fn tick(a: &mut App, press: [u16; 2], _: u16) {
    if let Scr::Play(m) = a.scr {
        a.play_tick(m, press);
    }
}
fn view(a: &mut App, v: &mut View) {
    v.cam.at.x += a.lean[0];
    v.cam.at.y += a.lean[1];
    v.cam.zoom *= 1.0 + a.lean[2];
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    if let Scr::Play(m) = a.scr {
        a.d_play(m, v, out);
    }
}

impl App {
    fn play_tick(&mut self, mode: Mode, press: [u16; 2]) {
        if mode == Mode::Demo {
            if press[0] | press[1] != 0 || self.t > 60.0 * 48.0 || self.world.run.over {
                self.go(Go::Title);
            }
            let i = [0, 1].map(|p| self.bots.get_mut(p).map(|b| b.play(&self.world, p)).unwrap_or_default());
            self.dlg = None;
            self.world.paused = false;
            self.world_tick(i);
            return;
        }
        if self.dlg.is_some() {
            self.dialog_tick(press[0] | press[1]);
            self.crew.step(&self.world, &mut self.art, &mut self.fx, true);
            self.fx.step(self.world.run.def.mood.storm);
            // A name waits until its owner has said what they came to say.
            if self.hud.cards.is_empty() {
                self.hud.tick();
            }
            return;
        }
        if press[0] & btn::START != 0 && self.wipe.is_none() {
            self.menu = Menu::Pause(0);
            self.sfx("pause");
            env::music_level(0.0, 1.0);
            return;
        }
        // A second player can walk in at any time, or take over from nobody.
        if self.camp.pal && press[1] & btn::START != 0 {
            self.camp.pal = false;
            self.sfx("start");
            return;
        }
        if press[1] & btn::START != 0 && self.camp.heroes.len() == 1 && self.world.run.phase != Phase::Done {
            let ids = self.hero_ids();
            let taken = self.camp.heroes[0].e.fighter.clone();
            let id = ids.iter().find(|i| **i != taken).cloned().unwrap_or(taken);
            let e = Entry { fighter: id.clone(), lives: 3, meter: 50.0, ..Entry::default() };
            self.camp.heroes.push(Hero { e: e.clone(), ..Hero::default() });
            self.art.who(&self.data, &id);
            self.world.add_hero(1, &e, true);
            self.sfx("start");
        } else if press[1] & btn::START != 0 && self.camp.heroes.len() == 2 {
            self.menu = Menu::Pause(0);
            self.sfx("pause");
            return;
        }
        if !self.bots.is_empty() {
            let i = [0, 1].map(|p| self.bots.get_mut(p).map(|b| b.play(&self.world, p)).unwrap_or_default());
            self.world_tick(i);
            self.after(mode);
            return;
        }
        let mut i = [0, 1].map(|p| {
            self.due[p] |= press[p];
            Input { held: self.held[p] | self.due[p], pressed: self.due[p] }
        });
        if i.iter().any(|b| b.held != 0) {
            self.pacing = None;
        }
        if self.camp.pal {
            i[1] = self.mate.play(&self.world, 1);
        }
        if let Some((run, t)) = &mut self.pacing {
            // Two taps and hold is a run.
            let (there, n) = (*t / 110 % 2 == 0, *t % 110);
            let held = if n > 96 || *run && (3..6).contains(&n) { 0 } else if there { btn::RIGHT } else { btn::LEFT };
            i[0] = Input { held, pressed: if n == 0 || *run && n == 6 { held } else { 0 } };
            *t += 1;
        }
        self.world_tick(i);
        if mode == Mode::Train {
            for a in &mut self.world.actors {
                if a.team == 0 {
                    a.hp = a.max_hp;
                    a.green = 0.0;
                    if a.meter < 100.0 {
                        a.meter = (a.meter + 0.5).min(100.0);
                    }
                }
            }
            if self.world.foes().filter(|f| f.hp > 0.0).count() == 0 && self.world.tick % 60 == 0 {
                self.dummy();
            }
        }
        self.after(mode);
    }
    fn after(&mut self, mode: Mode) {
        if self.world.run.phase == Phase::Done && mode == Mode::Story && self.wipe.is_none() {
            self.keep();
            let to = self.onward(&Go::Stage(String::new()));
            if to == Go::Tally {
                self.bind();
            }
            self.go(to);
        } else if self.world.run.phase == Phase::Done && mode == Mode::Lab {
            let id = self.stage_id.clone();
            self.start_stage(&id, Mode::Lab, self.clock as u32);
        }
    }
    pub fn dummy(&mut self) {
        let x = self.world.cam;
        self.world.run.left = x;
        let id = self.world.spawn(&Spawn { who: self.extra(), from: "wait".into(), x: 400.0, z: 60.0, hp: 6.0, ..Spawn::default() });
        if let Some(i) = self.world.find(id) {
            self.world.actors[i].face = -1.0;
        }
    }
    pub fn scene_start(&mut self, s: &str) {
        let lead = self.camp.heroes.first().map(|h| h.e.fighter.clone()).unwrap_or_else(|| self.lead());
        let story = &self.data.story;
        let lines: Vec<Line> = story
            .scenes
            .get(s)
            .into_iter()
            .flatten()
            .map(|l| {
                let mut l = l.clone();
                if l.who == "lead" {
                    l.who = lead.clone();
                    if let Some(k) = l.text.strip_prefix('@') {
                        // A newcomer borrows the words of whoever they are based on.
                        let kin = self.data.fighters.get(&lead).and_then(|f| f.base.clone()).unwrap_or_default();
                        l.text = [&lead, &kin].iter().find_map(|w| story.lead_lines.get(*w)).or(story.lead_lines.values().next()).and_then(|m| m.get(k)).cloned().unwrap_or_default();
                    }
                }
                l
            })
            .filter(|l| !l.text.is_empty())
            .collect();
        for l in &lines {
            if self.data.fighters.contains_key(&l.who) {
                self.art.who(&self.data, &l.who);
            }
        }
        if lines.is_empty() {
            self.world.paused = false;
        } else {
            self.dlg = Some(Dialog { lines, i: 0, shown: 0.0, t: 0.0 });
        }
    }
    /// While people talk the lens goes to whoever has the word, as far as they
    /// are in the street, and comes back afterwards.
    pub(crate) fn listen(&mut self) {
        let mut to = [0.0; 3];
        if let Some(d) = &self.dlg {
            let l = &d.lines[d.i];
            let who = self.world.actors.iter().find(|a| !a.gone && self.world.kits[a.kit].id == l.who && a.x > self.world.cam - 60.0 && a.x < self.world.cam + 700.0);
            to = self.lean;
            to[2] = 0.22;
            if let Some(a) = who {
                let mut cam = self.crew.cam(&self.world, 1.0);
                // Whoever they say it to belongs in the picture, and so do both
                // their hats.
                let hero = self.world.heroes().filter(|h| h.alive() && (h.x - a.x).abs() < 330.0).min_by(|p, q| (p.x - a.x).abs().total_cmp(&(q.x - a.x).abs()));
                let tall = |a: &haymaker_core::sim::Actor| self.world.kits[a.kit].tall * 1.08;
                let head = tall(a).max(hero.map_or(0.0, tall));
                let fits = 226.0 / (head * crate::render::M * cam.project(crate::render::world(a.x, 0.0, a.z))[2]);
                to[2] = (fits - 1.0).clamp(-0.18, 0.22);
                cam.zoom *= 1.0 + to[2];
                let q = cam.project(crate::render::world(a.x, 0.0, a.z));
                let (mut x, y): (f32, f32) = (if l.side == "right" { 290.0 } else { 376.0 }, 262.0);
                if let Some(h) = hero {
                    let o = cam.project(crate::render::world(h.x, 0.0, h.z))[0] - q[0];
                    x = if l.side == "right" { x.max(74.0 - o).min(420.0) } else { x.min(566.0 - o).max(220.0) };
                }
                // Never past an end of the street.
                let (lo, hi) = (320.0 / q[2] - cam.at.x, self.world.run.def.length * crate::render::M - 320.0 / q[2] - cam.at.x);
                to[0] = ((q[0] - x) / q[2]).clamp(-2.4, 2.4).min(hi).max(lo);
                to[1] = ((y - q[1]) / q[2]).clamp(-0.6, 0.6);
            }
        }
        for (v, t) in self.lean.iter_mut().zip(to) {
            *v = if (t - *v).abs() < 0.002 { t } else { *v + (t - *v) * 0.14 };
        }
    }
    fn dialog_tick(&mut self, any: u16) {
        self.listen();
        let Some(d) = &mut self.dlg else { return };
        d.t += 1.0;
        let l = &d.lines[d.i];
        let n = l.text.chars().count() as f32;
        let hit = any & (btn::HIT | btn::JUMP | btn::START) != 0;
        // A sound for every mouth that opens.
        let open = |t: f32| crate::studio::lips(&l.text, t - 6.0).is_some_and(|k| k > 0.4);
        if open(d.t) && !open(d.t - 1.0) {
            let v = self.data.fighters.get(&l.who).map(|f| f.voice).unwrap_or(0.0);
            self.snd.voice(if v > 0.0 { v } else { 1.0 });
        }
        if d.shown < n {
            d.shown += 0.75;
            if hit && d.t > 6.0 {
                d.shown = n;
            }
        } else if hit {
            d.i += 1;
            d.shown = 0.0;
            d.t = 0.0;
            self.snd.play("tick", 0.8, 0.0);
            if d.i >= d.lines.len() {
                self.dlg = None;
                self.world.paused = false;
            }
        }
        if any & btn::SUPER != 0 {
            self.dlg = None;
            self.world.paused = false;
        }
    }
    /// What is painted on the road for newcomers, with the keys they have.
    pub(crate) fn teach(&mut self) {
        let def = &self.world.run.def;
        if def.lessons.is_empty() || self.camp.long.is_some() || matches!(self.scr, Scr::Play(Mode::Demo)) {
            return;
        }
        // Not under the name of the place: one thing to read at a time.
        if self.hud.cards.iter().any(|c| matches!(c.kind, CardKind::Stage(..)) && c.t < 150.0) {
            return;
        }
        let pages: Vec<usize> = if self.people() > 1 { vec![1, 2] } else if self.hands == 1 { vec![3] } else if self.hands == 2 { vec![] } else { vec![0] };
        let keys: Vec<Vec<String>> = pages.iter().filter_map(|p| self.keys.get(*p).cloned()).collect();
        if self.fx.road.is_empty() && self.fx.road_keys.is_empty() || self.fx.road_keys != keys && self.world.tick < 400 {
            const ACTS: [&str; 5] = ["hit", "jump", "special", "dodge", "super"];
            self.fx.road = def.lessons.iter().map(|l| {
                let k: Vec<String> = match ACTS.iter().position(|a| *a == l.deed) {
                    Some(i) => keys.iter().filter_map(|k| k.get(4 + i)).map(|k| k.split(" / ").next().unwrap_or("").to_string()).collect(),
                    None => vec![],
                };
                crate::bill::Bill::paint(&l.deed, &k, &l.say, l.x * crate::render::M, l.z * crate::render::DEPTH)
            }).collect();
            self.fx.road_keys = keys;
            if self.fx.road_keys.is_empty() {
                self.fx.road_keys.push(vec![]);
            }
        }
        let mut road = std::mem::take(&mut self.fx.road);
        for b in &mut road {
            for (s, k, x) in b.step(&self.world, &mut self.fx) {
                self.snd.play(s, k, clamp((x - self.world.cam) / W * 2.0 - 1.0, -0.8, 0.8));
            }
        }
        road.retain(|b| !b.over());
        self.fx.road = road;
    }
    fn d_play(&mut self, m: Mode, v: &View, pages: &mut Vec<Page>) {
        let solo = self.camp.heroes.len() < 2;
        if self.dlg.is_none() {
            self.hud.heads = self.world.actors.iter().filter_map(|a| self.crew.head(a.id).map(|h| (a.id, h))).collect();
            self.hud.draw(&self.world, &v.cam, &mut self.art, &mut self.studio, &self.ty, self.clock, solo, m == Mode::Story, pages, &self.fx);
            self.d_bonus(pages);
        }
        if self.hud.last.is_none() && self.hud.cutin <= 0.0 && self.dlg.is_none() {
            self.d_inset(v, pages);
        }
        self.d_last(v, pages);
        if let Some((who, all)) = self.hud.proofs.clone() {
            // Drawings for the last page, side by side, to choose from.
            let mut u = Ui::new(&self.ty);
            u.rect(0.0, 0.0, W, H, [0.9, 0.5, 0.25], 1.0);
            for (i, d) in all.iter().enumerate() {
                let pic = self.studio.blow(&mut self.art, &self.data, &self.kits, &who, "", d, 1.0, 1.0, [1.0, 0.8, 0.6], 158.0, 220.0);
                u.pic(&pic, (i % 4) as f32 * 160.0, (i / 4) as f32 * 180.0 - 20.0, 158.0, 220.0, [1.0; 3], 1.0, [0.0; 4]);
            }
            pages.push(Page::Flat(u.q));
        }
        self.d_dialog(pages);
        let mut u = Ui::new(&self.ty);
        if self.boxes {
            self.d_zones(&v.cam, &mut u);
        }
        if m == Mode::Demo && (self.clock / 30.0) as i32 % 3 != 2 {
            u.scaled(Face::Big, W / 2.0, 120.0, say("PRESS START"), Al::C, GOLD, 1.3);
            u.text(Face::Small, W / 2.0, 136.0, say("DEMONSTRATION"), Al::C, WHITE);
        }
        if m == Mode::Train {
            u.text(Face::Small, W - 12.0, 15.0, say("TRAINING     START: MOVE LIST"), Al::R, DIM);
            self.d_inputs(&mut u);
        }
        pages.push(Page::Flat(u.q));
    }
    /// The last panel: the blow that ends a fight tears the page into strips.
    /// Whoever threw it, whoever took it, and between them the street in
    /// black and white. Then everything lets go at once.
    fn d_last(&mut self, v: &View, pages: &mut Vec<Page>) {
        let Some(l) = self.hud.last else { return };
        let (Some(a), Some(b)) = (self.world.find(l.by), self.world.find(l.who)) else { return };
        let (a, b) = (&self.world.actors[a], &self.world.actors[b]);
        let (Some(ha), Some(hb)) = (self.head(v, a.id), self.head(v, b.id)) else { return };
        let hue = view::trail_color(&self.world.kits[a.kit].def);
        let star = (self.world.kits[a.kit].id.clone(), a.tint.clone());
        let fell = (self.world.kits[b.kit].id.clone(), b.tint.clone());
        let page = self.world.run.def.mood.page.clone();
        let spot = page.get(4).map(|c| hex(c)).unwrap_or(BLOOD);
        let dir = if hb.x >= ha.x { 1.0 } else { -1.0 };
        let out = ease(((l.t - l.long()) / 8.0).clamp(0.0, 1.0));
        let lean = 0.20;
        let mut u = Ui::new(&self.ty);
        // Struck from the left, read from the left.
        let strips = [(hue, 3.0, -1.0, -dir), (spot, 7.0, 1.0, dir)];
        for (i, (field, from, way, place)) in strips.into_iter().enumerate() {
            let k = ease(((l.t - from) / 5.0).clamp(0.0, 1.0));
            if k <= 0.0 {
                continue;
            }
            // Both run off the page; the street shows between them.
            let (w, h) = (208.0, H + 24.0);
            let x = if place < 0.0 { -38.0 } else { W + 38.0 - w - h * lean };
            let y = -12.0 + way * (1.0 - k) * (H + 40.0) - way * out * (H + 60.0) + (1.0 - (l.t - from - 5.0) / 6.0).clamp(0.0, 1.0) * k.floor() * way * 5.0;
            // A gutter of bare paper, an ink rule, a flat field with speed in it.
            for (g, c) in [(9.0, PAPER), (2.4, INK)] {
                u.grad(x - g, y, w + g * 2.0, h, c, c, 1.0, lean);
            }
            let c4 = |c: Rgb, a: f32| [c[0], c[1], c[2], a];
            u.fill(Fin::Plain, x, y, w, h, c4(field, 1.0), c4(lerp3(field, INK, 0.30), 1.0), lean, 0.0);
            u.fill(Fin::Dots, x, y, w, h, c4(lerp3(field, INK, 0.45), 0.9), c4(field, 0.0), lean, 9.0);
            u.fill(Fin::Speed, x, y, w, h, c4(INK, 1.0), [if dir > 0.0 { 0.0 } else { 1.0 }, 0.0, 0.0, 0.85], lean, 34.0);
            let (fw, fh) = (w + h * lean, h);
            let drawn = &self.data.fighters[&star.0].last;
            let pic = if i == 0 && !drawn.is_empty() {
                // The blow itself, and whoever is behind it.
                let d = drawn[l.n % drawn.len()].clone();
                self.studio.blow(&mut self.art, &self.data, &self.kits, &star.0, &star.1, &d, dir, 1.0 - 0.002 * l.t, field, fw, fh)
            } else if i == 0 {
                // From the street nobody sees more of whoever threw it than a
                // back and an elbow. The panel is theirs: they pose for it.
                let f = crate::studio::Framing { tall: 0.80 - 0.0012 * l.t, up: -0.055, across: 0.0, yaw: 0.44 * dir, side: dir };
                self.studio.star(&mut self.art, &self.data, &self.kits, &star.0, &star.1, "last", Mood::Angry, "idle", Some(0.75), field, f, fw, fh)
            } else {
                // Nor of whoever took it, but for the back of a head. This is
                // the face the player has been waiting for.
                let f = crate::studio::Framing { tall: 0.66 + 0.0010 * l.t, up: -0.035, across: 0.0, yaw: -0.40 * dir, side: -dir };
                self.studio.star(&mut self.art, &self.data, &self.kits, &fell.0, &fell.1, "fell", Mood::Hurt, "idle", Some(0.9), field, f, fw, fh)
            };
            // It comes in out of the ink, not out of a white flash: the page has
            // just flashed, and three in a second is all anybody's eyes should get.
            u.pic_in(&pic, x, y, w, h, lean, [1.0; 3], 1.0, [0.02, 0.02, 0.03, (1.0 - (l.t - from) / 7.0).clamp(0.0, 1.0) * 0.8]);
        }
        pages.push(Page::Flat(u.q));
    }
    /// What can hurt and what can be hurt.
    fn d_zones(&self, cam: &Cam, u: &mut Ui) {
        let w = &self.world;
        for z in w.zones() {
            let c = [[0.25, 0.9, 0.8], [1.0, 0.25, 0.25], [1.0, 0.8, 0.2], [0.6, 0.6, 0.75]][z.kind as usize & 3];
            let hot = z.kind == 1;
            // Depth it covers, on the ground.
            let far = cam.project(world(z.x[0], 0.0, z.z - z.dz));
            let near = cam.project(world(z.x[1], 0.0, z.z + z.dz));
            u.rect(far[0], far[1], near[0] - far[0], near[1] - far[1], c, if hot { 0.30 } else { 0.22 });
            let a = cam.project(world(z.x[0], z.y[1], z.z));
            let b = cam.project(world(z.x[1], z.y[0], z.z));
            let (x0, y0, x1, y1) = (a[0], a[1], b[0], b[1]);
            u.rect(x0, y0, x1 - x0, y1 - y0, c, if hot { 0.28 } else { 0.10 });
            for (x, y, ww, h) in [(x0, y0, x1 - x0, 1.0), (x0, y1 - 1.0, x1 - x0, 1.0), (x0, y0, 1.0, y1 - y0), (x1 - 1.0, y0, 1.0, y1 - y0)] {
                u.rect(x, y, ww, h, c, 0.95);
            }
        }
    }

    fn d_dialog(&mut self, out: &mut Vec<Page>) {
        let Some(d) = &self.dlg else { return };
        let l = d.lines[d.i].clone();
        let (shown, t, at) = (d.shown, d.t, d.i);
        let left = l.side != "right";
        let hero = self.data.fighters.get(&l.who).is_some_and(|f| f.hero);
        let c = if hero { trail_color(&self.data.fighters[&l.who]) } else { hex("#e8453a") };
        // The panel arrives once; a new speaker slides in every time.
        let k = if at == 0 { ease((t / 12.0).min(1.0)) } else { 1.0 };
        let same = at > 0 && d.lines[at - 1].who == l.who;
        let e = if same { 1.0 } else { ease((t / 11.0).min(1.0)) };
        let mut u = Ui::new(&self.ty);
        let y = H - 80.0 * k;
        gutter(&mut u, 24.0 * k, 0.0);
        u.rect(0.0, y - 2.0, W, 84.0, INK, 1.0);
        let more = shown < l.text.chars().count() as f32;
        let side = if left { 1.0 } else { -1.0 };
        // Wide enough for a raised hand, wider still for a coil of rope; the
        // balloon covers the rest.
        let def = self.data.fighters.get(&l.who);
        let coil = def.and_then(|f| self.data.items.get(&f.wields)).is_some_and(|i| !i.coil.is_empty());
        let (pw, ph) = (if coil { 392.0 } else { 268.0 }, 204.0);
        // A window as much taller as what they wear is.
        let high = 1.12 + 1.6 * def.map_or(0.0, |f| f.look.headroom(None)) + if coil { 0.28 } else { 0.0 };
        let slide = (1.0 - e) * 90.0;
        let fx = if left { -31.0 - slide } else { W - pw + 31.0 + slide };
        // A slash of the speaker's colour behind them.
        let bx = if left { -30.0 } else { W + 30.0 - 262.0 * e };
        u.fill(Fin::Brush, bx, y - 70.0, 262.0 * e, 150.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
        let f = Framing { tall: 0.72, up: -0.135, across: (pw - 268.0) * 0.5 * 0.72 * 0.74 / ph, ..Framing::bust(side) };
        let (f, ph) = (Framing { up: f.up + 0.5 * f.tall * (high - 1.0), tall: f.tall * high, ..f }, ph * high);
        // The mouth goes with the words, at the pace of speech and not of the
        // pen; and the face changes for the last sentence, if it is to.
        let turn = l.text.trim_end_matches(['.', '!', '?']).rfind(['.', '!', '?']).map_or(0, |i| i + 1);
        let mood = if !l.then.is_empty() && t > crate::studio::breath(&l.text[..turn]) { &l.then } else { &l.mood };
        let pic = self.studio.star(&mut self.art, &self.data, &self.kits, &l.who, "", if left { "talkl" } else { "talkr" }, Mood::named(mood), "idle", crate::studio::lips(&l.text, t - 6.0), c, f, pw, ph);
        u.pic(&pic, fx, H - ph, pw, ph, [1.0; 3], e, [0.0; 4]);
        let name = self.data.fighters.get(&l.who).map(|f| f.name.clone()).unwrap_or_default();
        let tx = if left { 222.0 } else { 40.0 };
        let nw = self.ty.width(Face::Head, &name) * 1.1 + 28.0;
        // The balloon, its tail towards the mouth.
        let (bx, by, bw, bh) = (tx - 14.0, y - 6.0, 404.0, 72.0);
        caption(&mut u, bx, by, bw, bh, 0.03);
        for i in 0..26 {
            let v = i as f32 * 0.7;
            let (x, w) = if left { (bx - v, 1.0) } else { (bx + bw + v, 1.0) };
            let h = 12.0 - v * 0.62;
            u.rect(x - 0.5, by + 20.0 - v * 0.55 - 1.6, w, h + 3.2, INK, 1.0);
        }
        for i in 0..24 {
            let v = i as f32 * 0.7 - 2.0;
            let x = if left { bx - v } else { bx + bw + v };
            u.rect(x - 0.5, by + 20.0 - v * 0.55, 1.2, 12.0 - v * 0.66, PAPER, 1.0);
        }
        u.grad(tx - 6.0, by - 13.0, nw, 20.0, INK, INK, 1.0, 0.3);
        u.scaled(Face::Head, tx + 8.0, by + 2.4, &name, Al::L, ink(lerp3(c, [1.0; 3], 0.25)).bare(), 1.05);
        let lines = self.ty.wrap(Face::Small, &l.text, (bw - 36.0) / 1.12);
        let mut n = shown as usize;
        for (j, s) in lines.iter().enumerate() {
            let q: String = s.chars().take(n).collect();
            n = n.saturating_sub(s.chars().count() + 1);
            u.scaled(Face::Small, tx + 2.0, by + 24.0 + j as f32 * 15.6, &q, Al::L, ink(INK).bare(), 1.12);
        }
        if !more && (self.clock / 16.0) as i32 % 2 == 0 {
            let x = bx + bw - 14.0;
            for r in 0..10 {
                let r = r as f32 * 0.6;
                u.rect(x - 6.0 + r, by + bh - 12.0 + r, 12.0 - r * 2.0, 0.7, BLOOD, 1.0);
            }
        }
        out.push(Page::Flat(u.q));
    }
    fn d_inputs(&self, u: &mut Ui) {
        let rows = self.move_rows(0);
        for (i, (k, n)) in rows.iter().take(7).enumerate() {
            u.text(Face::Small, W - 12.0, 34.0 + i as f32 * 12.0, &format!("{n}   {k}"), Al::R, DIM.alpha(0.85));
        }
    }

    /// How to do things, read off the fighter's own data.
    pub fn move_rows(&self, p: usize) -> Vec<(&'static str, String)> {
        let Some(h) = self.camp.heroes.get(p) else { return vec![] };
        let f = &self.data.fighters[&h.e.fighter];
        let b = &f.binds;
        let n = |m: &str| f.moves.get(m).map(|m| m.name.clone()).filter(|n| !n.is_empty());
        let mut v = vec![];
        let mut add = |how: &'static str, m: &str| {
            if let Some(n) = n(m) {
                v.push((say(how), n));
            }
        };
        add("HIT x4", &b.finish_push);
        add("HIT x3, UP + HIT", &b.finish_lift);
        add("BACK + HIT", &b.back);
        add("RUN, HIT", &b.dash);
        add("JUMP, HIT", &b.air);
        add("JUMP, DOWN + HIT", &b.air_down);
        add("SPECIAL", &b.special);
        add("FORWARD + SPECIAL", &b.special_dir);
        add("JUMP, SPECIAL", &b.special_air);
        add("GRAB, FORWARD + HIT", &b.throw_fwd);
        add("GRAB, BACK + HIT", &b.throw_back);
        add("SUPER, OR HIT + SPECIAL", &b.superm);
        v
    }
}
