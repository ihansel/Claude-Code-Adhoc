//! The screens: what each does with a button press, and what it looks like.
//!
//! Each has a file of its own and one [`Screen`] in it, four plain functions.
//! What a screen has to remember is in its [`Scr`]; which screen it is decides
//! which functions are called, in [`Scr::screen`]. See `docs/EXTEND-shell.md`.

use crate::app::*;
use crate::env;
use crate::gl::{mark, Part};
use crate::house::{self, fill, say};
use crate::hud::*;
use crate::leaf::Pane;
use crate::render::*;
use crate::text::*;
use crate::view::{self, trail_color};
use haymaker_core::data::*;
use haymaker_core::sim::{btn, Input};
use crate::studio::{Framing, Mood, Pic, STRIP};
use haymaker_forge::color::{hex, lerp3, Palette, Rgb};
use haymaker_forge::letter;
use haymaker_forge::math::*;



mod album;
pub mod choice;
pub mod ending;
mod menu;
pub mod play;
pub mod select;
mod stills;
pub mod story;
pub mod tally;
pub mod title;
pub mod trick;

/// One screen. A static with four functions rather than a trait: there is one
/// of each, and `App` is all they work on.
pub struct Screen {
    /// What the Workshop and the tests call it.
    pub name: &'static str,
    /// Before a frame: loads or prints whatever has to be there for it.
    pub ready: fn(&mut App),
    /// One tick, with what each player pressed, and what any of them did.
    pub tick: fn(&mut App, [u16; 2], u16),
    /// Sets up the street behind it: the lens, the light, what is seen of it.
    pub view: fn(&mut App, &mut View),
    /// Lays out the page, back to front.
    pub draw: fn(&mut App, &mut View, &mut Vec<Page>),
}
/// A screen that does nothing and shows the street.
pub const BLANK: Screen = Screen { name: "blank", ready: |_| {}, tick: |a, _, _| a.live(false), view: |_, _| {}, draw: |_, _, _| {} };

impl Scr {
    /// The functions behind it.
    pub fn screen(&self) -> Screen {
        match self {
            Scr::Title { .. } => title::SCREEN,
            Scr::Select { .. } => select::SCREEN,
            Scr::Cover { .. } => crate::cover::SCREEN,
            Scr::Panels { .. } => story::SCREEN,
            Scr::Choice { .. } => choice::SCREEN,
            Scr::Perk { .. } => trick::SCREEN,
            Scr::Play(_) => play::SCREEN,
            Scr::Tally { .. } => tally::SCREEN,
            Scr::Continue { .. } => ending::CONTINUE,
            Scr::Over => ending::OVER,
            Scr::Cast { .. } => ending::CAST,
        }
    }
}
/// What a node of the story does when it is come to, by its `kind`. A new kind
/// of page is one more line.
pub const KINDS: [(&str, fn(&mut App, &Node)); 5] = [
    ("panels", story::enter),
    ("choice", choice::enter),
    ("perk", |a, _| trick::enter(a)),
    ("stage", |a, n| a.enter(Go::Stage(n.stage.clone()))),
    ("credits", |a, _| a.enter(Go::Credits)),
];

pub const OK: u16 = btn::HIT | btn::JUMP | btn::START;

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

impl App {
    /// A tick of the picture behind a screen nobody fights on. `storm`: its
    /// lightning is heard.
    pub fn live(&mut self, storm: bool) {
        self.world.live();
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
        self.fx.step(self.world.run.def.mood.storm);
        if self.fx.bolt >= 0.99 && storm {
            self.snd.play("thunder", 0.5, 0.0);
        }
    }
    /// The great lamp of this street, as it is just now: place, speed, strength.
    fn lamp(&self) -> [f32; 4] {
        let b = self.world.run.def.beam;
        if self.beam > 0.0 { [1870.0, -60.0, 0.5, 1.3] } else { [b[0], b[1], b[2].max(0.2), b[3]] }
    }
    /// A lamp turning on its post, seen from the side: wide sweeps, brightest as
    /// it passes us.
    fn sweep(&self, v: &mut View, [bx, by, sp, k]: [f32; 4]) {
        let a = v.t * sp * 2.0;
        v.beam = [bx - self.world.cam, by, (a.sin() * 0.20).atan2(a.cos()), k * (0.75 + 0.45 * a.sin())];
    }

    /// Draws the instant `alpha` of the way from the last tick to this one.
    pub fn draw(&mut self, alpha: f32) {
        let shake = self.fx.shake;
        if self.menu != Menu::None {
            self.fx.shake = 0.0;
        }
        let screen = self.scr.screen();
        (screen.ready)(self);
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
        self.studio.begin(self.clock, self.gfx.out[0] / W);
        if self.world.run.def.beam[3] > 0.0 || self.beam > 0.0 {
            self.sweep(&mut v, self.lamp());
        }
        (screen.view)(self, &mut v);
        if self.menu != Menu::None {
            v.tint = [0.34; 3];
        }
        let mut pages: Vec<Page> = vec![];
        (screen.draw)(self, &mut v, &mut pages);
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
}

/// Where a point of a scene lies on the page, seen through one of its panels.
fn on_pane(c: &Cam, p: &Pane, at: V3) -> [f32; 2] {
    let [x, y, _] = c.project(at);
    [x - W / 2.0 + p.at[0] + p.at[2] / 2.0, y - H / 2.0 + p.at[1] + p.at[3] / 2.0]
}
/// Nobody will see the street under a whole sheet of paper, so none is drawn.
pub(crate) fn bare(v: &mut View) {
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
