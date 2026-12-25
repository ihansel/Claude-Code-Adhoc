//! What each screen does with a button press, and what it looks like.

use crate::app::*;
use crate::env;
use crate::gl::{mark, Part};
use crate::hud::*;
use crate::leaf::Pane;
use crate::render::*;
use crate::text::*;
use crate::view;
use crate::view::trail_color;
use haymaker_core::data::*;
use haymaker_core::sim::btn;
use crate::studio::{Framing, Mood, Pic, STRIP};
use haymaker_forge::color::{hex, lerp3, Palette, Rgb};
use haymaker_forge::letter;
use haymaker_forge::math::*;

const OK: u16 = btn::HIT | btn::JUMP | btn::START;
/// Where the title menu sits.
const MX: f32 = 510.0;
/// Ticks between one picture landing on the page and the next.
pub const PASTE: f32 = 13.0;
const TITLE: [&str; 8] = [CONTINUE, READ, "1 PLAYER", "2 PLAYERS", LONG, "TRAINING", "OPTIONS", "CREDITS"];
/// The run just played, as the comic it was.
const READ: &str = "READ YOUR COMIC";
const CONTINUE: &str = "CONTINUE";
/// The one that is played until morning.
const LONG: &str = "THE LONG NIGHT";
const PAUSE: [&str; 5] = ["RESUME", "MOVE LIST", "OPTIONS", "RESTART STAGE", "QUIT TO TITLE"];
const OPTIONS: [&str; 9] = ["DIFFICULTY", "MUSIC", "SOUND", "SCREEN SHAKE", "RUMBLE", "FLASHES", "PICTURE", "CONTROLS", "BACK"];
/// The last two of them lead somewhere.
const CONTROLS: usize = 7;
const ACTS: [&str; 10] = ["UP", "DOWN", "LEFT", "RIGHT", "HIT", "JUMP", "SPECIAL", "DODGE", "SUPER", "PAUSE"];
const SEATS: [&str; 4] = ["ONE PLAYER", "TWO: LEFT", "TWO: RIGHT", "GAMEPAD"];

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
    /// The title's list; a story to go on with stands first, if there is one.
    fn title_rows(&self) -> Vec<&'static str> {
        TITLE.into_iter().filter(|r| match *r { CONTINUE => self.half_way().is_some(), READ => self.leaves > 1, _ => true }).collect()
    }
    pub fn menu_screens(&mut self, press: [u16; 2], any: u16) {
        let mut blip = false;
        let rows = self.title_rows();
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
                blip = step(sel, rows.len(), any & btn::UP != 0, any & btn::DOWN != 0);
                let s = rows[(*sel).min(rows.len() - 1)];
                if any & OK != 0 && any & btn::ESC == 0 {
                    self.sfx("start");
                    self.long = s == LONG;
                    match s {
                        CONTINUE => {
                            // Somebody who left the shop is handed the cover again.
                            let same = self.leaves > 0 && self.half_way().is_some_and(|r| r.issue == self.camp.issue);
                            self.camp = self.half_way().cloned().unwrap_or_default();
                            let to = Go::Node(self.camp.node.clone());
                            self.go(if same { to } else { Go::Cover(Box::new(to)) });
                        }
                        "1 PLAYER" | LONG => self.go(Go::Select { two: false, train: false }),
                        "2 PLAYERS" => self.go(Go::Select { two: true, train: false }),
                        "TRAINING" => self.go(Go::Select { two: false, train: true }),
                        "OPTIONS" => self.menu = Menu::Options(0, false),
                        READ => env::page("open", ""),
                        _ => self.go(Go::Credits),
                    }
                } else if any & (btn::SPECIAL | btn::DODGE | btn::ESC) != 0 {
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
                    self.camp = Camp { heroes: vec![h(cur[0], "")], credits: 0, kept: !train && !self.long, ..Camp::default() };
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
            }
            Scr::Cover { to } => {
                let to = to.clone();
                if self.t == 8.0 || self.t == 26.0 {
                    self.snd.play("slam", 0.8, 0.0);
                }
                if any & OK != 0 && self.t > 30.0 || self.t > 210.0 {
                    self.go(to);
                }
            }
            Scr::Panels { i, shown } => {
                let Some(n) = self.data.story.nodes.iter().find(|n| n.id == self.camp.node).cloned() else { return };
                let len = n.panels.get(*i).map(|p| p.text.chars().count()).unwrap_or(0) as f32;
                if let Some((k, w)) = &mut self.ahead {
                    *w += 1;
                    if self.dry || *w > 6 {
                        let k = *k;
                        self.panel(k);
                    }
                    return;
                }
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
                        if n.panels[k].turn {
                            self.go(Go::Page(k));
                        } else {
                            self.snd.play("page", 0.8, 0.0);
                            self.ahead = Some((k, 0));
                        }
                    } else {
                        self.go(Go::Node(n.next.clone()));
                    }
                }
            }
            Scr::Choice { sel } => {
                let n = self.data.story.nodes.iter().find(|n| n.id == self.camp.node).map(|n| n.choices.clone()).unwrap_or_default();
                let was = *sel;
                let moved = step(sel, n.len().max(1), any & (btn::LEFT | btn::UP) != 0, any & (btn::RIGHT | btn::DOWN) != 0);
                let s = *sel;
                if moved {
                    self.sfx("blip");
                    self.wait_in_ink(was);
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
                            let to = self.onward(&Go::Trick);
                            self.go(to);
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
                if let Some(mut b) = self.fx.bill.take() {
                    for (s, k, _) in b.step(&self.world, &mut self.fx) {
                        self.snd.play(s, k, 0.0);
                    }
                    self.fx.bill = Some(b);
                }
                if any & OK != 0 && self.t > 50.0 || self.t > 900.0 {
                    let dawn = self.camp.long.is_some_and(|(_, n)| n >= self.data.night.fights());
                    self.go(if dawn { Go::Credits } else { Go::Title });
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
        self.wide.resize(self.world.actors.len(), 0.0);
        for (i, w) in self.wide.iter_mut().enumerate() {
            let on = (cur[0] == i || two && cur[1] == i) as i32 as f32;
            *w += (on - *w) * 0.2;
        }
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
        let ok = any & (btn::HIT | btn::JUMP | btn::ENTER) != 0;
        let back = any & (btn::SPECIAL | btn::DODGE | btn::ESC) != 0;
        let start = any & btn::START != 0 && !ok;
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
                                Scr::Play(Mode::Story) if self.camp.long.is_some() => {
                                    self.midnight(self.clock as u32);
                                    self.go(Go::Night);
                                }
                                Scr::Play(Mode::Story) => {
                                    self.camp.stages = self.camp.stages.saturating_sub(self.world.run.def.bonus.is_none() as u32);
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
                let d = if d == 0 && ok && s < CONTROLS { 1 } else { d };
                if d != 0 && s < CONTROLS {
                    let bump = |v: &mut u32, m: u32| *v = (*v as i32 + d).clamp(0, m as i32) as u32;
                    let o = &mut self.opts;
                    match s {
                        0 => o.level = (o.level as i32 + d).rem_euclid(3) as usize,
                        1 => bump(&mut o.music, 10),
                        2 => bump(&mut o.sfx, 10),
                        3 => bump(&mut o.shake, 10),
                        4 => bump(&mut o.rumble, 10),
                        5 => o.flash = !o.flash,
                        6 => o.quality = (o.quality as i32 + d).rem_euclid(4) as usize,
                        _ => {}
                    }
                    self.apply_opts();
                    self.save();
                    self.sfx("tick");
                    if s == 4 {
                        let k = self.opts.rumble as f32 / 10.0;
                        env::rumble(0, k, k * 0.6, 160.0);
                    }
                }
                if ok && s == CONTROLS {
                    self.menu = Menu::Keys(4, if self.camp.heroes.len() > 1 && from { 1 } else { 0 }, from, false);
                    self.sfx("page");
                } else if back || start || ok && s + 1 == OPTIONS.len() {
                    self.menu = if from { Menu::Pause(2) } else { Menu::None };
                    self.sfx("tick");
                }
            }
            Menu::Keys(mut s, mut tab, from, wait) => {
                if wait {
                    return;
                }
                let d = (any & btn::RIGHT != 0) as i32 - (any & btn::LEFT != 0) as i32;
                tab = (tab as i32 + d).rem_euclid(SEATS.len() as i32) as usize;
                if step(&mut s, ACTS.len() + 2, up, down) || d != 0 {
                    self.sfx("blip");
                }
                let ask = ok && s < ACTS.len();
                self.menu = Menu::Keys(s, tab, from, ask);
                if ask {
                    env::ask_key(tab, s);
                    self.sfx("tick");
                } else if ok && s == ACTS.len() {
                    env::ask_key(tab, 99);
                } else if back || start || ok {
                    self.menu = Menu::Options(CONTROLS, from);
                    self.sfx("tick");
                }
            }
            Menu::None => {}
        }
    }

    // ---- drawing ----------------------------------------------------------------

    /// Draws the instant `alpha` of the way from the last tick to this one.
    pub fn draw(&mut self, alpha: f32) {
        let shake = self.fx.shake;
        if self.menu != Menu::None {
            self.fx.shake = 0.0;
        }
        if let Scr::Choice { sel } = self.scr {
            self.roads(sel);
        }
        mark(Part::Pose);
        let live = self.world.tick as f32 + alpha;
        let mut v = view::build(&self.world, &mut self.art, &self.set, &self.crew, &mut self.fx, live, alpha);
        self.fx.shake = shake;
        self.fx.last = self.hud.last.is_some_and(|l| l.t > 2.0 && l.t < l.long());
        v.t = self.clock / 60.0;
        if let Some(l) = self.hud.last.filter(|_| self.fx.last) {
            // The wide shot is a panel too: cut to it.
            let on = |id| self.crew.act(id).map(|a| a.at.x).unwrap_or(l.at.x);
            v.cam.at.x = (on(l.by) + on(l.who)) * 0.5;
            v.cam.at.y = 0.98;
            v.cam.zoom = 1.42 + 0.004 * l.t;
            v.cam.roll = 0.0;
        }
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let beam = self.world.run.def.beam;
        if beam[3] > 0.0 || self.beam > 0.0 || matches!(self.scr, Scr::Title { .. }) {
            let (bx, by, sp, k) = if self.beam > 0.0 { (1870.0, -60.0, 0.5, 1.3) } else { (beam[0], beam[1], beam[2].max(0.2), beam[3]) };
            let k = if matches!(self.scr, Scr::Title { .. }) { 0.9 } else { k };
            // A lamp turning on its post, seen from the side: wide sweeps, brightest as it passes us.
            let a = v.t * sp * 2.0;
            v.beam = [bx - self.world.cam, by, (a.sin() * 0.20).atan2(a.cos()), k * (0.75 + 0.45 * a.sin())];
        }
        if let Scr::Panels { i, .. } = self.scr {
            self.v_panel(i, &mut v);
        }
        if let Scr::Choice { sel } = self.scr {
            self.v_road(sel, &mut v);
        }
        let mut pages: Vec<Page> = vec![];
        let vig = |v: &mut View, k: f32| v.tint = [k; 3];
        match &self.scr {
            Scr::Continue { .. } => {
                v.stark = [1.0, 0.0, 1.0];
                vig(&mut v, 1.0);
                v.grey = 0.0;
            }
            Scr::Tally { .. } => vig(&mut v, 0.45),
            Scr::Over => {
                if self.camp.long.is_none_or(|(_, n)| n < self.data.night.fights()) {
                    v.stark = [1.0, 0.0, 1.0];
                    vig(&mut v, 1.0);
                }
            }
            _ => {}
        }
        if self.menu != Menu::None {
            vig(&mut v, 0.34);
        }
        match &self.scr {
            Scr::Title { menu, sel } => self.d_title(*menu, *sel, &v, &mut pages),
            Scr::Select { cur, lock, two, train } => {
                self.d_select(*cur, *lock, *two, *train, &v, &mut pages);
                bare(&mut v);
            }
            Scr::Cover { .. } => {
                self.d_cover(&mut pages);
                bare(&mut v);
            }
            Scr::Panels { i, shown } => self.d_panels(*i, *shown, &mut pages),
            Scr::Choice { sel } => self.d_choice(*sel, &mut pages),
            Scr::Perk { who, picks, sel, done } => {
                let (w, p, s, d) = (*who, picks.clone(), *sel, *done);
                self.d_perk(w, &p, s, d, &mut pages);
                bare(&mut v);
            }
            Scr::Play(m) => {
                let m = *m;
                let solo = self.camp.heroes.len() < 2;
                if self.dlg.is_none() {
                    self.hud.draw(&self.world, &v.cam, &mut self.art, &mut self.studio, &self.ty, self.clock, solo, m == Mode::Story, &mut pages, &self.fx);
                    if let Some((slot, at, kind)) = self.album.due(&self.world, |a| v.cam.project(crate::render::world(a[0], a[1], a[2]))[0] / W) {
                        if kind == "last" {
                            // Black, white and one colour, whatever the light was doing.
                            v.stark = [1.0, 0.0, 1.0];
                            v.tint = [1.0; 3];
                            v.grey = 0.0;
                        }
                        let p = v.cam.project(crate::render::world(at[0], at[1], at[2]));
                        pages.insert(1, Page::Keep(slot, [p[0], p[1]]));
                    }
                    self.d_bonus(&mut pages);
                }
                if self.hud.last.is_none() && self.hud.cutin <= 0.0 && self.dlg.is_none() {
                    self.d_inset(&v, &mut pages);
                }
                self.d_last(&v, &mut pages);
                self.d_dialog(&mut pages);
                let mut u = Ui::new(&self.ty);
                if self.boxes {
                    self.d_zones(&v.cam, &mut u);
                }
                if m == Mode::Demo && (self.clock / 30.0) as i32 % 3 != 2 {
                    u.scaled(Face::Big, W / 2.0, 120.0, "PRESS START", Al::C, GOLD, 1.3);
                    u.text(Face::Small, W / 2.0, 136.0, "DEMONSTRATION", Al::C, WHITE);
                }
                if m == Mode::Train {
                    u.text(Face::Small, W - 12.0, 15.0, "TRAINING     START: MOVE LIST", Al::R, DIM);
                    self.d_inputs(&mut u);
                }
                pages.push(Page::Flat(u.q));
            }
            Scr::Tally { done } => {
                self.d_tally(*done, &mut pages);
                if self.night.len() > 2 {
                    bare(&mut v);
                }
            }
            Scr::Continue { t } => self.d_continue(*t, &mut pages),
            Scr::Over if self.camp.long.is_some() => self.d_long(&mut pages),
            Scr::Over => {
                let mut u = Ui::new(&self.ty);
                let k = ease((self.t / 40.0).min(1.0));
                let (dark, end) = (ink(INK).bare(), "THE LIGHT STAYS OUT");
                u.fill(Fin::Brush, 26.0, 96.0, 596.0 * k, 78.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                u.scaled(Face::Big, W / 2.0, 149.0, end, Al::C, WHITE.alpha(k), 1.42 + (1.0 - k) * 0.8);
                let a = ((self.t - 40.0) / 14.0).clamp(0.0, 1.0);
                if a > 0.0 {
                    let say = "The Marigold is still out there.";
                    caption(&mut u, 18.0, 312.0, self.ty.width(Face::Small, say) + 20.0, 30.0, 0.0);
                    u.text(Face::Small, 28.0, 331.0, say, Al::L, dark);
                    let s = self.camp.heroes.iter().map(|h| h.e.score).max().unwrap_or(0);
                    let say = format!("SCORE {s}   BEST {}", self.opts.hi);
                    let w = self.ty.width(Face::Head, &say) + 24.0;
                    caption(&mut u, W - w - 20.0, 312.0, w, 30.0, 0.0);
                    u.text(Face::Head, W - 32.0, 332.0, &say, Al::R, dark);
                }
                pages.push(Page::Flat(u.q));
            }
            Scr::Cast { i } => self.d_cast(*i, &mut pages),
        }
        if self.menu != Menu::None {
            self.d_menu(&mut pages);
        }
        if let Some(w) = self.wipe.as_ref().filter(|w| w.to.is_none() && w.have) {
            pages.push(Page::Sheet(crate::leaf::swing(w.t / crate::app::TURN)));
        }
        mark(Part::Faces);
        self.gfx.film(&self.studio);
        self.gfx.scene(&v);
        self.gfx.page(&pages, v.t);
        if let Some(w) = self.wipe.as_mut().filter(|w| w.to.is_some() && !w.have) {
            self.gfx.lift();
            w.have = true;
            if let Some((kind, name)) = self.keepsake() {
                env::page(kind, &name);
                self.leaves += 1;
            }
        } else if let Some((kind, name)) = self.splash() {
            env::page(kind, &name);
            self.leaves += 1;
        }
        mark(Part::End);
    }

    /// Where a head really is, however its owner is tumbling.
    pub(crate) fn head(&self, v: &View, id: u32) -> Option<V3> {
        let s = self.crew.act(id)?;
        const HEAD: usize = haymaker_forge::skin::HEAD as usize;
        // Where he is drawn: on his way to where he will be, and as tall as
        // this one of them is.
        let (r, at, m, k) = v.bodies.iter().find(|c| c.head[3] > 0.0 && c.smear[1] == id as f32).map(|c| (c.head, c.at, v.bones.mat(c.row, HEAD), c.scale)).unwrap_or(([0.0, 1.6, 0.0, 0.1], s.at, s.p.now[HEAD], 1.0));
        let h = |i: usize| (m[i][0] * r[0] + m[i][1] * r[1] + m[i][2] * r[2] + m[i][3]) * k;
        Some(at + v3(h(0) * s.side, h(1), h(2)))
    }
    /// Looks for a place to see somebody's face from: three quarters on, with
    /// no arm in the way, his own or anybody's. Gives the lens its yaw, pitch
    /// and roll. `yaw` is where it would like to stand and `way` the side of
    /// the page the middle is on. Also says how much is still in the way: of
    /// theirs, and of the other's.
    #[allow(clippy::too_many_arguments)]
    fn vantage(&self, v: &View, id: u32, other: u32, at: V3, yaw: f32, roll: f32, way: f32) -> crate::hud::Look {
        let mut plain = crate::hud::Look { turn: [yaw, 0.0, roll], own: 0.0, other: 0.0, whole: None };
        let Some(me) = self.crew.act(id) else { return plain };
        let turn = |v: V3| v3(v.x * me.side, v.y, v.z);
        // How a head is turned in the picture: a body sent flying tumbles as a
        // whole, which its skeleton knows nothing about.
        let drawn = |who: u32| {
            let b = v.bodies.iter().find(|c| c.head[3] > 0.0 && c.smear[1] == who as f32)?;
            let m = v.bones.mat(b.row, haymaker_forge::skin::HEAD as usize);
            let col = |i: usize| v3(m[0][i], m[1][i], m[2][i]).norm();
            let mid = v3(b.head[0], b.head[1], b.head[2]);
            Some((b.at, M3 { x: col(0), y: col(1), z: col(2) }, v3(m[0][3], m[1][3], m[2][3]) + v3(m[0][0], m[1][0], m[2][0]) * mid.x + v3(m[0][1], m[1][1], m[2][1]) * mid.y + v3(m[0][2], m[1][2], m[2][2]) * mid.z))
        };
        let Some((_, seen, _)) = drawn(id) else { return plain };
        let (face, up) = (turn(seen.x), turn(seen.y));
        // Everything that could be in the way, as balls.
        let mut balls: Vec<(V3, f32, bool)> = vec![];
        for (who, own) in [(id, true), (other, false)] {
            let Some(s) = self.crew.act(who) else { continue };
            let k = &s.p.skel;
            let Some((feet, turned, mid)) = drawn(who) else { continue };
            let mut put = |p: V3, r: f32| {
                let p = turned.apply(k.rh.unapply(p - k.head)) + mid;
                balls.push((feet + v3(p.x * s.side, p.y, p.z), r * k.s, own));
            };
            for l in [&k.arm_r, &k.arm_l] {
                for i in 0..5 {
                    put(l.a + (l.b - l.a) * (0.45 + 0.11 * i as f32), 0.075);
                    put(l.b + (l.c - l.b) * (0.2 * i as f32), 0.07);
                }
                put(l.c + l.end.y * 0.07, 0.115);
            }
            for l in [&k.leg_r, &k.leg_l] {
                for i in 0..5 {
                    put(l.b + (l.c - l.b) * (0.25 * i as f32), 0.08);
                }
            }
            if own {
                plain.whole = Some(feet + turn(turned.apply(k.rh.unapply(k.pelvis - k.head)) * 0.55 + mid));
                // His own shoulders and collar.
                put(k.arm_r.a, 0.13);
                put(k.arm_l.a, 0.13);
                put((k.arm_r.a + k.arm_l.a) * 0.5, 0.10);
            } else {
                put(k.head, 0.15);
                put(k.chest, 0.24);
                put(k.pelvis, 0.20);
            }
        }
        let mut best = (f32::MAX, plain);
        for i in -13..=13 {
            for j in -5..=11 {
                let mut cam = Cam::new(at, 6.0);
                (cam.yaw, cam.pitch, cam.slope) = (i as f32 * 0.1, j as f32 * 0.1, 0.0);
                let M3 { x: right, y: high, z: to } = cam.turn();
                let front = to.dot(face);
                let mut bad = if front < 0.72 { (0.72 - front) * 2.4 } else { (front - 0.72) * 0.5 };
                bad += (cam.yaw - yaw).abs() * 0.16 + cam.pitch.abs() * 0.16;
                // Better looking into the page than out of it.
                bad += (-right.dot(face) * way).max(0.0) * 0.45;
                let mut hid = [0.0; 2];
                for (p, r, own) in &balls {
                    let along = (*p - at).dot(to);
                    if along > 0.02 {
                        let off = (*p - at - to * along).len();
                        hid[*own as usize] += (1.0 - off / (r + 0.125)).max(0.0);
                    }
                }
                bad += (hid[0] + hid[1]).min(3.0) * 1.5;
                if bad < best.0 {
                    // Nobody's portrait hangs upside down, whatever befell them.
                    let lean = up.dot(right).atan2(up.dot(high));
                    let turn = lean.clamp(-0.55, 0.55) - lean;
                    // Head over heels, or turned from every lens there is: then
                    // all of them is the picture.
                    let whole = plain.whole.filter(|_| lean.abs() > 1.9 || front < 0.35);
                    best = (bad, crate::hud::Look { turn: [cam.yaw, cam.pitch, if turn.abs() > 0.01 { turn } else { roll }], own: hid[1], other: hid[0], whole });
                }
            }
        }
        best.1
    }

    /// The last panel: the blow that ends a fight tears the page into strips.
    /// Whoever threw it, whoever took it, and between them the street in
    /// black and white. Then everything lets go at once.
    fn d_last(&mut self, v: &View, pages: &mut Vec<Page>) {
        let Some(l) = self.hud.last else { return };
        let (Some(a), Some(b)) = (self.world.find(l.by), self.world.find(l.who)) else { return };
        let (a, b) = (&self.world.actors[a], &self.world.actors[b]);
        let (Some(p), Some(q)) = (self.crew.act(a.id), self.crew.act(b.id)) else { return };
        let (Some(ha), Some(hb)) = (self.head(v, a.id), self.head(v, b.id)) else { return };
        let hue = view::trail_color(&self.world.kits[a.kit].def);
        let page = self.world.run.def.mood.page.clone();
        let spot = page.get(4).map(|c| hex(c)).unwrap_or(BLOOD);
        // Where they are drawn: a blow brings them together.
        let drawn = |id: u32, or: V3| v.bodies.iter().find(|c| c.shadow && c.head[3] > 0.0 && c.smear[1] == id as f32).map_or(or, |c| c.at);
        let (pa, pb) = (drawn(a.id, p.at), drawn(b.id, q.at));
        let dir = if hb.x >= ha.x { 1.0 } else { -1.0 };
        let out = ease(((l.t - l.long()) / 8.0).clamp(0.0, 1.0));
        let lean = 0.20;
        let mut u = Ui::new(&self.ty);
        // Struck from the left, read from the left.
        let strips = [(ha, 0.66, 0.34 * dir, 0.05 * dir, hue, 3.0, -1.0, -dir), (hb.lerp(l.at, if (hb - l.at).len() < 0.7 { 0.06 } else { 0.0 }), 0.70, -0.16 * dir, -0.09 * dir, spot, 7.0, 1.0, dir)];
        for (i, (at, tall, yaw, roll, field, from, way, place)) in strips.into_iter().enumerate() {
            let k = ease(((l.t - from) / 5.0).clamp(0.0, 1.0));
            if k <= 0.0 {
                continue;
            }
            // Found while the panel is still white: the bodies hold still from
            // there on.
            let (me, other) = if i == 0 { (a.id, b.id) } else { (b.id, a.id) };
            let look = self.hud.look[i].filter(|_| l.t > from + 5.0).unwrap_or_else(|| self.vantage(v, me, other, at, yaw, roll, -place));
            // Portraits. Whoever threw it has his to himself, with what is in his
            // hands; whoever took it may have a fist in the face, but nothing that
            // hides it.
            let (home, alone) = (if i == 0 { pa } else { pb }, i == 0 || look.other > 0.30);
            let pick = move |c: &Body| if c.head[3] > 0.0 { c.smear[1] == me as f32 || !alone && c.shadow && c.smear[1] == other as f32 } else { i == 0 && c.shadow && (c.at - home).len() < 0.22 };
            let (at, tall) = look.whole.map_or((at, tall), |m| (m, 1.70));
            self.hud.look[i] = Some(look);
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
            let mut cam = Cam::new(at, 6.0);
            let creep = 1.0 - 0.0032 * l.t;
            [cam.yaw, cam.pitch, cam.roll] = look.turn;
            cam.slope = 0.0;
            if i == 1 && look.own > 0.45 && look.whole.is_none() {
                // An arm of theirs, no matter from where: cut away.
                cam.near = 6.0 - 0.21;
            }
            cam.zoom = 2.0 * 6.0 / (FOCAL * tall * creep);
            let (fw, fh) = (w + h * lean, h);
            let pic = self.studio.close(v, pick, cam, field, dir, fw, fh);
            u.pic_in(&pic, x, y, w, h, lean, [1.0; 3], 1.0, [1.0, 1.0, 1.0, (1.0 - (l.t - from) / 7.0).clamp(0.0, 1.0)]);
        }
        pages.push(Page::Flat(u.q));
    }

    /// Solid letters on the studio floor. `cap` is the height of a capital on
    /// the page; the picture comes back with its size.
    pub(crate) fn word(&mut self, text: &str, cap: f32, turn: [f32; 2], light: Rgb, lamps: Vec<Light>, flash: f32) -> (Pic, f32, f32) {
        let geo = self.art.word(text, 0.150, 0.22, 1.0);
        let pal = self.art.pal("logo", || {
            Palette::build(|n| match n {
                "top" => Some("#f4ead2 .0".into()),
                "accent" => Some("#d3151c .0".into()),
                "ink" => Some("#0c0a12 .0".into()),
                _ => None,
            })
        });
        let w = ((letter::measure(text) / 6.0 + 1.0) * cap).min(STRIP - 4.0);
        let h = cap * 1.75;
        let r = M3::rot_y(turn[0]).mul(&M3::rot_x(turn[1]));
        (self.studio.thing(geo, pal, &r, v3(0.0, 0.5, 0.0), h / cap, light, lamps, flash, w, h), w, h)
    }

    fn d_title(&mut self, menu: bool, sel: usize, v: &View, out: &mut Vec<Page>) {
        let t0 = self.t.min(self.clock);
        let k = ease(((t0 - 12.0) / 26.0).clamp(0.0, 1.0));
        let title = self.data.story.title.clone();
        // Whatever the game is called, its name fits.
        let cap = (560.0 / (letter::measure(&title) / 6.0 + 0.6)).min(92.0);
        // The beam comes round and the letters catch it.
        let sweep = (v.t * 0.42).rem_euclid(3.4) - 0.7;
        let half = 300.0 / cap;
        let bx = -half * 1.6 + sweep * half * 2.0;
        let near = clamp(1.0 - (bx / half).abs() * 0.8, 0.0, 1.0);
        let lamps = vec![Light { at: v3(bx, 0.7, 1.3), r: 3.4, c: mul([1.0, 0.80, 0.30], near * 2.2), cone: 0.0 }];
        let turn = [0.26 + (v.t * 0.55).sin() * 0.05 + (1.0 - k) * 0.7, -0.20 + (v.t * 0.7).cos() * 0.03];
        let (pic, w, h) = self.word(&title, cap, turn, [1.0, 0.95, 0.85], lamps, 0.0);
        let z = 1.0 + (1.0 - k) * 1.6;
        let mut u = Ui::new(&self.ty);
        let cy = 72.0;
        u.pic(&pic, W / 2.0 - w * z / 2.0, cy - h * z / 2.0, w * z, h * z, [1.0; 3], k, [1.0, 1.0, 1.0, (1.0 - (t0 - 36.0) / 14.0).clamp(0.0, 1.0) * k * 0.8]);
        if k >= 1.0 {
            let a = ((t0 - 40.0) / 16.0).clamp(0.0, 1.0);
            let sw = self.ty.width(Face::Head, &self.data.story.subtitle) + 26.0;
            caption(&mut u, W - 34.0 - sw * ease(a), 122.0, sw * ease(a), 20.0, 0.12);
            u.text(Face::Head, W - 34.0 - sw * 0.5, 136.6, &self.data.story.subtitle, Al::C, ink(INK).bare().alpha(a));
        }
        if menu {
            // Night behind the list, in two strokes with ragged ends.
            let w = ease((self.t / 10.0).min(1.0)).max((self.t > 90.0) as i32 as f32);
            for (y, h, x) in [(170.0, 82.0, 0.0), (240.0, 90.0, 14.0)] {
                u.fill(Fin::Brush, MX - 150.0 + x, y, 300.0 * w, h, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
            }
            let rows = self.title_rows();
            let (top, step) = match rows.len() { 0..=6 => (198.0, 24.0), 7 => (186.0, 24.0), _ => (184.0, 21.0) };
            for (i, t) in rows.iter().enumerate() {
                let y = top + i as f32 * step;
                let q = ease(((self.t - 60.0 - i as f32 * 2.0) / 9.0).clamp(0.0, 1.0)).max((self.t > 90.0) as i32 as f32);
                if i == sel {
                    let p = 1.0 + 0.03 * (self.clock * 0.13).sin();
                    u.fill(Fin::Brush, MX - 104.0 * p, y - 18.0, 208.0 * p, 25.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    u.scaled(Face::Head, MX, y, t, Al::C, WHITE, 1.25);
                } else {
                    u.text(Face::Head, MX + (1.0 - q) * 80.0, y, t, Al::C, DIM.alpha(q));
                }
            }
        } else {
            // A stroke of night, so nothing on the wall reads through the words.
            u.fill(Fin::Brush, W - 262.0, 184.0, 270.0, 74.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
            if (self.clock / 26.0) as i32 % 3 != 2 {
                u.scaled(Face::Big, W - 26.0, 238.0, "PRESS START", Al::R, GOLD, 0.95);
            }
        }
        let row = if menu { self.title_rows().get(sel).copied().unwrap_or("") } else { "" };
        let long = row == LONG || row == CONTINUE;
        let best = if let (CONTINUE, Some(r)) = (row, self.half_way()) {
            let who: Vec<String> = r.heroes.iter().map(|h| self.data.fighters[&h.e.fighter].name.to_uppercase()).collect();
            let at = self.node(&r.node).and_then(|n| self.data.stages.get(&n.stage)).map(|s| s.name.clone()).filter(|n| !n.is_empty());
            format!("{}   {}", who.join(" AND "), at.unwrap_or_else(|| format!("AFTER STAGE {}", r.stages)))
        } else if long {
            let n = &self.data.night;
            if self.opts.night == 0 { n.line.clone() } else { format!("{}   LONGEST {}", n.line, if self.opts.night >= n.fights() { "DAWN".into() } else { n.clock(self.opts.night) }) }
        } else {
            format!("BEST {:06}", self.opts.hi)
        };
        if long {
            caption(&mut u, 10.0, H - 34.0, self.ty.width(Face::Small, &best) + 22.0, 24.0, 0.0);
            u.text(Face::Small, 21.0, H - 18.0, &best, Al::L, ink(INK).bare());
        } else {
            u.text(Face::Small, 12.0, H - 9.0, &best, Al::L, DIM);
        }
        u.text(Face::Small, W - 12.0, H - 9.0, "HAYMAKER ENGINE 2", Al::R, DIM);
        out.push(Page::Flat(u.q));
    }

    /// How long the night was. The hour itself stands in the picture.
    fn d_long(&mut self, out: &mut Vec<Page>) {
        let night = self.data.night.clone();
        let n = self.camp.long.map_or(0, |l| l.1);
        let dawn = n >= night.fights();
        let mut u = Ui::new(&self.ty);
        let dark = ink(INK).bare();
        let a = ((self.t - 40.0) / 14.0).clamp(0.0, 1.0);
        let head = if dawn { "YOU SAW THE SUN COME UP" } else { "YOU LASTED UNTIL" };
        let w = self.ty.width(Face::Head, head) * 1.3 + 30.0;
        caption(&mut u, 18.0 - (1.0 - ease(a)) * (w + 40.0), 16.0, w, 28.0, 0.12);
        u.scaled(Face::Head, 18.0 - (1.0 - ease(a)) * (w + 40.0) + w * 0.5, 36.4, head, Al::C, dark, 1.3);
        if self.t > 90.0 {
            let say = if dawn { &night.won } else { &night.lost };
            caption(&mut u, 18.0, 312.0, self.ty.width(Face::Small, say) + 20.0, 30.0, 0.0);
            u.text(Face::Small, 28.0, 331.0, say, Al::L, dark);
            let s = self.camp.heroes.iter().map(|h| h.e.score).max().unwrap_or(0);
            let best = if self.opts.night >= night.fights() { "DAWN".into() } else { night.clock(self.opts.night) };
            let say = if self.opts.night <= n && n > 0 { format!("SCORE {s}   YOUR LONGEST YET") } else { format!("SCORE {s}   LONGEST {best}") };
            let w = self.ty.width(Face::Head, &say) + 24.0;
            caption(&mut u, W - w - 20.0, 312.0, w, 30.0, 0.0);
            u.text(Face::Head, W - 20.0 - w * 0.5, 332.0, &say, Al::C, dark);
        }
        out.push(Page::Flat(u.q));
    }

    /// The line-up: a tall panel for each. Whoever is chosen gets the room and
    /// the colour, and may step out of it; the rest wait in black ink.
    fn d_select(&mut self, cur: [usize; 2], lock: [u32; 2], two: bool, train: bool, v: &View, out: &mut Vec<Page>) {
        let ids = self.hero_ids();
        let mut u = Ui::new(&self.ty);
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        let ask = if train { "WHO IS TRAINING?" } else if self.long { "WHO STAYS UP?" } else { "WHO GOES TO THE POINT?" };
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
        // The one stepping out is drawn over the others.
        at.sort_by(|a, b| wide[a.0].total_cmp(&wide[b.0]));
        for (i, x, w) in at {
            let g = wide[i];
            let d = &self.data.fighters[&ids[i]];
            let c = trail_color(d);
            let id = self.world.actors[i].id;
            let Some(p) = self.crew.act(id).map(|a| a.at) else { continue };
            let face = self.head(v, id).unwrap_or(p + v3(0.0, d.look.build.height - 0.2, 0.0));
            panel(&mut u, x, y, w, h, lerp3([0.045, 0.040, 0.058], c, g), LEAN, 0.0);
            u.fill(Fin::Dots, x, y, w, h, al4(lerp3(c, INK, 0.42), 0.9 * g), al4(c, 0.0), LEAN, 8.0);
            u.fill(Fin::Speed, x, y, w, h, al4(INK, g), [0.0, 0.0, 0.0, 0.7 * g], LEAN, 30.0);
            let tall = d.look.build.height;
            let mix = |a: f32, b: f32| a + (b - a) * g;
            let (ex, up, dn) = if g > 0.5 { (56.0, 46.0, 12.0) } else { (0.0, 0.0, 0.0) };
            let (fw, fh) = (w + h * LEAN + ex * 2.0, h + up + dn);
            // A bust, or the whole of them with their feet on the line.
            let up_arms = (0..1 + two as usize).any(|p| cur[p] == i && lock[p] > 0) as i32 as f32;
            let see = mix(0.92, tall * (1.02 + 0.16 * up_arms));
            let mut cam = Cam::new((face - v3(0.02, 0.17, 0.0)).lerp(p + v3(0.12, see * 0.44, 0.0), g), 6.0);
            cam.at.y += see * (up - dn) / h * 0.5;
            cam.zoom = 2.0 * 6.0 / (FOCAL * see * fh / h);
            cam.yaw = mix(0.30, 0.10);
            cam.slope = mix(-0.02, 0.05);
            // He stands on something: a pool of black.
            if g > 0.05 {
                u.fill(Fin::Brush, x + 8.0, y + h - 30.0, w - 10.0, 24.0, al4(INK, g), al4(INK, g), 0.0, 0.3);
            }
            let pic = self.studio.close(v, move |b: &Body| b.shadow && (b.at - p).len() < 0.22, cam, lerp3([1.0, 0.96, 0.88], c, 0.5), 1.0, fw, fh);
            if g > 0.5 {
                u.pic(&pic, x - ex, y - up, fw, fh, [1.0; 3], 1.0, [0.0; 4]);
            } else {
                u.pic_in(&pic, x, y, w, h, LEAN, [1.0; 3], 1.0, [0.0; 4]);
            }
            u.inked(1.0 - clamp(g * 1.05, 0.0, 1.0));
            if g < 0.6 {
                u.text(Face::Head, x + h * LEAN + 5.0, y + 19.0, &d.name, Al::L, ink(PAPER).alpha(1.0 - g / 0.6));
            }
            for p in (0..1 + two as usize).filter(|p| cur[*p] == i) {
                if two {
                    let tx = x + h * LEAN + 6.0 + if cur[0] == cur[1] { 30.0 * p as f32 } else { 0.0 };
                    u.rect(tx, y + 6.0, 26.0, 14.0, INK, 1.0);
                    u.text(Face::Small, tx + 13.0, y + 16.4, ["1P", "2P"][p], Al::C, WHITE);
                }
                if lock[p] > 0 {
                    let k = ((self.t - lock[p] as f32) / 9.0).clamp(0.0, 1.0);
                    u.scaled(Face::Big, x + w * 0.5 + 6.0, y + h - 14.0, "READY!", Al::C, GOLD.alpha(k), 1.25 + 2.2 * (1.0 - ease(k)));
                }
            }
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
            for (i, (n, v)) in [("POWER", d.power), ("SPEED", d.speed), ("REACH", d.reach)].iter().enumerate() {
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

    /// The panels of the page that panel `i` is on: the first of them, and
    /// where each lies.
    fn spread(&self, n: &haymaker_core::data::Node, i: usize) -> (usize, Vec<Pane>) {
        let first = (0..=i.min(n.panels.len().saturating_sub(1))).rev().find(|k| n.panels[*k].turn).unwrap_or(0);
        let len = n.panels[first..].iter().enumerate().position(|(k, p)| k > 0 && p.turn).unwrap_or(n.panels.len() - first);
        let auto = crate::leaf::layout(len);
        let at = |k: usize| {
            let p = &n.panels[first + k];
            if p.pane[2] > 0.0 { Pane { at: p.pane, skew: p.skew } } else { auto[k.min(auto.len() - 1)] }
        };
        (first, (0..len).map(at).collect())
    }
    /// Sets the view up to print the panel that is being drawn.
    fn v_panel(&mut self, i: usize, v: &mut View) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        let Some(p) = n.panels.get(i) else { return };
        let (first, at) = self.spread(&n, i);
        let on = (self.camp.node.clone(), first);
        let fresh = self.sheet.as_ref() != Some(&on);
        let lost = self.gfx.paper(fresh, PAPER);
        self.sheet = Some(on);
        if lost && i > first {
            // The screen was turned round: the page is drawn again, at once.
            self.upto = i;
            self.panel(first);
            return;
        }
        if p.cam[2] > 0.0 {
            v.cam.at.y = p.cam[1] * crate::render::M;
            v.cam.zoom = p.cam[2] * (1.0 + 0.00012 * self.t);
        }
        // Inked first, then coloured; and all at once when there is no more time.
        let t = if self.ahead.is_some() || self.wipe.as_ref().is_some_and(|w| w.to.is_some()) { 99.0 } else { self.t };
        v.print = Some(crate::render::Print { pane: at[i - first], drawn: ease((t / 16.0).min(1.0)), burst: p.burst * 3.0 });
        v.turn = clamp((t - 13.0) / 30.0, 0.0, 1.0);
        self.dry = v.turn >= 1.0;
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
    }
    fn d_panels(&mut self, i: usize, shown: f32, out: &mut Vec<Page>) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        if n.panels.get(i).is_none() {
            return;
        }
        let (first, at) = self.spread(&n, i);
        out.push(Page::Leaf);
        let mut u = Ui::new(&self.ty);
        for (k, pane) in at.iter().enumerate().take(i - first + 1) {
            let p = &n.panels[first + k];
            let now = first + k == i;
            if now && self.t < 18.0 {
                break;
            }
            let [x, y, w, h] = pane.at;
            let lines = self.ty.wrap(Face::Small, &p.text, ((w - 30.0) / 1.12).min(230.0));
            let bw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(0.0, f32::max) * 1.12 + 16.0;
            let bh = lines.len() as f32 * 13.4 + 8.0;
            let c = if p.corner.is_empty() { if k % 2 == 0 { "bl" } else { "br" } } else { p.corner.as_str() };
            // On the edge of the panel, a little way out of it.
            let bx = if c.ends_with('l') { x + 7.0 } else { x + w - bw - 7.0 };
            let by = if c.starts_with('t') { y + 7.0 } else { y + h - bh - 7.0 };
            caption(&mut u, bx, by, bw, bh, 0.0);
            let mut left = if now { shown as usize } else { usize::MAX };
            for (j, l) in lines.iter().enumerate() {
                let s: String = l.chars().take(left).collect();
                left = left.saturating_sub(l.chars().count() + 1);
                u.scaled(Face::Small, bx + 8.0, by + 13.4 + j as f32 * 13.4, &s, Al::L, ink(INK).bare(), 1.12);
            }
        }
        let done = shown >= n.panels[i].text.chars().count() as f32;
        if done && self.wipe.is_none() && (self.clock / 22.0) as i32 % 3 != 2 {
            let q = "PRESS HIT";
            let qw = self.ty.width(Face::Small, q) + 14.0;
            u.rect(W - qw - 6.0, H - 15.0, qw, 13.0, INK, 1.0);
            u.text(Face::Small, W - 13.0, H - 5.0, q, Al::R, WHITE);
        }
        out.push(Page::Flat(u.q));
    }

    fn d_choice(&mut self, sel: usize, out: &mut Vec<Page>) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        out.push(Page::Leaf);
        let mut u = Ui::new(&self.ty);
        let aw = self.ty.width(Face::Head, &n.title) * 1.15 + 30.0;
        caption(&mut u, 24.0, 22.0, aw, 24.0, 0.12);
        u.scaled(Face::Head, 24.0 + aw * 0.5, 39.2, &n.title, Al::C, ink(INK).bare(), 1.15);
        for (i, ((text, to), pane)) in n.choices.iter().zip(crate::leaf::layout(n.choices.len())).enumerate() {
            let on = i == sel;
            let inn = ease(((self.t - 6.0 - i as f32 * 6.0) / 14.0).clamp(0.0, 1.0));
            let (head, body) = text.split_once(':').unwrap_or((text, ""));
            let mut s = body.trim().to_string();
            if let Some(f) = s.get(0..1) {
                s = f.to_uppercase() + &s[1..] + ".";
            }
            let [px, py, pw, ph] = pane.at;
            let st = self.node(to).and_then(|n| self.data.stages.get(&n.stage));
            let name = st.map(|s| s.name.clone()).unwrap_or_default();
            let lines = self.ty.wrap(Face::Small, &s, pw - 90.0);
            let z = if on { 1.15 } else { 0.95 };
            let nz = ((pw - 76.0) / self.ty.width(Face::Head, &name).max(1.0)).min(1.0);
            // What the road is, in a box at the foot of its picture.
            let cw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(self.ty.width(Face::Head, &name) * nz, f32::max) + 24.0;
            let ch = lines.len() as f32 * 13.0 + 26.0;
            let left = px < 40.0;
            let x = if left { px + 14.0 } else { px + pw - 14.0 - cw } + (1.0 - inn) * if left { -400.0 } else { 400.0 };
            let y = py + ph - ch - 14.0;
            caption(&mut u, x, y, cw, ch, 0.0);
            u.scaled(Face::Head, x + 11.0, y + 18.0, &name, Al::L, ink(if on { BLOOD } else { INK }).bare(), nz);
            for (j, l) in lines.iter().enumerate() {
                u.text(Face::Small, x + 11.0, y + 32.0 + j as f32 * 13.0, l, Al::L, ink(INK).bare());
            }
            let hw = self.ty.width(Face::Big, head) * z;
            let hx = if left { x + 4.0 } else { x + cw - hw - 12.0 };
            let c = if on { BLOOD } else { INK };
            u.fill(Fin::Brush, hx - 14.0, y - 34.0, hw + 44.0, 38.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, hx, y - 5.0, head, Al::L, if on { WHITE } else { ink(PAPER) }, z);
        }
        out.push(Page::Flat(u.q));
    }
    /// Both roads lie on one page: the one picked is alive and in colour, the
    /// others wait in ink. This draws the ones that wait, when it has to.
    fn roads(&mut self, sel: usize) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        let on = (self.camp.node.clone(), 0);
        let fresh = self.sheet.as_ref() != Some(&on);
        if !self.gfx.paper(fresh, PAPER) && !fresh {
            return;
        }
        self.sheet = Some(on);
        for i in (0..n.choices.len()).filter(|i| *i != sel) {
            self.choice_view(i);
            self.settle();
            self.wait_in_ink(i);
        }
        self.choice_view(sel);
        self.settle();
    }
    /// Everybody in a new picture finds their place.
    fn settle(&mut self) {
        self.world.live();
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
    }
    /// The road on show goes back to ink where it stands.
    fn wait_in_ink(&mut self, i: usize) {
        let live = self.world.tick as f32;
        let mut v = view::build(&self.world, &mut self.art, &self.set, &self.crew, &mut self.fx, live, 1.0);
        v.t = self.clock / 60.0;
        self.v_road(i, &mut v);
        v.turn = 0.0;
        self.gfx.scene(&v);
    }
    fn v_road(&self, i: usize, v: &mut View) {
        let Some(n) = self.node(&self.camp.node) else { return };
        let Some(pane) = crate::leaf::layout(n.choices.len()).get(i).copied() else { return };
        if let Some(s) = n.views.get(i).filter(|s| s.cam[2] > 0.0) {
            v.cam.at.y = s.cam[1] * crate::render::M;
            v.cam.zoom = s.cam[2];
        }
        v.print = Some(crate::render::Print { pane, drawn: 1.0, burst: 0.0 });
        v.turn = clamp(self.world.tick as f32 / 26.0, 0.0, 1.0);
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
    }

    fn d_perk(&mut self, who: usize, picks: &[String], sel: usize, done: f32, out: &mut Vec<Page>) {
        let mut u = Ui::new(&self.ty);
        let h = self.camp.heroes.get(who).cloned().unwrap_or_default();
        let id = h.e.fighter.clone();
        let hero = self.data.fighters.get(&id).cloned().unwrap_or_default();
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        let ask = "LEARN A TRICK";
        let aw = self.ty.width(Face::Big, ask) * 1.1;
        u.fill(Fin::Brush, 4.0, 10.0, aw + 40.0, 36.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
        u.scaled(Face::Big, 20.0, 38.0, ask, Al::L, WHITE, 1.1);
        // What is known already goes under it, in as many lines as there is room for.
        let known: Vec<&str> = h.perks.iter().filter(|p| done == 0.0 || !picks.contains(p)).filter_map(|p| self.data.perks.get(p)).map(|p| p.name.as_str()).collect();
        let mut lines = if known.is_empty() { vec![] } else { self.ty.wrap(Face::Small, &format!("Knows {}.", known.join(", ")), W - aw - 70.0) };
        lines.truncate(2);
        let top = if lines.is_empty() { 34.0 } else { 20.0 };
        u.text(Face::Small, aw + 58.0, top, &format!("{} picks one. It lasts all night.", hero.name), Al::L, ink(INK).bare());
        for (i, l) in lines.iter().enumerate() {
            u.text(Face::Small, aw + 58.0, top + 12.5 + 11.5 * i as f32, l, Al::L, ink(INK).bare().alpha(0.72));
        }
        let (cw, ch, foot, lean) = (196.0, 284.0, 62.0, 0.09);
        let mut halos = vec![];
        let mut charms = vec![];
        for (i, perk) in picks.iter().enumerate() {
            let p = self.data.perks[perk].clone();
            let c = hex(&p.color);
            let on = i == sel;
            let inn = ease(((self.t - 4.0 - i as f32 * 6.0) / 18.0).clamp(0.0, 1.0));
            let mut y = 56.0 + (1.0 - inn) * 320.0;
            if done > 0.0 && !on {
                y += (done * 0.8).powi(2);
            }
            let x = W / 2.0 + (i as f32 - 1.5) * (cw + 8.0) + 4.0 - ch * lean * 0.5;
            // The hero doing it: in ink, until it is the one.
            let ph = ch - foot;
            u.grad(x - 2.0 - 2.0 * lean, y - 2.0, cw + 4.0, ch + 4.0, INK, INK, 1.0, lean);
            let field = if on { c } else { lerp3(PAPER, INK, 0.14) };
            let at = x + foot * lean;
            u.grad(at, y, cw, ph, field, lerp3(field, INK, if on { 0.34 } else { 0.10 }), 1.0, lean);
            if on {
                u.fill(Fin::Dots, at, y, cw, ph, al4(lerp3(c, INK, 0.45), 0.9), al4(c, 0.0), lean, 9.0);
                u.fill(Fin::Speed, at, y, cw, ph, al4(INK, 0.9), [0.0, 0.0, 0.0, 0.4], lean, 17.0);
            }
            let (clip, beat) = match hero.binds.named(&p.act).and_then(|m| hero.moves.get(m)) {
                Some(m) if p.at == 0 => (m.clip.clone(), m.hits.first().map_or(12, |h| h.at as i32 + 2)),
                Some(m) => (m.clip.clone(), p.at as i32),
                None => (p.act.clone(), p.at as i32),
            };
            let now = self.clock as i32;
            let t = match (on, beat) {
                (_, 0) => if on { now % 96 } else { 9 },
                (true, b) => (now % (b + 44)).min(b),
                (false, b) => b,
            };
            let tall = hero.look.build.height * if on { 0.92 } else { 0.98 };
            let f = Framing { tall, up: 0.10, across: 0.14, yaw: 0.34, side: 1.0 };
            let fw = cw + ph * lean;
            let pic = self.studio.figure(&mut self.art, &self.data, &self.kits, &id, &h.e.tint, &clip, t, &p.item, c, f, false, fw, ph);
            u.pic_in(&pic, at, y, cw, ph, lean, [1.0; 3], 1.0, [0.0; 4]);
            u.inked(if on { 0.0 } else { 1.0 });
            // A stroke with the name, and what it does on paper.
            u.grad(x, y + ph, cw, foot, PAPER, PAPER, 1.0, lean);
            let k = if on { BLOOD } else { INK };
            u.fill(Fin::Brush, x - 8.0, y + ph - 16.0, cw + 30.0, 33.0, al4(k, 1.0), al4(k, 1.0), 0.0, 0.0);
            let nz = ((cw - 14.0) / self.ty.width(Face::Head, &p.name)).min(1.35);
            u.scaled(Face::Head, x + cw / 2.0 + 6.0, y + ph + 7.0, &p.name, Al::C, if on { WHITE } else { ink(PAPER) }, nz);
            for (j, l) in self.ty.wrap(Face::Small, &p.text, cw - 26.0).iter().enumerate() {
                u.text(Face::Small, x + cw / 2.0 + 2.0, y + ph + 30.0 + j as f32 * 13.0, l, Al::C, ink(INK).bare());
            }
            let geo = self.art.thing(&format!("i_{}", p.icon));
            let pal = self.art.pal(&format!("c/{}", p.color), || {
                Palette::build(|n| match n {
                    "accent" => Some(format!("{} .6", p.color)),
                    "metal" => Some("#aab4c4 .9".into()),
                    "ink" => Some("#2a2c3c .8".into()),
                    "glow" => Some("#ffd84a .9 .6".into()),
                    _ => None,
                })
            });
            let sp = if done > 0.0 && on { 0.22 } else if on { 0.05 } else { 0.012 };
            let bob = if on { (self.clock * 0.08).sin() * 4.0 } else { 0.0 };
            let (cx, cy) = (x + cw - 8.0, y + 32.0 + bob);
            if done > 0.0 && on {
                let k = done / 46.0;
                let mut r = Prim::new(Sh::Ring, cx, cy, 30.0 + 300.0 * ease(k), 30.0 + 300.0 * ease(k), [c[0], c[1], c[2], 1.0 - k]);
                r.add = 1.0;
                r.p = 0.09 * (1.0 - k);
                halos.push(r);
            }
            let r = M3::rot_x(0.18).mul(&M3::rot_y(self.clock * sp + i as f32));
            let lamps = vec![Light { at: v3(0.4 * (self.clock * 0.06).cos(), 0.35, 0.5), r: 1.4, c: [1.6, 1.4, 1.0], cone: 0.0 }];
            let flash = if done > 0.0 && on { (1.0 - done / 12.0).max(0.0) } else { 0.0 };
            let pic = self.studio.thing(geo, pal, &r, V3::ZERO, 0.62, c, lamps, flash, 150.0, 130.0);
            let z = if on { 0.62 } else { 0.46 };
            charms.push((pic, cx - 75.0 * z, cy - 65.0 * z, 150.0 * z, 130.0 * z, if on { 0.0 } else { 1.0 }));
        }
        out.push(Page::Flat(u.q));
        out.push(Page::Fx(halos));
        let mut u = Ui::new(&self.ty);
        for (p, x, y, w, h, k) in charms {
            u.pic(&p, x, y, w, h, [1.0; 3], 1.0, [0.0; 4]);
            u.inked(k);
        }
        out.push(Page::Flat(u.q));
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
        // Wide enough for a raised hand; the balloon covers the rest.
        let (pw, ph) = (268.0, 204.0);
        // A window as much taller as what they wear is.
        let high = 1.0 + 1.6 * self.data.fighters.get(&l.who).map_or(0.0, |f| f.look.headroom(None));
        let slide = (1.0 - e) * 90.0;
        let fx = if left { -31.0 - slide } else { W - pw + 31.0 + slide };
        // A slash of the speaker's colour behind them.
        let bx = if left { -30.0 } else { W + 30.0 - 262.0 * e };
        u.fill(Fin::Brush, bx, y - 70.0, 262.0 * e, 150.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
        let f = Framing { tall: 0.72, up: -0.135, ..Framing::bust(side) };
        let (f, ph) = (Framing { up: f.up + 0.5 * f.tall * (high - 1.0), tall: f.tall * high, ..f }, ph * high);
        let pic = self.studio.star(&mut self.art, &self.data, &self.kits, &l.who, "", if left { "talkl" } else { "talkr" }, Mood::named(&l.mood), "idle", more, c, f, pw, ph);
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

    /// The night so far, as a page: its best moments, and what was said of them.
    /// Hands back the layer the figures go on.
    fn d_night<'a>(ty: &'a Type, night: &[(crate::leaf::Shot, String)], t: f32, k: f32, name: &str, out: &mut Vec<Page>) -> Ui<'a> {
        let mut u = Ui::new(ty);
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        out.push(Page::Flat(std::mem::take(&mut u.q)));
        let at = crate::leaf::spread(night.len());
        // They land one after another, the last with the most weight.
        let land = |i: usize| ((t - 4.0 - i as f32 * PASTE) / 7.0).clamp(0.0, 1.0);
        out.push(Page::Cuts(night.iter().zip(&at).enumerate().filter(|(i, _)| land(*i) > 0.0).map(|(i, ((s, _), p))| (*p, s.slot, 1.0 + (1.0 - ease(land(i))) * 0.35)).collect()));
        for (i, ((_, l), p)) in night.iter().zip(&at).enumerate() {
            let e = ((t - 14.0 - i as f32 * PASTE) / 8.0).clamp(0.0, 1.0);
            if e <= 0.0 || l.is_empty() {
                continue;
            }
            let [x, y, w, h] = p.at;
            let lines = ty.wrap(Face::Small, l, (w - 26.0).min(170.0));
            let bw = lines.iter().map(|l| ty.width(Face::Small, l)).fold(0.0, f32::max) + 13.0;
            let bh = lines.len() as f32 * 12.0 + 6.5;
            // Words at the top left, or at the foot, where the fight is not.
            let (bx, by) = if i % 2 == 0 { (x + 6.0, y + 6.0) } else { (x + w - bw - 6.0 - p.skew[1].abs() * 0.5, y + h - bh - 6.0) };
            caption(&mut u, bx, by - (1.0 - ease(e)) * 5.0, bw, bh, 0.0);
            for (j, l) in lines.iter().enumerate() {
                u.text(Face::Small, bx + 6.5, by + 11.6 + j as f32 * 12.0 - (1.0 - ease(e)) * 5.0, l, Al::L, ink(INK).bare());
            }
        }
        // The heading of the column beside it.
        let z = (200.0 / ty.width(Face::Head, name)).min(1.35);
        u.fill(Fin::Brush, 408.0, 13.0, 236.0 * k, 34.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
        u.scaled(Face::Head, 418.0, 35.0, name, Al::L, WHITE.alpha(k), z);
        u
    }
    fn d_tally(&mut self, done: f32, out: &mut Vec<Page>) {
        let t = self.t;
        let k = ease((t / 18.0).min(1.0));
        let run = self.world.run.time;
        let sec = run / 60;
        let par = if self.camp.long.is_some() { 70 } else { 150 + 30 * self.camp.stages };
        // A bonus round is marked on the job, not on the fighting.
        let job = self.world.run.def.bonus.clone().map(|b| (self.world.run.won, self.world.run.clock / 60, b));
        let grade = |a: &haymaker_core::sim::Actor| {
            if let Some((won, left, b)) = &job {
                return if !won { "C" } else if *left as f32 > b.seconds * 0.40 { "S" } else if *left as f32 > b.seconds * 0.15 { "A" } else { "B" };
            }
            let q = a.best as f32 * 1.6 + (300.0 - a.taken).max(0.0) * 0.18 + (par as f32 + 60.0 - sec as f32).max(0.0) * 0.18 - (3 - a.lives.min(3)) as f32 * 14.0;
            if q > 88.0 { "S" } else if q > 62.0 { "A" } else if q > 38.0 { "B" } else { "C" }
        };
        let heroes: Vec<_> = self.world.actors.iter().filter(|a| a.team == 0).cloned().collect();
        let two = heroes.len() > 1;
        // A page of the fight itself, when there was enough of one.
        let comic = self.night.len() > 2;
        let r = ((t - 120.0) / 7.0).clamp(0.0, 1.0);
        let marks: Vec<_> = heroes
            .iter()
            .map(|a| {
                let w = grade(a);
                let lamps = vec![Light { at: v3((self.clock * 0.045).sin() * 1.2, 0.9, 1.0), r: 2.6, c: [2.4, 2.0, 1.3], cone: 0.0 }];
                (w, self.word(w, if comic && two { 40.0 } else if comic { 66.0 } else { 74.0 }, [(self.clock * 0.05).sin() * 0.35, 0.0], [1.0, 0.6, 0.2], lamps, 1.0 - r))
            })
            .collect();
        // Alone, the hero stands beside the page and has an opinion of the mark.
        let face = (!two && !heroes.is_empty() && !comic).then(|| {
            let a = &heroes[0];
            let kit = &self.kits[a.kit];
            let c = trail_color(&kit.def);
            let mood = if t < 122.0 { Mood::Calm } else { match marks[0].0 { "S" | "A" => Mood::Laugh, "B" => Mood::Calm, _ => Mood::Hurt } };
            let id = kit.id.clone();
            (self.studio.star(&mut self.art, &self.data, &self.kits, &id, &a.tint, "tally", mood, "idle", false, c, Framing::bust(1.0), 268.0, 268.0), c)
        });
        let mut u = Ui::new(&self.ty);
        let (pw, ph) = if comic { (208.0, if two { 142.0 } else { 222.0 }) } else { (if two { 292.0 } else { 372.0 }, 232.0) };
        let name = self.world.run.def.name.clone();
        if comic {
            u = App::d_night(&self.ty, &self.night, t, k, &name, out);
        } else {
        let nw = self.ty.width(Face::Head, &name) * 1.3 + 30.0;
        caption(&mut u, 18.0 - (1.0 - k) * (nw + 40.0), 14.0, nw, 27.0, 0.12);
        u.scaled(Face::Head, 18.0 - (1.0 - k) * (nw + 40.0) + nw * 0.5, 33.6, &name, Al::C, ink(INK).bare(), 1.3);
        }
        if let Some((pic, c)) = face {
            u.fill(Fin::Brush, -30.0, 132.0, 330.0 * k, 190.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.pic(&pic, -14.0 - (1.0 - k) * 120.0, H - 268.0, 268.0, 268.0, [1.0; 3], 1.0, [0.0; 4]);
        }
        let (dark, red) = (ink(INK).bare(), ink(BLOOD).bare());
        for (p, a) in heroes.iter().enumerate().take(2) {
            let kit = self.kits[a.kit].clone();
            let c = trail_color(&kit.def);
            let x = if comic { W - pw - 14.0 } else if two { 20.0 + 308.0 * p as f32 } else { W - pw - 26.0 };
            let y = if comic { if two { 56.0 + 156.0 * p as f32 } else { 92.0 } } else { 74.0 } + (1.0 - k) * 300.0;
            panel(&mut u, x, y, pw, ph, PAPER, 0.0, 0.0);
            let hw = self.ty.width(Face::Big, &kit.def.name) * 0.9 + 42.0;
            u.fill(Fin::Brush, x - 12.0, y - 12.0, hw * k, 36.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, x + 14.0, y + 15.0, &kit.def.name, Al::L, WHITE, 0.9);
            let rows: Vec<(&str, String, u32)> = match &job {
                Some((won, left, b)) => vec![
                    ("THE JOB", if *won { "DONE".into() } else { "NOT TODAY".into() }, if *won { b.score } else { 0 }),
                    ("TIME LEFT", format!("{left} S"), if *won { left * b.spare } else { 0 }),
                ],
                None => vec![
                    ("TIME", format!("{}:{:02}", sec / 60, sec % 60), par.saturating_sub(sec) * 40),
                    ("KNOCKOUTS", a.kos.to_string(), a.kos * 60),
                    ("BEST COMBO", a.best.to_string(), a.best * 50),
                    ("DAMAGE TAKEN", (a.taken as i32).to_string(), (300.0 - a.taken).max(0.0) as u32 * 10),
                    ("LIVES LEFT", a.lives.max(0).to_string(), a.lives.max(0) as u32 * 500),
                ],
            };
            // Two people share the column, so their figures stand closer.
            let tight = comic && two;
            let gap = if job.is_some() { 32.0 } else if tight { 13.5 } else { 20.5 };
            let mut total = 0;
            for (i, (n, v, pts)) in rows.iter().enumerate() {
                let r = ((t - 20.0 - i as f32 * 14.0) / 26.0).clamp(0.0, 1.0);
                if r <= 0.0 {
                    continue;
                }
                let yy = y + if tight { 33.0 } else { 48.0 } + i as f32 * gap;
                let side = if comic { 9.0 } else { 16.0 };
                u.rect(x + side - 2.0, yy + if tight { 3.0 } else { 5.5 }, pw - side * 2.0 + 4.0, 0.8, INK, 0.22);
                u.text(Face::Small, x + side, yy, n, Al::L, dark);
                u.scaled(Face::Head, x + pw * if comic { 0.70 } else { 0.66 }, yy + if tight { 0.6 } else { 2.0 }, v, Al::R, dark, if tight { 0.74 } else { 1.0 });
                u.text(Face::Small, x + pw - side, yy, &format!("+{}", (*pts as f32 * r) as u32), Al::R, red);
                total += (*pts as f32 * r) as u32;
            }
            // The round paid for itself as it ended.
            if job.is_some() {
                total = 0;
            }
            let foot = y + ph;
            u.text(if tight { Face::Small } else { Face::Head }, x + if comic { 9.0 } else { 16.0 }, foot - if tight { 24.0 } else { 46.0 }, "SCORE", Al::L, dark);
            u.scaled(Face::Big, x + if comic { 8.0 } else { 15.0 }, foot - if tight { 7.0 } else { 18.0 }, &(a.score + total).to_string(), Al::L, red, if tight { 0.62 } else { 0.9 });
            if t > 120.0 {
                let (pic, w, h) = marks[p].1;
                let z = 1.0 + (1.0 - ease(r)) * 2.0;
                if comic {
                    // Stamped across the corner of the sheet.
                    let (cx, cy) = (x + pw - if two { 30.0 } else { 40.0 }, foot - if two { 25.0 } else { 27.0 });
                    let b = if two { 28.0 } else { 46.0 };
                    u.fill(Fin::Brush, cx - b * 1.15, cy - b * 0.5, b * 2.3 * r, b, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    u.pic(&pic, cx - w * z / 2.0, cy - h * z / 2.0, w * z, h * z, [1.0; 3], r, [0.0; 4]);
                } else {
                    u.fill(Fin::Brush, x + pw - 150.0, y + 166.0, 146.0 * r, 52.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    u.pic(&pic, x + pw - 70.0 - w * z / 2.0, y + 190.0 - h * z / 2.0, w * z, h * z, [1.0; 3], r, [0.0; 4]);
                }
            }
            if done == 0.0 && t == 125.0 {
                self.camp.heroes.get_mut(p).map(|h| h.e.score = a.score + total);
            }
        }
        if t > 140.0 && self.wipe.is_none() && (self.clock / 24.0) as i32 % 3 != 2 {
            u.text(Face::Small, W - 16.0, if comic { 351.0 } else { 330.0 }, "PRESS HIT TO GO ON", Al::R, if comic { dark } else { WHITE });
        }
        out.push(Page::Flat(u.q));
    }

    fn d_continue(&mut self, t: f32, out: &mut Vec<Page>) {
        let n = 9 - (t / 66.0) as i32;
        let f = (t % 66.0) / 66.0;
        let mut u = Ui::new(&self.ty);
        let dark = ink(INK).bare();
        caption(&mut u, 18.0, 14.0, 176.0, 28.0, 0.12);
        u.scaled(Face::Head, 106.0, 34.0, "CONTINUE?", Al::C, dark, 1.4);
        if n >= 0 {
            // The count, slapped on in red, and drying as it runs out.
            let z = 1.7 + 2.4 * (1.0 - (f * 7.0).min(1.0)).powi(2);
            u.fill(Fin::Brush, W - 226.0, 96.0, 220.0 * (0.5 + f * 4.0).min(1.0), 132.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.1 * n as f32);
            u.scaled(Face::Huge, W - 120.0, 196.0 + (z - 1.7) * 22.0, &n.to_string(), Al::C, WHITE, z);
        }
        caption(&mut u, 18.0, 312.0, 226.0, 30.0, 0.0);
        u.text(Face::Small, 28.0, 331.0, "Your score is halved. The night is not.", Al::L, dark);
        if (t * 0.05) as i32 % 3 != 2 {
            u.scaled(Face::Head, W - 120.0, 262.0, "PRESS START", Al::C, WHITE, 1.1);
        }
        out.push(Page::Flat(u.q));
    }

    fn d_cast(&mut self, i: usize, out: &mut Vec<Page>) {
        let n = self.roll().len();
        let k1 = ((self.t - 170.0 * n as f32) / 40.0).clamp(0.0, 1.0);
        let done = (i >= n).then(|| {
            let sway = (self.clock * 0.02).sin();
            let lamps = vec![Light { at: v3(sway * 5.0, 0.8, 1.2), r: 3.4, c: [3.2, 2.7, 1.6], cone: 0.0 }];
            self.word("THE LIGHT IS ON", 46.0, [sway * 0.08, 0.0], [0.3, 0.6, 0.9], lamps, 0.0)
        });
        let mut u = Ui::new(&self.ty);
        gutter(&mut u, 26.0, 34.0);
        if let Some(id) = self.roll().get(i) {
            let f = self.data.fighters.get(id).cloned().unwrap_or_default();
            let k = ease(((self.t % 170.0 - 14.0) / 18.0).clamp(0.0, 1.0));
            let x = 300.0 + (1.0 - k) * 300.0;
            let c = if f.hero { trail_color(&f) } else { hex("#e8453a") };
            let role = if f.hero { "STARRING" } else if f.brain.boss { "AND THE BOSS OF THE NIGHT" } else { "WITH" };
            let wide = (self.ty.width(Face::Big, &f.name) * 1.3).max(self.ty.width(Face::Head, &f.title)) + 70.0;
            u.fill(Fin::Brush, x - 34.0, 118.0, wide * k, 56.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
            u.fill(Fin::Brush, x - 18.0, 168.0, (wide - 20.0) * k, 26.0, al4(lerp3(c, INK, 0.12), 1.0), al4(lerp3(c, INK, 0.12), 1.0), 0.0, 0.0);
            let rw = self.ty.width(Face::Small, role) + 18.0;
            caption(&mut u, x - 8.0, 106.0, rw, 15.0, 0.1);
            u.text(Face::Small, x - 8.0 + rw * 0.5, 116.8, role, Al::C, ink(INK).bare());
            u.scaled(Face::Big, x + 4.0, 161.0, &f.name, Al::L, WHITE, 1.3);
            u.text(Face::Head, x + 4.0, 187.0, &f.title, Al::L, WHITE);
        } else {
            let k = k1;
            u.grad(0.0, 26.0, W, 120.0, NIGHT, NIGHT, 0.55 * k, 0.0);
            if let Some((pic, w, h)) = done {
                u.pic(&pic, W / 2.0 - w / 2.0, 70.0 - h / 2.0 - (1.0 - ease(k)) * 90.0, w, h, [1.0; 3], 1.0, [0.0; 4]);
            }
            u.text(Face::Head, W / 2.0, 116.0, "THANK YOU FOR PLAYING", Al::C, WHITE.alpha(k));
            if let Some(h) = self.camp.heroes.first() {
                let s = self.camp.time / 60;
                u.text(Face::Small, W / 2.0, 134.0, &format!("SCORE {}    BEST COMBO {}    TIME {}:{:02}    CONTINUES {}", h.e.score, h.best, s / 60, s % 60, self.camp.credits), Al::C, WHITE.alpha(k));
            }
        }
        u.text(Face::Small, W / 2.0, H - 13.0, "TIDEBREAKERS runs on HAYMAKER, a beat-em-up engine written from scratch in Rust.", Al::C, ink(INK).bare());
        out.push(Page::Flat(u.q));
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
                        u.fill(Fin::Brush, W / 2.0 - 122.0, y - 19.0, 244.0, 27.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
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
                // A page of the book, held up to the street.
                let (dark, red) = (ink(INK).bare(), ink(BLOOD).bare());
                panel(&mut u, 96.0, 30.0, 448.0, 300.0, PAPER, 0.0, 0.0);
                let nw = self.ty.width(Face::Big, &name) + 52.0;
                u.fill(Fin::Brush, 84.0, 34.0, nw, 42.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                u.text(Face::Big, 112.0, 66.0, &name, Al::L, WHITE);
                let seat = if self.camp.heroes.len() < 2 { 0 } else { 1 + p.min(1) };
                let key = |i: usize| self.keys.get(seat).and_then(|k| k.get(i)).and_then(|k| k.split(" / ").next()).unwrap_or("").to_string();
                u.text(Face::Small, 526.0, 62.0, &format!("{} hit   {} jump   {} special   {} dodge   {} super", key(4), key(5), key(6), key(7), key(8)), Al::R, dark);
                for (i, (k, n)) in self.move_rows(p).iter().enumerate() {
                    let y = 90.0 + i as f32 * 15.0;
                    if i % 2 == 0 {
                        u.rect(106.0, y - 10.5, 428.0, 15.0, INK, 0.09);
                    }
                    u.text(Face::Small, 118.0, y, n, Al::L, dark);
                    u.text(Face::Small, 526.0, y, k, Al::R, red);
                }
                let y = 90.0 + 12.0 * 15.0 + 8.0;
                for (i, l) in ["Tap DODGE as a blow lands to deflect it. Hold a direction to roll.", "Specials turn health green. Land hits to win it back.", "Walk into someone to grab them. Hold HIT to wind up a big one."].iter().enumerate() {
                    u.text(Face::Small, 118.0, y + i as f32 * 13.0, l, Al::L, dark.alpha(0.75));
                }
            }
            Menu::Options(s, _) => {
                panel(&mut u, 150.0, 46.0, 340.0, 274.0, PAPER, 0.0, 0.0);
                u.fill(Fin::Brush, 138.0, 50.0, 214.0, 42.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
                u.text(Face::Big, 172.0, 82.0, "OPTIONS", Al::L, GOLD);
                let o = &self.opts;
                let on = |b: bool| if b { "ON".to_string() } else { "OFF".to_string() };
                let vals = [LEVELS[o.level].to_string(), String::new(), String::new(), String::new(), String::new(), on(o.flash), ["AUTO", "FAST", "GOOD", "BEST"][o.quality.min(3)].to_string(), String::new(), String::new()];
                for (i, t) in OPTIONS.iter().enumerate() {
                    let y = 113.0 + i as f32 * 24.0;
                    if i == s {
                        u.fill(Fin::Brush, 158.0, y - 18.0, 324.0, 26.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    }
                    let k = if i == s { WHITE } else { ink(INK).bare() };
                    u.text(Face::Head, 176.0, y, t, Al::L, k);
                    if let Some(v) = match i {
                        1 => Some(o.music),
                        2 => Some(o.sfx),
                        3 => Some(o.shake),
                        4 => Some(o.rumble),
                        _ => None,
                    } {
                        for j in 0..10 {
                            let lit = j < v;
                            u.grad(358.0 + j as f32 * 10.0, y - 11.0, 8.0, 11.0, if i == s { PAPER } else { INK }, if i == s { PAPER } else { INK }, if lit { 1.0 } else { 0.16 }, 0.25);
                        }
                    } else {
                        u.text(Face::Head, 460.0, y, &vals[i], Al::R, k);
                    }
                }
            }
            Menu::Keys(s, tab, _, wait) => {
                panel(&mut u, 120.0, 8.0, 400.0, 344.0, PAPER, 0.0, 0.0);
                u.fill(Fin::Brush, 108.0, 12.0, 232.0, 42.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
                u.text(Face::Big, 142.0, 44.0, "CONTROLS", Al::L, GOLD);
                // Whose hands: four tabs, turned with left and right.
                for (i, t) in SEATS.iter().enumerate() {
                    let x = 134.0 + i as f32 * 94.0;
                    if i == tab {
                        u.fill(Fin::Brush, x - 4.0, 59.0, 96.0, 20.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
                    }
                    u.text(Face::Small, x + 44.0, 73.0, t, Al::C, if i == tab { WHITE } else { ink(INK).bare().alpha(0.6) });
                }
                let none = vec![];
                let page = self.keys.get(tab).unwrap_or(&none);
                for (i, t) in ACTS.iter().copied().chain(["AS IT WAS", "BACK"]).enumerate() {
                    let y = 100.0 + i as f32 * 20.4 + if i >= ACTS.len() { 8.0 } else { 0.0 };
                    if i == s {
                        u.fill(Fin::Brush, 128.0, y - 16.0, 384.0, 23.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    }
                    let k = if i == s { WHITE } else { ink(INK).bare() };
                    u.text(Face::Head, 146.0, y, t, Al::L, k);
                    let v = if wait && i == s {
                        if (self.clock as u32 / 14) % 2 == 0 { if tab == 3 { "PRESS A BUTTON" } else { "PRESS A KEY" } } else { "" }
                    } else {
                        page.get(i).map(|t| if t.is_empty() { "NOTHING" } else { t.as_str() }).unwrap_or("")
                    };
                    u.text(Face::Head, 496.0, y, v, Al::R, if i == s { GOLD } else { k });
                }
            }
            Menu::None => {}
        }
        out.push(Page::Flat(u.q));
    }
}

/// A box for words: paper, with a pen line round it.
/// Nobody will see the street under a whole sheet of paper, so none is drawn.
fn bare(v: &mut View) {
    v.bodies.clear();
    v.sets.clear();
    v.far.clear();
    v.fx.clear();
    v.ribbons.clear();
    v.lights.clear();
}
pub fn caption(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, slant: f32) {
    u.grad(x + 2.6, y + 3.0, w, h, INK, INK, 1.0, slant);
    u.grad(x - 1.6, y - 1.6, w + 3.2, h + 3.2, INK, INK, 1.0, slant);
    u.grad(x, y, w, h, PAPER, PAPER, 1.0, slant);
}
/// A frame on the page: paper gutter, ink rule, a flat field with a screen of
/// dots in its shade and, if asked, rows of speed.
#[allow(clippy::too_many_arguments)]
pub fn panel(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, field: Rgb, lean: f32, dots: f32) {
    for (g, c) in [(5.5, PAPER), (2.0, INK)] {
        u.grad(x - g - g * lean, y - g, w + g * 2.0, h + g * 2.0, c, c, 1.0, lean);
    }
    u.grad(x, y, w, h, field, field, 1.0, lean);
    if dots > 0.0 {
        u.fill(Fin::Dots, x, y, w, h, al4(lerp3(field, INK, if dots > 5.0 { 0.42 } else { 0.14 }), 0.9), al4(field, 0.0), lean, dots);
    }
}
/// Paper above and below, so that the picture becomes a wide panel.
pub fn gutter(u: &mut Ui, top: f32, foot: f32) {
    if top > 0.5 {
        u.rect(0.0, 0.0, W, top, PAPER, 1.0);
        u.rect(0.0, top, W, 2.0, INK, 1.0);
    }
    if foot > 0.5 {
        u.rect(0.0, H - foot, W, foot, PAPER, 1.0);
        u.rect(0.0, H - foot - 2.0, W, 2.0, INK, 1.0);
    }
}
fn al4(c: Rgb, a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}


impl App {
    /// Films up to 32 people at once over the canvas, eight to a row, for the
    /// Workshop's buttons to copy.
    pub fn stills(&mut self, who: &[(String, String)]) -> bool {
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        for (i, (id, tint)) in who.iter().take(32).enumerate() {
            let Some(f) = self.data.fighters.get(id) else { continue };
            let (c, k) = (trail_color(f), W / 8.0);
            let (x, y) = ((i % 8) as f32 * k, (i / 8) as f32 * k);
            u.grad(x, y, k, k, lerp3(c, NIGHT, 0.55), NIGHT, 1.0, 0.0);
            let pic = self.studio.star(&mut self.art, &self.data, &self.kits, id, tint, &format!("still{tint}"), Mood::Grim, "idle", false, c, Framing { tall: 0.42, ..Framing::face(1.0) }, k, k);
            u.pic(&pic, x, y, k, k, [1.0; 3], 1.0, [0.0; 4]);
        }
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// A clip as a strip of frames.
    #[allow(clippy::too_many_arguments)]
    pub fn strip(&mut self, who: &str, tint: &str, clip: &str, from: i32, step: i32, n: usize, cols: usize) -> bool {
        let Some(f) = self.data.fighters.get(who) else { return false };
        let c = trail_color(f);
        let rows = n.div_ceil(cols.max(1)).max(1);
        let (w, h) = (W / cols.max(1) as f32, H / rows as f32);
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, H, [0.30, 0.32, 0.38], [0.20, 0.21, 0.27], 1.0, 0.0);
        for (i, (p, t)) in self.studio.strip(&mut self.art, &self.data, &self.kits, who, tint, clip, from, step.max(1), n, c, w, h).into_iter().enumerate() {
            let (x, y) = ((i % cols) as f32 * w, (i / cols) as f32 * h);
            u.pic(&p, x, y, w, h, [1.0; 3], 1.0, [0.0; 4]);
            u.rect(x, y + h * 0.938, w - 1.0, 0.4, [0.1; 3], 0.6);
            u.text(Face::Small, x + 3.0, y + 10.0, &if i == 0 { format!("{clip} {t}") } else { t.to_string() }, Al::L, DIM);
        }
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// A model sheet: the whole figure, two moves, and the head from two sides.
    pub fn sheet(&mut self, who: &str, tint: &str, acts: &[(String, i32)]) -> bool {
        let Some(f) = self.data.fighters.get(who) else { return false };
        let (c, name, high) = (trail_color(f), f.name.clone(), f.look.build.height);
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        let mut u = Ui::new(&self.ty);
        u.grad(0.0, 0.0, W, H, [0.62, 0.58, 0.50], [0.48, 0.44, 0.38], 1.0, 0.0);
        let full = |yaw: f32| Framing { tall: high * 1.24, up: 0.0, across: 0.10, yaw, side: 1.0 };
        let head = |yaw: f32| Framing { tall: 0.50, up: -0.03, across: 0.0, yaw, side: 1.0 };
        let put = |u: &mut Ui, st: &mut crate::studio::Studio, art: &mut crate::art::Art, clip: &str, t: i32, fr: Framing, close: bool, r: [f32; 4]| {
            let p = st.figure(art, &self.data, &self.kits, who, tint, clip, t, "", c, fr, close, r[2], r[3]);
            u.pic(&p, r[0], r[1], r[2], r[3], [1.0; 3], 1.0, [0.0; 4]);
        };
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, full(0.0), false, [0.0, 0.0, 250.0, 360.0]);
        for (i, (clip, t)) in acts.iter().take(2).enumerate() {
            put(&mut u, &mut self.studio, &mut self.art, clip, *t, Framing { across: 0.35, tall: high * 1.35, ..full(0.0) }, false, [250.0, 180.0 * i as f32, 210.0, 180.0]);
        }
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, head(0.0), true, [460.0, 0.0, 180.0, 180.0]);
        put(&mut u, &mut self.studio, &mut self.art, "idle", 0, head(0.75), true, [460.0, 180.0, 180.0, 180.0]);
        u.text(Face::Head, 8.0, 24.0, &name, Al::L, WHITE);
        let pages = [Page::Flat(u.q)];
        self.gfx.film(&self.studio);
        self.gfx.page(&pages, 0.0);
        true
    }
    /// The whole wall of a stage from far away, so nothing leans. Its foot is
    /// the bottom edge. Returns the metres the picture is wide.
    pub fn still_wall(&mut self, id: &str) -> f32 {
        let Some(mut def) = self.data.stages.get(id).cloned() else { return 0.0 };
        def.mood.rain = 0.0;
        def.mood.haze_amount = 0.0;
        def.lamps.clear();
        // Of a shaft, its foot.
        let mut first = true;
        def.wall.retain(|p| match p.str("ride", "") {
            "shaft" => std::mem::replace(&mut first, false),
            "top" => false,
            _ => true,
        });
        let set = crate::art::StageArt::load(&mut self.art, &def);
        let mut v = View { tone: Tone::of(&def.mood), sets: set.walls, sky_kind: 2, ..View::default() };
        let wide = def.length * M;
        let tall = wide * H / W;
        v.cam = Cam::new(v3(wide * 0.5, tall * 0.5, WALL_Z), 16.0 * wide / 8.0);
        v.cam.slope = 0.0;
        v.cam.zoom = 2.0 * v.cam.dist / (crate::render::FOCAL * tall);
        self.gfx.scene(&v);
        wide
    }
}
