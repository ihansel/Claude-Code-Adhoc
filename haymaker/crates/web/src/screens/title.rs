//! The front door: the name of the game, and what there is to do.

use super::*;

/// Where the title menu sits.
const MX: f32 = 510.0;
/// Everything that can be on the list; `title` of `shell.jsonc` says what is.
pub const ROWS: [&str; 9] = [CONTINUE, READ, "1 PLAYER", PAL, "2 PLAYERS", LONG, "TRAINING", "OPTIONS", "CREDITS"];
/// The run just played, as the comic it was.
pub const READ: &str = "READ YOUR COMIC";
pub const CONTINUE: &str = "CONTINUE";
/// Two of them, and one of you.
const PAL: &str = "WITH A PARTNER";
/// The one that is played until morning.
const LONG: &str = "THE LONG NIGHT";

pub const SCREEN: Screen = Screen { name: "title", tick, view, draw, ..BLANK };

pub fn enter(a: &mut App) {
    a.picture(house::scene("title"));
    a.world.tick = 200;
    a.camp = Camp::default();
    a.scr = Scr::Title { menu: false, sel: 0 };
    a.music(house::song("title"));
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(true);
    a.title_tick(any);
}
fn view(a: &mut App, v: &mut View) {
    // The lamp is the subject here, so it shines whatever the scene says.
    let b = a.lamp();
    a.sweep(v, [b[0], b[1], b[2], 0.9]);
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    let Scr::Title { menu, sel } = a.scr else { return };
    a.d_title(menu, sel, v, out);
}

impl App {
    /// The title's list; a story to go on with stands first, if there is one.
    fn title_rows(&self) -> Vec<&'static str> {
        house::now().title.iter().filter_map(|r| ROWS.into_iter().find(|x| x == r)).filter(|r| match *r { CONTINUE => self.half_way().is_some(), READ => self.leaves > 1, _ => true }).collect()
    }
    fn title_tick(&mut self, any: u16) {
        let rows = self.title_rows();
        let Scr::Title { menu, sel } = &mut self.scr else { return };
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
        if step(sel, rows.len(), any & btn::UP != 0, any & btn::DOWN != 0) {
            self.sfx("blip");
        }
        let Scr::Title { menu, sel } = &mut self.scr else { return };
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
                    u.scaled(Face::Head, MX, y, say(t), Al::C, WHITE, 1.25);
                } else {
                    u.text(Face::Head, MX + (1.0 - q) * 80.0, y, say(t), Al::C, DIM.alpha(q));
                }
            }
        } else {
            // A stroke of night, so nothing on the wall reads through the words.
            u.fill(Fin::Brush, W - 262.0, 184.0, 270.0, 74.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
            if (self.clock / 26.0) as i32 % 3 != 2 {
                u.scaled(Face::Big, W - 26.0, 238.0, say("PRESS START"), Al::R, GOLD, 0.95);
            }
        }
        let row = if menu { self.title_rows().get(sel).copied().unwrap_or("") } else { "" };
        let long = row == LONG || row == CONTINUE;
        let best = if let (CONTINUE, Some(r)) = (row, self.half_way()) {
            let who: Vec<String> = r.heroes.iter().map(|h| self.data.fighters[&h.e.fighter].name.to_uppercase()).collect();
            let at = self.node(&r.node).and_then(|n| self.data.stages.get(&n.stage)).map(|s| s.name.clone()).filter(|n| !n.is_empty());
            format!("{}   {}", who.join(say(" AND ")), at.unwrap_or_else(|| fill("AFTER STAGE {}", &[&r.stages])))
        } else if long {
            let n = &self.data.night;
            if self.opts.night == 0 { n.line.clone() } else { fill("{}   LONGEST {}", &[&n.line, &if self.opts.night >= n.fights() { say("DAWN").into() } else { n.clock(self.opts.night) }]) }
        } else {
            fill("BEST {}", &[&format!("{:06}", self.opts.hi)])
        };
        if long {
            caption(&mut u, 10.0, H - 34.0, self.ty.width(Face::Small, &best) + 22.0, 24.0, 0.0);
            u.text(Face::Small, 21.0, H - 18.0, &best, Al::L, ink(INK).bare());
        } else {
            u.text(Face::Small, 12.0, H - 9.0, &best, Al::L, DIM);
        }
        u.text(Face::Small, W - 12.0, H - 9.0, say("HAYMAKER ENGINE 2"), Al::R, DIM);
        out.push(Page::Flat(u.q));
    }
}
