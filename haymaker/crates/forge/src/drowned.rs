//! What somebody wears who stands on the rocks at night with a lamp: an
//! oilskin that has been under water, and thirty years of candle fat run down
//! over it and gone hard.

use super::*;

impl Tailor<'_> {
    /// The body of the coat, a short cape over it, and what has dripped on that.
    pub(super) fn oilskin(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        if l.over != "oilskin" {
            return;
        }
        let c = self.k.chest;
        let hem = self.pe(0.0, -0.03, 0.0).y;
        // Buttoned up to the chin, a little too tight, over nothing much.
        let mut coat = self.throat(self.yoke(self.cloth(mat::OVER, 0.020), 0.020), 0.074);
        // It never fitted, and there is less of him every winter: straight down
        // from the shoulders, with no chest and no waist to it.
        let mid = self.k.pelvis.lerp(c, 0.55);
        coat.prims.push(er(mid + self.v(0.012, 0.030, 0.0), self.v(0.134, 0.270, 0.140), M3::ID, 0.040 * s));
        self.put(coat.cut(self.above(hem)).bump(Bump::Cloth(s * 0.8, 0), M3::ID, c).group(44));
        // A rope end does for a belt, twice round.
        for (y, t, g) in [(0.110f32, -0.05f32, 96), (0.082, 0.10, 97)] {
            self.put(Part::new(mat::BELT).add(ring(self.pe(0.006, y, 0.0), M3::rot_z(t).y, 0.150 * s, 0.0110 * s, 0.0)).zone(zone::HIPS).group(g).cell(0.0080 * s));
        }
        // The cape is a cone from the neck to outside the shoulders. Its edge
        // has run, too.
        let nk = self.k.neck;
        let (w, d) = (0.270 * b.shoulders, 0.206 * b.chest.max(0.86));
        let bell = |g: f32| er(nk + self.v(-0.012, -0.150, 0.0), self.v(d + g, 0.200 + g, w + g), M3::rot_z(-0.10), 0.0);
        let low = nk.y - 0.142 * s;
        let cape = Part::new(mat::OVER2).add(bell(0.0)).cut(self.above(low)).group(48).cell(0.0100 * s);
        let cape = self.throat(cape, 0.066);
        // Fat off the brim lands here first.
        let mut run = Part::new(mat::EYE).group(47).cell(0.0070 * s);
        for (i, (deg, long)) in RUNS.iter().enumerate() {
            let (sn, cs) = deg.to_radians().sin_cos();
            let at = |t: f32| {
                let f = 0.42 + 0.575 * t;
                nk + self.v(-0.012, -0.150, 0.0) + M3::rot_z(-0.10).apply(self.v(d * f * cs, 0.200 * (1.0 - f * f).sqrt(), w * f * sn))
            };
            let r = 0.0110 + 0.0050 * ((i * 7 % 5) as f32 / 4.0);
            for k in 0..4 {
                let q = |k: usize| at(long * k as f32 / 4.0);
                run.prims.push(cone(q(k), q(k + 1), r * s, r * s, 0.008 * s));
            }
            run.prims.push(e(at(*long), self.v(r * 1.25, r * 1.5, r * 1.25), 0.008 * s));
        }
        self.put(cape.zone(zone::CHEST));
        self.put(run.zone(zone::CHEST));
        let mut fat = Part::new(mat::EYE).group(49).cell(0.0062 * s);
        for (i, a) in (0..13).map(|i| (i, 0.24 + i as f32 * 0.483)) {
            let (sn, cs) = a.sin_cos();
            let p = v3(nk.x + (-0.012 + (d - 0.006) * cs) * s, low + 0.006 * s, (w - 0.006) * sn * s);
            let long = [0.050, 0.092, 0.034, 0.070, 0.118, 0.042][i % 6];
            drip(&mut fat, p, long * s, 0.0100 * s);
        }
        self.put(fat.zone(zone::CHEST));
        // The collar has nobody to keep the rain off any more.
        for sd in [1.0f32, -1.0] {
            let f = M3::rot_y(0.30 * sd).mul(&M3::rot_x(0.46 * sd)).mul(&M3::rot_z(-0.16));
            self.put(Part::new(mat::OVER2).add(block(nk + self.v(-0.020, 0.046, 0.072 * sd), self.v(0.066, 0.046, 0.0070), 0.005 * s, f, 0.0)).group(50).cell(0.0072 * s).zone(zone::CHEST));
        }
        // Down both sleeves to the cuffs, where it has made a ring of itself.
        for (i, a) in [self.k.arm_r, self.k.arm_l].into_iter().enumerate() {
            let lo = (a.c - a.b).norm();
            let (u, r) = (lo.cross(v3(0.0, 0.0, 1.0)).norm(), 0.046 * b.forearms.max(0.8) * s);
            let w = lo.cross(u);
            let mut q = Part::new(mat::EYE).group(4 + i as u8).cell(0.0062 * s);
            for (j, from) in [0.34f32, 0.62, 0.48, 0.70, 0.56].into_iter().enumerate() {
                let (sn, cs) = (j as f32 * 1.257 + 0.5).sin_cos();
                let out = (u * cs + w * sn) * r;
                q.prims.push(cone(a.b.lerp(a.c, from) + out, a.b.lerp(a.c, 0.90) + out, 0.0060 * s, 0.0135 * s, 0.010 * s));
            }
            self.put(q.zone(zone::ARM + i as u8));
        }
    }

    /// A drowned man's hat: no shape left in the crown, a brim that hangs like a
    /// jellyfish, and all the candles he has ever carried on it run down over it.
    pub(super) fn drowned(&mut self) {
        let b = self.b;
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        // The brim: the lower part of a flat dome, hollow, longer behind.
        let t = M3::rot_z(0.13);
        let dome = |g: f32| er(h(-0.040, -0.010, 0.0), r(0.262 + g, 0.106 + g, 0.236 + g), t, 0.0);
        let rim = t.y;
        let edge = h(-0.040, 0.022, 0.0).dot(rim);
        let brim = Part::new(mat::HAT).add(dome(0.0)).cut(Cut::Outside(dome(-0.0140))).cut(Cut::Plane(-rim, -edge));
        self.put(brim.group(116).cell(0.0084 * s).zone(z));
        // The crown has been slept on.
        let crown = [er(h(-0.030, 0.092, 0.0), r(0.112, 0.074, 0.104), M3::rot_z(0.20), 0.0), er(h(-0.074, 0.122, 0.010), r(0.070, 0.050, 0.078), M3::rot_z(0.50), 0.040 * s)];
        let top = Part::new(mat::HAT).all(&crown).cut(self.above(h(0.0, 0.050, 0.0).y)).cut(Cut::Carve(er(h(0.020, 0.176, 0.0), r(0.070, 0.034, 0.030), M3::rot_z(-0.30), 0.0), 0.020 * s));
        self.put(top.group(115).cell(0.0080 * s).zone(z));
        // One white shape: what is on the crown, and where it has run to.
        let c = h(-0.066, 0.160, 0.006);
        let mut run = Part::new(mat::EYE).group(117).cell(0.0070 * s).add(er(c, r(0.052, 0.018, 0.050), M3::rot_z(0.34), 0.0));
        let on = |deg: f32, k: f32| {
            // Down over the crown, then out along the brim to its edge.
            let (sn, cs) = deg.to_radians().sin_cos();
            if k < 0.45 {
                let k = k / 0.45;
                c.lerp(h(-0.030 + 0.112 * cs, 0.082 + 0.018 * cs, 0.104 * sn), k) + v3(0.0, 0.034 * s * (k * std::f32::consts::PI).sin(), 0.0)
            } else {
                let k = (k - 0.45) / 0.55;
                let f = mix(0.44, 0.985, k);
                h(-0.040, -0.010, 0.0) + t.apply(r(0.262 * f * cs, 0.106 * (1.0 - f * f).max(0.0).sqrt() + 0.002, 0.236 * f * sn))
            }
        };
        for (deg, far, w) in [(16.0f32, 0.98f32, 0.019f32), (96.0, 0.76, 0.026), (152.0, 1.0, 0.018), (222.0, 0.90, 0.022), (296.0, 1.0, 0.019)] {
            for k in 0..6 {
                let q = |k: usize| on(deg, far * k as f32 / 6.0);
                run.prims.push(cone(q(k), q(k + 1), w * (1.0 - 0.06 * k as f32) * s, w * (0.94 - 0.06 * k as f32) * s, 0.010 * s));
            }
            run.prims.push(e(on(deg, far), r(w * 0.95, w * 0.70, w * 0.95), 0.008 * s));
        }
        self.put(run.zone(z));
        // And off the edge, where it froze as it fell. None in front of his
        // eyes: they are all there is to see of him.
        let mut fat = Part::new(mat::EYE).group(119).cell(0.0056 * s);
        for (i, deg) in [52.0f32, 76.0, 92.0, 126.0, 150.0, 161.0, 196.0, 222.0, 251.0, 284.0, 296.0].into_iter().enumerate() {
            let (sn, cs) = deg.to_radians().sin_cos();
            let p = h(-0.040, -0.010, 0.0) + t.apply(r(0.248 * cs, 0.034, 0.223 * sn));
            let long = [0.040, 0.110, 0.050, 0.030, 0.200, 0.090, 0.050, 0.130, 0.036, 0.060, 0.170][i];
            drip(&mut fat, p, long * s, 0.0105 * s);
        }
        self.put(fat.zone(z));
    }
}

/// Where fat has run down the cape: round from the front, and how far it got.
const RUNS: [(f32, f32); 11] = [(8.0, 0.86), (38.0, 1.0), (66.0, 0.72), (92.0, 1.0), (120.0, 0.82), (164.0, 1.0), (200.0, 0.80), (238.0, 1.0), (268.0, 0.74), (296.0, 1.0), (330.0, 0.90)];

/// One drip: a neck, and a bead at the end of it.
fn drip(p: &mut Part, at: V3, long: f32, r: f32) {
    let end = at - v3(0.0, long, 0.0);
    p.prims.push(cone(at, end, r, r * 0.46, 0.0));
    p.prims.push(e(end, v3(r * 0.74, r * 1.10, r * 0.74), 0.0));
}
