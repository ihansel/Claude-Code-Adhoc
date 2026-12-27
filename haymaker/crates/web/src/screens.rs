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
const TITLE: [&str; 9] = [CONTINUE, READ, "1 PLAYER", PAL, "2 PLAYERS", LONG, "TRAINING", "OPTIONS", "CREDITS"];
/// The run just played, as the comic it was.
const READ: &str = "READ YOUR COMIC";
const CONTINUE: &str = "CONTINUE";
/// Two of them, and one of you.
const PAL: &str = "WITH A PARTNER";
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
                    self.pal = s == PAL;
                    match s {
                        CONTINUE => {
                            // Somebody who left the shop is handed the cover again.
                            let same = self.leaves > 0 && self.half_way().is_some_and(|r| r.issue == self.camp.issue);
                            self.camp = self.half_way().cloned().unwrap_or_default();
                            let to = Go::Node(self.camp.node.clone());
                            self.go(if same { to } else { Go::Cover(Box::new(to)) });
                        }
                        "1 PLAYER" | LONG => self.go(Go::Select { two: false, train: false }),
                        PAL | "2 PLAYERS" => self.go(Go::Select { two: true, train: false }),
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
            Scr::Panels { i, .. } => {
                let Some(n) = self.data.story.nodes.iter().find(|n| n.id == self.camp.node).cloned() else { return };
                let Some(p) = n.panels.get(*i) else { return };
                let len = (p.text.chars().count() + self.said(p).iter().map(|s| s.1.chars().count()).sum::<usize>()) as f32;
                if let Some((k, w)) = &mut self.ahead {
                    *w += 1;
                    if self.dry || *w > 6 {
                        let k = *k;
                        self.panel(k);
                    }
                    return;
                }
                let Scr::Panels { i, shown } = &mut self.scr else { return };
                if self.t > 24.0 {
                    *shown = (*shown + 0.62).min(len);
                }
                // Whoever cannot wait for the light gets it at once, but gets it.
                let (dark, lit) = if p.dark > 0.0 { (p.dark, p.dark + crate::ray::Ray::dawns(self.world.run.def.beacon[2] * 60.0)) } else { (0.0, 0.0) };
                if self.t < dark && any & (btn::HIT | btn::JUMP) != 0 {
                    self.t = dark;
                }
                if self.t == dark && dark > 0.0 {
                    self.snd.play("relight", 1.0, 0.0);
                }
                let any = if self.t < lit { any & btn::START } else { any };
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
                    self.menu = Menu::Keys(4, if self.people() > 1 && from { 1 } else { 0 }, from, false);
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
        if let Scr::Perk { sel, picks, .. } = &self.scr {
            let (sel, n) = (*sel, picks.len());
            self.cards(sel, n);
        }
        mark(Part::Pose);
        let live = self.world.tick as f32 + alpha;
        self.fx.dip = self.hud.drop(alpha);
        let mut v = view::build(&self.world, &mut self.art, &self.set, &self.crew, &mut self.fx, live, alpha);
        self.fx.shake = shake;
        self.fx.last = self.hud.last.is_some_and(|l| l.t > 2.0 && l.t < l.long());
        v.t = self.clock / 60.0;
        if let Some(l) = self.hud.last.filter(|_| self.fx.last) {
            // The wide shot is a panel too: cut to it.
            let on = |id| self.crew.act(id).map(|a| a.at).unwrap_or(l.at);
            let (a, b) = (on(l.by), on(l.who));
            // Between two portraits there is room for two metres of street. If
            // the blow has thrown them further apart than that, stand back; and
            // if that is not enough, it is about whoever was thrown.
            let (gap, up) = ((a.x - b.x).abs(), a.y.max(b.y).max(0.0));
            let zoom = (1.42 * f32::min(2.1 / (gap + 1.0), 2.6 / (up + 1.9))).clamp(0.74, 1.42);
            let room = (2.1 * 1.42 / zoom - 1.0).max(0.0);
            v.cam.at.x = (a.x + b.x) * 0.5 + (b.x - a.x).signum() * (gap - room).max(0.0) * 0.5;
            v.cam.at.y = 0.98 + (up * 0.5).min(1.0);
            v.cam.zoom = zoom + 0.004 * l.t;
            v.cam.roll = 0.0;
        }
        if matches!(self.scr, Scr::Play(_)) {
            v.cam.at.x += self.lean[0];
            v.cam.at.y += self.lean[1];
            v.cam.zoom *= 1.0 + self.lean[2];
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
        if let Scr::Perk { sel, .. } = self.scr {
            self.v_card(sel, &mut v);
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
            Scr::Panels { i, shown } => self.d_panels(*i, *shown, &v, &mut pages),
            Scr::Choice { sel } => self.d_choice(*sel, &mut pages),
            Scr::Perk { who, picks, sel, done } => {
                let (w, p, s, d) = (*who, picks.clone(), *sel, *done);
                self.d_perk(w, &p, s, d, &mut pages);
            }
            Scr::Play(m) => {
                let m = *m;
                let solo = self.camp.heroes.len() < 2;
                if self.dlg.is_none() {
                    self.hud.heads = self.world.actors.iter().filter_map(|a| self.crew.head(a.id).map(|h| (a.id, h))).collect();
                    self.hud.draw(&self.world, &v.cam, &mut self.art, &mut self.studio, &self.ty, self.clock, solo, m == Mode::Story, &mut pages, &self.fx);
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
        if self.dlg.is_none() && matches!(self.scr, Scr::Play(_)) {
            self.keepsake(&mut v);
        }
        self.gfx.film(&self.studio);
        self.gfx.scene(&v);
        self.gfx.page(&pages, v.t);
        if let Some(w) = self.wipe.as_mut().filter(|w| w.to.is_some() && !w.have) {
            self.gfx.lift();
            w.have = true;
            if let Some((kind, name)) = self.turned() {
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
            let k = &s.sk;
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

    /// Takes a picture for the album when one is due: the same instant, seen
    /// from wherever both of them can be seen best.
    fn keepsake(&mut self, v: &mut View) {
        let Some((kind, ids, last)) = self.album.due() else { return };
        let Some((cam, cut, faces, bad)) = self.portrait(v, ids, kind) else {
            if last {
                self.album.drop_it();
            }
            return;
        };
        // Backs of heads and faces behind an arm are not worth paper: a tick
        // later may be better, and the blow that ends a night is always kept.
        if bad > if last { 1.0 } else { 0.6 } && kind != "last" {
            if last {
                self.album.drop_it();
            }
            return;
        }
        let Some(slot) = self.album.take(cut, faces.clone(), bad) else { return };
        let sets = std::mem::take(&mut v.sets);
        let (front, back): (Vec<_>, Vec<_>) = sets.into_iter().partition(|s| s.front);
        let was = (v.cam, v.stark, v.tint, v.grey, v.shake, v.sweep, v.flash, v.white, v.spot, v.punch, v.danger, v.plate);
        v.sets = back;
        v.cam = cam;
        // Stars and smoke go where no face is.
        let clear = |p: &Prim| {
            let q = cam.project(v3(p.at[0], p.at[1], p.at[2]));
            let r = p.half[0].max(p.half[1]) * q[2];
            p.flat || p.add > 0.9 || r > 200.0 || faces.iter().all(|f| (q[0] - W * 0.5 - f[0]).hypot(q[1] - H * 0.5 - f[1]) > r * 0.8 + f[2] * 0.5)
        };
        let (fx, over): (Vec<_>, Vec<_>) = std::mem::take(&mut v.fx).into_iter().partition(clear);
        v.fx = fx;
        (v.shake, v.sweep, v.flash, v.white, v.danger, v.punch) = ([0.0; 2], [0.0; 3], 0.0, 0.0, 0.0, [0.0; 4]);
        // The great blows leave nothing behind them but one flat colour: the
        // hero's own, and red for the one that ended it.
        let field = match kind {
            "last" => Some(BLOOD),
            "super" => self.world.find(ids[0]).map(|i| view::trail_color(&self.world.kits[self.world.actors[i].kit].def)),
            _ => None,
        };
        (v.stark, v.tint, v.grey, v.plate) = ([0.0; 3], [1.0; 3], 0.0, field.map(linear));
        // Nobody is still white from the blow by the time it is on paper.
        let lit: Vec<_> = v.bodies.iter_mut().map(|b| (std::mem::take(&mut b.tint), std::mem::take(&mut b.glow))).collect();
        self.gfx.scene(v);
        self.gfx.page(&[Page::Keep(slot)], v.t);
        v.bodies.iter_mut().zip(lit).for_each(|(b, l)| (b.tint, b.glow) = l);
        v.sets.extend(front);
        v.fx.extend(over);
        (v.cam, v.stark, v.tint, v.grey, v.shake, v.sweep, v.flash, v.white, v.spot, v.punch, v.danger, v.plate) = was;
    }
    /// Where to stand to have two people in one picture, both faces to be seen
    /// and no head cut. Gives the box round them in it, their faces, and how
    /// bad it is: nothing in the way and nobody's back turned is 0.
    fn portrait(&self, v: &View, ids: [u32; 2], kind: &str) -> Option<(Cam, [f32; 4], Vec<[f32; 4]>, f32)> {
        use crate::leaf::BOX;
        let flat = kind == "splat";
        let two = [self.crew.act(ids[0])?, self.crew.act(ids[1])?];
        let heads = [self.head(v, ids[0])?, self.head(v, ids[1])?];
        // What has to be in it, and what could be in the way, as balls.
        let (mut all, mut balls): (Vec<(V3, f32)>, Vec<(V3, f32, usize)>) = (vec![], vec![]);
        let mut others = vec![];
        for b in v.bodies.iter().filter(|b| b.head[3] > 0.0 && b.fade > 0.4) {
            let Some(s) = self.crew.act(b.smear[1] as u32) else { continue };
            let own = ids.iter().position(|i| *i as f32 == b.smear[1]).unwrap_or(2);
            let k = &s.sk;
            let put = |p: V3| b.at + v3(p.x * s.side, p.y, p.z);
            let hand = |l: &haymaker_forge::rig::Limb| l.c + l.end.y * (0.08 * k.s);
            for (p, r) in [(k.chest, 0.24), (k.pelvis, 0.20), (k.arm_r.b, 0.08), (k.arm_l.b, 0.08), (hand(&k.arm_r), 0.15), (hand(&k.arm_l), 0.15), (k.arm_r.b.lerp(k.arm_r.c, 0.5), 0.08), (k.arm_l.b.lerp(k.arm_l.c, 0.5), 0.08)] {
                balls.push((put(p), r * k.s, own));
                if own < 2 {
                    all.push((put(p), r * k.s * 0.9));
                }
            }
            for l in [&k.leg_r, &k.leg_l] {
                balls.push((put(l.c), 0.13 * k.s, own));
                balls.push((put(l.b), 0.12 * k.s, own));
                if own < 2 {
                    all.push((put(l.b), 0.10));
                    // A foot on the ground can be left out, one in the air cannot.
                    if l.c.y > 0.45 {
                        all.push((put(l.c), 0.16));
                    }
                }
            }
            // A coil of rope on a back is as wide as the back.
            if let Some(i) = self.data.items.get(&self.world.kits[s.kit()].def.wields).filter(|i| !i.coil.is_empty()) {
                for a in 0..10 {
                    let (y, z) = (a as f32 * 0.6283).sin_cos();
                    balls.push((put(k.chest + k.rc.apply(v3(-i.hang[0], i.hang[1] + y * 0.36, z * 0.36) * k.s)), 0.09, own));
                }
            }
            if own < 2 {
                // Room for what is worn on it.
                all.push((heads[own], 0.21 * k.s));
                let worn = self.world.kits[s.kit()].def.look.headroom(None);
                all.push((heads[own] + v3(0.0, 0.14 + worn, 0.0), 0.20 * k.s));
            } else {
                balls.push((put(k.head), 0.17, own));
                others.push(put(k.head));
                // A great blow is about everybody it sends up.
                let (h, to) = (put(k.head), (heads[0] + heads[1]) * 0.5);
                if kind == "super" && (h.x - to.x).abs() < 1.3 && (h.y - to.y).abs() < 1.3 {
                    all.push((h + v3(0.0, 0.06, 0.0), 0.26));
                }
            }
        }
        if (heads[0] - heads[1]).len() > 2.7 {
            return None;
        }
        let turn = |i: usize, p: V3| v3(p.x * two[i].side, p.y, p.z);
        let face = [0, 1].map(|i| turn(i, two[i].p.skel.rh.apply(v3(1.0, 0.0, 0.0))));
        let mid = (heads[0] + heads[1]) * 0.5;
        let mut best: Option<(Cam, [f32; 4], Vec<[f32; 4]>, f32)> = None;
        for i in -5i32..=5 {
            for j in -1i32..=2 {
                let mut cam = Cam::new(v3(mid.x, 1.1, mid.z), 14.0);
                (cam.yaw, cam.pitch) = (i as f32 * 0.12, j as f32 * 0.10);
                if flat {
                    cam = v.cam;
                    cam.roll = 0.0;
                }
                // The box round them on the page; then the lens moves to fit it.
                let mut cut = [0.0; 4];
                for n in 0..if flat { 1 } else { 4 } {
                    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
                    for (p, r) in &all {
                        let q = cam.project(*p);
                        let r = r * q[2];
                        b = [b[0].min(q[0] - r), b[1].min(q[1] - r), b[2].max(q[0] + r), b[3].max(q[1] + r)];
                    }
                    cut = [(b[0] + b[2] - W) * 0.5, (b[1] + b[3] - H) * 0.5, (b[2] - b[0]) * 0.5, (b[3] - b[1]) * 0.5];
                    if !flat && n < 3 {
                        let k = (BOX[0] / cut[2] / 2.0).min(BOX[1] / cut[3] / 2.0);
                        let m = cam.project(cam.at)[2];
                        let t = cam.turn();
                        cam.at = cam.at + t.x * (cut[0] / m) - t.y * (cut[1] / m);
                        cam.zoom = (cam.zoom * k).clamp(0.8, 3.4);
                    }
                }
                let far = (heads[0] - heads[1]).len();
                let mut bad = 0.10 * (cam.yaw.abs() + cam.pitch.abs()) + (far - 1.7).max(0.0);
                for n in 0..2 {
                    let to = (cam.eye() - heads[n]).norm();
                    let mut hid = 0.0;
                    for (p, r, own) in &balls {
                        let along = (*p - heads[n]).dot(to);
                        if along > 0.05 {
                            let off = (*p - heads[n] - to * along).len();
                            hid += (1.0 - off / (r + if *own == n { 0.08 } else { 0.15 })).max(0.0);
                        }
                    }
                    bad += hid.min(1.5) * 1.2 + (0.10 - to.dot(face[n])).max(0.0) * if n == 0 { 1.4 } else { 0.8 };
                }
                let at = [0, 1].map(|n| {
                    let q = cam.project(heads[n]);
                    [q[0] - W * 0.5, q[1] - H * 0.5, 0.20 * q[2], 1.0]
                });
                // One behind the other is one of them too few.
                bad += (1.0 - (at[0][0] - at[1][0]).hypot(at[0][1] - at[1][1]) / (at[0][2] * 2.0)).max(0.0) * 1.2;
                if best.as_ref().is_none_or(|b| bad < b.3) {
                    let rest = others.iter().map(|p| cam.project(*p)).map(|q| [q[0] - W * 0.5, q[1] - H * 0.5, 0.18 * q[2], 0.35]);
                    best = Some((cam, cut, at.into_iter().chain(rest).collect(), bad));
                }
            }
        }
        best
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
        let star = (self.world.kits[a.kit].id.clone(), a.tint.clone());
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
            let pic = if i == 0 {
                // From the street nobody sees more of whoever threw it than a
                // back and an elbow. The panel is theirs: they pose for it.
                let f = crate::studio::Framing { tall: 0.80 - 0.0012 * l.t, up: -0.055, across: 0.0, yaw: 0.44 * dir, side: dir };
                self.studio.star(&mut self.art, &self.data, &self.kits, &star.0, &star.1, "last", Mood::Angry, "idle", Some(0.75), field, f, fw, fh)
            } else {
                self.studio.close(v, pick, cam, field, dir, fw, fh)
            };
            // It comes in out of the ink, not out of a white flash: the page has
            // just flashed, and three in a second is all anybody's eyes should get.
            u.pic_in(&pic, x, y, w, h, lean, [1.0; 3], 1.0, [0.02, 0.02, 0.03, (1.0 - (l.t - from) / 7.0).clamp(0.0, 1.0) * 0.8]);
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
            let (top, step) = match rows.len() { 0..=6 => (198.0, 24.0), 7 => (186.0, 24.0), 8 => (184.0, 21.0), _ => (177.0, 19.5) };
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
        let ask = if train { "WHO IS TRAINING?" } else if self.long { "WHO STAYS UP?" } else if self.pal && lock[0] > 0 { "AND WHO GOES ALONG?" } else { "WHO GOES TO THE POINT?" };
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
            u.scaled(Face::Big, x, y, "READY!", Al::C, GOLD.alpha(k), 1.25 + 2.2 * (1.0 - ease(k)));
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
        if p.slope > 0.0 {
            v.cam.slope = p.slope;
        }
        let pane = at[i - first];
        // Whatever moves in here is printed over what lay under it.
        self.gfx.under(self.fresh != Some((self.camp.node.clone(), i)));
        self.fresh = Some((self.camp.node.clone(), i));
        let b = self.world.run.def.beacon;
        if b[3] > 0.0 {
            let lamp = on_pane(&v.cam, &pane, world(b[0], b[1], -6.0));
            let turn = b[2] * 60.0;
            // Once another panel follows it stays as it is, with its light on.
            let t = if self.ahead.is_some() { turn * 0.07 } else { self.t - p.dark };
            v.ray = crate::ray::Ray::new(lamp, t, turn, b[3] * 0.5 * std::f32::consts::PI / 180.0, !p.shade.is_empty());
        }
        // Inked first, then coloured; and all at once when there is no more time.
        let t = if self.ahead.is_some() || self.wipe.as_ref().is_some_and(|w| w.to.is_some()) { 99.0 } else { self.t };
        v.print = Some(crate::render::Print { pane, drawn: ease((t / 16.0).min(1.0)), burst: p.burst * 3.0 });
        v.turn = clamp((t - 13.0) / 30.0, 0.0, 1.0);
        self.dry = v.turn >= 1.0;
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
        if p.dark > 0.0 {
            // The night before the light: ink, and the little that shows in it.
            let g = v.tone.page;
            v.turn = 1.0;
            v.were = [g[0], lerp3(g[0], g[1], 0.16), lerp3(g[0], g[1], 0.16), lerp3(g[0], g[1], 0.72), g[1]];
        }
    }
    /// The black shapes of whoever plays, in front of the great lamp.
    fn shades(&mut self, p: &haymaker_core::data::Panel, pane: &Pane, ray: &crate::ray::Ray, out: &mut Vec<Page>) {
        if p.shade.is_empty() || ray.t < 0.0 || ray.how[3] > 0.0 {
            return;
        }
        let [x, y, w, h] = pane.at;
        let all: Vec<(String, String)> = self.camp.heroes.iter().take(2).map(|h| (h.e.fighter.clone(), h.e.tint.clone())).collect();
        let all = if all.is_empty() { vec![(self.lead(), String::new())] } else { all };
        let mut u = Ui::new(&self.ty);
        for (k, (who, tint)) in all.iter().enumerate().rev() {
            let two = all.len() > 1;
            let tall = 2.0;
            let mut cam = Cam::new(v3(0.0, 1.98 - tall * 0.5 + 0.10, 0.0), 9.0);
            cam.slope = -0.04;
            cam.zoom = 2.0 * cam.dist / (crate::render::FOCAL * tall);
            let side = if k == 0 { 1.0 } else { -1.0 };
            let ww = h * 1.1;
            let pic = self.studio.act(&mut self.art, &self.data, &self.kits, who, tint, if k == 0 { "shade" } else { "shade2" }, &p.shade, ray.t - 56.0, cam, side, [1.0, 0.92, 0.7], ww, h - 3.0);
            let cx = x + w * if !two { 0.62 } else if k == 0 { 0.54 } else { 0.82 };
            u.pic(&pic, cx - ww * 0.5, y + 1.5, ww, h - 3.0, [1.0; 3], 1.0, [0.0; 4]);
            if let Some(q) = u.q.last_mut() {
                q.seed = 1.0;
            }
        }
        out.push(Page::Flat(u.q));
    }
    /// What somebody in a panel says, `shown` letters of it: in the corner over
    /// their head, its tail towards their mouth.
    #[allow(clippy::too_many_arguments)]
    fn balloon(&self, u: &mut Ui, k: usize, who: &str, text: &str, shown: f32, pane: &Pane, v: &View) {
        let me = self.world.actors.iter().find(|a| self.world.kits[a.kit].id == who).map(|a| a.id);
        let Some(head) = me.and_then(|id| self.head(v, id)).filter(|_| shown > 0.0) else { return };
        let [hx, hy] = on_pane(&v.cam, pane, head);
        let [x, y, w, _] = pane.at;
        let z = 1.24;
        let lines = self.ty.wrap(Face::Small, text, (w * 0.46 / z).min(150.0));
        let bw = lines.iter().map(|l| self.ty.width(Face::Small, l)).fold(0.0, f32::max) * z + 20.0;
        let bh = lines.len() as f32 * 14.6 + 12.0;
        let left = if self.camp.heroes.len() > 1 { k == 0 } else { hx > x + w * 0.5 };
        let bx = if left { x + 9.0 } else { x + w - bw - 9.0 };
        let by = y + 9.0 + if k > 0 { 6.0 } else { 0.0 };
        // The tail, from the foot of the box towards the mouth.
        let root = [clamp(hx, bx + 22.0, bx + bw - 22.0), by + bh - 1.5];
        let (dx, dy) = (hx - root[0], hy - root[1]);
        let far = dx.hypot(dy).max(1.0);
        let k = clamp((far - 34.0) / far, 0.1, 0.8);
        for (c, fat) in [(INK, 1.6), (PAPER, 0.0)] {
            let n = (far * k / 0.5) as i32;
            for j in 0..n {
                let q = j as f32 / n as f32;
                let half = 7.0 * (1.0 - q) + fat;
                u.rect(root[0] + dx * k * q - half, root[1] + dy * k * q - fat, half * 2.0, 1.0 + fat * 2.0, c, 1.0);
            }
            if fat > 0.0 {
                caption(u, bx, by, bw, bh, 0.0);
            }
        }
        let mut n = shown as usize;
        for (j, l) in lines.iter().enumerate() {
            let s: String = l.chars().take(n).collect();
            n = n.saturating_sub(l.chars().count() + 1);
            u.scaled(Face::Small, bx + 10.0, by + 16.0 + j as f32 * 14.6, &s, Al::L, ink(INK).bare(), z);
        }
    }
    fn d_panels(&mut self, i: usize, shown: f32, v: &View, out: &mut Vec<Page>) {
        let Some(n) = self.node(&self.camp.node).cloned() else { return };
        if n.panels.get(i).is_none() {
            return;
        }
        let (first, at) = self.spread(&n, i);
        out.push(Page::Leaf);
        self.shades(&n.panels[i], &at[i - first], &v.ray, out);
        let mut u = Ui::new(&self.ty);
        for (k, pane) in at.iter().enumerate().take(i - first + 1) {
            let p = &n.panels[first + k];
            let now = first + k == i;
            if now && self.t < 18.0 {
                break;
            }
            if p.text.is_empty() {
                continue;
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
        let p = &n.panels[i];
        let mut from = p.text.chars().count();
        for (k, (who, text)) in self.said(p).into_iter().enumerate() {
            self.balloon(&mut u, k, &who, &text, shown - from as f32, &at[i - first], v);
            from += text.chars().count();
        }
        let done = shown >= from as f32 && !(v.ray.turns < 1.0 && v.ray.how[2] > 0.5);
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

    /// Has the cards that wait in ink, each at the moment that says it best, and
    /// the chosen one playing.
    fn cards(&mut self, sel: usize, n: usize) {
        let on = (format!("trick {:?}", self.scr_picks()), 0);
        let fresh = self.sheet.as_ref() != Some(&on);
        if (self.gfx.paper(fresh, PAPER) || fresh) && n > 0 {
            self.sheet = Some(on);
            for i in (0..n).filter(|i| *i != sel) {
                self.card_waits(i);
            }
            self.show(sel);
        } else if self.playing != Some(sel) {
            if let Some(was) = self.playing {
                self.card_waits(was);
            }
            self.show(sel);
        }
    }
    fn scr_picks(&self) -> Vec<String> {
        if let Scr::Perk { picks, .. } = &self.scr { picks.clone() } else { vec![] }
    }
    fn card_waits(&mut self, i: usize) {
        self.show(i);
        let s = self.scr_picks().get(i).and_then(|p| self.data.perks.get(p)).map(|p| p.shown()).unwrap_or_default();
        while self.world.tick < s.still as u64 {
            let k = self.world.cue(&s);
            self.world.step(&[k, Default::default()]);
            self.world.events.clear();
            self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
        }
        let live = self.world.tick as f32;
        let mut v = view::build(&self.world, &mut self.art, &self.set, &self.crew, &mut self.fx, live, 1.0);
        v.t = self.clock / 60.0;
        self.v_card(i, &mut v);
        v.turn = 0.0;
        self.gfx.scene(&v);
    }
    /// Where the picture on a card is, and how it is seen.
    fn card_pane(i: usize) -> Pane {
        let (x, y, w, h, lean) = card_at(i);
        Pane::new(x + FOOT * lean + (h - FOOT) * lean * 0.5, y, w, h - FOOT, [(h - FOOT) * lean, (h - FOOT) * lean, 0.0, 0.0])
    }
    fn v_card(&self, i: usize, v: &mut View) {
        let Some(p) = self.scr_picks().get(i).and_then(|p| self.data.perks.get(p)).cloned() else { return };
        let pane = App::card_pane(i);
        let s = &p.shown();
        let c = hex(&p.color);
        let x = if s.follow { self.world.actors.first().map_or(0.0, |a| a.x) } else { self.world.cam + 294.0 };
        let mut cam = Cam::new(crate::render::world(x + s.lens[0], 0.0, 60.0) + v3(0.0, s.lens[1], 0.0), 12.0);
        cam.zoom = 2.0 * 12.0 / (FOCAL * s.lens[2].max(0.5)) * pane.at[3] / H;
        v.cam = cam;
        v.shake = [0.0; 2];
        v.print = Some(crate::render::Print { pane, drawn: 1.0, burst: 0.0 });
        v.plate = Some(linear(c));
        (v.flash, v.white, v.stark, v.tint, v.grey) = (0.0, 0.0, [0.0; 3], [1.0; 3], 0.0);
        v.turn = clamp(self.world.tick as f32 / 12.0, 0.0, 1.0);
        v.were = [INK, PAPER, PAPER, PAPER, PAPER];
    }

    fn d_perk(&mut self, who: usize, picks: &[String], sel: usize, done: f32, out: &mut Vec<Page>) {
        let mut u = Ui::new(&self.ty);
        let h = self.camp.heroes.get(who).cloned().unwrap_or_default();
        let id = h.e.fighter.clone();
        let hero = self.data.fighters.get(&id).cloned().unwrap_or_default();
        out.push(Page::Leaf);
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
        let mut halos = vec![];
        let mut charms = vec![];
        for (i, perk) in picks.iter().enumerate() {
            let p = self.data.perks[perk].clone();
            let c = hex(&p.color);
            let on = i == sel;
            let (x, y, cw, ch, lean) = card_at(i);
            let (foot, ph) = (FOOT, ch - FOOT);
            // Handed round one after another; whatever is not taken goes back.
            let away = if done > 0.0 && !on { ease((done / 16.0).min(1.0)) } else { 1.0 - ease(((self.t - 4.0 - i as f32 * 6.0) / 14.0).clamp(0.0, 1.0)) };
            let bare = (ch + 16.0) * away;
            if away >= 1.0 {
                u.grad(x - 4.0 - 10.0 * lean, y - 6.0, cw + 8.0, bare, PAPER, PAPER, 1.0, lean);
                continue;
            }
            u.grad(x - 2.0, y + ph, cw + 4.0, foot + 2.0, INK, INK, 1.0, lean);
            // A stroke with the name, and what it does on paper.
            u.grad(x, y + ph, cw, foot, PAPER, PAPER, 1.0, lean);
            let k = if on { BLOOD } else { INK };
            // The stroke is wider than the card, so it goes down when all is there.
            if bare < ph - 16.0 {
                u.fill(Fin::Brush, x - 8.0, y + ph - 16.0, cw + 30.0, 33.0, al4(k, 1.0), al4(k, 1.0), 0.0, 0.0);
                let nz = ((cw - 14.0) / self.ty.width(Face::Head, &p.name)).min(1.35);
                u.scaled(Face::Head, x + cw / 2.0 + 6.0, y + ph + 7.0, &p.name, Al::C, if on { WHITE } else { ink(PAPER) }, nz);
            }
            for (j, l) in self.ty.wrap(Face::Small, &p.text, cw - 26.0).iter().enumerate() {
                u.text(Face::Small, x + cw / 2.0 + 2.0, y + ph + 30.0 + j as f32 * 13.0, l, Al::C, ink(INK).bare());
            }
            // What it does to a bar, where it does something to one.
            if let Some(a) = self.world.actors.first().filter(|_| on && !p.show.bar.is_empty()) {
                let (full, now, back) = if p.show.bar == "meter" { (1.0, a.meter / 100.0, 0.0) } else { (a.max_hp / self.kits[a.kit].def.stats.hp, a.hp.max(0.0) / a.max_hp, a.green / a.max_hp) };
                let (bw, by) = (92.0, y + 12.0);
                let bx = x + (y + ch - by) * lean + 12.0;
                let wide = bw * full;
                u.grad(bx - 2.5, by - 2.5, wide + 5.0, 13.0, INK, INK, 1.0, 0.3);
                u.grad(bx, by, wide, 8.0, PAPER, PAPER, 1.0, 0.3);
                let hot = if p.show.bar == "meter" { if a.meter >= 100.0 { hex("#ffd23a") } else { hex("#3c8cff") } } else { BLOOD };
                u.grad(bx, by, wide * (now + back).min(1.0), 8.0, hex("#7fd08a"), hex("#7fd08a"), 1.0, 0.3);
                u.grad(bx, by, wide * now, 8.0, hot, hot, 1.0, 0.3);
                // Where it would have ended without.
                if full > 1.01 {
                    u.grad(bx + bw - 1.0, by - 4.0, 2.0, 16.0, INK, INK, 1.0, 0.3);
                }
            }
            if away > 0.0 {
                u.grad(x - 4.0 + (ch + 6.0 - bare) * lean, y - 6.0, cw + 8.0, bare, PAPER, PAPER, 1.0, lean);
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
            if away > 0.0 {
                continue;
            }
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

    /// The lines of what is said in a panel of that page, and the size of the box.
    pub fn blurb(ty: &Type, l: &str, p: &Pane) -> (Vec<String>, [f32; 2]) {
        let lines = ty.wrap(Face::Small, l, (p.at[2] - 26.0).min(170.0));
        let bw = lines.iter().map(|l| ty.width(Face::Small, l)).fold(0.0, f32::max) + 13.0;
        let bh = lines.len() as f32 * 12.0 + 6.5;
        (lines, [bw, bh])
    }
    /// The night so far, as a page: its best moments, and what was said of them.
    /// Hands back the layer the figures go on.
    fn d_night<'a>(ty: &'a Type, night: &[(crate::leaf::Shot, String)], at: &[(Pane, crate::leaf::Laid)], t: f32, k: f32, name: &str, out: &mut Vec<Page>) -> Ui<'a> {
        let mut u = Ui::new(ty);
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        out.push(Page::Flat(std::mem::take(&mut u.q)));
        // They land one after another, the last with the most weight.
        let land = |i: usize| ((t - 4.0 - i as f32 * PASTE) / 7.0).clamp(0.0, 1.0);
        out.push(Page::Cuts(night.iter().zip(at).enumerate().filter(|(i, _)| land(*i) > 0.0).map(|(i, ((s, _), (p, f)))| {
            (*p, s.slot, 1.0 + (1.0 - ease(land(i))) * 0.35, f.k, f.mid)
        }).collect()));
        for (i, ((_, l), (p, f))) in night.iter().zip(at).enumerate() {
            let e = ((t - 14.0 - i as f32 * PASTE) / 8.0).clamp(0.0, 1.0);
            if e <= 0.0 || l.is_empty() {
                continue;
            }
            let ((lines, [bw, bh]), [bx, by]) = (App::blurb(ty, l, p), f.words);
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
        // The mark, and what the next one up still asked for.
        let story = self.data.clone();
        let falls = self.world.run.falls;
        let grade = |a: &haymaker_core::sim::Actor| -> (String, String) {
            let (mark, next) = if let Some((won, left, b)) = &job {
                let at = |k: f32| (b.seconds * k) as u32 + 1;
                let need = |m: &str, k: f32| Some((m.to_string(), vec![format!("{} SECONDS LEFT", at(k))]));
                if !won { ("C", Some(("B".to_string(), vec!["THE JOB DONE".to_string()]))) } else if *left >= at(0.40) { ("S", None) } else if *left >= at(0.15) { ("A", need("S", 0.40)) } else { ("B", need("A", 0.15)) }
            } else {
                let f = haymaker_core::data::Fought { taken: a.taken, bar: a.max_hp, falls: falls[a.player.unwrap_or(0).min(1)], sec, par, combo: a.best };
                let (m, n) = story.story.rank(&f);
                (match m.as_str() { "S" => "S", "A" => "A", "B" => "B", _ => "C" }, n)
            };
            // Two things are enough to be told at once.
            let next = next.map_or(String::new(), |(m, n)| format!("{} {m} IS {}{}.", if m == "B" { "A" } else { "AN" }, n[..n.len().min(2)].join(" AND "), if n.len() > 2 { ", TO BEGIN WITH" } else { "" }));
            (mark.to_string(), next)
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
                let (w, next) = w;
                (w.clone(), self.word(&w, if comic && two { 40.0 } else if comic { 60.0 } else { 74.0 }, [(self.clock * 0.05).sin() * 0.35, 0.0], [1.0, 0.6, 0.2], lamps, 1.0 - r), next)
            })
            .collect();
        // Alone, the hero stands beside the page and has an opinion of the mark.
        let face = (!two && !heroes.is_empty() && !comic).then(|| {
            let a = &heroes[0];
            let kit = &self.kits[a.kit];
            let c = trail_color(&kit.def);
            let mood = if t < 122.0 { Mood::Calm } else { match marks[0].0.as_str() { "S" | "A" => Mood::Laugh, "B" => Mood::Calm, _ => Mood::Hurt } };
            let id = kit.id.clone();
            (self.studio.star(&mut self.art, &self.data, &self.kits, &id, &a.tint, "tally", mood, "idle", None, c, Framing::bust(1.0), 268.0, 268.0), c)
        });
        let mut u = Ui::new(&self.ty);
        let (pw, ph) = if comic { (208.0, if two { 142.0 } else { 222.0 }) } else { (if two { 292.0 } else { 372.0 }, 232.0) };
        let name = self.world.run.def.name.clone();
        if comic {
            u = App::d_night(&self.ty, &self.night, &self.laid, t, k, &name, out);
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
            // What was missing for a better one, where the figures end.
            let k = ease(((t - 136.0) / 9.0).clamp(0.0, 1.0));
            if k > 0.0 && !marks[p].2.is_empty() {
                let side = if comic { 9.0 } else { 16.0 };
                let wrap = |z: f32| self.ty.wrap(Face::Small, &marks[p].2, (pw - side * 2.0 + if tight { -46.0 } else { 0.0 }) / z);
                // Two lines of it have the room of one and a half.
                let z = if tight { 0.86 } else { 1.0 };
                let (z, up) = if wrap(z).len() > 1 { (z * 0.86, if tight { 2.0 } else { 5.0 }) } else { (z, 0.0) };
                let y = if tight { foot - 41.0 } else { foot - if job.is_some() { 104.0 } else { 72.0 } } - up;
                for (i, l) in wrap(z).iter().take(2).enumerate() {
                    u.scaled(Face::Small, x + side - (1.0 - k) * 8.0, y + i as f32 * 11.0 * z, l, Al::L, Ink { a: k, ..red }, z);
                }
            }
            if t > 120.0 {
                let (pic, w, h) = marks[p].1;
                let z = 1.0 + (1.0 - ease(r)) * 2.0;
                if comic {
                    // Stamped across the corner of the sheet.
                    let (cx, cy) = (x + pw - if two { 30.0 } else { 40.0 }, foot - if two { 25.0 } else { 23.0 });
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
            // Beside two sheets there is no room for it but under the pictures.
            let (x, al) = if comic && two { (12.0, Al::L) } else { (W - 16.0, Al::R) };
            u.text(Face::Small, x, if comic && two { 358.0 } else if comic { 351.0 } else { 330.0 }, "PRESS HIT TO GO ON", al, if comic { dark } else { WHITE });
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
                let seat = if self.people() < 2 { 0 } else { 1 + p.min(1) };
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
/// A card with a trick on it: left, top, width, height and lean; its foot has
/// the words.
fn card_at(i: usize) -> (f32, f32, f32, f32, f32) {
    let (w, h, lean) = (196.0, 284.0, 0.09);
    (W / 2.0 + (i as f32 - 1.5) * (w + 8.0) + 4.0 - h * lean * 0.5, 56.0, w, h, lean)
}
const FOOT: f32 = 62.0;

/// Where a point of a scene lies on the page, seen through one of its panels.
fn on_pane(c: &Cam, p: &Pane, at: V3) -> [f32; 2] {
    let [x, y, _] = c.project(at);
    [x - W / 2.0 + p.at[0] + p.at[2] / 2.0, y - H / 2.0 + p.at[1] + p.at[3] / 2.0]
}
/// Nobody will see the street under a whole sheet of paper, so none is drawn.
fn bare(v: &mut View) {
    v.bodies.clear();
    v.sets.clear();
    v.far.clear();
    v.fx.clear();
    v.ribbons.clear();
    v.lights.clear();
}
/// A box for words: paper, with a pen line round it.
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
            let pic = self.studio.star(&mut self.art, &self.data, &self.kits, id, tint, &format!("still{tint}"), Mood::Grim, "idle", None, c, Framing { tall: 0.42, ..Framing::face(1.0) }, k, k);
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
