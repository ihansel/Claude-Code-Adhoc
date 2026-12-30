//! What lies over a screen when somebody stops for a moment: the pause menu,
//! the options, the controls and the list of moves.

use super::*;

const PAUSE: [&str; 5] = ["RESUME", "MOVE LIST", "OPTIONS", "RESTART STAGE", "QUIT TO TITLE"];
const OPTIONS: [&str; 9] = ["DIFFICULTY", "MUSIC", "SOUND", "SCREEN SHAKE", "RUMBLE", "FLASHES", "PICTURE", "CONTROLS", "BACK"];
/// The last two of them lead somewhere.
const CONTROLS: usize = 7;
const ACTS: [&str; 10] = ["UP", "DOWN", "LEFT", "RIGHT", "HIT", "JUMP", "SPECIAL", "DODGE", "SUPER", "PAUSE"];
const SEATS: [&str; 4] = ["ONE PLAYER", "TWO: LEFT", "TWO: RIGHT", "GAMEPAD"];

impl App {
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
                                    self.go(Go::Stage(id));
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
    pub(crate) fn d_menu(&mut self, out: &mut Vec<Page>) {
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
