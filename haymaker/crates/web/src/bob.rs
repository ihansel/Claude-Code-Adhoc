//! Whatever hangs from the thing in somebody's hand: a weight on a chain, that
//! swings as they walk and flies out as they turn. It knows nothing of the
//! rules and the rules know nothing of it.

use crate::art::Art;
use crate::render::{Body, Bones};
use crate::view::rigid;
use haymaker_core::data::{GameData, Hung};
use haymaker_forge::math::*;
use haymaker_forge::skin::Mat;

/// Metres from one link to the next.
const LINK: f32 = 0.090;

#[derive(Clone, Debug, Default)]
pub struct Bob {
    /// Its middle, in the world, now and a tick ago.
    p: V3,
    old: V3,
    on: bool,
    /// Turned about the chain, and how fast.
    twist: [f32; 2],
    /// Where the weight and then each link are, from the feet of whoever has
    /// it: a tick ago, and now.
    pub mats: [Vec<Mat>; 2],
}

impl Bob {
    /// One tick. `grip` is the frame of what it hangs from, in the body's own
    /// space; the body stands at `at` and faces `side`.
    pub fn step(&mut self, h: &Hung, grip: &Mat, at: V3, side: f32, stop: bool) {
        let g = |x: f32, y: f32| v3((grip[0][0] * x + grip[0][1] * y + grip[0][3]) * side, grip[1][0] * x + grip[1][1] * y + grip[1][3], grip[2][0] * x + grip[2][1] * y + grip[2][3]);
        let peg = at + g(h.at[0], h.at[1]);
        let long = h.chain + h.low;
        if !self.on || (self.p - peg).len() > long * 3.0 {
            (self.p, self.old, self.on) = (peg - v3(0.0, long, 0.0), peg - v3(0.0, long, 0.0), true);
        }
        if !stop {
            // Whoever turns on his heel does not take it along at the speed of light.
            let v = (self.p - self.old) * 0.985;
            let v = v * (0.11 / v.len().max(0.11));
            // Nor does it loop the loop: above the peg it has no chain to go on.
            let over = ((self.p.y - peg.y) / long + 0.25).max(0.0);
            let v = v * (1.0 - 0.35 * over.min(1.0)) - v3(0.0, 0.022 * over, 0.0);
            // And it falls off to the side it leans to, or else forwards.
            let v = v + v3(0.012 * over * if (self.p.x - peg.x).abs() > 0.02 { (self.p.x - peg.x).signum() } else { side }, 0.0, 0.0);
            self.old = self.p;
            self.p += v - v3(0.0, 9.8 / 3600.0, 0.0);
        }
        let d = (self.p - peg).norm();
        self.p = peg + d * long;
        // It does not go through the street.
        self.p.y = self.p.y.max(h.low * 0.55);
        let d = (self.p - peg).norm();
        self.twist[1] = (self.twist[1] + (d.x * 0.10 - self.twist[0] * 0.012)) * 0.96;
        self.twist[0] += if stop { 0.0 } else { self.twist[1] * 0.2 };
        let f = hang(d).mul(&M3::rot_y(self.twist[0]));
        let mut m = vec![rigid(&f, peg + d * h.chain - at, 1.0)];
        let n = (h.chain / LINK).round().max(1.0) as usize;
        for i in 0..n {
            let q = f.mul(&M3::rot_y(if i % 2 == 0 { 0.5 } else { 2.07 }));
            m.push(rigid(&q, peg + d * (h.chain * i as f32 / n as f32) - at, 1.0));
        }
        if self.mats[1].len() != m.len() {
            self.mats[1] = m.clone();
        }
        self.mats[0] = std::mem::replace(&mut self.mats[1], m);
    }
    /// Its middle, from the feet of whoever has it.
    pub fn light(h: &Hung, m: &Mat) -> V3 {
        v3(m[0][3] - m[0][1] * h.low, m[1][3] - m[1][1] * h.low, m[2][3] - m[2][1] * h.low)
    }
    /// What to draw: the weight itself first. `now` and `was` are its places at
    /// this instant and a tick before it.
    #[allow(clippy::too_many_arguments)]
    pub fn bodies(h: &Hung, shut: bool, art: &mut Art, g: &GameData, bones: &mut Bones, now: &[Mat], was: &[Mat], at: V3) -> Vec<Body> {
        let what = if shut && !h.shut.is_empty() { &h.shut } else { &h.item };
        let Some(d) = g.items.get(what) else { return vec![] };
        let pal = art.item_pal(g, what);
        let geo = [art.thing(&d.model), art.thing("link")];
        now.iter().zip(was).enumerate().map(|(i, (a, b))| Body::new(geo[(i > 0) as usize], pal, bones.push(&[*a], &[*b]), at)).collect()
    }
}

/// A frame whose -Y points along `d`.
fn hang(d: V3) -> M3 {
    let y = -d;
    let x = v3(y.y, -y.x, 0.0).norm();
    M3 { x, y, z: x.cross(y).norm() }
}
