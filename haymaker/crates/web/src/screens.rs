//! What each screen does with a button press, and what it looks like.

use crate::app::*;
use crate::hud::*;
use crate::render::*;
use crate::text::*;
use crate::view;
use crate::view::trail_color;
use haymaker_core::data::*;
use haymaker_core::sim::btn;
use haymaker_forge::color::{hex, lerp3, Palette, Rgb};
use haymaker_forge::letter;
use haymaker_forge::look::mat;
use haymaker_forge::math::*;

const OK: u16 = btn::HIT | btn::JUMP | btn::START;
/// Where the title menu sits.
const MX: f32 = 510.0;
const TEAL: Rgb = [0.25, 0.88, 0.82];
const TITLE: [&str; 5] = ["1 PLAYER", "2 PLAYERS", "TRAINING", "OPTIONS", "CREDITS"];
const PAUSE: [&str; 5] = ["RESUME", "MOVE LIST", "OPTIONS", "RESTART STAGE", "QUIT TO TITLE"];
const OPTIONS: [&str; 7] = ["DIFFICULTY", "MUSIC", "SOUND", "SCREEN SHAKE", "FLASHES", "TUBE SCREEN", "BACK"];

fn step(sel: &mut usize, n: usize, less: bool, more: bool) -> bool {
    let old = *sel;
    if less {
        *sel = (*sel + n - 1) % n;
    }
    if more {
        *sel = (*sel + 1) % n;
    }
    *sel != old
}

/// Where the i-th of n stands on the select screen.
pub fn spot(i: usize, n: usize) -> f32 {
    let m = if n > 4 { 80.0 } else { 130.0 };
    if n < 2 { 320.0 } else { m + (640.0 - 2.0 * m) * i as f32 / (n - 1) as f32 }
}

impl App {
    pub fn menu_screens(&mut self, press: [u16; 2], any: u16) {
        let mut blip = false;
        match &mut self.scr {
            Scr::Title { menu, sel } => {
                if !*menu {
                    if any != 0 && self.t > 10.0 {
                        *menu = true;
                        self.t = 60.0;
                        self.sfx("start");
                    } else if self.t > 60.0 * 24.0 {
                        self.go(Go::Demo);
                    }
                    return;
                }
                if any != 0 {
                    self.t = 60.0;
                }
                blip = step(sel, TITLE.len(), any & btn::UP != 0, any & btn::DOWN != 0);
                let s = *sel;
                if any & (btn::HIT | btn::START | btn::JUMP) != 0 {
                    self.sfx("start");
                    match s {
                        0 => self.go(Go::Select { two: false, train: false }),
                        1 => self.go(Go::Select { two: true, train: false }),
                        2 => self.go(Go::Select { two: false, train: true }),
                        3 => self.menu = Menu::Options(0, false),
                        _ => self.go(Go::Credits),
                    }
                } else if any & (btn::SPECIAL | btn::DODGE) != 0 {
                    *menu = false;
                } else if self.t > 60.0 * 30.0 {
                    self.go(Go::Demo);
                }
            }
            Scr::Select { cur, lock, two, train } => {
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
                        blip |= step(&mut cur[p], n, b & btn::LEFT != 0, b & btn::RIGHT != 0);
                        if b & OK != 0 && self.t > 14.0 {
                            if p == 1 && cur[1] == cur[0] && lock[0] > 0 {
                                step(&mut cur[1], n, false, true);
                            }
                            lock[p] = self.t.max(1.0) as u32;
                        }
                    }
                    back |= b & (btn::SPECIAL | btn::DODGE) != 0;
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
                    self.camp = Camp { heroes: vec![h(cur[0], "")], credits: 0, ..Camp::default() };
                    if two {
                        self.camp.heroes.push(h(cur[1], if cur[1] == cur[0] { "p2" } else { "" }));
                    }
                    let start = self.data.story.start.clone();
                    self.go(if train { Go::Train(self.data.story.nodes.iter().find(|n| n.kind == "stage").map(|n| n.stage.clone()).unwrap_or_default()) } else { Go::Node(start) });
                }
                self.select_cast(cur, lock, two);
            }
            Scr::Panels { i, shown } => {
                let Some(n) = self.data.story.nodes.iter().find(|n| n.id == self.camp.node).cloned() else { return };
                let len = n.panels.get(*i).map(|p| p.text.chars().count()).unwrap_or(0) as f32;
                if self.t > 24.0 {
                    *shown = (*shown + 0.62).min(len);
                }
                if any & btn::START != 0 {
                    self.go(Go::Node(n.next.clone()));
                } else if any & (btn::HIT | btn::JUMP) != 0 && self.t > 16.0 || self.t > 60.0 * 11.0 {
                    if *shown < len && any != 0 {
                        *shown = len;
                    } else if *i + 1 < n.panels.len() {
                        let k = *i + 1;
                        self.snd.play("page", 0.8, 0.0);
                        self.picture(&n.panels[k].art);
                        self.scr = Scr::Panels { i: k, shown: 0.0 };
                        self.t = 0.0;
                    } else {
                        self.go(Go::Node(n.next.clone()));
                    }
                }
            }
            Scr::Choice { sel } => {
                let n = self.data.story.nodes.iter().find(|n| n.id == self.camp.node).map(|n| n.choices.clone()).unwrap_or_default();
                let moved = step(sel, n.len().max(1), any & (btn::LEFT | btn::UP) != 0, any & (btn::RIGHT | btn::DOWN) != 0);
                let s = *sel;
                if moved {
                    self.sfx("blip");
                    self.choice_view(s);
                    self.scr = Scr::Choice { sel: s };
                } else if any & OK != 0 && self.t > 20.0 {
                    self.sfx("start");
                    self.go(Go::Node(n.get(s).map(|c| c.1.clone()).unwrap_or_default()));
                }
            }
            Scr::Perk { who, picks, sel, done } => {
                if *done > 0.0 {
                    *done += 1.0;
                    if *done > 46.0 {
                        let w = *who + 1;
                        *done = 1.0;
                        if w < self.camp.heroes.len() {
                            self.offer(w);
                        } else {
                            let next = self.node(&self.camp.node).map(|n| n.next.clone()).unwrap_or_default();
                            self.go(Go::Node(next));
                        }
                    }
                    return;
                }
                blip = step(sel, picks.len().max(1), any & btn::LEFT != 0, any & btn::RIGHT != 0);
                if any & OK != 0 && self.t > 24.0 {
                    *done = 1.0;
                    if let Some(id) = picks.get(*sel).cloned() {
                        let p = self.data.perks[&id].clone();
                        if let Some(h) = self.camp.heroes.get_mut(*who) {
                            h.e.mods.add(&p);
                            h.perks.push(id);
                        }
                    }
                    self.sfx("perk");
                }
            }
            Scr::Over => {
                if any & OK != 0 && self.t > 50.0 || self.t > 900.0 {
                    self.go(Go::Title);
                }
            }
            Scr::Cast { i } => {
                let n = self.data.fighters.len();
                let k = (self.t / 170.0) as usize;
                *i = k;
                if any & OK != 0 && self.t > 40.0 {
                    if k < n + 1 && self.t < 170.0 * n as f32 {
                        self.t = (k as f32 + 1.0) * 170.0;
                    } else {
                        self.go(Go::Title);
                    }
                }
                if self.t > 170.0 * n as f32 + 1500.0 {
                    self.go(Go::Title);
                }
                self.cast_roll();
            }
            _ => {}
        }
        if blip {
            self.sfx("blip");
        }
    }

    /// The heroes warm up while you make up your mind.
    fn select_cast(&mut self, cur: [usize; 2], lock: [u32; 2], two: bool) {
        for (i, a) in self.world.actors.iter_mut().enumerate() {
            let kit = &self.kits[a.kit];
            let mine = cur[0] == i || two && cur[1] == i;
            let l = if cur[0] == i { lock[0] } else if two && cur[1] == i { lock[1] } else { 0 };
            let show = [&kit.def.binds.chain[0], &kit.def.binds.finish_lift, &kit.def.binds.special_dir, &kit.def.binds.back];
            let want = if l > 0 {
                "victory".to_string()
            } else if mine {
                let k = (self.t / 74.0) as usize;
                if self.t % 74.0 < 44.0 { kit.def.moves.get(show[k % 4]).map(|m| m.clip.clone()).unwrap_or_default() } else { "idle".into() }
            } else {
                "relax".to_string()
            };
            let c = kit.clip(&want);
            if a.clip != c {
                a.clip = c;
                a.ct = 0.0;
            }
            if want != "idle" && want != "relax" && a.ct >= kit.clips[c].total as f32 - 1.0 && l == 0 {
                a.clip = kit.clip("idle");
                a.ct = 0.0;
            }
            if let Some(lamp) = self.world.run.def.lamps.get_mut(i) {
                lamp.power += (if mine { 1.7 } else { 0.22 } - lamp.power) * 0.14;
            }
        }
    }

    fn cast_roll(&mut self) {
        let ids: Vec<String> = {
            self.roll()
        };
        let k = (self.t / 170.0) as usize;
        let u = self.t % 170.0;
        if self.world.run.def.cast.len() != 1 && k < ids.len() {
            self.world.run.def.cast = vec![Cast::default()];
            self.world.actors.truncate(1);
        }
        if let Some(id) = ids.get(k) {
            self.art.need(&format!("fighter/{id}"));
            let kit = self.world.kit_of(id);
            let def = self.kits[kit].def.clone();
            let c = {
                let moves: Vec<&String> = if def.hero { vec![&def.binds.finish_push, &def.binds.superm] } else { def.brain.tactics.iter().map(|t| &t.mv).collect() };
                let mv = moves.get((u > 100.0) as usize % moves.len().max(1)).and_then(|m| def.moves.get(*m)).map(|m| m.clip.clone()).unwrap_or("idle".into());
                if u < 60.0 { "walk".to_string() } else if u < 128.0 { mv } else { "idle".to_string() }
            };
            let clip = self.kits[kit].clip(&c);
            let cam = self.world.cam;
            if let Some(a) = self.world.actors.get_mut(0) {
                if a.kit != kit || a.clip != clip {
                    a.ct = 0.0;
                }
                a.kit = kit;
                a.clip = clip;
                a.tint.clear();
                a.face = 1.0;
                a.x = cam + if u < 60.0 { -60.0 + u * 4.2 } else { 192.0 };
                a.z = 84.0;
                a.item = None;
                if a.ct > self.kits[kit].clips[clip].total as f32 && c != "walk" && c != "idle" {
                    a.clip = self.kits[kit].clip("idle");
                }
            }
        } else if k >= ids.len() && self.world.actors.len() == 1 {
            // Everybody back on for the curtain call.
            self.picture("dawn");
        }
    }

    pub fn menu_tick(&mut self, any: u16) {
        let (up, down) = (any & btn::UP != 0, any & btn::DOWN != 0);
        let ok = any & (btn::HIT | btn::JUMP) != 0;
        let back = any & (btn::SPECIAL | btn::DODGE) != 0;
        let start = any & btn::START != 0;
        match self.menu {
            Menu::Pause(mut s) => {
                if step(&mut s, PAUSE.len(), up, down) {
                    self.sfx("blip");
                }
                self.menu = Menu::Pause(s);
                if start || back || ok && s == 0 {
                    self.menu = Menu::None;
                    self.sfx("pause");
                } else if ok {
                    self.sfx("tick");
                    match s {
                        1 => self.menu = Menu::Moves(0),
                        2 => self.menu = Menu::Options(0, true),
                        3 => {
                            self.menu = Menu::None;
                            let id = self.stage_id.clone();
                            match self.scr {
                                Scr::Play(Mode::Story) => {
                                    self.camp.stages = self.camp.stages.saturating_sub(1);
                                    self.go(Go::Stage(id, false));
                                }
                                _ => self.go(Go::Train(id)),
                            }
                        }
                        _ => {
                            self.menu = Menu::None;
                            self.go(Go::Title);
                        }
                    }
                }
            }
            Menu::Moves(p) => {
                if any & (btn::LEFT | btn::RIGHT) != 0 && self.camp.heroes.len() > 1 {
                    self.menu = Menu::Moves(1 - p.min(1));
                    self.sfx("blip");
                } else if ok || back || start {
                    self.menu = Menu::Pause(1);
                    self.sfx("tick");
                }
            }
            Menu::Options(mut s, from) => {
                if step(&mut s, OPTIONS.len(), up, down) {
                    self.sfx("blip");
                }
                self.menu = Menu::Options(s, from);
                let d = (any & btn::RIGHT != 0) as i32 - (any & btn::LEFT != 0) as i32;
                let d = if d == 0 && ok && s != 6 { 1 } else { d };
                if d != 0 {
                    let bump = |v: &mut u32, m: u32| *v = (*v as i32 + d).clamp(0, m as i32) as u32;
                    let o = &mut self.opts;
                    match s {
                        0 => o.level = (o.level as i32 + d).rem_euclid(3) as usize,
                        1 => bump(&mut o.music, 10),
                        2 => bump(&mut o.sfx, 10),
                        3 => bump(&mut o.shake, 10),
                        4 => o.flash = !o.flash,
                        5 => o.crt = !o.crt,
                        _ => {}
                    }
                    self.apply_opts();
                    self.save();
                    self.sfx("tick");
                }
                if back || start || ok && s == 6 {
                    self.menu = if from { Menu::Pause(2) } else { Menu::None };
                    self.sfx("tick");
                }
            }
            Menu::None => {}
        }
    }

    // ---- drawing ----------------------------------------------------------------

    pub fn draw(&mut self) {
        let shake = self.fx.shake;
        if self.menu != Menu::None {
            self.fx.shake = 0.0;
        }
        let mut v = view::build(&self.world, &mut self.art, &self.set, &mut self.fx, self.world.tick as f32);
        self.fx.shake = shake;
        v.t = self.clock / 60.0;
        let beam = self.world.run.def.beam;
        if beam[3] > 0.0 || self.beam > 0.0 || matches!(self.scr, Scr::Title { .. }) {
            let (bx, by, sp, k) = if self.beam > 0.0 { (1870.0, -60.0, 0.5, 1.3) } else { (beam[0], beam[1], beam[2].max(0.2), beam[3]) };
            let k = if matches!(self.scr, Scr::Title { .. }) { 0.9 } else { k };
            // A lamp turning on its post, seen from the side: wide sweeps, brightest as it passes us.
            let a = v.t * sp * 2.0;
            v.beam = [bx - v.cam, by, (a.sin() * 0.20).atan2(a.cos()), k * (0.75 + 0.45 * a.sin())];
        }
        let mut pages: Vec<Page> = vec![];
        let mut tone = Tone { key: [0.92, 0.94, 1.05], amb: [0.62, 0.64, 0.86], rim: v.tone.rim, key_dir: [-0.40, 0.62, 0.67], rim_dir: [0.86, 0.36, -0.36], ..Tone::default() };
        let vig = |v: &mut View, k: f32| v.tint = [k; 3];
        match &self.scr {
            Scr::Title { .. } => vig(&mut v, 0.92),
            Scr::Perk { .. } => vig(&mut v, 0.34),
            Scr::Continue { .. } => {
                v.grey = 0.85;
                vig(&mut v, 0.42);
            }
            Scr::Tally { .. } => vig(&mut v, 0.52),
            Scr::Over => {
                v.grey = 0.5;
                vig(&mut v, 0.5);
            }
            _ => {}
        }
        if self.menu != Menu::None {
            vig(&mut v, 0.38);
        }
        self.gfx.scene(&self.art, &self.set, &v);
        match &self.scr {
            Scr::Title { menu, sel } => self.d_title(*menu, *sel, &v, &mut tone, &mut pages),
            Scr::Select { cur, lock, two, train } => self.d_select(*cur, *lock, *two, *train, &mut pages),
            Scr::Panels { i, shown } => self.d_panels(*i, *shown, &mut pages),
            Scr::Choice { sel } => self.d_choice(*sel, &mut pages),
            Scr::Perk { who, picks, sel, done } => {
                let (w, p, s, d) = (*who, picks.clone(), *sel, *done);
                self.d_perk(w, &p, s, d, &mut pages)
            }
            Scr::Play(m) => {
                let m = *m;
                let solo = self.camp.heroes.len() < 2;
                if self.dlg.is_none() {
                    self.hud.draw(&self.world, &mut self.art, &self.ty, self.clock, solo, m == Mode::Story, &mut pages, &self.fx.pops);
                }
                self.d_dialog(&mut pages);
                let mut u = Ui::new(&self.ty);
                if self.boxes {
                    self.d_zones(&mut u);
                }
                if m == Mode::Demo && (self.clock / 30.0) as i32 % 3 != 2 {
                    u.text(Face::Big, W / 2.0, 120.0, "PRESS START", Al::C, GOLD);
                    u.text(Face::Small, W / 2.0, 134.0, "DEMONSTRATION", Al::C, WHITE);
                }
                if m == Mode::Train {
                    u.text(Face::Small, W - 12.0, 15.0, "TRAINING     START: MOVE LIST", Al::R, DIM);
                    self.d_inputs(&mut u);
                }
                pages.push(Page::Flat(u.q));
            }
            Scr::Tally { done } => self.d_tally(*done, &mut pages),
            Scr::Continue { t } => self.d_continue(*t, &mut pages),
            Scr::Over => {
                let mut u = Ui::new(&self.ty);
                let k = ease((self.t / 40.0).min(1.0));
                u.scaled(Face::Big, W / 2.0, 150.0, "THE LIGHT STAYS OUT", Al::C, duo([1.0, 0.75, 0.7], [0.85, 0.15, 0.2]).alpha(k), 1.0 + (1.0 - k) * 0.6);
                u.text(Face::Small, W / 2.0, 172.0, "The Marigold is still out there.", Al::C, WHITE.alpha(k));
                let s = self.camp.heroes.iter().map(|h| h.e.score).max().unwrap_or(0);
                u.text(Face::Head, W / 2.0, 204.0, &format!("SCORE {s}   BEST {}", self.opts.hi), Al::C, GOLD.alpha(k));
                pages.push(Page::Flat(u.q));
            }
            Scr::Cast { i } => self.d_cast(*i, &mut pages),
        }
        if self.menu != Menu::None {
            self.d_menu(&mut pages);
        }
        if let Some((t, _)) = &self.wipe {
            let mut u = Ui::new(&self.ty);
            wipe(&mut u, *t);
            pages.push(Page::Flat(u.q));
        }
        self.gfx.page(&self.art, &tone, &pages, v.t);
    }

    fn word(&mut self, key: &str, text: &str, cap: f32, weight: f32) -> (usize, f32) {
        let set = self.art.raw(&format!("word/{key}"), || vec![letter::emboss(text, cap, weight, 0.22, mat::TOP, mat::ACCENT, mat::INK)]);
        let pal = self.art.pal("logo", || {
            Palette::build(|n| match n {
                "top" => Some("#ffc23a .8".into()),
                "accent" => Some("#ff7a2a .9".into()),
                "ink" => Some("#0a0c1c".into()),
                _ => None,
            })
        });
        (set, pal)
    }

    fn d_title(&mut self, menu: bool, sel: usize, v: &View, tone: &mut Tone, out: &mut Vec<Page>) {
        let k = ease(((self.t.min(self.clock) - 12.0) / 34.0).clamp(0.0, 1.0));
        let title = self.data.story.title.clone();
        // Whatever the game is called, its name fits.
        let cap = (640.0 / title.chars().count().max(6) as f32).min(72.0) * 0.98;
        let (set, pal) = self.word("logo", &title, cap, 1.0);
        let s = self.art.slot(set, 0);
        let y = 104.0 - (1.0 - k) * 130.0;
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, 150.0, [0.01, 0.02, 0.07], [0.01, 0.02, 0.07], 0.30, 0.0);
        out.push(Page::Flat(u.q));
        // The beam comes round and the letters catch it.
        let sweep = (v.t * 0.42).rem_euclid(3.4) - 0.7;
        let bx = -260.0 + sweep * 640.0;
        let d = (bx - 320.0) / 320.0;
        tone.key = [0.86, 0.80, 0.94];
        tone.amb = [0.62, 0.52, 0.76];
        let q = Quad { z: 0.0, h: 0.0, ..Quad::new(s, pal, ((W - s.w) / 2.0 + s.ox).round(), y) };
        let near = clamp(1.0 - d.abs() * 0.9, 0.0, 1.0);
        out.push(Page::Art(
            vec![q],
            vec![Light { at: [bx, 34.0, 80.0], r: 330.0, c: mul([1.0, 0.92, 0.70], 1.1 + near * 1.3) }, Light { at: [320.0 + 260.0 * (v.t * 0.5).sin(), -30.0, 40.0], r: 240.0, c: [0.15, 0.7, 0.75] }],
        ));
        let mut u = Ui::new(&self.ty);
        if k >= 1.0 {
            u.text(Face::Head, W / 2.0, 132.0, &self.data.story.subtitle, Al::C, ink([0.62, 0.95, 0.95]));
        }
        if menu {
            u.grad(MX - 92.0, 200.0, 184.0, 118.0, NIGHT, [0.06, 0.07, 0.20], 0.82, 0.18);
            for (i, t) in TITLE.iter().enumerate() {
                let y = 222.0 + i as f32 * 21.0;
                if i == sel {
                    u.grad(MX - 86.0, y - 15.0, 168.0, 19.0, TEAL, [0.10, 0.45, 0.62], 0.95, 0.3);
                }
                u.text(Face::Head, MX, y, t, Al::C, if i == sel { WHITE } else { DIM });
            }
        } else if (self.clock / 26.0) as i32 % 3 != 2 {
            u.scaled(Face::Big, MX, 250.0, "PRESS START", Al::C, GOLD, 1.0);
        }
        u.text(Face::Small, 10.0, H - 7.0, &format!("BEST {:06}", self.opts.hi), Al::L, DIM);
        u.text(Face::Small, W - 10.0, H - 7.0, "HAYMAKER ENGINE 0.1", Al::R, DIM);
        out.push(Page::Flat(u.q));
    }

    fn d_select(&mut self, cur: [usize; 2], lock: [u32; 2], two: bool, train: bool, out: &mut Vec<Page>) {
        let ids = self.hero_ids();
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, 30.0, NIGHT, NIGHT, 0.85, 0.0);
        u.text(Face::Head, W / 2.0, 21.0, if train { "WHO IS TRAINING?" } else { "WHO GOES TO THE POINT?" }, Al::C, WHITE);
        let mut faces = vec![];
        for p in 0..1 + two as usize {
            let id = &ids[cur[p]];
            let d = &self.data.fighters[id];
            let c = trail_color(d);
            let x = spot(cur[p], ids.len());
            // Marker over the head.
            let my = 100.0 + (self.clock * 0.12).sin() * 3.0 - if p == 1 && cur[0] == cur[1] { 16.0 } else { 0.0 };
            u.text(Face::Head, x, my, if two { ["1P", "2P"][p] } else { "" }, Al::C, ink(c));
            for r in 0..9 {
                let r = r as f32;
                u.rect(x - 10.0 + r, my + 3.0 + r, 20.0 - r * 2.0, 1.0, NIGHT, 1.0);
                if r > 0.0 && r < 7.0 {
                    u.rect(x - 8.0 + r, my + 3.0 + r, 16.0 - r * 2.0, 1.0, if r < 3.0 { [1.0; 3] } else { c }, 1.0);
                }
            }
            let (px, pw) = if two { (6.0 + 318.0 * p as f32, 310.0) } else { (70.0, 500.0) };
            let py = 270.0;
            u.grad(px, py, pw, 84.0, lerp3(c, NIGHT, 0.72), NIGHT, 0.94, 0.0);
            u.rect(px, py, pw, 2.0, c, 1.0);
            let fx = px + 6.0;
            u.rect(fx - 1.0, py - 13.0, 98.0, 98.0, c, 1.0);
            u.grad(fx, py - 12.0, 96.0, 96.0, lerp3(c, [0.0; 3], 0.45), lerp3(c, NIGHT, 0.85), 1.0, 0.0);
            let set = self.art.need(&format!("faces/{id}"));
            let pal = self.art.fighter_pal(&self.data, id, if p == 1 && cur[0] == cur[1] { "p2" } else { "" });
            let s = self.art.slot(set, if lock[p] > 0 { 3 } else { 0 });
            faces.push(Quad { h: 96.0, ..Quad::new(crate::art::Slot { ox: 0.0, oy: 0.0, ..s }, pal, fx, py - 12.0) });
            let tx = fx + 106.0;
            u.text(Face::Big, tx, py + 25.0, &d.name, Al::L, duo([1.0; 3], c));
            if !two {
                let nw = self.ty.width(Face::Big, &d.name);
                u.text(Face::Small, tx + nw + 6.0, py + 24.0, &d.title, Al::L, ink(c));
            } else {
                u.text(Face::Small, tx + 4.0, py + 36.0, &d.title, Al::L, ink(c));
            }
            let (sx, sy) = if two { (tx + 4.0, py + 50.0) } else { (px + 384.0, py + 24.0) };
            for (i, (n, v)) in [("POWER", d.power), ("SPEED", d.speed), ("REACH", d.reach)].iter().enumerate() {
                let y = sy + i as f32 * 13.0;
                u.text(Face::Small, sx, y, n, Al::L, DIM);
                for k in 0..5 {
                    let on = k < *v as i32;
                    u.grad(sx + 40.0 + k as f32 * 13.0, y - 7.0, 11.0, 7.0, if on { [1.0, 0.85, 0.4] } else { [0.13, 0.14, 0.26] }, if on { [0.95, 0.5, 0.15] } else { [0.10, 0.10, 0.20] }, 1.0, 0.3);
                }
            }
            if !two {
                for (i, l) in self.ty.wrap(Face::Small, &d.bio, 262.0).iter().enumerate() {
                    u.text(Face::Small, tx, py + 43.0 + i as f32 * 13.0, l, Al::L, WHITE);
                }
            }
        }
        out.push(Page::Flat(u.q));
        let t = self.clock * 0.05;
        out.push(Page::Art(faces, vec![Light { at: [180.0 + 60.0 * t.sin(), 130.0, 80.0], r: 260.0, c: [0.9, 0.6, 0.3] }, Light { at: [560.0, 100.0, 60.0], r: 240.0, c: [0.2, 0.6, 0.7] }]));
        let mut u = Ui::new(&self.ty);
        for p in 0..1 + two as usize {
            if lock[p] > 0 {
                let k = ((self.t - lock[p] as f32) / 9.0).clamp(0.0, 1.0);
                u.scaled(Face::Big, spot(cur[p], ids.len()), 246.0, "READY!", Al::C, GOLD.alpha(k), 2.4 - 1.4 * ease(k));
            }
        }
        out.push(Page::Flat(u.q));
    }

    fn d_panels(&mut self, i: usize, shown: f32, out: &mut Vec<Page>) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        let Some(p) = n.panels.get(i) else { return };
        let mut u = Ui::new(&self.ty);
        let k = ease((self.t / 26.0).min(1.0));
        u.rect(0.0, H - 78.0, W, 78.0, [0.0; 3], 1.0);
        u.rect(0.0, H - 78.0, W * k, 1.0, TEAL, 1.0);
        u.rect(0.0, 0.0, W, H, [0.0; 3], 1.0 - k);
        let lines = self.ty.wrap(Face::Small, &p.text, 430.0);
        let mut left = shown as usize;
        let y0 = H - 78.0 + 40.0 - lines.len() as f32 * 8.0 + 8.0;
        for (j, l) in lines.iter().enumerate() {
            let s: String = l.chars().take(left).collect();
            left = left.saturating_sub(l.chars().count() + 1);
            let w = self.ty.width(Face::Small, l);
            u.text(Face::Small, (W - w) / 2.0, y0 + j as f32 * 16.0, &s, Al::L, WHITE.bare());
        }
        for j in 0..n.panels.len() {
            u.rect(W / 2.0 - n.panels.len() as f32 * 6.0 + j as f32 * 12.0, H - 9.0, 8.0, 2.0, if j == i { TEAL } else { [0.2, 0.2, 0.3] }, 1.0);
        }
        u.text(Face::Small, W - 12.0, H - 8.0, "START: SKIP", Al::R, DIM.alpha(0.8));
        out.push(Page::Flat(u.q));
    }

    fn d_choice(&mut self, sel: usize, out: &mut Vec<Page>) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, 46.0, NIGHT, NIGHT, 0.88, 0.0);
        u.rect(0.0, 46.0, W, 2.0, TEAL, 1.0);
        u.text(Face::Big, W / 2.0, 34.0, &n.title, Al::C, GOLD);
        let cw = 292.0;
        for (i, (text, to)) in n.choices.iter().enumerate() {
            let on = i == sel;
            let x = W / 2.0 + (i as f32 - n.choices.len() as f32 / 2.0) * (cw + 12.0) + 6.0;
            let y = if on { 256.0 } else { 268.0 };
            let c = if on { TEAL } else { [0.25, 0.28, 0.42] };
            u.grad(x - 2.0, y - 2.0, cw + 4.0, 86.0, c, lerp3(c, NIGHT, 0.6), 1.0, 0.0);
            u.grad(x, y, cw, 82.0, if on { [0.08, 0.16, 0.30] } else { [0.06, 0.06, 0.14] }, NIGHT, 0.96, 0.0);
            let (head, body) = text.split_once(':').unwrap_or((text, ""));
            u.text(Face::Head, x + 14.0, y + 22.0, head, Al::L, if on { GOLD } else { DIM });
            let mut s = body.trim().to_string();
            if let Some(f) = s.get(0..1) {
                s = f.to_uppercase() + &s[1..] + ".";
            }
            for (j, l) in self.ty.wrap(Face::Small, &s, cw - 28.0).iter().enumerate() {
                u.text(Face::Small, x + 14.0, y + 40.0 + j as f32 * 13.0, l, Al::L, if on { WHITE } else { DIM });
            }
            if let Some(st) = self.node(to).and_then(|n| self.data.stages.get(&n.stage)) {
                u.text(Face::Small, x + 14.0, y + 71.0, &st.name, Al::L, ink(if on { TEAL } else { [0.4, 0.45, 0.6] }));
                u.text(Face::Small, x + cw - 14.0, y + 71.0, &st.clock, Al::R, DIM);
            }
        }
        out.push(Page::Flat(u.q));
    }

    fn d_perk(&mut self, who: usize, picks: &[String], sel: usize, done: f32, out: &mut Vec<Page>) {
        let mut u = Ui::new(&self.ty);
        let h = self.camp.heroes.get(who).cloned().unwrap_or_default();
        let name = self.data.fighters.get(&h.e.fighter).map(|f| f.name.clone()).unwrap_or_default();
        u.text(Face::Big, W / 2.0, 42.0, "LEARN A TRICK", Al::C, GOLD);
        u.text(Face::Small, W / 2.0, 58.0, &format!("{name} picks one. It lasts all night."), Al::C, WHITE);
        let cw = 178.0;
        let mut charms = vec![];
        let mut lights = vec![];
        let mut halos = vec![];
        for (i, id) in picks.iter().enumerate() {
            let p = self.data.perks[id].clone();
            let c = hex(&p.color);
            let on = i == sel;
            let inn = ease(((self.t - 4.0 - i as f32 * 6.0) / 20.0).clamp(0.0, 1.0));
            let mut y = if on { 78.0 } else { 88.0 } + (1.0 - inn) * 300.0;
            if done > 0.0 && !on {
                y += (done * 0.8).powi(2);
            }
            let x = W / 2.0 + (i as f32 - 1.5) * (cw + 14.0) + 7.0;
            let edge = if on { c } else { lerp3(c, NIGHT, 0.65) };
            u.grad(x - 2.0, y - 2.0, cw + 4.0, 236.0, lerp3(edge, [1.0; 3], if on { 0.25 } else { 0.0 }), lerp3(edge, NIGHT, 0.4), 1.0, 0.0);
            u.grad(x, y, cw, 232.0, lerp3(c, NIGHT, if on { 0.70 } else { 0.86 }), NIGHT, 1.0, 0.0);
            u.grad(x, y + 122.0, cw, 26.0, edge, lerp3(edge, NIGHT, 0.5), 1.0, 0.0);
            u.text(Face::Head, x + cw / 2.0, y + 141.0, &p.name, Al::C, WHITE);
            for (j, l) in self.ty.wrap(Face::Small, &p.text, cw - 26.0).iter().enumerate() {
                u.text(Face::Small, x + cw / 2.0, y + 168.0 + j as f32 * 14.0, l, Al::C, if on { WHITE } else { DIM });
            }
            let set = self.art.need(&format!("charm/{}", p.icon));
            let pal = self.art.pal(&format!("c/{}", p.color), || {
                Palette::build(|n| match n {
                    "accent" => Some(format!("{} .6", p.color)),
                    "metal" => Some("#aab4c4 .9".into()),
                    "ink" => Some("#2a2c3c .8".into()),
                    "glow" => Some("#ffd84a .9 .6".into()),
                    _ => None,
                })
            });
            let sp = if done > 0.0 && on { 2.0 } else if on { 5.0 } else { 14.0 };
            let f = (self.clock / sp) as usize % 16;
            let bob = if on { (self.clock * 0.08).sin() * 4.0 } else { 0.0 };
            let (cx, cy) = (x + cw / 2.0, y + 62.0 + bob);
            let mut p1 = Prim::new(Sh::Halo, cx, cy, if on { 74.0 } else { 46.0 }, if on { 66.0 } else { 42.0 }, [c[0], c[1], c[2], if on { 0.55 } else { 0.2 }]);
            p1.add = 1.0;
            halos.push(p1);
            if done > 0.0 && on {
                let k = done / 46.0;
                let mut r = Prim::new(Sh::Ring, cx, cy, 30.0 + 260.0 * ease(k), 30.0 + 260.0 * ease(k), [c[0], c[1], c[2], 1.0 - k]);
                r.add = 1.0;
                r.p = 0.09 * (1.0 - k);
                halos.push(r);
            }
            let mut q = Quad::new(self.art.slot(set, f), pal, cx, cy + 4.0);
            q.h = 360.0 - cy;
            q.flash = if done > 0.0 && on { (1.0 - done / 12.0).max(0.0) } else { 0.0 };
            charms.push(q);
            if on {
                lights.push(Light { at: [cx + 60.0 * (self.clock * 0.06).cos(), 360.0 - cy + 40.0, 60.0], r: 170.0, c: [1.0, 0.9, 0.7] });
            }
        }
        out.push(Page::Flat(u.q));
        out.push(Page::Fx(halos));
        out.push(Page::Art(charms, lights));
        if !h.perks.is_empty() {
            let mut u = Ui::new(&self.ty);
            let l: Vec<&str> = h.perks.iter().filter(|p| done == 0.0 || !picks.contains(p)).filter_map(|p| self.data.perks.get(p)).map(|p| p.name.as_str()).collect();
            if !l.is_empty() {
                u.text(Face::Small, W / 2.0, H - 12.0, &format!("Already learned: {}", l.join(", ")), Al::C, DIM);
            }
            out.push(Page::Flat(u.q));
        }
    }

    /// What can hurt and what can be hurt.
    fn d_zones(&self, u: &mut Ui) {
        let w = &self.world;
        for z in w.zones() {
            let c = [[0.25, 0.9, 0.8], [1.0, 0.25, 0.25], [1.0, 0.8, 0.2], [0.6, 0.6, 0.75]][z.kind as usize & 3];
            let (x0, x1) = ((z.x[0] - w.cam).round(), (z.x[1] - w.cam).round());
            let f = crate::render::FLOOR_Y + z.z;
            let (y0, y1) = ((f - z.y[1]).round(), (f - z.y[0]).round());
            let hot = z.kind == 1;
            // Depth it covers, on the ground.
            u.rect(x0, f - z.dz, x1 - x0, z.dz * 2.0, c, if hot { 0.30 } else { 0.22 });
            u.rect(x0, y0, x1 - x0, y1 - y0, c, if hot { 0.28 } else { 0.10 });
            for (x, y, ww, h) in [(x0, y0, x1 - x0, 1.0), (x0, y1 - 1.0, x1 - x0, 1.0), (x0, y0, 1.0, y1 - y0), (x1 - 1.0, y0, 1.0, y1 - y0)] {
                u.rect(x, y, ww, h, c, 0.95);
            }
        }
    }

    fn d_dialog(&mut self, out: &mut Vec<Page>) {
        let Some(d) = &self.dlg else { return };
        let l = d.lines[d.i].clone();
        let (shown, t, last) = (d.shown, d.t, d.i);
        let left = l.side != "right";
        let hero = self.data.fighters.get(&l.who).is_some_and(|f| f.hero);
        let c = if hero { trail_color(&self.data.fighters[&l.who]) } else { hex("#e8453a") };
        let k = if last == 0 { ease((t / 12.0).min(1.0)) } else { 1.0 };
        let mut u = Ui::new(&self.ty);
        u.rect(0.0, 0.0, W, 26.0 * k, [0.0; 3], 1.0);
        let y = H - 84.0 * k;
        u.grad(0.0, y, W, 84.0, [0.05, 0.06, 0.15], [0.02, 0.02, 0.06], 0.97, 0.0);
        u.rect(0.0, y, W, 2.0, c, 1.0);
        let slide = (1.0 - ease((t / 9.0).min(1.0))) * 40.0;
        let fx = if left { 18.0 - slide } else { W - 114.0 + slide };
        let fy = y - 22.0;
        u.grad(fx - 2.0, fy - 2.0, 100.0, 100.0, lerp3(c, [1.0; 3], 0.2), lerp3(c, NIGHT, 0.4), 1.0, 0.0);
        u.grad(fx, fy, 96.0, 96.0, lerp3(c, [0.0; 3], 0.45), lerp3(c, NIGHT, 0.85), 1.0, 0.0);
        let name = self.data.fighters.get(&l.who).map(|f| f.name.clone()).unwrap_or_default();
        let tx = if left { 134.0 } else { 54.0 };
        let nw = self.ty.width(Face::Head, &name) + 26.0;
        u.grad(tx - 14.0, y - 11.0, nw, 19.0, lerp3(c, [0.0; 3], 0.1), lerp3(c, NIGHT, 0.45), 1.0, 0.3);
        u.text(Face::Head, tx, y + 4.0, &name, Al::L, WHITE);
        let lines = self.ty.wrap(Face::Small, &l.text, 440.0);
        let mut n = shown as usize;
        for (j, s) in lines.iter().enumerate() {
            let q: String = s.chars().take(n).collect();
            n = n.saturating_sub(s.chars().count() + 1);
            u.text(Face::Small, tx, y + 32.0 + j as f32 * 16.0, &q, Al::L, WHITE);
        }
        if shown >= l.text.chars().count() as f32 && (self.clock / 16.0) as i32 % 2 == 0 {
            let x = if left { W - 24.0 } else { W - 134.0 };
            for r in 0..5 {
                u.rect(x - 5.0 + r as f32, H - 14.0 + r as f32, 10.0 - r as f32 * 2.0, 1.0, c, 1.0);
            }
        }
        out.push(Page::Flat(u.q));
        let mood = haymaker_core::art::MOODS.iter().position(|m| *m == l.mood).unwrap_or(0);
        let set = self.art.need(&format!("faces/{}", l.who));
        let pal = self.art.fighter_pal(&self.data, &l.who, "");
        let s = self.art.slot(set, mood);
        let talk = if shown < l.text.chars().count() as f32 { ((self.clock / 5.0) as i32 % 2) as f32 } else { 0.0 };
        let q = Quad { h: 96.0, flip: !left, ..Quad::new(crate::art::Slot { ox: if left { 0.0 } else { s.w }, oy: 0.0, ..s }, pal, fx, fy + talk) };
        let sway = (self.clock * 0.03).sin() * 30.0;
        out.push(Page::Art(vec![q], vec![Light { at: [fx + if left { 110.0 } else { -14.0 } + sway, 80.0, 60.0], r: 170.0, c: mul(lerp3(c, [1.0, 0.8, 0.6], 0.4), 1.1) }]));
    }

    fn d_tally(&mut self, done: f32, out: &mut Vec<Page>) {
        let t = self.t;
        let k = ease((t / 18.0).min(1.0));
        let mut words = vec![];
        let run = self.world.run.time;
        let sec = run / 60;
        let par = 150 + 30 * self.camp.stages;
        let grade = |a: &haymaker_core::sim::Actor| {
            let q = a.best as f32 * 1.6 + (300.0 - a.taken).max(0.0) * 0.18 + (par as f32 + 60.0 - sec as f32).max(0.0) * 0.18 - (3 - a.lives.min(3)) as f32 * 14.0;
            if q > 88.0 { "S" } else if q > 62.0 { "A" } else if q > 38.0 { "B" } else { "C" }
        };
        let ranks: Vec<_> = self.world.actors.iter().filter(|a| a.team == 0).map(grade).collect::<Vec<_>>().into_iter().map(|r| self.word(&format!("rank{r}"), r, 58.0, 1.05)).collect();
        let mut u = Ui::new(&self.ty);
        let two = self.camp.heroes.len() > 1;
        u.text(Face::Big, W / 2.0, 46.0, &self.world.run.def.name, Al::C, GOLD.alpha(k));
        let heroes: Vec<_> = self.world.actors.iter().filter(|a| a.team == 0).cloned().collect();
        for (p, a) in heroes.iter().enumerate().take(2) {
            let kit = self.kits[a.kit].clone();
            let c = trail_color(&kit.def);
            let pw = if two { 300.0 } else { 420.0 };
            let x = if two { 14.0 + 312.0 * p as f32 } else { (W - pw) / 2.0 };
            let y = 66.0 + (1.0 - k) * 60.0;
            u.grad(x, y, pw, 236.0, lerp3(c, NIGHT, 0.80), NIGHT, 0.94 * k, 0.0);
            u.rect(x, y, pw * k, 2.0, c, 1.0);
            u.text(Face::Head, x + 16.0, y + 24.0, &kit.def.name, Al::L, ink(c));
            let rows: [(&str, String, u32); 5] = [
                ("TIME", format!("{}:{:02}", sec / 60, sec % 60), par.saturating_sub(sec) * 40),
                ("KNOCKOUTS", a.kos.to_string(), a.kos * 60),
                ("BEST COMBO", a.best.to_string(), a.best * 50),
                ("DAMAGE TAKEN", (a.taken as i32).to_string(), (300.0 - a.taken).max(0.0) as u32 * 10),
                ("LIVES LEFT", a.lives.max(0).to_string(), a.lives.max(0) as u32 * 500),
            ];
            let mut total = 0;
            for (i, (n, v, pts)) in rows.iter().enumerate() {
                let r = ((t - 20.0 - i as f32 * 14.0) / 26.0).clamp(0.0, 1.0);
                if r <= 0.0 {
                    continue;
                }
                let yy = y + 50.0 + i as f32 * 21.0;
                u.rect(x + 14.0, yy + 5.0, pw - 28.0, 1.0, [0.2, 0.22, 0.36], 0.8);
                u.text(Face::Small, x + 16.0, yy, n, Al::L, DIM);
                u.text(Face::Head, x + pw * 0.60, yy + 2.0, v, Al::R, WHITE);
                u.text(Face::Small, x + pw - 16.0, yy, &format!("+{}", (*pts as f32 * r) as u32), Al::R, GOLD);
                total += (*pts as f32 * r) as u32;
            }
            u.text(Face::Head, x + 16.0, y + 180.0, "SCORE", Al::L, WHITE);
            u.text(Face::Head, x + 16.0, y + 198.0, &(a.score + total).to_string(), Al::L, GOLD);
            if t > 120.0 {
                let r = ((t - 120.0) / 7.0).min(1.0);
                let (set, pal) = ranks[p];
                let s = self.art.slot(set, 0);
                let mut q = Quad::new(s, pal, x + pw - 92.0, y + 222.0);
                q.h = 60.0;
                q.scale = 1.0;
                q.flash = 1.0 - r;
                if r < 1.0 {
                    q.y -= (1.0 - r) * 40.0;
                }
                words.push(q);
                u.text(Face::Small, x + pw - 120.0, y + 218.0, "RANK", Al::R, DIM);
            }
            if done == 0.0 && t == 125.0 {
                self.camp.heroes.get_mut(p).map(|h| h.e.score = a.score + total);
            }
        }
        if t > 140.0 && (self.clock / 24.0) as i32 % 3 != 2 {
            u.text(Face::Small, W / 2.0, 322.0, "PRESS HIT TO GO ON", Al::C, WHITE);
        }
        out.push(Page::Flat(u.q));
        let sw = (self.clock * 0.045).sin();
        out.push(Page::Art(words, vec![Light { at: [420.0 + 170.0 * sw, 110.0, 70.0], r: 190.0, c: [1.5, 1.3, 0.9] }]));
    }

    fn d_continue(&mut self, t: f32, out: &mut Vec<Page>) {
        let n = 9 - (t / 66.0) as i32;
        let f = (t % 66.0) / 66.0;
        let mut u = Ui::new(&self.ty);
        u.text(Face::Big, W / 2.0, 110.0, "CONTINUE?", Al::C, GOLD);
        if n >= 0 {
            let z = 1.0 + 1.4 * (1.0 - (f * 6.0).min(1.0)).powi(2);
            let c = if n < 4 { duo([1.0, 0.6, 0.4], RED) } else { WHITE };
            u.scaled(Face::Huge, W / 2.0, 200.0 + (z - 1.0) * 22.0, &n.to_string(), Al::C, c, z);
        }
        u.text(Face::Head, W / 2.0, 236.0, "PRESS START", Al::C, WHITE.alpha(0.6 + 0.4 * (t * 0.15).sin()));
        u.text(Face::Small, W / 2.0, 252.0, "Your score is halved. The night is not.", Al::C, DIM);
        out.push(Page::Flat(u.q));
    }

    fn d_cast(&mut self, i: usize, out: &mut Vec<Page>) {
        let done = self.word("done", "THE LIGHT IS ON", 42.0, 1.0);
        let mut end = None;
        let mut u = Ui::new(&self.ty);
        u.rect(0.0, 0.0, W, 26.0, [0.0; 3], 1.0);
        u.rect(0.0, H - 34.0, W, 34.0, [0.0; 3], 1.0);
        if let Some(id) = self.roll().get(i) {
            let f = self.data.fighters.get(id).cloned().unwrap_or_default();
            let k = ease(((self.t % 170.0 - 14.0) / 18.0).clamp(0.0, 1.0));
            let x = 300.0 + (1.0 - k) * 300.0;
            let c = if f.hero { trail_color(&f) } else { hex("#e8453a") };
            u.grad(x - 30.0, 118.0, 420.0, 74.0, lerp3(c, NIGHT, 0.4), NIGHT, 0.88, 0.4);
            u.text(Face::Small, x + 12.0, 132.0, if f.hero { "STARRING" } else if f.brain.boss { "AND THE BOSS OF THE NIGHT" } else { "WITH" }, Al::L, DIM);
            u.text(Face::Big, x + 8.0, 164.0, &f.name, Al::L, duo([1.0; 3], c));
            u.text(Face::Head, x + 6.0, 183.0, &f.title, Al::L, GOLD);
        } else {
            let k = ((self.t - 170.0 * self.roll().len() as f32) / 40.0).clamp(0.0, 1.0);
            let s = self.art.slot(done.0, 0);
            let sway = (self.clock * 0.02).sin();
            u.grad(0.0, 26.0, W, 120.0, NIGHT, NIGHT, 0.55 * k, 0.0);
            end = Some((Quad { h: 0.0, ..Quad::new(s, done.1, ((W - s.w) / 2.0 + s.ox).round(), 92.0 - (1.0 - ease(k)) * 90.0) }, Light { at: [320.0 + sway * 300.0, 60.0, 70.0], r: 260.0, c: [1.6, 1.3, 0.8] }));
            u.text(Face::Head, W / 2.0, 116.0, "THANK YOU FOR PLAYING", Al::C, WHITE.alpha(k));
            if let Some(h) = self.camp.heroes.first() {
                let s = self.camp.time / 60;
                u.text(Face::Small, W / 2.0, 134.0, &format!("SCORE {}    BEST COMBO {}    TIME {}:{:02}    CONTINUES {}", h.e.score, h.best, s / 60, s % 60, self.camp.credits), Al::C, WHITE.alpha(k));
            }
        }
        u.text(Face::Small, W / 2.0, H - 13.0, "TIDEBREAKERS runs on HAYMAKER, a beat-em-up engine written from scratch in Rust.", Al::C, DIM);
        out.push(Page::Flat(u.q));
        if let Some((q, l)) = end {
            out.push(Page::Art(vec![q], vec![l]));
        }
    }

    fn d_inputs(&self, u: &mut Ui) {
        let rows = self.move_rows(0);
        for (i, (k, n)) in rows.iter().take(7).enumerate() {
            u.text(Face::Small, W - 12.0, 34.0 + i as f32 * 12.0, &format!("{n}   {k}"), Al::R, DIM.alpha(0.85));
        }
    }

    /// How to do things, read off the fighter's own data.
    pub fn move_rows(&self, p: usize) -> Vec<(String, String)> {
        let Some(h) = self.camp.heroes.get(p) else { return vec![] };
        let f = &self.data.fighters[&h.e.fighter];
        let b = &f.binds;
        let n = |m: &str| f.moves.get(m).map(|m| m.name.clone()).filter(|n| !n.is_empty());
        let mut v = vec![];
        let mut add = |how: &str, m: &str| {
            if let Some(n) = n(m) {
                v.push((how.to_string(), n));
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

    fn d_menu(&mut self, out: &mut Vec<Page>) {
        let mut u = Ui::new(&self.ty);
        match self.menu {
            Menu::Pause(s) => {
                u.text(Face::Big, W / 2.0, 96.0, "PAUSED", Al::C, GOLD);
                for (i, t) in PAUSE.iter().enumerate() {
                    let y = 140.0 + i as f32 * 26.0;
                    if i == s {
                        u.grad(W / 2.0 - 116.0, y - 17.0, 226.0, 22.0, TEAL, [0.10, 0.45, 0.62], 0.95, 0.3);
                    }
                    u.text(Face::Head, W / 2.0, y, t, Al::C, if i == s { WHITE } else { DIM });
                }
                let mut y = 290.0;
                for h in &self.camp.heroes {
                    let l: Vec<&str> = h.perks.iter().filter_map(|p| self.data.perks.get(p)).map(|p| p.name.as_str()).collect();
                    if !l.is_empty() {
                        u.text(Face::Small, W / 2.0, y, &format!("{}: {}", self.data.fighters[&h.e.fighter].name, l.join(", ")), Al::C, DIM);
                        y += 13.0;
                    }
                }
            }
            Menu::Moves(p) => {
                let name = self.camp.heroes.get(p).map(|h| self.data.fighters[&h.e.fighter].name.clone()).unwrap_or_default();
                u.panel(96.0, 30.0, 448.0, 300.0, TEAL);
                u.text(Face::Big, 118.0, 66.0, &name, Al::L, GOLD);
                u.text(Face::Small, 526.0, 62.0, "J hit   K jump   L special   I dodge   U super", Al::R, DIM);
                for (i, (k, n)) in self.move_rows(p).iter().enumerate() {
                    let y = 90.0 + i as f32 * 15.0;
                    if i % 2 == 0 {
                        u.rect(106.0, y - 10.0, 428.0, 15.0, [0.14, 0.16, 0.30], 0.5);
                    }
                    u.text(Face::Small, 118.0, y, n, Al::L, WHITE);
                    u.text(Face::Small, 526.0, y, k, Al::R, ink([0.55, 0.92, 0.9]));
                }
                let y = 90.0 + 12.0 * 15.0 + 8.0;
                for (i, l) in ["Tap DODGE as a blow lands to deflect it. Hold a direction to roll.", "Specials turn health green. Land hits to win it back.", "Walk into someone to grab them. Hold HIT to wind up a big one."].iter().enumerate() {
                    u.text(Face::Small, 118.0, y + i as f32 * 13.0, l, Al::L, DIM);
                }
            }
            Menu::Options(s, _) => {
                u.panel(150.0, 62.0, 340.0, 236.0, TEAL);
                u.text(Face::Big, W / 2.0, 98.0, "OPTIONS", Al::C, GOLD);
                let o = &self.opts;
                let on = |b: bool| if b { "ON".to_string() } else { "OFF".to_string() };
                let vals = [LEVELS[o.level].to_string(), String::new(), String::new(), String::new(), on(o.flash), on(o.crt), String::new()];
                for (i, t) in OPTIONS.iter().enumerate() {
                    let y = 130.0 + i as f32 * 24.0;
                    if i == s {
                        u.grad(162.0, y - 16.0, 312.0, 21.0, TEAL, [0.10, 0.45, 0.62], 0.9, 0.3);
                    }
                    let k = if i == s { WHITE } else { DIM };
                    u.text(Face::Head, 176.0, y, t, Al::L, k);
                    if let Some(v) = match i {
                        1 => Some(o.music),
                        2 => Some(o.sfx),
                        3 => Some(o.shake),
                        _ => None,
                    } {
                        for j in 0..10 {
                            let lit = j < v;
                            u.grad(358.0 + j as f32 * 10.0, y - 11.0, 8.0, 11.0, if lit { [1.0, 0.85, 0.4] } else { [0.12, 0.13, 0.24] }, if lit { [0.95, 0.5, 0.15] } else { [0.10, 0.10, 0.20] }, 1.0, 0.25);
                        }
                    } else {
                        u.text(Face::Head, 460.0, y, &vals[i], Al::R, k);
                    }
                }
            }
            Menu::None => {}
        }
        out.push(Page::Flat(u.q));
    }
}

/// A tide of slanted planks washes over the screen and drains away.
pub fn wipe(u: &mut Ui, t: f32) {
    let n = 14;
    let ph = H / n as f32;
    for i in 0..n {
        let d = i as f32 * 0.7;
        let span = W + 80.0;
        let a = ease(((t - d) / 12.0).clamp(0.0, 1.0));
        let b = ease(((t - 24.0 - d) / 12.0).clamp(0.0, 1.0));
        let (x0, x1) = (-40.0 + span * b, -40.0 + span * a);
        if x1 > x0 {
            let y = (i as f32 * ph).floor();
            let k = i as f32 / n as f32;
            u.grad(x0, y, x1 - x0, ph + 1.0, lerp3([0.05, 0.10, 0.24], NIGHT, k), lerp3([0.04, 0.08, 0.20], NIGHT, k), 1.0, 0.4);
            for x in [x0, x1 - 5.0] {
                if x > -40.0 && x < W + 30.0 {
                    u.grad(x, y, 5.0, ph + 1.0, [0.55, 0.98, 0.95], TEAL, 1.0, 0.4);
                }
            }
        }
    }
}
