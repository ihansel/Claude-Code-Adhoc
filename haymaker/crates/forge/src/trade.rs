//! What somebody wears who has gutted fish for sixty years: a skirt like a
//! bell, rubber gloves, spectacles like bottle ends, and a bun with the tools
//! of the trade kept in it.

use super::*;

/// The bell hangs from the waist on five ribs, and is closed at the back.
pub(super) fn bell(b: &Build) -> Vec<(V3, V3, usize, f32, f32)> {
    let (wx, wz) = ((0.100 * b.waist).max(0.096) + 0.014, (0.120 * b.waist).max(0.112) + 0.014);
    let drop = 0.873 * b.leg_len + 0.075;
    // In the order `cloth` hangs them: the edges, behind, come last.
    [262.0f32, 360.0, 458.0, 176.0, 544.0]
        .iter()
        .map(|deg| {
            let (z, x) = deg.to_radians().sin_cos();
            // It stands out further behind than in front, as a bustle does.
            let out = 0.50 - 0.05 * x;
            (v3(x * wx, 0.085, z * wz), v3(x * out, -1.0, z * out), 6, drop * (1.0 + out * out).sqrt() / 6.0, 0.55)
        })
        .collect()
}

impl Tailor<'_> {
    /// Bodice and bib.
    pub(super) fn trade(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        if l.hands == "rubbers" {
            self.rubbers();
        }
        if l.over != "bell" {
            return;
        }
        let c = self.k.chest;
        let up = v3(0.0, 1.0, 0.0);
        let hem = self.pe(0.0, 0.060, 0.0).y;
        let p = self.throat(self.cloth(mat::OVER, 0.016), 0.080);
        self.put(p.cut(self.above(hem)).bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), 0), M3::ID, c).group(44));
        // The strings of the apron, and the bib with its own two.
        self.put(self.cloth(mat::BELT, 0.024).slab(self.pe(0.0, 0.088, 0.0), up, -0.017 * s, 0.017 * s).zone(zone::HIPS).group(96).cell(0.0085 * s));
        let front = Cut::Plane(v3(-1.0, 0.0, 0.0), -(c.x + 0.012 * s));
        let p = self.cloth(mat::LEATHER, 0.0225).cut(front).cut(self.below(self.ch(0.0, 0.084, 0.0).y)).cut(self.above(self.pe(0.0, 0.074, 0.0).y));
        self.put(p.slab(c, v3(0.0, 0.0, 1.0), -0.094 * s * b.chest, 0.094 * s * b.chest).group(82).cell(0.0090 * s));
        for sd in [1.0f32, -1.0] {
            self.put(self.cloth(mat::LEATHER, 0.0205).slab(self.ch(0.0, 0.0, 0.082 * b.chest * sd), v3(0.0, 0.0, 1.0), -0.012 * s, 0.012 * s).cut(self.above(self.ch(0.0, 0.070, 0.0).y)).cut(self.below(self.k.neck.y + 0.03 * s)).group(83).cell(0.0072 * s));
        }
    }

    /// Rubber to the elbow, rolled over at the top where the brine would run in.
    fn rubbers(&mut self) {
        let (s, b) = (self.s, self.b);
        for (i, a) in [self.k.arm_r, self.k.arm_l].into_iter().enumerate() {
            let (z, g) = (zone::ARM + i as u8, 2 + i as u8);
            let (lo, lf, fr) = ((a.c - a.b).norm(), (a.c - a.b).len(), b.forearms);
            let on = |t: f32| a.b + lo * (lf * t);
            // It stands open, wider than the arm that comes out of it.
            let q = Part::new(mat::GLOVE).add(cone(on(0.14), on(0.62), 0.068 * fr * s, 0.044 * fr * s, 0.0)).add(cone(on(0.55), on(1.02), 0.046 * fr * s, 0.040 * fr.sqrt() * b.hands.sqrt() * s, 0.020 * s));
            self.put(q.slab(a.b, lo, lf * 0.14, lf * 1.05).zone(z).group(g + 20).cell(0.0090 * s));
            self.put(Part::new(mat::GLOVE).add(ring(on(0.15), lo, 0.064 * fr * s, 0.0110 * s, 0.0)).zone(z).group(g + 21).cell(0.0080 * s));
        }
    }

    /// A bun as big as the head under it, and what is stuck in it. `fallen`, it
    /// has come down behind, and so has half of what was in it.
    pub(super) fn loaf(&mut self) {
        let (l, b) = (self.l, self.b);
        let down = l.hair == "fallen";
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        let c = if down { h(-0.118, 0.112, 0.020) } else { h(-0.052, 0.202, 0.0) };
        // Scraped back so hard that it does the work of a surgeon.
        let up = (c - h(0.0, 0.03, 0.0)).norm();
        let comb = Bump::Hair(1.0, 75.0);
        let n = v3(0.80, -0.60, 0.0);
        let cap = Part::new(mat::HAIR).group(100).cell(0.0062 * s).bump(comb, M3::along(up, v3(1.0, 0.0, 0.0)), o)
            .add(Prim { grow: 0.005 * s, ..e(h(-0.016, 0.040, 0.0), r(0.095, 0.099, 0.084), 0.0) })
            .add(cone(h(-0.022, 0.086, 0.0), c - up * (0.040 * s), 0.072 * s, 0.050 * s, 0.020 * s));
        self.put(cap.cut(Cut::Plane(n, h(0.064, 0.074, 0.0).dot(n))).zone(z));
        let bun = er(c, if down { r(0.100, 0.076, 0.112) } else { r(0.112, 0.092, 0.112) }, M3::rot_z(if down { 0.9 } else { 0.18 }), 0.0);
        self.put(Part::new(mat::HAIR).group(101).cell(0.0074 * s).bump(comb, M3::along(up, v3(0.0, 0.0, 1.0)), c).add(bun).zone(z));
        if down {
            // What has worked loose, over one eye and down both cheeks.
            for (i, p) in [
                [v3(0.052, 0.112, 0.020), v3(0.112, 0.066, 0.046), v3(0.112, -0.010, 0.066), v3(0.090, -0.096, 0.060)],
                [v3(0.034, 0.112, 0.050), v3(0.066, 0.050, 0.090), v3(0.054, -0.040, 0.098), v3(0.030, -0.150, 0.092)],
                [v3(0.052, 0.112, -0.016), v3(0.104, 0.070, -0.046), v3(0.094, 0.000, -0.080), v3(0.080, -0.072, -0.078)],
                [v3(-0.030, 0.060, 0.080), v3(-0.034, -0.010, 0.100), v3(-0.044, -0.090, 0.098), v3(-0.040, -0.170, 0.080)],
            ]
            .iter()
            .enumerate()
            {
                let q = p.map(|p| h(p.x, p.y, p.z));
                let mut w = Part::new(mat::HAIR).group(102 + (i as u8 & 1)).cell(0.0060 * s).bump(comb, M3::ID, q[0]);
                lock(&mut w, &q, 0.0155 * s, 0.0030 * s, 0.006 * s);
                self.put(w.zone(z));
            }
        }
        if !l.has("pins") {
            return;
        }
        // Points up, in a fan, so that nobody pats her on the head.
        let up_: &[(f32, f32, f32)] = &[(-80.0, 0.16, 0.150), (-42.0, -0.20, 0.195), (-6.0, 0.16, 0.225), (30.0, -0.20, 0.200), (66.0, 0.16, 0.160)];
        let left: &[(f32, f32, f32)] = &[(-104.0, 0.30, 0.170), (-40.0, 0.10, 0.200)];
        for (i, (deg, out, long)) in (if down { left } else { up_ }).iter().enumerate() {
            let (sn, cs) = deg.to_radians().sin_cos();
            let d = v3(sn * 0.88 - 0.08, cs, sn * -0.48 + out).norm();
            let side = v3(-cs * 0.5, sn * 0.5, 0.86);
            // The edge is on the outside of the fan.
            let edge = d.cross(side).norm() * if *deg < -20.0 { 1.0 } else { -1.0 };
            let (root, tip) = (c + d * (0.050 * s), c + d * ((0.096 + long) * s));
            let half = (tip - root).len() * 0.5;
            // The back runs straight, and the edge comes up to it.
            let q = Part::new(mat::METAL).add(block(root.lerp(tip, 0.5), v3(0.0072 * s, half, 0.0215 * s), 0.0030 * s, M3::along(d, side), 0.0));
            let n = (edge + d * 0.36).norm();
            self.put(q.cut(Cut::Plane(n, (tip - edge * (0.014 * s)).dot(n))).zone(z).group(104 + (i as u8 & 1)).cell(0.0064 * s));
        }
        if down {
            return;
        }
        // Two more go right through and hold it up.
        let mut grip = Part::new(mat::WOOD).group(106).cell(0.0070 * s);
        for (deg, out) in [(112.0f32, 0.45f32), (-110.0, 0.40)] {
            let (sn, cs) = deg.to_radians().sin_cos();
            let d = v3(sn, cs, out).norm();
            grip.prims.push(cone(c + d * (0.088 * s), c + d * (0.168 * s), 0.0125 * s, 0.0165 * s, 0.0));
        }
        self.put(grip.zone(z));
    }

    /// Two bottle ends in wire.
    pub(super) fn pebbles(&mut self) {
        let s = self.s * self.b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        for sd in [1.0f32, -1.0] {
            let f = M3::rot_y(-0.34 * sd).mul(&M3::rot_z(-1.5708));
            let c = h(0.103, 0.004, 0.0400 * sd);
            // One disc: the wire round it is drawn, or it would show the corners
            // of the net it is measured on.
            let mut q = Part::new(mat::EYE).add(er(c + f.y * (0.0030 * s), v3(0.0395, 0.0110, 0.0395) * s, f, 0.0)).group(109).cell(0.0040 * s).bump(Bump::Specs, M3::ID, o);
            q.origin = o;
            self.put(q.zone(zone::HEAD));
            self.put(Part::new(mat::INK).add(cone(h(0.094, 0.008, 0.074 * sd), h(-0.014, 0.012, 0.083 * sd), 0.0042 * s, 0.0042 * s, 0.0)).zone(zone::HEAD).group(107).cell(0.0048 * s));
        }
        self.put(Part::new(mat::INK).add(cone(h(0.113, 0.010, -0.010), h(0.113, 0.010, 0.010), 0.0050 * s, 0.0050 * s, 0.0)).zone(zone::HEAD).group(107).cell(0.0048 * s));
    }
}
