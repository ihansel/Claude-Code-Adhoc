//! The bonus round: what a car does when you hit it, and the clock over it.

use crate::app::App;
use crate::hud::ease;
use crate::render::*;
use crate::text::*;
use crate::view::glow;
use haymaker_core::data::ItemDef;
use haymaker_core::sim::Thing;
use haymaker_forge::color::Rgb;
use haymaker_forge::math::*;

const INK: Rgb = [0.045, 0.035, 0.055];
const PAPER: Rgb = [0.95, 0.92, 0.84];
const BLOOD: Rgb = [0.80, 0.09, 0.10];
const GOLD: Rgb = [1.0, 0.77, 0.19];

fn al(c: Rgb, a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// Rocks a big thing on its springs, and gives it its lamps, smoke and fire.
pub fn engine(p: &Thing, d: &ItemDef, t: f32, at: &mut V3, rot: &mut M3, v: &mut View) {
    let worn = d.worn(p.hp);
    let last = d.wears.len().saturating_sub(1);
    let half = d.half[0] * M;
    if p.jolt > 0 {
        let k = p.jolt as f32 / 8.0;
        *rot = M3::rot_z((p.jolt as f32 * 1.9).sin() * 0.022 * k).mul(&M3::rot_x((p.jolt as f32 * 2.3).cos() * 0.045 * k));
        at.y += 0.03 * k;
    }
    let w = |x: f32, y: f32, z: f32| *at + rot.apply(v3(x, y, z));
    // One headlight for as long as it lasts, and what it shows of the road.
    if worn < last {
        let flick = if worn > 0 && noise2(t * 0.13, p.id as f32, 4) > 0.62 { 0.25 } else { 1.0 };
        for (z, on) in [(0.43, worn == 0), (-0.43, true)] {
            if on {
                let g = w(half - 0.02, 0.72, z);
                v.fx.push(glow(Sh::Halo, g + v3(0.08, 0.0, 0.1), 0.42, 0.42, [1.0, 0.84, 0.42], 0.55 * flick));
                v.lights.push(Light { at: g + v3(0.7, 0.1, 0.1), r: 2.6, c: [2.2 * flick, 1.75 * flick, 0.85 * flick], cone: 0.0 });
            }
        }
    }
    // Steam, then smoke, then the rest.
    if worn >= 2 {
        let n = if worn == last { 9 } else { 5 };
        for i in 0..n {
            let q = (t * 0.011 + i as f32 / n as f32).fract();
            let sway = noise2(i as f32 * 3.1, t * 0.02, 5) - 0.5;
            let s = 0.12 + q * if worn == last { 0.46 } else { 0.28 };
            let c = if worn == last { [0.10, 0.08, 0.11] } else { [0.80, 0.80, 0.84] };
            let a = w(1.05 + sway * 0.5 + q * 0.3, 1.05 + q * if worn == last { 1.9 } else { 1.1 }, 0.1);
            v.fx.push(Prim { seed: i as f32 * 0.31, ..Prim::on(Sh::Puff, a, s, s, [c[0], c[1], c[2], (1.0 - q) * 0.85]) });
        }
    }
    if worn == last && p.hp <= 0.0 {
        for i in 0..6 {
            let h = 0.34 + 0.22 * noise2(t * 0.16, i as f32 * 2.0, 6);
            let a = w(0.72 + 0.17 * i as f32, 0.98 + h * 0.45, 0.16);
            v.fx.push(Prim { seed: i as f32 * 0.17, glow: 0.9, ..glow(Sh::Flame, a, 0.17, h, [1.0, 0.48, 0.12], 1.0) });
        }
        v.lights.push(Light { at: w(1.1, 1.6, 0.6), r: 3.4, c: mul(linear([1.0, 0.55, 0.22]), 2.6 + 1.2 * noise2(t * 0.17, 1.0, 2)), cone: 0.0 });
    }
}

impl App {
    pub fn d_bonus(&self, out: &mut Vec<Page>) {
        let run = &self.world.run;
        let Some(b) = &run.def.bonus else { return };
        let mut u = Ui::new(&self.ty);
        // Between the two players' bars.
        let mid = W / 2.0 + if self.camp.heroes.len() < 2 { 24.0 } else { 0.0 };
        // The clock: seconds as big as a fist, tenths beside them.
        let total = b.seconds * 60.0;
        let left = if run.begun { run.clock as f32 } else { total };
        let hot = left < 360.0 && run.after == 0;
        let beat = if hot { (1.0 - (left % 60.0) / 60.0).powi(6) } else { 0.0 };
        let c = if hot { BLOOD } else { INK };
        u.fill(Fin::Brush, mid - 56.0, 4.0, 124.0, 44.0, al(c, 1.0), al(c, 1.0), 0.0, 0.0);
        let sec = (left / 60.0).floor();
        u.scaled(Face::Big, mid + 14.0, 40.0, &format!("{sec:.0}"), Al::R, ink(PAPER), 1.35 + 0.25 * beat);
        u.scaled(Face::Big, mid + 16.0, 40.0, &format!(".{:.0}", ((left / 60.0).fract() * 10.0).floor()), Al::L, ink(GOLD), 0.85);
        // What is left of it, under the clock.
        if let Some((p, d)) = self.world.props.iter().find_map(|p| self.world.data.items.get(&p.item).filter(|d| d.half[0] > 0.0).map(|d| (p, d))) {
            let k = (p.hp / d.hp).clamp(0.0, 1.0);
            let (x, y, w) = (mid - 110.0, 56.0, 220.0);
            u.grad(x - 2.5, y - 2.5, w + 5.0, 11.0, INK, INK, 1.0, 0.3);
            u.grad(x, y, w, 6.0, PAPER, PAPER, 0.35, 0.3);
            u.grad(x, y, w * k, 6.0, BLOOD, [0.62, 0.05, 0.08], 1.0, 0.3);
            u.text(Face::Small, mid, y + 18.0, &d.name, Al::C, ink(PAPER));
        }
        // The call, a word at a time, then out of the way.
        let t = run.t as f32;
        if run.after == 0 && t < 104.0 && !b.call.is_empty() && self.hud.cards.is_empty() {
            let n = b.call.split(' ').count() as f32;
            let out = ease(((104.0 - t) / 10.0).clamp(0.0, 1.0));
            let z = (560.0 / self.ty.width(Face::Big, &b.call)).min(1.9);
            let mut x = W / 2.0 - self.ty.width(Face::Big, &b.call) * z * 0.5;
            for (i, w) in b.call.split(' ').enumerate() {
                let q = ((t - 8.0 - i as f32 * (44.0 / n)) / 7.0).clamp(0.0, 1.0);
                let ww = self.ty.width(Face::Big, w) * z;
                if q > 0.0 {
                    let s = z + 1.6 * (1.0 - ease(q));
                    u.scaled(Face::Big, x + ww * 0.5 + 2.5, 133.0, w, Al::C, ink(INK).edge(INK).alpha(q * out), s);
                    u.scaled(Face::Big, x + ww * 0.5, 130.0, w, Al::C, ink(GOLD).alpha(q * out), s);
                }
                x += ww + self.ty.width(Face::Big, " ") * z;
            }
        }
        // How it went.
        if run.after > 0 && run.phase == haymaker_core::stage::Phase::Roam {
            let q = run.after as f32;
            let k = ease(((q - 14.0) / 8.0).clamp(0.0, 1.0));
            if k > 0.0 {
                let s = 2.3 + 2.4 * (1.0 - k);
                let (word, c) = if run.won { ("WRITTEN OFF", GOLD) } else { ("TIME", PAPER) };
                let bw = self.ty.width(Face::Big, word) * 2.3 + 110.0;
                u.fill(Fin::Brush, W / 2.0 - bw / 2.0, 92.0, bw * k, 62.0, al(INK, 1.0), al(INK, 1.0), 0.0, 0.0);
                u.scaled(Face::Big, W / 2.0, 138.0, word, Al::C, ink(c).alpha(k), s);
                if run.won && q > 30.0 {
                    let spare = b.spare * (run.clock / 60);
                    let m = ease(((q - 30.0) / 8.0).min(1.0));
                    u.scaled(Face::Head, W / 2.0, 168.0, &format!("{} POINTS + {} FOR THE TIME LEFT", b.score, spare), Al::C, ink(PAPER).alpha(m), 1.25);
                }
            }
        }
        out.push(Page::Flat(u.q));
    }
}

