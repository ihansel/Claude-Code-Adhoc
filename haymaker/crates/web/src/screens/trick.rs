//! A trick between two fights: three cards, and the one held up plays.

use super::*;
use std::rc::Rc;

pub const SCREEN: Screen = Screen { name: "perk", ready, tick, view, draw };

pub fn enter(a: &mut App) {
    a.picture(house::scene("select"));
    a.world.actors.clear();
    Rc::make_mut(&mut a.world.run.def).cast.clear();
    a.offer(0);
    a.music(house::song("select"));
}
fn ready(a: &mut App) {
    if let Scr::Perk { sel, picks, .. } = &a.scr {
        let (sel, n) = (*sel, picks.len());
        a.cards(sel, n);
    }
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.show_tick();
    a.trick_tick(any);
}
fn view(a: &mut App, v: &mut View) {
    if let Scr::Perk { sel, .. } = a.scr {
        a.v_card(sel, v);
    }
}
fn draw(a: &mut App, _: &mut View, out: &mut Vec<Page>) {
    if let Scr::Perk { who, picks, sel, done } = &a.scr {
        let (w, p, s, d) = (*who, picks.clone(), *sel, *done);
        a.d_perk(w, &p, s, d, out);
    }
}

impl App {
    fn trick_tick(&mut self, any: u16) {
        let Scr::Perk { who, picks, sel, done } = &mut self.scr else { return };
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
        let blip = step(sel, picks.len().max(1), any & btn::LEFT != 0, any & btn::RIGHT != 0);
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
        if blip {
            self.sfx("blip");
        }
    }
    pub fn offer(&mut self, who: usize) {
        let have = self.camp.heroes.get(who).map(|h| h.perks.clone()).unwrap_or_default();
        let mut pool: Vec<String> = self.data.perks.keys().filter(|k| !have.contains(k)).cloned().collect();
        let mut r = Rng::new(self.clock as u32 * 31 + 7 + who as u32);
        let mut picks = vec![];
        while picks.len() < 3 && !pool.is_empty() {
            picks.push(pool.swap_remove(r.int(pool.len() as u32) as usize));
        }
        for p in &picks {
            let icon = self.data.perks[p].icon.clone();
            self.art.thing(&format!("i_{icon}"));
        }
        self.scr = Scr::Perk { who, picks, sel: 1, done: 0.0 };
        (self.playing, self.sheet) = (None, None);
        self.t = 0.0;
    }
    /// The trick on one of the cards, from its beginning.
    pub fn show(&mut self, i: usize) {
        let Scr::Perk { who, picks, .. } = &self.scr else { return };
        let (Some(p), Some(h)) = (picks.get(i).and_then(|p| self.data.perks.get(p)).cloned(), self.camp.heroes.get(*who)) else { return };
        let world = haymaker_core::sim::World::trick(self.data.clone(), self.kits.clone(), &h.e, &p);
        self.stand(world);
        self.crew.calm = false;
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
        self.phase = 0.0;
        self.hold = 0.0;
        self.heat = None;
        self.playing = Some(i);
    }
    /// One tick of it; it goes round and round.
    pub fn show_tick(&mut self) {
        let Scr::Perk { picks, sel, .. } = &self.scr else { return };
        let (sel, s) = (*sel, picks.get(*sel).and_then(|p| self.data.perks.get(p)).map(|p| p.shown()).unwrap_or_default());
        if self.playing != Some(sel) {
            return;
        }
        if self.world.tick >= s.long as u64 {
            self.show(sel);
        }
        let i = self.world.cue(&s);
        self.snd.soft = 0.45;
        self.world_tick([i, Input::default()]);
        self.snd.soft = 1.0;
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
        let g = self.data.clone();
        let Some(hero) = g.fighters.get(&id) else { return };
        out.push(Page::Leaf);
        let ask = say("LEARN A TRICK");
        let aw = self.ty.width(Face::Big, ask) * 1.1;
        u.fill(Fin::Brush, 4.0, 10.0, aw + 40.0, 36.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
        u.scaled(Face::Big, 20.0, 38.0, ask, Al::L, WHITE, 1.1);
        // What is known already goes under it, in as many lines as there is room for.
        let known: Vec<&str> = h.perks.iter().filter(|p| done == 0.0 || !picks.contains(p)).filter_map(|p| self.data.perks.get(p)).map(|p| p.name.as_str()).collect();
        let mut lines = if known.is_empty() { vec![] } else { self.ty.wrap(Face::Small, &fill("Knows {}.", &[&known.join(", ")]), W - aw - 70.0) };
        lines.truncate(2);
        let top = if lines.is_empty() { 34.0 } else { 20.0 };
        u.text(Face::Small, aw + 58.0, top, &fill("{} picks one. It lasts all night.", &[&hero.name]), Al::L, ink(INK).bare());
        for (i, l) in lines.iter().enumerate() {
            u.text(Face::Small, aw + 58.0, top + 12.5 + 11.5 * i as f32, l, Al::L, ink(INK).bare().alpha(0.72));
        }
        let mut halos = vec![];
        let mut charms = vec![];
        for (i, perk) in picks.iter().enumerate() {
            let Some(p) = g.perks.get(perk) else { continue };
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
}
/// A card with a trick on it: left, top, width, height and lean; its foot has
/// the words.
fn card_at(i: usize) -> (f32, f32, f32, f32, f32) {
    let (w, h, lean) = (196.0, 284.0, 0.09);
    (W / 2.0 + (i as f32 - 1.5) * (w + 8.0) + 4.0 - h * lean * 0.5, 56.0, w, h, lean)
}
const FOOT: f32 = 62.0;
