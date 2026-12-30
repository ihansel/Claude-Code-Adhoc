//! Hats. Each is an arm of one `match`; those of steel are in `armour`.

use super::*;

impl Tailor<'_> {
    /// One hat for each name in `Look::hat`, and what is stuck in it or in the hair.
    pub(super) fn hat(&mut self) -> Vec<Part> {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        let id = M3::ID;
        let cap = |g: f32| Prim { grow: g * s, ..e(h(-0.016, 0.040, 0.0), r(0.095, 0.099, 0.084), 0.0) };
        let cr = b.crown;
        let mut add: Vec<Part> = vec![];
        let dome = |x: f32, y: f32, z: f32| e(h(-0.016, 0.044 + 0.030 * (cr - 1.0), 0.0), r(x, y + 0.070 * (cr - 1.0), z), 0.0);
        let hat = |m: u8| Part::new(m).group(115).cell(0.0070 * s);
        match l.hat.as_str() {
            // One that is written out in the fighter's own file, in the words of props.rs.
            w if w.starts_with(':') => add.extend(w[1..].split(';').enumerate().filter_map(|(i, p)| Some(crate::props::written(p, &mat::NAMES, o, s)?.group(150 + i as u8 % 40).cell(0.0070 * s)))),
            "beanie" => {
                // Pulled down to the brows, and standing up behind where the wool
                // has nothing in it.
                let ax = v3(0.20, 1.0, 0.0).norm();
                let c = h(0.0, 0.066, 0.0);
                let q = hat(mat::HAT).add(dome(0.112, 0.112, 0.095)).add(er(h(-0.058, 0.136 + 0.030 * (cr - 1.0), 0.0), r(0.066, 0.050, 0.062), M3::rot_z(0.4), 0.040 * s)).add(er(h(-0.136, 0.132 + 0.030 * (cr - 1.0), 0.0), r(0.050, 0.033, 0.042), M3::rot_z(0.45), 0.026 * s));
                add.push(q.cut(Cut::Plane(-ax, -c.dot(ax))).bump(Bump::Ribs(0.7, 115.0), M3::ID, o));
                let q = hat(mat::HAT).add(dome(0.123, 0.123, 0.105)).slab(c, ax, -0.020 * s, 0.024 * s);
                add.push(q.bump(Bump::Ribs(0.9, 115.0), M3::ID, o).group(116));
            }
            "cap" => {
                let c = h(0.0, 0.056, 0.0);
                add.push(hat(mat::HAT).add(dome(0.113, 0.108, 0.096)).cut(self.above(c.y)));
                add.push(hat(mat::ACCENT).add(er(h(0.106, 0.062, 0.0), r(0.074, 0.0090, 0.070), M3::rot_z(-0.14), 0.0)).group(116));
                add.push(hat(mat::ACCENT).add(e(h(-0.016, 0.153, 0.0), r(0.010, 0.006, 0.010), 0.0)).group(117));
            }
            "hankie" => {
                // Knotted at the four corners: the whole of his seaside.
                let ax = v3(0.16, 1.0, 0.0).norm();
                let y = 0.062 + 0.020 * (cr - 1.0);
                let skull = e(h(-0.016, 0.036 + 0.050 * (cr - 1.0), 0.0), r(0.088, 0.094 + 0.050 * (cr - 1.0), 0.076), 0.0);
                let brow = block(h(0.040, 0.056 + 0.030 * (cr - 1.0), 0.0), r(0.030, 0.036 + 0.030 * (cr - 1.0), 0.047), 0.022 * s, M3::rot_z(0.20), 0.026 * s);
                let mut q = hat(mat::HAT).add(Prim { grow: 0.0125 * s, ..skull }).add(Prim { grow: 0.0110 * s, ..brow }).cut(Cut::Plane(-ax, -h(0.0, y, 0.0).dot(ax)));
                q = q.bump(Bump::Folds(1.0, 20.0), id, o);
                for (x, z) in [(0.050f32, 0.058f32), (0.050, -0.058), (-0.084, 0.060), (-0.084, -0.060)] {
                    let p = h(x, y + 0.010 - 0.16 * x, z);
                    let d = v3(if x > 0.0 { 0.7 } else { -0.8 }, 0.0, if z > 0.0 { 0.7 } else { -0.7 }).norm();
                    q.prims.push(e(p + d * (0.007 * s), r(0.0145, 0.0140, 0.0145), 0.014 * s));
                    let side = d.cross(v3(0.0, 1.0, 0.0)).norm();
                    for (u, w, l) in [(0.62f32, 0.62f32, 0.046f32), (-0.10, -0.80, 0.042)] {
                        blade(&mut q.prims, p + d * (0.010 * s), p + (d + v3(0.0, u, 0.0) + side * w).norm() * (l * s), side, 0.0140 * s, 0.0075 * s, 0.007 * s);
                    }
                }
                add.push(q.cell(0.0058 * s));
            }
            "topper" => {
                // A top hat that has been sat on, more than once.
                let kink = [(0.092f32, 0.040f32, 0.090f32, 0.10f32, -0.012f32), (0.158, 0.036, 0.094, -0.20, -0.020), (0.222, 0.040, 0.102, 0.12, -0.044)];
                let mut q = hat(mat::HAT).cell(0.0100 * s);
                for (y, hh, w, t, x) in kink {
                    q.prims.push(Prim::new(Shape::Cyl(hh * s, w * s, 0.012 * s), M3::rot_z(t), h(x, y, 0.0), 0.010 * s));
                }
                // Somebody put a foot in it.
                q.cuts.push(Cut::Carve(e(h(0.030, 0.262, 0.030), r(0.060, 0.034, 0.060), 0.0), 0.020 * s));
                add.push(q);
                let t = M3::rot_z(0.10);
                let brim = er(h(-0.012, 0.058, 0.0), r(0.176, 0.0130, 0.158), t, 0.0);
                let curl = |sd: f32| er(h(-0.012, 0.070, 0.142 * sd), r(0.120, 0.012, 0.030), t.mul(&M3::rot_x(-0.7 * sd)), 0.012 * s);
                add.push(hat(mat::HAT).add(brim).add(curl(1.0)).add(curl(-1.0)).cut(Cut::Outside(e(h(-0.010, -0.050, 0.0), r(0.090, 0.200, 0.078), 0.0))).group(116));
                let ax = v3(-0.10, 0.995, 0.0);
                add.push(hat(mat::ACCENT).add(Prim::new(Shape::Cyl(0.017 * s, 0.0955 * s, 0.004 * s), M3::rot_z(0.10), h(-0.012, 0.082, 0.0) + ax * (0.004 * s), 0.0)).group(117));
            }
            "welder" => {
                // Two plates that meet in a keel, a slit to look out of, and
                // whatever he felt like painting on them that day.
                let c = h(0.0, 0.052, 0.0);
                add.push(hat(mat::LEATHER).add(dome(0.114, 0.110, 0.098)).cut(self.above(c.y - 0.030 * s)).cell(0.0080 * s));
                let mut q = hat(mat::HAT).group(116).cell(0.0062 * s);
                let (mut frame, mut glass) = (hat(mat::METAL).group(118).cell(0.0056 * s), hat(mat::GLOW).group(119).cell(0.0056 * s));
                for sd in [1.0f32, -1.0] {
                    let f = M3::rot_y(-0.52 * sd);
                    let m = h(0.108, -0.022, 0.050 * sd);
                    q.prims.push(block(m, r(0.0085, 0.122, 0.060), 0.006 * s, f, 0.002 * s));
                    q.prims.push(block(h(0.036, -0.012, 0.099 * sd), r(0.056, 0.104, 0.0085), 0.006 * s, M3::rot_y(-0.06 * sd), 0.010 * s));
                    let at = |out: f32, y: f32, z: f32| m + f.apply(r(out, y, z * sd));
                    frame.prims.push(block(at(0.006, 0.042, -0.002), r(0.0085, 0.0270, 0.0500), 0.005 * s, f, 0.002 * s));
                    glass.prims.push(block(at(0.0125, 0.042, -0.002), r(0.0050, 0.0150, 0.0400), 0.003 * s, f, 0.001 * s));
                    add.push(hat(mat::METAL).add(Prim::new(Shape::Cyl(0.012 * s, 0.026 * s, 0.005 * s), M3::rot_x(1.5708), h(-0.012, 0.040, 0.106 * sd), 0.0)).group(117));
                }
                // The lid slopes back over the brow; the jaw is cut to a wedge.
                q.prims.push(block(h(0.066, 0.098, 0.0), r(0.066, 0.0085, 0.086), 0.006 * s, M3::rot_z(-0.34), 0.012 * s));
                for sd in [1.0f32, -1.0] {
                    let n = v3(0.0, -0.80, 0.60 * sd);
                    q = q.cut(Cut::Plane(n, h(0.0, -0.140, 0.026 * sd).dot(n)));
                }
                let n = v3(-0.42, -0.90, 0.0).norm();
                add.push(q.cut(Cut::Plane(n, h(-0.012, -0.070, 0.0).dot(n))).bump(Bump::Maw(s * 0.5), id, o));
                add.push(frame);
                add.push(glass);
            }
            "bandana" => {
                add.push(hat(mat::ACCENT).add(cap(0.012)).slab(h(0.0, 0.060, 0.0), v3(-0.12, 1.0, 0.0).norm(), -0.018 * s, 0.018 * s).bump(Bump::Folds(0.8, 24.0), id, o));
                add.push(hat(mat::ACCENT).add(e(h(-0.118, 0.040, 0.0), r(0.018, 0.020, 0.018), 0.0)).group(116));
            }
            "durag" => {
                let q = hat(mat::ACCENT).add(cap(0.011)).cut(Cut::Plane(v3(0.55, -0.83, 0.0), h(0.070, 0.050, 0.0).dot(v3(0.55, -0.83, 0.0))));
                add.push(q.add(e(h(-0.112, 0.004, 0.0), r(0.022, 0.026, 0.026), 0.010 * s)).bump(Bump::Folds(0.6, 20.0), id, o));
            }
            "captain" => {
                let t = M3::rot_z(0.10);
                add.push(hat(mat::HAT).add(er(h(-0.012, 0.134, 0.0), r(0.142, 0.034, 0.128), t, 0.0)).add(Prim::new(Shape::Cyl(0.030 * s, 0.103 * s, 0.012 * s), t, h(-0.014, 0.092, 0.0), 0.026 * s)));
                add.push(hat(mat::INK).add(Prim::new(Shape::Cyl(0.0170 * s, 0.1085 * s, 0.006 * s), t, h(-0.013, 0.076, 0.0), 0.0)).group(116));
                add.push(hat(mat::ACCENT).add(Prim::new(Shape::Cyl(0.0052 * s, 0.1175 * s, 0.003 * s), t, h(-0.013, 0.0960, 0.0), 0.0)).group(117));
                add.push(hat(mat::INK).add(er(h(0.088, 0.058, 0.0), r(0.064, 0.0085, 0.076), M3::rot_z(-0.36), 0.0)).group(118));
                add.push(hat(mat::METAL).add(er(h(0.114, 0.112, 0.0), r(0.010, 0.023, 0.020), t, 0.0)).group(119).cell(0.0055 * s));
            }
            "souwester" => {
                // Short in front and pulled down over the eyes, and behind as
                // long as a slipway, so that the sea runs off it past the collar.
                let t = M3::rot_z(0.20);
                let q = hat(mat::HAT).add(er(h(-0.016, 0.074 + 0.030 * (cr - 1.0), 0.0), r(0.122, 0.108 + 0.040 * (cr - 1.0), 0.108), t, 0.0)).add(er(h(0.012, 0.128, 0.0), r(0.090, 0.066, 0.084), t, 0.020 * s));
                add.push(q.cut(Cut::Plane(-t.y, -h(-0.010, 0.052, 0.0).dot(t.y))));
                let hole = Cut::Outside(e(h(-0.008, -0.060, 0.0), r(0.094, 0.200, 0.084), 0.0));
                let q = hat(mat::HAT)
                    .add(er(h(0.020, 0.056, 0.0), r(0.158, 0.0135, 0.156), t, 0.0))
                    .add(er(h(-0.165, 0.010, 0.0), r(0.190, 0.0150, 0.162), M3::rot_z(0.36), 0.050 * s))
                    .add(er(h(-0.300, -0.052, 0.0), r(0.100, 0.0130, 0.132), M3::rot_z(0.56), 0.050 * s));
                add.push(q.cut(hole).group(116).cell(0.0078 * s));
                add.push(hat(mat::ACCENT).add(Prim { grow: 0.0060 * s, ..er(h(-0.016, 0.074 + 0.030 * (cr - 1.0), 0.0), r(0.122, 0.108 + 0.040 * (cr - 1.0), 0.108), t, 0.0) }).slab(h(-0.010, 0.066, 0.0), t.y, -0.004 * s, 0.016 * s).group(117));
            }
            "bucket" => {
                let c = h(0.0, 0.054, 0.0);
                add.push(hat(mat::HAT).add(dome(0.116, 0.113, 0.099)).cut(self.above(c.y)));
                let brim = er(h(-0.014, 0.048, 0.0), r(0.160, 0.0125, 0.148), M3::rot_z(0.04), 0.0);
                add.push(hat(mat::HAT).add(brim).cut(Cut::Outside(e(h(-0.010, -0.050, 0.0), r(0.092, 0.200, 0.080), 0.0))).group(116));
                let ax = v3(-0.040, 0.999, 0.0);
                add.push(hat(mat::ACCENT).add(dome(0.119, 0.116, 0.102)).slab(h(-0.014, 0.048, 0.0) + ax * (0.024 * s), ax, -0.012 * s, 0.008 * s).group(117));
            }
            "hood" => {
                // Round on the skull, slumped behind, gathered on the shoulders. Never
                // a peak: a pale pointed hood says one thing only, and not this.
                let m = if l.top == "hoodie" { mat::TOP } else { mat::HAT };
                let q = hat(m)
                    .add(e(h(-0.018, 0.018, 0.0), r(0.122, 0.126, 0.110), 0.0))
                    .add(e(h(-0.098, -0.034, 0.0), r(0.070, 0.082, 0.082), 0.050 * s))
                    .add(e(h(-0.034, -0.118, 0.0), r(0.092, 0.062, 0.116), 0.045 * s))
                    // A rolled lip that keeps the brow in the dark.
                    .add(cone(h(0.066, 0.092, -0.042), h(0.066, 0.092, 0.042), 0.024 * s, 0.024 * s, 0.024 * s));
                let q = q.cut(Cut::Outside(e(h(0.098, -0.020, 0.0), r(0.088, 0.106, 0.068), 0.0)));
                add.push(q.bump(Bump::Folds(0.9, 14.0), id, o).cell(0.0085 * s));
            }
            "helmet" => {
                let c = h(0.0, 0.040, 0.0);
                add.push(hat(mat::HAT).add(dome(0.122, 0.118, 0.105)).cut(self.above(c.y)));
                add.push(hat(mat::ACCENT).add(dome(0.127, 0.123, 0.110)).slab(o, v3(0.0, 0.0, 1.0), -0.017 * s, 0.017 * s).cut(self.above(c.y)).group(116));
                add.push(hat(mat::METAL).add(dome(0.128, 0.126, 0.111)).slab(c, v3(0.0, 1.0, 0.0), -0.003 * s, 0.017 * s).group(117));
                add.push(hat(mat::METAL).add(er(h(0.096, 0.044, 0.0), r(0.060, 0.008, 0.080), M3::rot_z(-0.18), 0.0)).group(118));
            }
            "diver" => {
                // A brass helmet with a round window.
                let c = h(-0.006, 0.010, 0.0);
                let w = c + r(0.118, 0.0, 0.0);
                add.push(hat(mat::METAL).add(e(c, r(0.150, 0.155, 0.145), 0.0)).cut(Cut::Outside(e(w, r(0.060, 0.062, 0.062), 0.0))).cell(0.0090 * s));
                add.push(hat(mat::METAL).add(Prim::new(Shape::Torus(0.066 * s, 0.0155 * s), M3::rot_z(1.5708), w + r(0.014, 0.0, 0.0), 0.0)).group(116));
                add.push(hat(mat::GLOW).add(e(w - r(0.018, 0.0, 0.0), r(0.030, 0.060, 0.060), 0.0)).bump(Bump::Pane, id, o).group(117));
                for i in 0..2 {
                    let y = [-0.022, 0.022][i];
                    add.push(hat(mat::METAL).add(cone(w + r(0.018, y, -0.060), w + r(0.018, y, 0.060), 0.0055 * s, 0.0055 * s, 0.0)).group(118).cell(0.006 * s));
                }
                // The rim the helmet locks into, and under it one bronze collar
                // that lies on the shoulders like a bell.
                add.push(hat(mat::METAL).add(ring(h(-0.010, -0.128, 0.0), v3(0.0, 1.0, 0.0), 0.112 * s, 0.021 * s, 0.0)).group(119).cell(0.0090 * s));
                let c = self.k.neck + self.v(-0.004, 0.004, 0.0);
                let base = c - self.v(0.0, 0.026, 0.0);
                // One dome from the collar to the shoulders, spun like the helmet itself.
                let (o2, r2) = (c - self.v(0.004, 0.100, 0.0), self.v(0.134 * self.b.chest + 0.046, 0.150, 0.166 * self.b.chest + 0.056));
                let bell = Part::new(mat::METAL).add(e(o2, r2, 0.0)).add(cone(base, h(-0.010, -0.150, 0.0), 0.130 * self.s, 0.106 * s, 0.030 * self.s)).cut(self.above(c.y - 0.100 * self.s)).cut(self.below(h(0.0, -0.140, 0.0).y));
                self.put(bell.zone(zone::CHEST).group(120).cell(0.0100 * self.s));
                let mut nuts = Part::new(mat::ACCENT).zone(zone::CHEST).group(121).cell(0.0060 * self.s);
                for i in 0..5 {
                    let (sn, cs) = ((i as f32 - 2.0) * 0.72).sin_cos();
                    let y = 0.024 * self.s;
                    let f = (1.0 - (y / r2.y).powi(2)).sqrt();
                    let at = o2 + v3(cs * r2.x * f, y, sn * r2.z * f);
                    nuts.prims.push(e(at, self.v(0.012, 0.012, 0.012), 0.0).of(zone::CHEST));
                }
                self.put(nuts);
                for sd in [1.0f32, -1.0] {
                    add.push(hat(mat::METAL).add(Prim::new(Shape::Cyl(0.012 * s, 0.042 * s, 0.005 * s), M3::rot_x(1.5708), h(-0.010, 0.030, 0.146 * sd), 0.0)).group(116));
                }
            }
            "lantern" => {
                // A ship's lamp, worn where a head would be. Whatever looks out
                // through the glass is drawn on it. The roof is round and low.
                let cyl = |m: u8, y: f32, half: f32, rad: f32, edge: f32| Part::new(m).add(Prim::new(Shape::Cyl(half * s, rad * s, edge * s), id, h(-0.004, y, 0.0), 0.0)).cell(0.0072 * s);
                add.push(cyl(mat::GLOW, 0.004, 0.068, 0.098, 0.004).bump(Bump::Lamp, id, o).group(119));
                add.push(cyl(mat::HAT, -0.079, 0.018, 0.120, 0.007).group(115));
                add.push(cyl(mat::METAL, -0.108, 0.013, 0.098, 0.006).group(116));
                add.push(cyl(mat::HAT, 0.080, 0.010, 0.130, 0.006).add(e(h(-0.004, 0.084, 0.0), r(0.116, 0.062, 0.116), 0.006 * s)).group(115));
                add.push(cyl(mat::METAL, 0.152, 0.016, 0.046, 0.005).group(116));
                add.push(Part::new(mat::HAT).add(e(h(-0.004, 0.170, 0.0), r(0.062, 0.021, 0.062), 0.0)).group(117).cell(0.0070 * s));
                add.push(Part::new(mat::METAL).add(ring(h(-0.004, 0.222, 0.0), v3(0.0, 0.0, 1.0), 0.036 * s, 0.0075 * s, 0.0)).group(118).cell(0.0060 * s));
                let mut bars = Part::new(mat::METAL).group(118).cell(0.0064 * s);
                for a in [1.20f32, -1.20, 2.25, -2.25] {
                    let (sn, cs) = a.sin_cos();
                    bars.prims.push(cone(h(-0.004 + 0.111 * cs, -0.074, 0.111 * sn), h(-0.004 + 0.111 * cs, 0.080, 0.111 * sn), 0.0075 * s, 0.0075 * s, 0.0));
                }
                add.push(bars);
                // Fed from whatever he has on his back.
                let mut hose = Part::new(mat::LEATHER).group(117).cell(0.0078 * s).bump(Bump::Wrap(0.016), id, o);
                let pts = [h(-0.100, -0.090, 0.040), h(-0.168, -0.130, 0.050), self.ch(-0.215, 0.150, 0.050), self.ch(-0.205, 0.070, 0.040)];
                for (i, w) in pts.windows(2).enumerate() {
                    hose.prims.push(cone(w[0], w[1], 0.0145 * s, 0.0145 * s, 0.002 * s).of(if i == 0 { z } else { zone::CHEST }));
                }
                self.put(hose);
            }
            "bicorne" => {
                // Worn fore and aft: two leaves turned up against the crown and
                // laced along the edge, a point before and a point behind.
                add.push(hat(mat::HAT).add(dome(0.108, 0.104, 0.094)).cut(self.above(h(0.0, 0.046, 0.0).y)));
                for sd in [1.0f32, -1.0] {
                    let t = M3::rot_x(-0.40 * sd);
                    let c = h(-0.014, 0.066, 0.084 * sd);
                    let arch = Cut::Outside(e(h(-0.030, -0.286, 0.0), r(0.560, 0.360, 0.560), 0.0));
                    add.push(hat(mat::HAT).add(er(c, r(0.250, 0.158, 0.026), t, 0.0)).cut(arch).group(116).cell(0.0078 * s));
                    let lace = Part::new(mat::ACCENT).add(er(c, r(0.257, 0.165, 0.029), t, 0.0)).cut(arch).cut(Cut::Outside(er(c, r(0.232, 0.141, 0.120), t, 0.0)));
                    add.push(lace.group(117).cell(0.0070 * s));
                }
                add.push(Part::new(mat::METAL).add(er(h(0.036, 0.112, 0.090), r(0.026, 0.026, 0.012), M3::rot_x(-0.40), 0.0)).group(118).cell(0.0056 * s));
            }
            "fishhead" => {
                // The biggest thing he ever landed, worn as Hercules wore the
                // lion: he looks out of its open jaws, and the rest of it hangs
                // down his back, three fins and a tail.
                let t = M3::rot_z(0.34);
                let bs = self.s;
                let cw = self.b.chest.max(0.8);
                let c = h(-0.020, 0.0, 0.0);
                let mut q = hat(mat::HAT)
                    .add(er(h(0.030, 0.158, 0.0), r(0.250, 0.132, 0.164), t, 0.0))
                    .add(er(h(0.200, 0.226, 0.0), r(0.100, 0.076, 0.116), t, 0.050 * s))
                    .add(er(h(-0.110, 0.034, 0.0), r(0.116, 0.150, 0.158), id, 0.070 * s));
                // The mouth, opened wide, with room in it for a face.
                q = q.cut(Cut::Outside(block(c + M3::rot_z(0.56).apply(r(0.250, -0.150, 0.0)), r(0.250, 0.150, 0.300), 0.004 * s, M3::rot_z(0.56), 0.0)));
                q = q.cut(Cut::Outside(block(c + r(0.300, -0.200, 0.0), r(0.300, 0.200, 0.300), 0.004 * s, id, 0.0)));
                q = q.cut(Cut::Outside(e(h(0.120, -0.020, 0.0), r(0.190, 0.134, 0.112), 0.0)));
                add.push(q.bump(Bump::Fish(0.0), id, o).cell(0.0100 * s));
                // What hangs down the back runs on from it.
                let back = [(h(-0.110, 0.020, 0.0), 0.126 * s), (self.ch(-0.160 * cw, 0.060, 0.0), 0.118 * bs), (self.ch(-0.150 * cw, -0.110, 0.0), 0.094 * bs), (self.pe(-0.180, 0.040, 0.0), 0.058 * bs), (self.pe(-0.255, -0.080, 0.0), 0.026 * bs)];
                let mut pelt = Part::new(mat::HAT).group(115).cell(0.0130 * bs);
                for w in back.windows(2) {
                    pelt.prims.push(cone(w[0].0, w[1].0, w[0].1, w[1].1, 0.030 * bs));
                }
                self.put(pelt.bump(Bump::Fish(1.0), id, self.k.chest).zone(zone::TORSO));
                // Fins are plates with three corners.
                let fin = |a: V3, b: V3, c: V3, z: u8, w: f32| {
                    let m = (a + b + c) * (1.0 / 3.0);
                    let far = (a - m).len().max((b - m).len()).max((c - m).len());
                    let mut p = Part::new(mat::OVER2).add(block(m, v3(far, far, w), 0.0, id, 0.0)).group(118).cell(0.0100 * s);
                    for (u, v, o) in [(a, b, c), (b, c, a), (c, a, b)] {
                        let n = v3(v.y - u.y, u.x - v.x, 0.0).norm();
                        let n = if (o - u).dot(n) > 0.0 { -n } else { n };
                        p.cuts.push(Cut::Plane(n, u.dot(n)));
                    }
                    p.zone(z)
                };
                add.push(fin(h(0.090, 0.270, 0.0), h(-0.150, 0.150, 0.0), h(-0.215, 0.470, 0.0), z, 0.0150 * s));
                self.put(fin(self.ch(-0.190 * cw, 0.150, 0.0), self.ch(-0.200 * cw, -0.030, 0.0), self.ch(-0.200 * cw - 0.225, 0.020, 0.0), zone::CHEST, 0.0140 * bs));
                self.put(fin(self.ch(-0.195 * cw, -0.110, 0.0), self.pe(-0.200, 0.060, 0.0), self.pe(-0.380, 0.070, 0.0), zone::TORSO, 0.0130 * bs));
                let tail = back[4].0;
                self.put(fin(tail + self.v(0.050, 0.050, 0.0), tail + self.v(0.0, -0.060, 0.0), tail + self.v(-0.220, 0.050, 0.0), zone::HIPS, 0.0150 * bs));
                self.put(fin(tail + self.v(0.050, 0.040, 0.0), tail + self.v(-0.060, 0.020, 0.0), tail + self.v(-0.060, -0.245, 0.0), zone::HIPS, 0.0150 * bs));
                // Gill plates, standing out over the shoulders.
                for sd in [1.0f32, -1.0] {
                    let g = M3::rot_y(0.42 * sd).mul(&M3::rot_x(0.30 * sd)).mul(&M3::rot_z(0.12));
                    add.push(hat(mat::HAT).add(er(h(-0.056, -0.020, 0.158 * sd), r(0.100, 0.150, 0.026), g, 0.0)).group(119).cell(0.0100 * s));
                }
                // The gums, and the teeth in them.
                let rim = |a: f32| {
                    let (sn, cs) = a.sin_cos();
                    let x = 0.020 + 0.258 * cs;
                    h(x, 0.002 + 0.628 * (0.020 + x), 0.148 * sn)
                };
                let mut gum = hat(mat::OVER2).group(120).cell(0.0080 * s);
                let mut fang = hat(mat::EYE).group(121).cell(0.0070 * s);
                let n = 14;
                for i in 0..n {
                    let a = |i: usize| (i as f32 / n as f32 - 0.5) * 3.10;
                    gum.prims.push(cone(rim(a(i)), rim(a(i + 1)), 0.0170 * s, 0.0170 * s, 0.002 * s));
                }
                for i in 0..9 {
                    let p = rim((i as f32 - 4.0) * 0.36);
                    let long = if i & 1 == 0 { 0.094 } else { 0.062 };
                    fang.prims.push(cone(p, p + v3(-0.10, -1.0, 0.0).norm() * (long * s), 0.0230 * s, 0.0012 * s, 0.0));
                }
                add.push(gum);
                add.push(fang);
            }
            "drowned" => self.drowned(),
            _ => self.helm(),
        }
        if l.has("coif") {
            self.coif();
        }
        if l.has("starfish") {
            // Pinned over the ear that shows.
            let mut q = Part::new(mat::ACCENT).group(129).cell(0.0052 * s);
            let c = h(0.014, 0.066, 0.1215);
            let f = M3::rot_y(0.52).mul(&M3::rot_x(-0.22));
            for i in 0..5 {
                let (sn, cs) = (i as f32 * 1.25664 + 0.20).sin_cos();
                q.prims.push(cone(c, c + f.apply(r(sn * 0.041, cs * 0.041, -0.006)), 0.0125 * s, 0.0052 * s, 0.003 * s));
            }
            add.push(q);
        }
        if l.has("pebbles") {
            self.pebbles();
        }
        if l.has("lens") {
            // A lamp where the near eye was, in a brass ring.
            let f = M3::rot_y(-0.34).mul(&M3::rot_z(-1.5708));
            let c = h(0.084, 0.000, 0.037);
            add.push(Part::new(mat::ACCENT).add(Prim::new(Shape::Cyl(0.0120 * s, 0.0265 * s, 0.004 * s), f, c, 0.0)).group(107).cell(0.0052 * s));
            add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.0095 * s), r(0.0185, 0.0080, 0.0185), f, 0.0)).group(109).cell(0.0050 * s));
            let ax = v3(-0.05, 0.9, -0.34).norm();
            add.push(Part::new(mat::INK).add(cap(0.0095)).slab(h(0.080, 0.014, 0.034), ax, -0.0055 * s, 0.0055 * s).group(107).cell(0.005 * s));
        }
        if l.has("candle") {
            // Stuck to the brim in its own wax, so that both hands are free.
            let (a, b) = (h(0.098, 0.060, 0.046), h(0.100, 0.136, 0.048));
            add.push(Part::new(mat::EYE).add(cone(a, b, 0.0190 * s, 0.0150 * s, 0.0)).add(e(a, r(0.032, 0.012, 0.028), 0.010 * s)).group(127).cell(0.0062 * s));
            add.push(Part::new(mat::GLOW).add(e(b + r(0.0, 0.026, 0.0), r(0.0125, 0.0180, 0.0125), 0.0)).add(cone(b + r(0.0, 0.034, 0.0), b + r(-0.006, 0.068, 0.0), 0.0100 * s, 0.0016 * s, 0.006 * s)).group(128).cell(0.0054 * s));
        }
        add
    }
}
