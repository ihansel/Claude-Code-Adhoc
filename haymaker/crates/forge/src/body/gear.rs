//! What is carried or strapped on: belts, pads, pouches, and stranger things.

use super::*;

impl Tailor<'_> {
    pub(super) fn gear(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        let y = self.waist();
        let up = v3(0.0, 1.0, 0.0);
        // Armour of one's own: `:chest` or `:hips`, then parts in the words of props.rs.
        for (i, w) in l.gear.iter().filter_map(|w| w.strip_prefix(':')?.split_once(' ')).flat_map(|(at, w)| w.split(';').map(move |p| (at, p))).enumerate() {
            let (o, z) = if w.0 == "hips" { (self.k.pelvis, zone::HIPS) } else { (self.k.chest, zone::CHEST) };
            if let Some(p) = crate::props::written(w.1, &mat::NAMES, o, s) {
                self.put(p.zone(z).group(200 + i as u8 % 40).cell(0.0090 * s));
            }
        }
        if l.has("suspenders") {
            for sd in [1.0f32, -1.0] {
                // Thin and finely cut: a thick strap shows every step of its side.
                let p = self.cloth(mat::LEATHER, 0.0105).slab(self.ch(0.0, 0.0, 0.088 * b.chest * sd), v3(0.0, 0.0, 1.0), -0.018 * s, 0.018 * s);
                self.put(p.cut(self.above(y)).cut(self.below(self.k.neck.y + 0.03 * s)).group(80).cell(0.0066 * s));
                self.put(Part::new(mat::METAL).add(block(v3((0.110 * b.waist + 0.024 + 0.05 * b.belly) * s, y + 0.020 * s, 0.084 * b.chest * sd * s), self.v(0.008, 0.016, 0.020), 0.005 * s, M3::ID, 0.0)).group(81).cell(0.006 * s));
            }
        }
        if l.has("apron") {
            let p = self.cloth(mat::LEATHER, 0.018).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(self.k.chest.x + 0.015 * s)));
            let p = p.cut(self.below(self.ch(0.0, 0.085, 0.0).y)).slab(self.k.chest, v3(0.0, 0.0, 1.0), -0.132 * bib(b) * s, 0.132 * bib(b) * s);
            self.put(p.bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()), M3::ID, self.k.chest).group(82));
            for sd in [1.0f32, -1.0] {
                self.put(self.cloth(mat::BELT, 0.0150).slab(self.ch(0.0, 0.0, 0.112 * bib(b) * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, 0.070, 0.0).y)).group(83).cell(0.009 * s));
            }
        }
        let strap = |t: &Self, m: u8, grow: f32, wd: f32, sd: f32| {
            let ax = v3(0.0, -0.78, 0.62 * sd).norm();
            t.cloth(m, grow).slab(t.ch(0.0, 0.020, 0.0), ax, -wd * s, wd * s).cut(t.above(y - 0.03 * s)).cell(0.009 * s)
        };
        if l.has("satchel") {
            let c = self.pe(-0.060, -0.060, 0.190 * b.hips);
            self.put(Part::new(mat::LEATHER).add(block(c, self.v(0.105, 0.080, 0.036), 0.022 * s, M3::ID, 0.0)).zone(zone::HIPS).group(84).cell(0.010 * s));
            self.put(Part::new(mat::ACCENT).add(block(c + self.v(0.0, 0.034, 0.004), self.v(0.109, 0.046, 0.040), 0.018 * s, M3::ID, 0.0)).zone(zone::HIPS).group(85).cell(0.010 * s));
            for x in [-0.050, 0.050] {
                self.put(Part::new(mat::BELT).add(block(c + self.v(x, -0.004, 0.042), self.v(0.010, 0.040, 0.006), 0.004 * s, M3::ID, 0.0)).zone(zone::HIPS).group(86).cell(0.006 * s));
                self.put(Part::new(mat::METAL).add(block(c + self.v(x, -0.026, 0.048), self.v(0.013, 0.010, 0.005), 0.003 * s, M3::ID, 0.0)).zone(zone::HIPS).group(87).cell(0.0055 * s));
            }
            let p = strap(self, mat::LEATHER, 0.0160, 0.016, 1.0);
            self.put(p.group(86));
        }
        if l.has("headlamp") {
            // The lamp off the front of a tram, in a harness, on the breastbone.
            for sd in [1.0f32, -1.0] {
                let p = strap(self, mat::BELT, 0.0150, 0.015, sd);
                self.put(p.group(86));
            }
            let at = self.onto(self.ch(0.45, 0.016, 0.0), v3(-1.0, 0.0, 0.0), 0.010);
            let f = M3::rot_z(-1.5708);
            self.put(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.026 * s, 0.074 * s, 0.010 * s), f, at + self.v(0.008, 0.0, 0.0), 0.0)).add(Prim::new(Shape::Torus(0.066 * s, 0.013 * s), f, at + self.v(0.034, 0.0, 0.0), 0.004 * s)).zone(zone::CHEST).group(130).cell(0.0076 * s));
            self.put(Part::new(mat::GLOW).add(er(at + self.v(0.030, 0.0, 0.0), self.v(0.022, 0.058, 0.058), M3::ID, 0.0)).zone(zone::CHEST).group(131).cell(0.0072 * s));
        }
        if l.has("jaws") {
            // The jaws of the biggest shark she ever landed: the upper stands
            // up behind her head, the lower lies on her chest, and she looks out.
            let c = self.k.neck + self.v(-0.020, 0.052, 0.0);
            let at = |a: f32, out: f32| c + self.v(a.cos() * (0.166 + out) - 0.022, 0.004 - 0.112 * a.cos(), a.sin() * (0.192 + out));
            let mut bone = Part::new(mat::LEATHER).group(132).cell(0.0092 * s);
            let mut fangs = Part::new(mat::SOLE).group(133).cell(0.0070 * s);
            let n = 16;
            for i in 0..n {
                let a = |i: usize| i as f32 / n as f32 * std::f32::consts::TAU;
                let r = |i: usize| (0.0225 - 0.0060 * a(i).cos()) * s;
                bone.prims.push(cone(at(a(i), 0.0), at(a(i + 1), 0.0), r(i), r(i + 1), 0.004 * s));
                let m = a(i) + 0.5 * std::f32::consts::TAU / n as f32;
                // A crown of them behind the head, and a row under the chin.
                let long = 0.092 - 0.020 * m.cos();
                let d = v3(m.cos() * 0.42 - 0.10, 1.0, m.sin() * 0.46).norm();
                let p = at(m, 0.0) + d * (0.008 * s);
                fangs.prims.push(cone(p, p + d * (long * s), (0.0250 - 0.0035 * m.cos()) * s, 0.0010 * s, 0.0));
            }
            self.put(bone.zone(zone::CHEST));
            self.put(fangs.zone(zone::CHEST));
        }
        if l.has("bandolier") {
            let p = strap(self, mat::LEATHER, 0.0260, 0.022, -1.0);
            self.put(p.group(86));
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let z = mix(-0.085, 0.085, t);
                let c = self.ch(0.128 * b.chest + 0.020 - z.abs() * 0.30, 0.020 + z * 0.80, -z);
                self.put(Part::new(mat::METAL).add(cone(c - self.v(0.0, 0.020, 0.0), c + self.v(0.0, 0.020, 0.0), 0.0095 * s, 0.0080 * s, 0.0)).group(87).cell(0.006 * s));
            }
        }
        if l.has("lifering") {
            // Hung on the near shoulder with the arm through it, so that whoever
            // looks on sees the whole round of it.
            let up = v3(0.0, 0.98, -0.20).norm();
            let (fw, ax) = (v3(1.0, 0.0, 0.0), v3(1.0, 0.0, 0.0).cross(up).norm());
            let (r, th) = (0.212 * s, 0.047 * s);
            let c = self.ch(0.012, -0.052, 0.150 * b.shoulders.min(1.3));
            let dir = |a: f32| fw * a.cos() + up * a.sin();
            let run = |a: f32| up * a.cos() - fw * a.sin();
            for q in 0..8 {
                let band = q % 2 == 1;
                let mid = q as f32 * std::f32::consts::FRAC_PI_4 + 0.30;
                let half = if band { 0.20 } else { 0.60 };
                let (m, g, th) = if band { (mat::OVER2, 87, th + 0.0035 * s) } else { (mat::OVER, 86, th) };
                let (lo, hi) = (run(mid - half) * -1.0, run(mid + half));
                let p = Part::new(m).add(ring(c, ax, r, th, 0.0)).cut(Cut::Plane(lo, c.dot(lo))).cut(Cut::Plane(hi, c.dot(hi))).cut(Cut::Plane(dir(mid) * -1.0, -c.dot(dir(mid))));
                self.put(p.zone(zone::CHEST).group(g).cell(0.0105 * s));
            }
            // The line round it, made fast at every band.
            let mut p = Part::new(mat::WOOD).group(88).cell(0.0072 * s);
            let out = |i: usize| {
                let a = i as f32 * std::f32::consts::TAU / 32.0;
                c + dir(a) * (r + th + (0.004 + 0.022 * ((a - 0.30 - std::f32::consts::FRAC_PI_4) * 2.0).sin().abs()) * s)
            };
            for i in 0..32 {
                p.prims.push(cone(out(i), out(i + 1), 0.0072 * s, 0.0072 * s, 0.0));
            }
            self.put(p.zone(zone::CHEST));
        }
        if l.has("knives") {
            // Four of them, handles up, across the chest.
            let ax = v3(0.0, -0.78, -0.62).norm();
            let p = strap(self, mat::LEATHER, 0.0260, 0.024, -1.0);
            self.put(p.group(86));
            let (mut grip, mut steel) = (Part::new(mat::SOLE).group(87).cell(0.0070 * s), Part::new(mat::METAL).group(88).cell(0.0066 * s));
            for i in 0..4 {
                let z = mix(-0.090, 0.070, i as f32 / 3.0);
                let y = 0.020 + z * 0.795;
                let at = self.onto(self.ch(0.4, y, -z), v3(-1.0, 0.0, 0.0), 0.034);
                let up = (v3(0.10, 0.0, 0.0) - ax).norm();
                grip.prims.push(cone(at + up * (0.022 * s), at + up * (0.074 * s), 0.0115 * s, 0.0140 * s, 0.0));
                steel.prims.push(er(at + up * (0.020 * s), self.v(0.010, 0.006, 0.020), M3::along(up, v3(1.0, 0.0, 0.0)), 0.0));
                steel.prims.push(er(at - up * (0.030 * s), self.v(0.007, 0.052, 0.015), M3::along(up, v3(1.0, 0.0, 0.0)), 0.002 * s));
            }
            self.put(grip.zone(zone::CHEST));
            self.put(steel.zone(zone::CHEST));
        }
        if l.has("rope") {
            for (i, g) in [0.020, 0.030].iter().enumerate() {
                let ax = v3(0.0, -0.78, 0.62).norm();
                let p = self.cloth(mat::ACCENT, *g).slab(self.ch(0.0, 0.010 - 0.030 * i as f32, 0.0), ax, -0.015 * s, 0.015 * s);
                self.put(p.bump(Bump::Wrap(0.020), M3::along(ax, v3(1.0, 0.0, 0.0)), self.k.chest).group(88).cell(0.009 * s));
            }
        }
        if l.has("chain") {
            let nc = self.k.neck + self.v(0.034, -0.040, 0.0);
            let rot = M3::rot_z(-0.80);
            let mut p = Part::new(mat::METAL).group(89).cell(0.0058 * s);
            for i in 0..26 {
                let (t, c) = (i as f32 / 26.0 * std::f32::consts::TAU).sin_cos();
                p.prims.push(er(nc + rot.apply(self.v(0.096 * c, 0.0, 0.096 * t)), self.v(0.0095, 0.0095, 0.0095), M3::ID, 0.003 * s));
            }
            self.put(p.zone(zone::CHEST));
            self.put(Part::new(mat::METAL).add(e(nc + rot.apply(self.v(0.100, 0.014, 0.0)), self.v(0.012, 0.022, 0.020), 0.0)).zone(zone::CHEST).group(90).cell(0.006 * s));
        }
        if l.has("tank") {
            for sd in [1.0f32, -1.0] {
                self.put(Part::new(mat::METAL).add(cone(self.ch(-0.205, -0.170, 0.066 * sd), self.ch(-0.195, 0.190, 0.066 * sd), 0.062 * s, 0.062 * s, 0.0)).zone(zone::CHEST).group(91).cell(0.010 * s));
                self.put(Part::new(mat::BELT).add(cone(self.ch(-0.195, 0.245, 0.066 * sd), self.ch(-0.195, 0.285, 0.066 * sd), 0.018 * s, 0.026 * s, 0.0)).zone(zone::CHEST).group(92).cell(0.007 * s));
                let p = self.cloth(mat::LEATHER, 0.024).slab(self.ch(0.0, 0.0, 0.092 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(y + 0.04 * s)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
            for y in [-0.090, 0.110] {
                self.put(Part::new(mat::ACCENT).add(block(self.ch(-0.200, y, 0.0), self.v(0.069, 0.022, 0.137), 0.010 * s, M3::ID, 0.0)).zone(zone::CHEST).group(94).cell(0.009 * s));
            }
        }
        if l.has("horns") {
            // The harbour tannoy, mast and all, on a harness: two loudspeakers
            // that stand clear of the head.
            let (foot, top) = (self.ch(-0.165, -0.150, 0.0), self.ch(-0.240, 0.625, 0.0));
            self.put(Part::new(mat::METAL).add(cone(foot, top, 0.017 * s, 0.015 * s, 0.0)).zone(self.mast).group(94).cell(0.0120 * s));
            self.put(Part::new(mat::OVER2).add(block(self.ch(-0.172, -0.010, 0.0), self.v(0.034, 0.090, 0.070), 0.010 * s, M3::rot_z(0.19), 0.0)).zone(zone::CHEST).group(92).cell(0.0180 * s));
            for sd in [1.0f32, -1.0] {
                let d = v3(0.42, 0.16, 0.89 * sd).norm();
                let on = |t: f32| top + d * (t * s);
                let rot = M3::along(d, v3(0.0, 1.0, 0.0));
                // The bell is solid; a painted disc and a plug make the mouth.
                let bell = Part::new(mat::OVER).add(cone(on(0.020), on(0.120), 0.036 * s, 0.040 * s, 0.0)).add(cone(on(0.110), on(0.250), 0.036 * s, 0.092 * s, 0.030 * s)).add(Prim::new(Shape::Cyl(0.018 * s, 0.128 * s, 0.008 * s), rot, on(0.240), 0.034 * s));
                self.put(bell.cut(Cut::Plane(d, on(0.256).dot(d))).zone(self.mast).group(91).cell(0.0138 * s));
                self.put(Part::new(mat::OVER2).add(Prim::new(Shape::Cyl(0.008 * s, 0.104 * s, 0.003 * s), rot, on(0.256), 0.0)).zone(self.mast).group(93).cell(0.0130 * s));
                self.put(Part::new(mat::OVER).add(cone(on(0.254), on(0.276), 0.036 * s, 0.020 * s, 0.0)).zone(self.mast).group(97).cell(0.0110 * s));
                let p = self.cloth(mat::BELT, 0.013).slab(self.ch(0.0, 0.0, 0.078 * sd), v3(0.0, 0.0, 1.0), -0.014 * s, 0.014 * s).cut(self.above(self.ch(0.0, -0.10, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(95).cell(0.0145 * s));
            }
        }
        if l.has("loot") {
            // Everything that was not nailed down, in a sack half his size.
            let bag = |c: V3, r: V3, rot: f32, k: f32| er(self.ch(c.x, c.y, c.z), r * s, M3::rot_z(rot), k * s);
            let mut q = Part::new(mat::LEATHER).group(91).cell(0.0175 * s);
            q.prims.extend([
                bag(v3(-0.235, -0.020, 0.010), v3(0.150, 0.190, 0.178), 0.20, 0.0),
                bag(v3(-0.270, -0.120, -0.050), v3(0.120, 0.110, 0.130), 0.0, 0.050),
                bag(v3(-0.300, 0.030, 0.080), v3(0.080, 0.080, 0.080), 0.0, 0.030),
                bag(v3(-0.200, 0.150, 0.0), v3(0.090, 0.080, 0.100), 0.30, 0.060),
                bag(v3(-0.215, 0.255, 0.0), v3(0.085, 0.034, 0.100), 0.10, 0.018),
            ]);
            self.put(q.bump(Bump::Folds(1.0, 9.0), M3::ID, self.ch(-0.2, 0.0, 0.0)).zone(zone::CHEST));
            self.put(Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(0.066 * s, 0.013 * s), M3::rot_z(0.24), self.ch(-0.206, 0.218, 0.0), 0.0)).group(92).zone(zone::CHEST).cell(0.0110 * s));
            // A ship's horn, somebody's umbrella, and a frying pan on a string.
            let (a, b) = (self.ch(-0.210, 0.200, 0.040), self.ch(-0.330, 0.430, 0.100));
            let d = (b - a).norm();
            self.put(Part::new(mat::METAL).add(cone(a, b, 0.013 * s, 0.024 * s, 0.0)).add(cone(b - d * (0.030 * s), b + d * (0.050 * s), 0.020 * s, 0.072 * s, 0.010 * s)).cut(Cut::Plane(d, b.dot(d) + 0.070 * s)).group(94).zone(zone::CHEST).cell(0.0125 * s));
            self.put(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.003 * s, 0.066 * s, 0.002 * s), M3::along(d, v3(1.0, 0.0, 0.0)), b + d * (0.070 * s), 0.0)).group(95).zone(zone::CHEST).cell(0.0125 * s));
            let (a, b) = (self.ch(-0.220, 0.180, -0.050), self.ch(-0.160, 0.500, -0.110));
            let d = (b - a).norm();
            self.put(Part::new(mat::TOP2).add(cone(a, b - d * (0.060 * s), 0.034 * s, 0.012 * s, 0.0)).group(97).zone(zone::CHEST).cell(0.0125 * s));
            let hook = Part::new(mat::WOOD).add(cone(b - d * (0.080 * s), b, 0.0085 * s, 0.0085 * s, 0.0)).add(Prim::new(Shape::Torus(0.026 * s, 0.0085 * s), M3::rot_x(1.5708), b + self.v(-0.026, 0.0, 0.0), 0.002 * s)).cut(Cut::Outside(block(b + self.v(-0.040, -0.040, 0.0), self.v(0.030, 0.040, 0.030), 0.001, M3::ID, 0.0)));
            self.put(hook.group(98).zone(zone::CHEST).cell(0.0092 * s));
            let c = self.ch(-0.250, -0.100, 0.205);
            let f = M3::rot_x(1.40).mul(&M3::rot_z(0.10));
            self.put(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.013 * s, 0.080 * s, 0.006 * s), f, c, 0.0)).add(cone(c + self.v(0.010, 0.070, 0.0), c + self.v(0.040, 0.205, -0.020), 0.0100 * s, 0.0115 * s, 0.004 * s)).group(99).zone(zone::CHEST).cell(0.0115 * s));
            for sd in [1.0f32, -1.0] {
                let p = self.cloth(mat::BELT, 0.027).slab(self.ch(0.0, 0.0, 0.095 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, -0.08, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
        }
        if l.has("backpack") {
            self.put(Part::new(mat::LEATHER).add(block(self.ch(-0.190, 0.000, 0.0), self.v(0.075, 0.165, 0.120), 0.040 * s, M3::ID, 0.0)).zone(zone::CHEST).bump(Bump::Folds(0.7, 12.0), M3::ID, self.k.chest).group(91).cell(0.012 * s));
            self.put(Part::new(mat::ACCENT).add(cone(self.ch(-0.185, 0.185, -0.130), self.ch(-0.185, 0.185, 0.130), 0.044 * s, 0.044 * s, 0.0)).zone(zone::CHEST).group(92).cell(0.010 * s));
            for sd in [1.0f32, -1.0] {
                let p = self.cloth(mat::BELT, 0.027).slab(self.ch(0.0, 0.0, 0.095 * sd), v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(self.ch(0.0, -0.08, 0.0).y)).cut(self.below(self.k.neck.y + 0.02 * s));
                self.put(p.group(93).cell(0.009 * s));
            }
        }
        if l.has("scarf") {
            // Wound three times, each turn lying its own way over the last,
            // and one end thrown down the front.
            let nc = self.k.neck + self.v(-0.004, 0.018, 0.0);
            for (i, (r, q, tilt, roll, y)) in [(0.070, 0.0165, -0.06, 0.10, 0.030), (0.080, 0.0185, -0.36, -0.12, 0.004), (0.088, 0.0170, -0.62, 0.10, -0.026)].into_iter().enumerate() {
                let m = M3::rot_x(roll).mul(&M3::rot_z(tilt));
                let mut p = Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(r * s, q * s), m, nc + up * (y * s), 0.0));
                p.prims.push(Prim::new(Shape::Torus((r + 0.002) * s, q * 0.72 * s), m, nc + up * ((y - 0.017) * s), 0.010 * s));
                self.put(p.zone(zone::CHEST).group([95, 122, 95][i]).cell(0.0080 * s));
            }
            let kn = nc + self.v(0.074, -0.052, 0.052);
            self.put(Part::new(mat::ACCENT).add(er(kn, self.v(0.022, 0.026, 0.025), M3::rot_z(0.3), 0.0)).zone(zone::CHEST).group(123).cell(0.0070 * s));
            let mut q = Part::new(mat::ACCENT).group(124).cell(0.0075 * s);
            blade(&mut q.prims, kn, kn + self.v(0.034, -0.150, 0.026), v3(1.0, 0.2, 0.55).norm(), 0.034 * s, 0.0075 * s, 0.008 * s);
            blade(&mut q.prims, kn, kn + self.v(0.020, -0.105, 0.052), v3(1.0, 0.2, 0.75).norm(), 0.024 * s, 0.0075 * s, 0.004 * s);
            self.put(q.zone(zone::CHEST));
        }
        if l.has("sash") {
            self.put(self.cloth(mat::ACCENT, 0.026).slab(v3(0.0, y - 0.004 * s, 0.0), v3(0.06, 1.0, 0.10).norm(), -0.034 * s, 0.032 * s).zone(zone::HIPS).group(96).cell(0.010 * s));
            self.put(Part::new(mat::ACCENT).add(e(self.pe(0.105 + 0.03 * b.belly, 0.045, 0.080), self.v(0.032, 0.034, 0.034), 0.0)).zone(zone::HIPS).group(97).cell(0.009 * s));
        }
        if l.has("hook") {
            let c = self.pe(0.020, -0.030, -0.170);
            self.put(Part::new(mat::METAL).add(cone(c + self.v(0.0, 0.07, 0.0), c, 0.010 * s, 0.010 * s, 0.0)).add(Prim::new(Shape::Torus(0.034 * s, 0.010 * s), M3::rot_x(1.5708), c - self.v(-0.034, 0.010, 0.0), 0.006 * s)).zone(zone::HIPS).group(98).cell(0.007 * s));
        }
    }
}
