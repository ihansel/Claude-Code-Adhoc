//! The ways a run ends: the count, the end of it, how long the night was, and
//! everybody taking a bow.

use super::*;
use std::rc::Rc;

/// Ten seconds to think about it.
pub const CONTINUE: Screen = Screen { name: "continue", tick: |a, _, any| a.continue_tick(any), view: dark, draw: |a, _, out| if let Scr::Continue { t } = a.scr { a.d_continue(t, out) }, ..BLANK };
pub const OVER: Screen = Screen { name: "over", tick: over_tick, view: over_view, draw: over_draw, ..BLANK };
pub const CAST: Screen = Screen { name: "credits", tick: cast_tick, draw: |a, _, out| if let Scr::Cast { i } = a.scr { a.d_cast(i, out) }, ..BLANK };

pub fn enter_over(a: &mut App) {
    let dawn = match a.camp.long {
        Some((seed, n)) => a.last_page(seed, n),
        None => {
            a.picture(house::scene("ferry"));
            Rc::make_mut(&mut a.world.run.def).lamps.clear();
            false
        }
    };
    a.scr = Scr::Over;
    a.music(house::song(if dawn { "dawn" } else { "over" }));
}
pub fn enter_cast(a: &mut App) {
    a.picture(house::scene("dawn"));
    a.scr = Scr::Cast { i: 0 };
    a.music(house::song("dawn"));
}
/// Black, white, and one colour.
fn dark(_: &mut App, v: &mut View) {
    v.stark = [1.0, 0.0, 1.0];
    v.tint = [1.0; 3];
    v.grey = 0.0;
}
fn over_tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(false);
    if let Some(mut b) = a.fx.bill.take() {
        for (s, k, _) in b.step(&a.world, &mut a.fx) {
            a.snd.play(s, k, 0.0);
        }
        a.fx.bill = Some(b);
    }
    if any & OK != 0 && a.t > 50.0 || a.t > 900.0 {
        let dawn = a.camp.long.is_some_and(|(_, n)| n >= a.data.night.fights());
        a.go(if dawn { Go::Credits } else { Go::Title });
    }
}
fn over_view(a: &mut App, v: &mut View) {
    if a.camp.long.is_none_or(|(_, n)| n < a.data.night.fights()) {
        v.stark = [1.0, 0.0, 1.0];
        v.tint = [1.0; 3];
    }
}
fn over_draw(a: &mut App, _: &mut View, out: &mut Vec<Page>) {
    if a.camp.long.is_some() { a.d_long(out) } else { a.d_over(out) }
}
fn cast_tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(false);
    let Scr::Cast { i } = &mut a.scr else { return };
    let n = a.data.fighters.len();
    let k = (a.t / 170.0) as usize;
    *i = k;
    if any & OK != 0 && a.t > 40.0 {
        if k < n + 1 && a.t < 170.0 * n as f32 {
            a.t = (k as f32 + 1.0) * 170.0;
        } else {
            a.go(Go::Title);
        }
    }
    if a.t > 170.0 * n as f32 + 1500.0 {
        a.go(Go::Title);
    }
    a.cast_roll();
}

impl App {
    fn continue_tick(&mut self, any: u16) {
        self.fx.step(false);
        let Scr::Continue { t } = &mut self.scr else { return };
        let before = (*t / 66.0) as i32;
        *t += 1.0;
        if any & (btn::HIT | btn::JUMP) != 0 && *t > 20.0 {
            *t = (before + 1) as f32 * 66.0;
        }
        let now = (*t / 66.0) as i32;
        let (t, now2) = (*t, now);
        if any & btn::START != 0 && t > 20.0 {
            self.camp.credits += 1;
            self.world.revive(3);
            self.scr = Scr::Play(Mode::Story);
            self.sfx("start");
            return;
        }
        if now2 != before && now2 < 10 {
            self.sfx("count");
        }
        if now2 >= 10 {
            self.keep();
            self.go(Go::Over);
        }
    }
    fn cast_roll(&mut self) {
        let ids: Vec<String> = {
            self.roll()
        };
        let k = (self.t / 170.0) as usize;
        let u = self.t % 170.0;
        if self.world.run.def.cast.len() != 1 && k < ids.len() {
            Rc::make_mut(&mut self.world.run.def).cast = vec![Cast::default()];
            self.world.actors.truncate(1);
        }
        if let Some(id) = ids.get(k) {
            let kit = self.world.kit_of(id);
            let kits = self.kits.clone();
            let def = &kits[kit].def;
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
                a.tint = Default::default();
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
            self.picture(house::scene("dawn"));
        }
    }
    fn d_over(&mut self, out: &mut Vec<Page>) {
        let mut u = Ui::new(&self.ty);
        let k = ease((self.t / 40.0).min(1.0));
        let (dark, end) = (ink(INK).bare(), say("GAME OVER"));
        u.fill(Fin::Brush, 26.0, 96.0, 596.0 * k, 78.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
        u.scaled(Face::Big, W / 2.0, 149.0, end, Al::C, WHITE.alpha(k), 1.42 + (1.0 - k) * 0.8);
        let a = ((self.t - 40.0) / 14.0).clamp(0.0, 1.0);
        if a > 0.0 {
            let say = say("It is not over yet.");
            caption(&mut u, 18.0, 312.0, self.ty.width(Face::Small, say) + 20.0, 30.0, 0.0);
            u.text(Face::Small, 28.0, 331.0, say, Al::L, dark);
            let s = self.camp.heroes.iter().map(|h| h.e.score).max().unwrap_or(0);
            let say = fill("SCORE {}   BEST {}", &[&s, &self.opts.hi]);
            let w = self.ty.width(Face::Head, &say) + 24.0;
            caption(&mut u, W - w - 20.0, 312.0, w, 30.0, 0.0);
            u.text(Face::Head, W - 32.0, 332.0, &say, Al::R, dark);
        }
        out.push(Page::Flat(u.q));
    }
    /// How long the night was. The hour itself stands in the picture.
    fn d_long(&mut self, out: &mut Vec<Page>) {
        let g = self.data.clone();
        let night = &g.night;
        let n = self.camp.long.map_or(0, |l| l.1);
        let dawn = n >= night.fights();
        let mut u = Ui::new(&self.ty);
        let dark = ink(INK).bare();
        let a = ((self.t - 40.0) / 14.0).clamp(0.0, 1.0);
        let head = say(if dawn { "YOU SAW THE SUN COME UP" } else { "YOU LASTED UNTIL" });
        let w = self.ty.width(Face::Head, head) * 1.3 + 30.0;
        caption(&mut u, 18.0 - (1.0 - ease(a)) * (w + 40.0), 16.0, w, 28.0, 0.12);
        u.scaled(Face::Head, 18.0 - (1.0 - ease(a)) * (w + 40.0) + w * 0.5, 36.4, head, Al::C, dark, 1.3);
        if self.t > 90.0 {
            let say = if dawn { &night.won } else { &night.lost };
            caption(&mut u, 18.0, 312.0, self.ty.width(Face::Small, say) + 20.0, 30.0, 0.0);
            u.text(Face::Small, 28.0, 331.0, say, Al::L, dark);
            let s = self.camp.heroes.iter().map(|h| h.e.score).max().unwrap_or(0);
            let best = if self.opts.night >= night.fights() { house::say("DAWN").into() } else { night.clock(self.opts.night) };
            let say = if self.opts.night <= n && n > 0 { fill("SCORE {}   YOUR LONGEST YET", &[&s]) } else { fill("SCORE {}   LONGEST {}", &[&s, &best]) };
            let w = self.ty.width(Face::Head, &say) + 24.0;
            caption(&mut u, W - w - 20.0, 312.0, w, 30.0, 0.0);
            u.text(Face::Head, W - 20.0 - w * 0.5, 332.0, &say, Al::C, dark);
        }
        out.push(Page::Flat(u.q));
    }
    fn d_continue(&mut self, t: f32, out: &mut Vec<Page>) {
        let n = 9 - (t / 66.0) as i32;
        let f = (t % 66.0) / 66.0;
        let mut u = Ui::new(&self.ty);
        let dark = ink(INK).bare();
        caption(&mut u, 18.0, 14.0, 176.0, 28.0, 0.12);
        u.scaled(Face::Head, 106.0, 34.0, say("CONTINUE?"), Al::C, dark, 1.4);
        if n >= 0 {
            // The count, slapped on in red, and drying as it runs out.
            let z = 1.7 + 2.4 * (1.0 - (f * 7.0).min(1.0)).powi(2);
            u.fill(Fin::Brush, W - 226.0, 96.0, 220.0 * (0.5 + f * 4.0).min(1.0), 132.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.1 * n as f32);
            u.scaled(Face::Huge, W - 120.0, 196.0 + (z - 1.7) * 22.0, &n.to_string(), Al::C, WHITE, z);
        }
        caption(&mut u, 18.0, 312.0, 226.0, 30.0, 0.0);
        u.text(Face::Small, 28.0, 331.0, say("Your score is halved. The night is not."), Al::L, dark);
        if (t * 0.05) as i32 % 3 != 2 {
            u.scaled(Face::Head, W - 120.0, 262.0, say("PRESS START"), Al::C, WHITE, 1.1);
        }
        out.push(Page::Flat(u.q));
    }

    fn d_cast(&mut self, i: usize, out: &mut Vec<Page>) {
        let n = self.roll().len();
        let k1 = ((self.t - 170.0 * n as f32) / 40.0).clamp(0.0, 1.0);
        let done = (i >= n).then(|| {
            let sway = (self.clock * 0.02).sin();
            let lamps = vec![Light { at: v3(sway * 5.0, 0.8, 1.2), r: 3.4, c: [3.2, 2.7, 1.6], cone: 0.0 }];
            self.word(say("THE END"), 46.0, [sway * 0.08, 0.0], [0.3, 0.6, 0.9], lamps, 0.0)
        });
        let mut u = Ui::new(&self.ty);
        gutter(&mut u, 26.0, 34.0);
        if let Some(id) = self.roll().get(i) {
            let g = self.data.clone();
            let Some(f) = g.fighters.get(id) else { return };
            let k = ease(((self.t % 170.0 - 14.0) / 18.0).clamp(0.0, 1.0));
            let x = 300.0 + (1.0 - k) * 300.0;
            let c = if f.hero { trail_color(&f) } else { hex("#e8453a") };
            let role = say(if f.hero { "STARRING" } else if f.brain.boss { "AND THE BOSS OF THE NIGHT" } else { "WITH" });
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
            u.text(Face::Head, W / 2.0, 116.0, say("THANK YOU FOR PLAYING"), Al::C, WHITE.alpha(k));
            if let Some(h) = self.camp.heroes.first() {
                let s = self.camp.time / 60;
                u.text(Face::Small, W / 2.0, 134.0, &fill("SCORE {}    BEST COMBO {}    TIME {}    CONTINUES {}", &[&h.e.score, &h.best, &format!("{}:{:02}", s / 60, s % 60), &self.camp.credits]), Al::C, WHITE.alpha(k));
            }
        }
        u.text(Face::Small, W / 2.0, H - 13.0, &fill("{} runs on HAYMAKER, a beat-em-up engine written from scratch in Rust.", &[&self.data.story.title]), Al::C, ink(INK).bare());
        out.push(Page::Flat(u.q));
    }
}
