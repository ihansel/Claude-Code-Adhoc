//! The front of the issue: whoever was picked, what is waiting for them, and
//! the name of the game over both. It is the first page of the comic that every
//! run turns into (see `web/comic.js`), and this file says which of the others
//! are worth keeping.

use crate::app::*;
use crate::hud::*;
use crate::render::*;
use crate::env;
use crate::house::{self, say};
use crate::screens::{bare, caption, Screen, BLANK, OK};
use crate::studio::{Framing, Mood};
use crate::text::*;
use haymaker_forge::color::{hex, lerp3, Rgb};
use haymaker_forge::letter;

fn c4(c: Rgb, a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}
/// 0 until `from`, 1 after `len` more ticks, and quick about it.
fn slam(t: f32, from: f32, len: f32) -> f32 {
    ease(((t - from) / len).clamp(0.0, 1.0))
}

pub const SCREEN: Screen = Screen { name: "cover", tick, draw: |a, v, out| { a.d_cover(out); bare(v) }, ..BLANK };

pub fn enter(a: &mut App, to: Go) {
    a.picture(house::scene("select"));
    if a.camp.issue == 0 {
        a.opts.issue += 1;
        a.camp.issue = a.opts.issue;
        a.save();
    }
    env::page("new", &a.camp.issue.to_string());
    a.leaves = 0;
    a.printed.clear();
    a.scr = Scr::Cover { to };
    a.music(house::song("story"));
    a.sfx("thunder");
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.live(false);
    if a.t == 8.0 || a.t == 26.0 {
        a.snd.play("slam", 0.8, 0.0);
    }
    if any & OK != 0 && a.t > 30.0 || a.t > 210.0 {
        if let Scr::Cover { to } = &a.scr {
            a.go(to.clone());
        }
    }
}
impl App {
    pub fn d_cover(&mut self, out: &mut Vec<Page>) {
        let t = self.t;
        let heroes: Vec<(String, String)> = self.camp.heroes.iter().map(|h| (h.e.fighter.clone(), h.e.tint.clone())).collect();
        let g = self.data.clone();
        let Some(lead) = heroes.first().and_then(|h| g.fighters.get(&h.0)) else { return };
        let title = self.data.story.title.clone();
        let cap = (590.0 / (letter::measure(&title) / 6.0 + 0.6)).min(96.0);
        let (word, w, h) = self.word(&title, cap, [0.0, -0.12], [1.0, 0.95, 0.85], vec![], 0.0);
        let mut u = Ui::new(&self.ty);
        // One flat colour, a screen of dots in the shade of it, and rain.
        let field = lerp3(BLOOD, [0.62, 0.05, 0.07], 0.5);
        u.rect(0.0, 0.0, W, H, field, 1.0);
        u.fill(Fin::Dots, 0.0, 0.0, W, H, c4(INK, 0.55), c4(field, 0.0), 0.0, 9.0);

        // Him, as large as a house and as dark as one.
        let foe = self.data.story.villain.clone();
        let k = slam(t, 0.0, 22.0);
        let f = Framing { tall: 0.64, up: -0.075, across: 0.0, yaw: -0.30, side: -1.0 };
        let (fw, fh) = (430.0, 352.0);
        let pic = self.studio.star(&mut self.art, &self.data, &self.kits, &foe, "", "still_cover", Mood::Grim, "idle", None, [1.0, 0.25, 0.18], f, fw, fh);
        let z = 1.06 + 0.0004 * t.min(240.0);
        u.pic(&pic, 236.0 - (z - 1.0) * 200.0, 20.0 + (1.0 - k) * 60.0, fw * z, fh * z, [0.62, 0.055, 0.075], k, [0.0; 4]);

        // The street they stand in is one stroke of ink.
        u.fill(Fin::Brush, -30.0, 262.0, 700.0, 130.0, c4(INK, 1.0), c4(INK, 1.0), 0.0, 0.0);

        // The name of the thing, dropped on to the page from above.
        let q = slam(t, 8.0, 7.0);
        let zz = 1.0 + (1.0 - q) * 1.4;
        u.pic(&word, W / 2.0 - w * zz / 2.0, 58.0 - h * zz / 2.0, w * zz, h * zz, [1.0; 3], q, [1.0, 1.0, 1.0, (1.0 - (t - 15.0) / 9.0).clamp(0.0, 1.0) * q]);

        // Whoever it is about, in front of all of it, their own name included.
        for (i, (who, tint)) in heroes.iter().enumerate().rev() {
            let k = slam(t, 14.0 + 5.0 * i as f32, 9.0);
            let two = heroes.len() > 1;
            let f = Framing { tall: 1.53, up: -0.327, across: 0.0, yaw: 0.10, side: 1.0 };
            let hue = hex(&self.data.fighters[who].color);
            let clip = self.data.fighters[who].cover.clone();
            let clip = if clip.is_empty() { "idle".into() } else { clip };
            let (pw, ph) = (380.0, 388.0);
            let pic = self.studio.star(&mut self.art, &self.data, &self.kits, who, tint, &format!("still_cover{i}"), Mood::Act, &clip, None, hue, f, pw, ph);
            let x = if two { [-58.0, 138.0][i.min(1)] } else { -10.0 };
            u.pic(&pic, x - (1.0 - k) * 300.0, -14.0, pw, ph, [1.0; 3], 1.0, [1.0, 1.0, 1.0, (1.0 - (t - 22.0) / 8.0).clamp(0.0, 1.0) * 0.9]);
        }

        // What it says on the front.
        let ink_ = ink(INK).bare();
        let k = slam(t, 26.0, 8.0);
        if k > 0.0 {
            let names: Vec<String> = heroes.iter().map(|h| self.data.fighters[&h.0].name.to_uppercase()).collect();
            let name = names.join(" & ");
            let z = if names.len() > 1 { 1.0 } else { 1.9 };
            let nw = self.ty.width(Face::Big, &name) * z;
            let x = W - 22.0 + (1.0 - k) * 360.0;
            u.fill(Fin::Brush, x - nw - 26.0, 272.0 - 40.0 * z * 0.62, nw + 60.0, 44.0 * z, c4(INK, 1.0), c4(INK, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, x, 272.0 + 14.0 * z * 0.7, &name, Al::R, WHITE, z);
            let line = if names.len() > 1 { self.data.story.subtitle.clone() } else { lead.title.clone() };
            let lw = self.ty.width(Face::Head, &line) + 22.0;
            caption(&mut u, x - lw, 305.0, lw, 20.0, 0.12);
            u.text(Face::Head, x - lw * 0.5, 319.6, &line, Al::C, ink_);
            if !lead.tag.is_empty() && names.len() < 2 {
                let q = slam(t, 34.0, 8.0);
                u.text(Face::Small, x - 2.0, 343.0, &lead.tag, Al::R, GOLD.alpha(q));
            }
        }
        // The corner box, where the number and the price go.
        let k = slam(t, 40.0, 6.0);
        if k > 0.0 {
            let (x, y) = (16.0, H - 74.0 + (1.0 - k) * 90.0);
            for (g, c) in [(3.4, INK), (1.8, PAPER), (0.0, INK)] {
                u.rect(x - g, y - g, 62.0 + 2.0 * g, 58.0 + 2.0 * g, c, 1.0);
            }
            u.rect(x, y, 62.0, 16.0, BLOOD, 1.0);
            u.text(Face::Small, x + 31.0, y + 11.6, say("HAYMAKER"), Al::C, WHITE.bare());
            u.scaled(Face::Big, x + 31.0, y + 38.5, &format!("{}", self.camp.issue.max(1)), Al::C, WHITE.bare(), 0.84);
            u.text(Face::Small, x + 31.0, y + 53.0, say("ONE COIN"), Al::C, GOLD.bare());
        }
        out.push(Page::Flat(u.q));
    }

    /// Whether the page now being turned belongs in the comic, what kind it is
    /// and what to call it.
    pub fn turned(&self) -> Option<(&'static str, String)> {
        let place = || self.world.run.def.name.clone();
        Some(match &self.scr {
            Scr::Cover { .. } => ("cover", format!("No. {}", self.camp.issue.max(1))),
            Scr::Panels { i, .. } => ("story", self.node(&self.camp.node).and_then(|n| n.panels.get(*i)).map(|p| p.text.clone()).unwrap_or_default()),
            Scr::Choice { sel } => ("road", self.node(&self.camp.node).and_then(|n| n.choices.get(*sel)).map(|c| c.0.clone()).unwrap_or_default()),
            Scr::Tally { .. } => ("stage", place()),
            Scr::Over => ("end", String::new()),
            _ => return None,
        })
    }
    /// The same for pictures that nobody turns away from: the name of a place
    /// over its street, somebody with a health bar of their own at the door,
    /// and the last blow, once both of them are in their panels.
    pub fn splash(&mut self) -> Option<(&'static str, String)> {
        if !matches!(self.scr, Scr::Play(Mode::Story)) || self.menu != Menu::None {
            return None;
        }
        let place = &self.world.run.def.name;
        let card = |of: fn(&CardKind) -> bool, from: f32| self.hud.cards.iter().find(|c| of(&c.kind) && c.t >= from && c.t < from + 30.0);
        let (kind, id, name) = if let Some(l) = self.hud.last.as_ref().filter(|l| l.t >= 17.0 && l.t < l.long()) {
            ("blow", l.who, place.clone())
        } else if let Some(CardKind::Boss(id)) = card(|k| matches!(k, CardKind::Boss(_)), 46.0).map(|c| &c.kind) {
            ("meet", *id, self.world.find(*id).map(|i| self.data.fighters[&self.world.kits[self.world.actors[i].kit].id].name.clone())?)
        } else if card(|k| matches!(k, CardKind::Stage(..)), 84.0).is_some() {
            ("place", 0, place.clone())
        } else {
            return None;
        };
        let key = (kind, self.camp.stages, id);
        if self.printed.contains(&key) {
            return None;
        }
        self.printed.push(key);
        Some((kind, name))
    }
}
