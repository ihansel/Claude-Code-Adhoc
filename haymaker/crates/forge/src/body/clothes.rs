//! What is worn on the body: a top, and something over it.

use super::*;

impl Tailor<'_> {
    /// Prints that replace plain cloth on the shirt.
    pub(super) fn top_pattern(&self) -> Option<Bump> {
        let l = self.l;
        if l.has("stripes") {
            Some(Bump::Stripes(0.052))
        } else if l.has("plaid") {
            Some(Bump::Plaid(0.085))
        } else if l.has("camo") {
            Some(Bump::Camo(0.11))
        } else if l.has("floral") {
            Some(Bump::Floral(0.09))
        } else {
            None
        }
    }

    pub(super) fn cloth(&self, m: u8, grow: f32) -> Part {
        Part::new(m).shell(&self.torso, grow * self.s).cell(0.0115 * self.s)
    }
    /// Carries a sleeved garment out over the shoulders so it meets its sleeves.
    pub(super) fn yoke(&self, mut p: Part, grow: f32) -> Part {
        let ar = self.b.arms;
        for (i, a) in [&self.k.arm_r, &self.k.arm_l].into_iter().enumerate() {
            let up = (a.b - a.a).norm();
            let q = er(a.a + up * (0.010 * self.s), self.v(0.064 * ar, 0.070 * ar, 0.060 * ar), M3::along(up, v3(1.0, 0.0, 0.0)), 0.035 * self.s);
            p.prims.push(Prim { grow: (grow - 0.005) * self.s, ..q }.of(zone::ARM + i as u8));
        }
        p
    }
    pub(super) fn neckline(&self, p: Part, drop: f32) -> Part {
        let n = v3(0.38, 0.92, 0.0).norm();
        p.cut(Cut::Plane(n, (self.k.neck - v3(0.0, drop * self.s, 0.0)).dot(n)))
    }
    pub(super) fn armhole(&self, sd: f32, r: f32) -> Cut {
        let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
        Cut::Outside(e(a.a + self.v(0.0, 0.006, 0.050 * sd), self.v(r * 1.75, r * 1.55, r), 0.0))
    }

    pub(super) fn tops(&mut self) {
        let (l, s) = (self.l, self.s);
        let folds = self.top_pattern().unwrap_or(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * self.b.chest), 0));
        let id = M3::ID;
        let c = self.k.chest;
        match l.top.as_str() {
            "tank" | "singlet" => {
                let mut p = self.throat(self.cloth(mat::TOP, 0.0080), 0.100);
                p = p.cut(self.armhole(1.0, 0.052)).cut(self.armhole(-1.0, 0.052));
                p = p.cut(Cut::Outside(e(self.k.neck + self.v(0.090, -0.010, 0.0), self.v(0.11, 0.105, 0.074), 0.0)));
                let y = self.waist() - if l.top == "singlet" { 0.06 } else { 0.02 } * s;
                let mut r = vec![];
                rucks(&mut r, self.pe(0.0, 0.05, 0.0), self.k.chest, (0.112 * s * self.b.waist, 0.120 * s), (0.05, 0.45), 3, 0.006 * s, 4, 0);
                if self.b.belly > 0.2 {
                    r.clear();
                }
                self.put(p.all(&r).cut(self.above(y)).bump(folds, id, c).group(40));
            }
            "crop" => {
                let mut p = self.neckline(self.cloth(mat::TOP, 0.008), 0.015);
                p = p.cut(self.armhole(1.0, 0.074)).cut(self.armhole(-1.0, 0.074));
                p = p.cut(Cut::Outside(e(self.k.neck + self.v(0.060, -0.012, 0.0), self.v(0.10, 0.090, 0.055), 0.0)));
                let y = c.y - 0.048 * s;
                self.put(p.cut(self.above(y)).bump(folds, id, c).group(40));
                self.put(self.cloth(mat::TOP2, 0.0115).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.016 * s, 0.010 * s).group(41));
            }
            "tee" | "longsleeve" | "hoodie" | "shirt" => {
                let tight = l.has("tight");
                let grow = if l.top == "hoodie" { 0.020 } else if l.top == "shirt" { 0.014 } else if tight { 0.0055 } else { 0.0095 };
                let folds = if l.has("panel") { Bump::Piping(0.050) } else if tight { Bump::None } else { folds };
                let mut p = self.throat(self.yoke(self.cloth(mat::TOP, grow), grow), 0.074);
                let y = self.waist() - if tight { 0.004 } else { 0.050 } * s;
                let mut r = vec![];
                if self.b.belly < 0.3 && !tight {
                    rucks(&mut r, self.pe(0.0, 0.0, 0.0), c, ((0.108 * self.b.waist + grow) * s, (0.112 + grow) * s), (0.10, 0.50), 3, (0.006 + grow * 0.3) * s, 7, 0);
                }
                p = p.all(&r);
                if l.top == "shirt" {
                    p = p.cut(Cut::Outside(e(self.ch(0.15, 0.03, 0.0), self.v(0.12, 0.24, 0.052), 0.0)));
                }
                self.put(p.cut(self.above(y)).bump(folds, id, c).group(40));
                let nc = self.k.neck + self.v(-0.006, 0.006, 0.0);
                if l.top == "hoodie" {
                    self.put(self.cloth(mat::TOP, grow + 0.008).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.004 * s, 0.045 * s).bump(Bump::Ribs(0.3, 120.0), id, c).group(41));
                    // The hood lies in a heap on the shoulders.
                    let h = Part::new(mat::TOP).add(Prim::new(Shape::Torus(0.086 * s, 0.036 * s), M3::rot_z(0.42), nc + self.v(-0.012, 0.006, 0.0), 0.0)).add(e(nc + self.v(-0.090, -0.020, 0.0), self.v(0.048, 0.060, 0.090), 0.030 * s));
                    self.put(h.bump(Bump::Folds(0.9, 16.0), id, nc).group(42).zone(zone::CHEST).cell(0.010 * s));
                    let pk = Part::new(mat::TOP).add(e(self.k.pelvis.lerp(c, 0.36) + self.v(0.090 * self.b.waist + grow, 0.0, 0.0), self.v(0.034, 0.070, 0.105), 0.0));
                    self.put(pk.group(43).cell(0.010 * s));
                    for sd in [1.0f32, -1.0] {
                        self.put(Part::new(mat::TOP2).add(cone(nc + self.v(0.082, -0.016, 0.030 * sd), nc + self.v(0.120, -0.120, 0.034 * sd), 0.0045 * s, 0.0055 * s, 0.0)).group(44).zone(zone::CHEST).cell(0.005 * s));
                    }
                } else if l.top == "shirt" {
                    for sd in [1.0f32, -1.0] {
                        let r = M3::rot_y(-0.5 * sd).mul(&M3::rot_z(0.5)).mul(&M3::rot_x(0.5 * sd));
                        self.put(Part::new(mat::TOP).add(block(nc + self.v(0.056, 0.010, 0.052 * sd), self.v(0.012, 0.042, 0.034), 0.008 * s, r, 0.0)).group(42).zone(zone::CHEST).cell(0.008 * s));
                    }
                } else if !l.has("turtle") && l.hat != "diver" {
                    self.put(Part::new(if l.has("stripes") { mat::TOP2 } else { mat::TOP }).add(Prim::new(Shape::Torus(0.064 * s * self.b.neck.max(0.8), 0.010 * s), M3::rot_z(-0.30), nc + self.v(0.006, 0.012, 0.0), 0.0)).zone(zone::CHEST).group(42).cell(0.007 * s));
                }
            }
            "mail" => self.mail(),
            _ => {}
        }
    }

    pub(super) fn outer(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        let kind = l.over.as_str();
        if kind == "gown" {
            // Poured on. Held up by nothing anybody can see.
            let c = self.k.chest;
            let bust = c.y + 0.052 * s;
            let dip = Cut::Outside(e(self.ch(0.150, 0.080, 0.0), self.v(0.075, 0.066, 0.026), 0.0));
            let p = self.cloth(mat::OVER, 0.0085).cut(self.above(self.pe(0.0, 0.020, 0.0).y)).cut(self.below(bust)).cut(dip);
            let axis = v3(self.k.pelvis.x, self.pe(0.0, 0.055, 0.0).y, 0.0);
            self.put(p.bump(Bump::Scales(s * 0.5), M3::ID, axis).group(44));
            self.put(self.cloth(mat::OVER2, 0.0115).slab(v3(0.0, bust, 0.0), v3(0.0, 1.0, 0.0), -0.007 * s, 0.006 * s).cut(Cut::Outside(e(self.ch(0.150, 0.080, 0.0), self.v(0.075, 0.066, 0.026), 0.0))).group(45).cell(0.007 * s));
            return;
        }
        if !matches!(kind, "vest" | "jacket" | "coat" | "cloak" | "robe" | "lifevest" | "plate") {
            return;
        }
        let id = M3::ID;
        let c = self.k.chest;
        if kind == "plate" {
            // Bolted boiler plate over a leather harness.
            // Beaten over one true barrel, not over a chest, so that the light runs
            // across it in one clean band.
            let (o, r) = (self.ch(-0.010, 0.006, 0.0), self.v(0.134 * b.chest, 0.236, 0.166 * b.chest));
            let barrel = move |g: f32| Part::new(mat::METAL).add(e(o, r + v3(g, g, g) * s, 0.0)).cell(0.0100 * s);
            let p = self.neckline(barrel(0.024), 0.030).cut(self.armhole(1.0, 0.070)).cut(self.armhole(-1.0, 0.070));
            self.put(p.cut(self.above(c.y - 0.080 * s)).group(44));
            // Hoops below it, each tucked under the one above and riveted flush.
            for (i, y) in [-0.100, -0.140, -0.180].iter().enumerate() {
                let q = barrel(0.0190 - 0.0035 * i as f32).slab(self.ch(0.0, *y, 0.0), v3(0.0, 1.0, 0.0), -0.018 * s, 0.022 * s);
                self.put(q.group(45 + (i as u8 & 1)));
            }
            for sd in [1.0f32, -1.0] {
                for (x, y, z) in [(0.128, 0.080, 0.105), (0.140, -0.030, 0.112), (0.146, 0.080, 0.030), (0.150, -0.030, 0.030)] {
                    let q = self.ch(x, y, z * sd * b.chest);
                    let g = r + v3(0.022, 0.022, 0.022) * s;
                    let at = v3(o.x + g.x * (1.0 - ((q.y - o.y) / g.y).powi(2) - ((q.z - o.z) / g.z).powi(2)).max(0.0).sqrt(), q.y, q.z);
                    self.put(Part::new(mat::LEATHER).add(e(at, self.v(0.010, 0.013, 0.013), 0.0)).group(47).cell(0.006 * s));
                }
            }
            return;
        }
        let puffy = kind == "lifevest";
        let grow = if puffy { 0.038 } else { 0.023 };
        let w = if puffy { 0.026 } else if kind == "robe" { 0.050 } else { 0.074 };
        let gap = Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0));
        // Open right up to the throat, or it would close in an arch there.
        let mouth = Cut::Outside(e(self.k.neck + self.v(0.100, -0.060, 0.0), self.v(0.120, 0.150, w * 0.86), 0.0));
        let hem = if kind == "coat" || kind == "robe" { -0.03 } else { 0.030 };
        let base = self.cloth(mat::OVER, grow);
        let base = if kind == "vest" || puffy || l.sleeve <= 0.0 { base } else { self.yoke(base, grow) };
        let mut p = self.throat(base, 0.078).cut(gap).cut(mouth);
        if kind == "vest" || puffy || l.sleeve <= 0.0 {
            p = p.cut(self.armhole(1.0, 0.058)).cut(self.armhole(-1.0, 0.058));
        }
        let pat = if puffy { Bump::Quilt(0.10) } else { Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()) };
        self.put(p.cut(self.above(self.pe(0.0, hem, 0.0).y)).bump(pat, id, c).group(44));
        if puffy {
            for y in [0.050, -0.080] {
                self.put(self.cloth(mat::LEATHER, grow + 0.004).slab(self.ch(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.013 * s, 0.013 * s).group(45));
                self.put(Part::new(mat::METAL).add(block(self.ch(0.150 * b.chest + grow + b.belly * 0.05, y, 0.0), self.v(0.012, 0.020, 0.030), 0.006 * s, id, 0.0)).group(46).cell(0.007 * s));
            }
            return;
        }
        // Faced edges down the opening.
        let edge = self.throat(self.cloth(mat::OVER2, grow + 0.0045), 0.076).cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0))).cut(mouth);
        let edge = edge.cut(Cut::Inside(e(self.ch(0.165, -0.13, 0.0), self.v(0.156, 0.45, w + 0.020), 0.0)));
        self.put(edge.cut(self.above(self.pe(0.0, hem + 0.01, 0.0).y)).group(45).cell(0.009 * s));
        if matches!(kind, "vest" | "jacket" | "cloak") {
            let h = self.cloth(mat::OVER2, grow + 0.006).cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0)));
            self.put(h.slab(self.pe(0.0, hem + 0.012, 0.0), v3(0.0, 1.0, 0.0), -0.022 * s, 0.026 * s).bump(Bump::Ribs(0.4, 150.0), id, c).group(46));
        }
        if kind == "vest" || l.sleeve <= 0.0 {
            for sd in [1.0f32, -1.0] {
                let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
                let r = 0.058f32;
                let o = a.a + self.v(0.0, 0.006, 0.050 * sd);
                let q = self.throat(self.cloth(mat::OVER2, grow + 0.005), 0.078).cut(self.armhole(sd, r)).cut(Cut::Inside(e(o, self.v(r * 1.95, r * 1.75, r * 1.22), 0.0)));
                self.put(q.group(47).cell(0.009 * s));
            }
        }
        // Collar: stiff boards standing round the neck, open in front.
        let nc = self.k.neck + self.v(-0.014, 0.020, 0.0);
        let nk = b.neck.max(0.9);
        let tall = if l.has("highcollar") { 0.058 } else if kind == "vest" { 0.026 } else if kind == "robe" { 0.030 } else { 0.044 };
        if kind == "robe" {
            // A soft shawl, rolled over at the nape and running into the lapels.
            let q = Part::new(mat::OVER2).group(49).cell(0.0085 * s).add(Prim::new(Shape::Torus(0.078 * s * nk, 0.021 * s), M3::rot_z(-0.34), nc + self.v(0.006, 0.022, 0.0), 0.0));
            self.put(q.cut(Cut::Plane(v3(1.0, 0.0, 0.0), nc.x + 0.040 * s)).zone(zone::CHEST));
        } else if l.has("fur") {
            // A ruff of pelt that stands off the shoulders in points.
            let mut q = Part::new(mat::OVER2).group(48).cell(0.0098 * s).bump(Bump::Hair(0.7, 60.0), M3::ID, nc);
            q.prims.push(Prim::new(Shape::Torus(0.086 * s * nk, 0.028 * s), M3::rot_z(-0.50), nc + self.v(-0.010, 0.046, 0.0), 0.0));
            for i in 0..19 {
                let a = 0.50 + (std::f32::consts::TAU - 1.0) * i as f32 / 18.0;
                let (sn, cs) = a.sin_cos();
                let far = [1.0f32, 0.62, 0.86, 0.55][i & 3];
                let d = v3(cs, 0.0, sn);
                let root = nc + d * (0.074 * nk * s) + self.v(-0.006, 0.048 - 0.046 * cs, 0.0);
                let tip = nc + d * ((0.116 + 0.066 * far) * s) + self.v(-0.006, 0.062 - 0.026 * far - 0.070 * cs, 0.0);
                blade(&mut q.prims, root, tip, (d * 0.6 + v3(0.0, 1.0, 0.0)).norm(), 0.028 * s, 0.016 * s, 0.005 * s);
            }
            self.put(q.cut(Cut::Outside(e(self.k.neck + self.v(0.150, -0.02, 0.0), self.v(0.130, 0.30, 0.030), 0.0))).zone(zone::CHEST));
        } else if kind != "vest" {
            let mut q = Part::new(mat::OVER2).group(48).cell(0.0070 * s);
            q.prims.push(block(nc + self.v(-0.080 * nk, tall * 0.55, 0.0), self.v(0.008, tall, 0.060 * nk), 0.005 * s, M3::rot_z(0.24), 0.0));
            for sd in [1.0f32, -1.0] {
                // One board a side, turned to wrap the throat, its corner sharp.
                let f = M3::rot_y(0.20 * sd).mul(&M3::rot_x(0.40 * sd)).mul(&M3::rot_z(-0.10));
                q.prims.push(block(nc + self.v(-0.022, tall * 0.50, 0.084 * nk * sd), self.v(0.072, tall, 0.0075), 0.005 * s, f, 0.010 * s));
            }
            self.put(q.zone(zone::CHEST));
        }
        for sd in [1.0f32, -1.0] {
            // Lapels: a second layer of the coat trimmed to a long triangle.
            let low = if kind == "vest" { -0.02 } else { -0.17 };
            let (p1, p2) = (self.ch(0.0, 0.150, 0.132 * sd), self.ch(0.0, low, 0.046 * sd));
            let n = v3(0.0, -(p2.z - p1.z) * sd, (p2.y - p1.y) * sd * sd).norm() * -1.0;
            let n = v3(0.0, n.y, n.z.abs() * sd);
            let notch = self.ch(0.0, 0.118, 0.122 * sd);
            let nn = v3(0.0, 0.86, 0.50 * sd).norm();
            let q = self.throat(self.cloth(mat::OVER2, grow + 0.011), 0.074)
                .cut(Cut::Plane(n, p1.dot(n)))
                .cut(Cut::Plane(nn, notch.dot(nn)))
                .cut(Cut::Outside(e(self.ch(0.165, -0.13, 0.0), self.v(0.14, 0.42, w), 0.0)))
                .cut(mouth)
                .cut(Cut::Plane(v3(0.0, 0.0, -sd), -(self.k.chest.z + 0.010 * s * sd) * sd))
                .cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(self.k.chest.x + 0.02 * s)));
            self.put(q.zone(zone::CHEST).group(49).cell(0.0080 * s));
            if kind == "robe" || kind == "coat" {
                continue;
            }
            // Pocket flaps.
            let (px, py, pz) = if kind == "vest" { (0.118, -0.050, 0.092) } else { (0.100, -0.150, 0.100) };
            self.put(Part::new(mat::OVER).add(block(self.ch(px * b.chest + grow, py, pz * sd * b.chest), self.v(0.012, 0.017, 0.040), 0.006 * s, M3::rot_y(-0.55 * sd), 0.0)).group(50).cell(0.008 * s));
        }
        if l.has("badge") {
            self.put(Part::new(mat::METAL).add(e(self.ch(0.128 * b.chest + grow, 0.060, -0.075), self.v(0.010, 0.020, 0.018), 0.0)).zone(zone::CHEST).group(51).cell(0.006 * s));
        }
        if l.has("epaulets") {
            for (i, a) in [&self.k.arm_r, &self.k.arm_l].into_iter().enumerate() {
                let sd = 1.0 - 2.0 * i as f32;
                // On top of the sleeve, however thick the arm in it.
                let (w, tip) = (b.arms.max(0.9) * 1.22, M3::rot_x(0.30 * sd));
                let c = a.a + self.v(0.0, 0.070 * w + if l.sleeve > 0.0 { 0.032 } else { 0.014 }, 0.010 * w * sd);
                let board = Part::new(mat::ACCENT).add(er(c + tip.apply(self.v(0.0, 0.0, 0.012 * w * sd)), self.v(0.064 * w, 0.017, 0.070 * w), tip, 0.0)).add(Prim::new(Shape::Cyl(0.007 * s, 0.040 * w * s, 0.004 * s), tip, c + tip.apply(self.v(0.0, 0.010, 0.020 * w * sd)), 0.004 * s));
                let mut v = vec![board.zone(zone::PAD + i as u8).group(52).cell(0.008 * s)];
                let mut fr = Part::new(mat::ACCENT).group(53).cell(0.0092 * s);
                for j in 0..9 {
                    let t = (j as f32 - 4.0) * 0.42;
                    let p = c + tip.apply(self.v(0.060 * w * t.sin(), -0.004, (0.012 + 0.066 * t.cos()) * w * sd));
                    fr.prims.push(cone(p, p + self.v(0.010 * t.sin(), -0.066 - 0.010 * (j & 1) as f32, 0.020 * t.cos() * sd), 0.0175 * s, 0.0125 * s, 0.0));
                }
                v.push(fr.zone(zone::PAD + i as u8));
                self.out.extend(v);
            }
        }
    }
}
