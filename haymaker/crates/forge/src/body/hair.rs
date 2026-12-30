//! Hair and beards. A style is an arm of one `match`.

use super::*;

impl Tailor<'_> {
    /// One style for each name in `Look::hair`.
    pub(super) fn hair(&mut self) {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        let id = M3::ID;
        let covered = matches!(l.hat.as_str(), "beanie" | "captain" | "hood" | "souwester" | "helmet" | "cap" | "bucket" | "diver" | "welder" | "topper" | "bicorne" | "fishhead" | "drowned" | "greathelm" | "nasal" | "kettle" | "sallet") || l.has("coif") || l.hat.starts_with(':');
        let cap = |g: f32| Prim { grow: g * s, ..e(h(-0.016, 0.040, 0.0), r(0.095, 0.099, 0.084), 0.0) };
        let line = |p: Part, x: f32, y: f32| {
            let n = v3(0.80, -0.60, 0.0);
            p.cut(Cut::Plane(n, h(x, y, 0.0).dot(n)))
        };
        let strand = Bump::Hair(1.0, 75.0);
        // Strands run back over the skull, or straight down for hair that hangs.
        let grain = if matches!(l.hair.as_str(), "bob" | "long" | "waves") { id } else { M3::along(v3(-1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)) };
        let hp = || Part::new(mat::HAIR).group(100).cell(0.0062 * s).bump(strand, grain, o);
        // A lock that leaves the scalp at `d` and is combed towards `to`.
        let comb = |p: &mut Part, d: V3, to: V3, len: f32, w: f32, lift: f32| {
            let c = h(-0.016, 0.040, 0.0);
            let d = d.norm();
            let tan = (to - d * to.dot(d)).norm();
            // Round the skull, rising off it and settling again at the tip.
            let at = |t: f32| {
                let (sn, cs) = (len * t / 0.100).sin_cos();
                let q = d * cs + tan * sn;
                c + q.mul_el(r(0.092, 0.096, 0.081)) + q * (lift * (t * 3.0).sin().max(0.0) * s)
            };
            lock(p, &[at(0.0), at(0.28), at(0.55), at(0.80), at(1.0)], w * s, 0.0040 * s, 0.010 * s);
        };
        match l.hair.as_str() {
            "bald" => {}
            "buzz" => self.put(line(hp().add(cap(0.0035)), 0.069, 0.056).zone(z)),
            "flattop" => {
                let q = line(hp().add(cap(0.003)), 0.068, 0.056);
                self.put(q.zone(z));
                let q = hp().add(block(h(-0.010, 0.128, 0.0), r(0.084, 0.042, 0.072), 0.016 * s, M3::rot_z(0.08), 0.0));
                self.put(q.add(block(h(-0.012, 0.100, 0.0), r(0.078, 0.030, 0.076), 0.020 * s, id, 0.010 * s)).zone(z));
            }
            "quiff" => {
                // Shaved round the sides, and all of it on top thrown forward
                // like the bow of a ship: up off the crown, out over the brow.
                self.put(line(hp().add(cap(0.0035)), 0.069, 0.055).zone(z));
                let mut q = hp();
                for i in 0..5 {
                    let a = (i as f32 - 2.0) / 2.0;
                    let k = 1.0 - a * a;
                    let p = [
                        h(-0.088 + 0.020 * k, 0.086 + 0.018 * k, 0.050 * a),
                        h(-0.034, 0.120 + 0.016 * k, 0.056 * a),
                        h(0.034 + 0.010 * k, 0.134 + 0.026 * k, 0.057 * a),
                        h(0.096 + 0.034 * k, 0.126 + 0.034 * k, 0.050 * a),
                        h(0.120 + 0.060 * k, 0.092 + 0.040 * k, 0.036 * a),
                    ];
                    for (j, w) in [0.020f32, 0.030, 0.034, 0.024, 0.0030].windows(2).enumerate() {
                        q.prims.push(cone(p[j], p[j + 1], w[0] * s, w[1] * s, 0.005 * s));
                    }
                }
                // What it stands on.
                q.prims.push(er(h(0.030, 0.104, 0.0), r(0.056, 0.042, 0.058), M3::rot_z(0.30), 0.012 * s));
                blade(&mut q.prims, h(0.074, 0.110, 0.026), h(0.112, 0.044, 0.042), v3(1.0, 0.5, 0.2), 0.0110 * s, 0.0065 * s, 0.004 * s);
                for sd in [1.0f32, -1.0] {
                    blade(&mut q.prims, h(0.004, 0.044, 0.078 * sd), h(0.018, -0.046, 0.077 * sd), v3(0.0, 0.0, sd), 0.0150 * s, 0.0055 * s, 0.003 * s);
                }
                if covered {
                    q = q.cut(self.below(h(0.0, 0.050, 0.0).y));
                }
                self.put(q.zone(z));
            }
            "loaf" | "fallen" => self.loaf(),
            "mohawk" => {
                // One tall fin of blades, the front ones raked forward.
                let mut q = hp();
                let c = h(-0.014, 0.034, 0.0);
                for i in 0..13 {
                    let a = 0.92 - i as f32 * 0.215;
                    let d = v3(a.sin(), a.cos(), 0.0);
                    let t = i as f32 / 12.0;
                    let l = 0.150 + 0.066 * (1.0 - (t * 2.2 - 0.7).abs()).max(0.0) - if i & 1 == 1 { 0.020 } else { 0.0 };
                    let rake = v3(0.030 - 0.075 * t, 0.012, 0.0);
                    let z = if i & 1 == 0 { 0.004 } else { -0.004 };
                    lock(&mut q, &[c + d * (0.076 * s) + v3(0.0, 0.0, z * s), c + (d * (l * 0.72) + rake * 0.35) * s, c + (d * l + rake) * s], 0.0230 * s, 0.0025 * s, 0.010 * s);
                }
                self.put(q.zone(z));
            }
            "slicked" | "slick" | "ponytail" | "whip" | "braid" | "undercut" | "twintails" | "bun" | "topknot" => {
                let tied = !matches!(l.hair.as_str(), "slicked" | "slick" | "undercut");
                if tied && l.has("rows") {
                    // Plaited flat to the head, nine rows from the brow to the
                    // knot, and skin in the partings.
                    let c = h(-0.016, 0.040, 0.0);
                    let on = |x: f32, y: f32, z: f32| c + v3(x, y, z).norm().mul_el(r(0.0925, 0.0985, 0.0805));
                    let mut q = Part::new(mat::HAIR).group(100).cell(0.0046 * s);
                    for i in 0..9 {
                        let a = (i as f32 - 4.0) / 4.0;
                        let start = if i & 1 == 0 { 0.05 } else { -0.05 };
                        let pts = [on(0.90 - 0.42 * a * a, 0.50 + start - 0.30 * a * a, 0.92 * a), on(0.40, 0.92 - 0.42 * a * a, 1.05 * a), on(-0.42, 0.86 - 0.52 * a * a, 0.98 * a), on(-0.98, 0.20 - 0.10 * a * a, 0.30 * a)];
                        let at = |t: f32| {
                            let x = clamp(t, 0.0, 1.0) * 3.0;
                            let (j, u) = ((x as usize).min(2) as i32, x - (x as usize).min(2) as f32);
                            let p = |n: i32| pts[n.clamp(0, 3) as usize];
                            let (a, b, c, d) = (p(j - 1), p(j), p(j + 1), p(j + 2));
                            (b * 2.0 + (c - a) * u + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (u * u) + (b * 3.0 - a - c * 3.0 + d) * (u * u * u)) * 0.5
                        };
                        let m = 14;
                        let w = |t: f32| 0.0112 * s * (0.40 + 0.60 * (t * 5.0).min(1.0)) * (1.0 + 0.10 * ((t * m as f32 * std::f32::consts::PI).cos())) * (1.0 - 0.25 * smoothstep(0.7, 1.0, t));
                        for n in 0..m * 2 {
                            let (t0, t1) = (n as f32 / (2 * m) as f32, (n + 1) as f32 / (2 * m) as f32);
                            q.prims.push(cone(at(t0), at(t1), w(t0), w(t1), 0.0004 * s));
                        }
                    }
                    self.put(q.zone(z));
                    // The nape, where it is too short to plait.
                    self.put(hp().add(cap(0.001)).cut(self.above(h(0.0, 0.030, 0.0).y)).cut(Cut::Plane(v3(1.0, 0.0, 0.0), h(-0.040, 0.0, 0.0).x)).zone(z));
                } else {
                let q = line(hp().add(cap(0.006)), 0.074, 0.062);
                if l.hair == "undercut" || l.hair == "topknot" {
                    self.put(line(Part::new(mat::HAIR).add(cap(0.002)).group(99).cell(0.0065 * s), 0.066, 0.052).zone(z));
                    self.put(q.cut(self.above(h(0.0, 0.066, 0.0).y)).zone(z));
                } else {
                    self.put(q.zone(z));
                }
                let mut q = hp();
                if tied {
                    // Drawn back to the knot over a full crown.
                    q.prims.push(cap(0.006));
                    q.prims.push(er(h(-0.014, 0.078, 0.0), r(0.074, 0.056, 0.070), M3::rot_z(0.30), 0.030 * s));
                    q.prims.push(cone(h(-0.050, 0.060, 0.0), h(-0.104, 0.080, 0.0), 0.066 * s, 0.028 * s, 0.020 * s));
                    q = line(q, 0.072, 0.066);
                } else {
                    // Combed back in a few flat blades, each with its own edge.
                    for i in 0..7 {
                        let a = (i as f32 - 3.0) / 3.0;
                        let lift = 0.012 * (1.0 - a * a);
                        let p0 = h(0.062 - 0.030 * a * a, 0.098 - 0.036 * a * a, 0.052 * a);
                        let p1 = h(0.000, 0.138 + lift - 0.040 * a * a, 0.070 * a);
                        let p2 = h(-0.100, 0.086 - 0.050 * a.abs(), 0.060 * a);
                        let up = v3(0.1, 1.0, a * 1.3).norm();
                        blade(&mut q.prims, p0 - (p1 - p0) * 0.15, p1 + (p2 - p1) * 0.30, up, 0.0190 * s, 0.0095 * s, 0.004 * s);
                        blade(&mut q.prims, p1 - (p2 - p1) * 0.18, p2, (up + v3(-0.8, 0.0, 0.0)).norm(), 0.0200 * s, 0.0095 * s, 0.004 * s);
                    }
                }
                self.put(q.zone(z));
                if tied && l.hair != "topknot" && !l.has("nofringe") {
                    // One big sweep from a parting on the far side, over the
                    // crown and down past the near temple, clear of the eyes.
                    let sweep = M3::along(v3(-0.30, -0.45, 1.0).norm(), v3(0.6, 0.8, 0.0));
                    let mut q = Part::new(mat::HAIR).group(101).cell(0.0060 * s).bump(strand, sweep, o);
                    let long = l.hair == "braid";
                    for i in 0..6 {
                        let t = i as f32 / 5.0;
                        let fall = if long { [-0.095, -0.050, -0.006, 0.020, 0.030, 0.040][i] } else { [-0.060, 0.004, -0.014, 0.022, 0.030, 0.040][i] };
                        let a0 = h(0.056 - 0.105 * t, 0.116 + 0.014 * (t * 3.1).sin(), -0.044);
                        let a1 = h(0.080 - 0.110 * t, 0.104 + 0.022 * (t * 3.1).sin(), 0.030 + 0.012 * t);
                        let a2 = h(0.074 - 0.108 * t, 0.058, 0.080 + 0.008 * (t * 3.1).sin());
                        let a3 = h(0.040 - 0.088 * t, fall, 0.092 + 0.004 * (t * 3.1).sin());
                        let w = 0.0235 - 0.003 * t;
                        blade(&mut q.prims, a0, a1 + (a2 - a1) * 0.35, v3(0.45 - 0.5 * t, 1.0, 0.1).norm(), w * s, 0.0115 * s, 0.012 * s);
                        blade(&mut q.prims, a1 - (a2 - a1) * 0.25, a2 + (a3 - a2) * 0.35, v3(0.45 - 0.5 * t, 0.7, 0.8).norm(), w * s, 0.0105 * s, 0.012 * s);
                        blade(&mut q.prims, a2 - (a3 - a2) * 0.30, a3, v3(0.35 - 0.4 * t, 0.1, 1.0).norm(), w * 0.86 * s, 0.0090 * s, 0.005 * s);
                    }
                    // What falls on the far side of the parting.
                    blade(&mut q.prims, h(0.040, 0.124, -0.034), h(0.060, 0.030, -0.082), v3(1.0, 0.6, -0.8).norm(), 0.0190 * s, 0.0085 * s, 0.004 * s);
                    self.put(q.zone(z));
                }
                if matches!(l.hair.as_str(), "bun" | "topknot") {
                    let c = if l.hair == "bun" { h(-0.112, 0.070, 0.0) } else { h(-0.040, 0.158, 0.0) };
                    let mut q = hp().add(e(c, r(0.040, 0.040, 0.040), 0.0));
                    for i in 0..5 {
                        let a = i as f32 * 1.25;
                        q.prims.push(e(c + r(0.022 * a.sin(), 0.022 * a.cos(), 0.012 * (i as f32 - 2.0)), r(0.024, 0.024, 0.020), 0.004 * s));
                    }
                    self.put(q.zone(z));
                    self.put(Part::new(mat::ACCENT).add(ring(c.lerp(o, 0.24), c - o, 0.026 * s, 0.008 * s, 0.0)).zone(z).group(103).cell(0.006 * s));
                }
                }
            }
            "mane" => {
                // Swept straight back off the skull in long torn wedges.
                self.put(line(hp().add(cap(0.006)), 0.066, 0.070).zone(z));
                let mut q = hp();
                let mut g = Rng::new(31);
                for row in 0..4 {
                    for i in 0..7 {
                        let a = (i as f32 - 3.0) / 3.0;
                        let t = [0.95, 0.35, -0.35, -1.05][row] + g.range(-0.08, 0.08);
                        let d = v3(t.sin(), t.cos() * (1.0 - 0.55 * a * a), a * 1.05).norm();
                        let c = h(-0.016, 0.036, 0.0) + d.mul_el(r(0.086, 0.092, 0.076));
                        let to = v3(-1.0, 0.10 - 0.22 * row as f32, a * 0.42).norm();
                        let l = [0.105, 0.120, 0.130, 0.120][row] * g.range(0.80, 1.20);
                        blade(&mut q.prims, c - to * (0.020 * s), c + to * (l * s) + d * (0.022 * s), d, 0.0230 * s, 0.0105 * s, 0.004 * s);
                    }
                }
                if covered {
                    q = q.cut(self.below(h(0.0, 0.050, 0.0).y));
                }
                self.put(q.zone(z));
            }
            "shock" => {
                // Every hair as far from every other as it can get.
                self.put(line(hp().add(cap(0.006)), 0.072, 0.060).zone(z));
                let mut q = hp().cell(0.0070 * s);
                let mut g = Rng::new(41);
                for (row, up) in [(-0.40f32, -0.42f32), (-0.06, 0.05), (0.34, 0.48), (0.80, 1.00)].into_iter().take(if covered { 2 } else { 4 }) {
                    for i in 0..8 {
                        let a = 1.36 + i as f32 * 0.510 + if row > -0.2 { 0.06 } else { 0.30 };
                        let w = (1.0 - row * row).max(0.0).sqrt();
                        let d = v3(a.cos() * w, row, a.sin() * w).norm();
                        let c = h(-0.016, 0.036, 0.0) + d.mul_el(r(0.086, 0.092, 0.076));
                        let to = v3(d.x, up + g.range(-0.12, 0.12), d.z).norm();
                        let l = g.range(0.115, 0.165) * if i & 1 == 0 { 1.15 } else { 0.85 };
                        q.prims.push(cone(c, c + to * (l * 0.45 * s), 0.0220 * s, 0.0120 * s, 0.006 * s));
                        q.prims.push(cone(c + to * (l * 0.45 * s), c + to * (l * s), 0.0120 * s, 0.0016 * s, 0.002 * s));
                    }
                }
                self.put(q.zone(z));
            }
            "bob" => {
                // Cut with a ruler: one bell of hair, short at the nape and
                // running down to a point beside each cheek, with a window for
                // the face and a fringe as straight as a sill.
                let bell = [
                    e(h(-0.016, 0.046, 0.0), r(0.106, 0.104, 0.096), 0.0),
                    e(h(-0.022, -0.022, 0.0), r(0.110, 0.092, 0.110), 0.050 * s),
                    cone(h(-0.018, -0.030, 0.0), h(0.000, -0.120, 0.0), 0.106 * s, 0.112 * s, 0.040 * s),
                ];
                let n = v3(-0.42, -1.0, 0.0).norm();
                let mut q = hp().all(&bell).cut(Cut::Plane(n, h(0.062, -0.112, 0.0).dot(n)));
                q = q.cut(Cut::Plane(v3(1.0, 0.0, 0.0), h(0.088, 0.0, 0.0).x));
                // The window: straight sides, square corners.
                q = q.cut(Cut::Outside(block(h(0.112, -0.080, 0.0), r(0.098, 0.1150, 0.0560), 0.008 * s, id, 0.0)));
                // The sides stop short of the eyes, which must show from the side.
                q = q.cut(Cut::Outside(block(h(0.150, -0.080, 0.0), r(0.092, 0.1150, 0.200), 0.004 * s, id, 0.0)));
                // Partings that nick the hem, where the pen will find them.
                for (x, z, d) in [(0.030, 0.112, 0.060), (-0.030, 0.116, 0.045), (-0.080, 0.080, 0.050), (0.030, -0.112, 0.060), (-0.030, -0.116, 0.045), (-0.080, -0.080, 0.050)] {
                    q.cuts.push(Cut::Outside(cone(h(x * 1.08, -0.125, z * 1.06), h(x * 1.02, -0.125 + d * 1.5, z * 1.05), 0.0075 * s, 0.0010 * s, 0.0)));
                }
                // Under a hat only what hangs out of it.
                let brim = self.below(h(0.0, 0.056, 0.0).y);
                let tuck = |q: Part| if covered { q.cut(brim) } else { q };
                self.put(tuck(q).zone(z));
            }
            "waves" => {
                // One mass of hair, set in waves. It is parted low on the near
                // side and swept off that temple, so that the ear shows and
                // what hangs from it; the rest goes over the crown, dips across
                // the far eye and comes in again at the jaw. `hang` runs it on
                // down the back, and the waves themselves are drawn.
                let mut q = Part::new(mat::HAIR).group(100).cell(0.0088 * s).bump(Bump::Waves(1.0), id, o);
                q.free = true;
                q.prims.push(e(h(-0.020, 0.046, -0.002), r(0.099, 0.101, 0.090), 0.0));
                q.prims.push(e(h(-0.056, 0.000, 0.0), r(0.066, 0.078, 0.082), 0.040 * s));
                let roll = |q: &mut Part, pts: &[(f32, f32, f32, f32)], k: f32| {
                    for w in pts.windows(2) {
                        q.prims.push(cone(h(w[0].0, w[0].1, w[0].2), h(w[1].0, w[1].1, w[1].2), w[0].3 * s, w[1].3 * s, k * s));
                    }
                };
                // Over the crown, across the far eye and in under the cheekbone.
                roll(&mut q, &[(0.004, 0.122, 0.022, 0.030), (0.052, 0.116, -0.008, 0.034), (0.082, 0.078, -0.044, 0.034), (0.080, 0.028, -0.074, 0.031), (0.056, -0.022, -0.090, 0.030), (0.052, -0.070, -0.084, 0.029), (0.026, -0.118, -0.094, 0.028), (-0.012, -0.160, -0.092, 0.024)], 0.016);
                // Off the near temple and back behind the ear.
                roll(&mut q, &[(0.040, 0.112, 0.036, 0.022), (0.030, 0.092, 0.066, 0.027), (-0.012, 0.062, 0.084, 0.028), (-0.052, 0.022, 0.084, 0.030), (-0.074, -0.030, 0.076, 0.034)], 0.014);
                // The face, and the near ear.
                q = q.cut(Cut::Carve(er(h(0.082, -0.032, 0.012), r(0.066, 0.108, 0.070), M3::rot_z(0.12), 0.0), 0.006 * s));
                q = q.cut(Cut::Carve(er(h(0.010, -0.034, 0.104), r(0.044, 0.056, 0.044), M3::rot_z(0.30), 0.0), 0.006 * s));
                if covered {
                    q = q.cut(self.below(h(0.0, 0.056, 0.0).y));
                }
                self.mane = Some(q.zone(z));
            }
            "long" => {
                // Under a hat only what hangs out of it.
                let brim = self.below(h(0.0, 0.056, 0.0).y);
                let tuck = |q: Part| if covered { q.cut(brim) } else { q };
                let q = line(hp().add(cap(0.007)), 0.076, 0.052);
                self.put(tuck(q).zone(z));
                let low = -0.060;
                let mut q = hp();
                for i in 0..15 {
                    let a = (i as f32 - 7.0) / 7.0 * 2.25;
                    let (sn, c) = a.sin_cos();
                    let (x, y) = (-0.016 - 0.094 * c, 0.090 * sn);
                    lock(&mut q, &[h(x * 0.72, 0.100, y * 0.72), h(x * 1.08, 0.040, y * 1.08), h(x * 1.12, -0.030, y * 1.10), h(x * 0.98 + 0.010, low, y * 0.98)], 0.0230 * s, 0.0085 * s, 0.010 * s);
                }
                // A fringe across the brow.
                for i in 0..if covered { 0 } else { 7 } {
                    let t = (i as f32 - 3.0) / 3.0;
                    lock(&mut q, &[h(0.030, 0.118, 0.030 * t), h(0.072, 0.092, 0.046 * t), h(0.084 - 0.020 * t * t, 0.052, 0.060 * t), h(0.082 - 0.024 * t * t, 0.030 - 0.012 * t.abs(), 0.066 * t)], 0.0170 * s, 0.0040 * s, 0.007 * s);
                }
                self.put(tuck(q).zone(z));
            }
            "curly" | "afro" => {
                let big = if l.hair == "afro" { 1.45 } else { 1.0 };
                let mut q = line(hp().bump(Bump::Curls(0.030), id, o).add(cap(0.004)), 0.070, 0.050);
                q.cuts.clear();
                let mut g = Rng::new(11);
                for i in 0..46 {
                    let y = 1.0 - i as f32 / 46.0 * 1.35;
                    let a = i as f32 * 2.39996;
                    let q0 = (1.0 - y * y).max(0.0).sqrt();
                    let d = v3(a.cos() * q0, y, a.sin() * q0);
                    if d.x > 0.45 && d.y < 0.48 {
                        continue;
                    }
                    let w = g.range(0.027, 0.036) * big;
                    q.prims.push(e(h(-0.016, 0.040, 0.0) + d.mul_el(r(0.090 * big, 0.094 * big, 0.081 * big)), r(w, w, w), 0.006 * s));
                }
                self.put(q.zone(z));
            }
            "dreads" => {
                self.put(line(hp().add(cap(0.006)), 0.074, 0.056).zone(z));
                let mut q = hp().bump(Bump::Wrap(0.016), id, o);
                for i in 0..9 {
                    let a = (i as f32 - 4.0) / 4.0;
                    comb(&mut q, v3(0.55 - 0.3 * a * a, 0.9, a * 0.9), v3(-1.0, 0.1, a * 0.4), 0.170, 0.0150, 0.010);
                }
                self.put(q.zone(z));
            }
            "spiky" => {
                self.put(line(hp().add(cap(0.004)), 0.070, 0.054).zone(z));
                let mut q = hp();
                let mut g = Rng::new(23);
                for i in 0..26 {
                    let y = 1.0 - i as f32 / 26.0 * 0.95;
                    let a = i as f32 * 2.39996;
                    let q0 = (1.0 - y * y).max(0.0).sqrt();
                    let d = v3(a.cos() * q0, y, a.sin() * q0);
                    if d.x > 0.62 && d.y < 0.55 {
                        continue;
                    }
                    let c = h(-0.016, 0.040, 0.0) + d.mul_el(r(0.084, 0.088, 0.074));
                    let e1 = (d + v3(-0.35, 0.40, 0.0)).norm();
                    let len = g.range(0.050, 0.085);
                    lock(&mut q, &[c, c + d * (0.030 * s) + e1 * (len * 0.3 * s), c + d * (0.030 * s) + e1 * (len * s)], 0.026 * s, 0.0030 * s, 0.006 * s);
                }
                self.put(q.zone(z));
            }
            _ => {
                // Short: swept up and over from a parting.
                self.put(line(hp().add(cap(0.0045)), 0.070, 0.054).zone(z));
                if !covered {
                    let mut q = hp();
                    // Three rows of blades, brushed up off the brow and back.
                    for (row, (x, y, dx, dy, w)) in [(0.066, 0.084, -0.030, 0.064, 0.022), (0.034, 0.112, -0.068, 0.046, 0.023), (-0.022, 0.124, -0.084, 0.004, 0.023)].into_iter().enumerate() {
                        for i in 0..5 {
                            let a = (i as f32 - 2.0) / 2.0 + if row & 1 == 0 { 0.0 } else { 0.18 };
                            let j = if i & 1 == 0 { 1.0 } else { 0.72 };
                            let p0 = h(x - 0.022 * a * a, y - 0.030 * a * a, 0.050 * a);
                            blade(&mut q.prims, p0, p0 + r(dx, dy * j, 0.016 * a), v3(if row == 0 { 1.0 } else { -0.2 }, 1.0, a).norm(), w * s, 0.0100 * s, 0.004 * s);
                        }
                    }
                    // Two locks that never stay up.
                    blade(&mut q.prims, h(0.058, 0.096, 0.020), h(0.098, 0.036, 0.034), v3(1.0, 0.5, 0.2), 0.0120 * s, 0.0065 * s, 0.004 * s);
                    blade(&mut q.prims, h(0.060, 0.094, 0.004), h(0.104, 0.052, 0.006), v3(1.0, 0.5, 0.0), 0.0095 * s, 0.0060 * s, 0.004 * s);
                    for sd in [1.0f32, -1.0] {
                        // Sideburns.
                        blade(&mut q.prims, h(0.008, 0.040, 0.078 * sd), h(0.016, -0.034, 0.077 * sd), v3(0.0, 0.0, sd), 0.0120 * s, 0.0055 * s, 0.003 * s);
                    }
                    self.put(q.zone(z));
                }
            }
        }
    }

    /// Whatever grows below the nose. It goes on with the hat.
    pub(super) fn beard(&mut self) -> Vec<Part> {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let j = b.jaw;
        let id = M3::ID;
        let big = (b.chin - 1.0).max(0.0);
        let jawline = [
            e(h(0.024, -0.058, 0.0), r(0.062, 0.050, 0.060 * (0.5 + 0.5 * j)), 0.0),
            e(h(0.012, -0.070, 0.0), r(0.062, 0.036, 0.050 * j), 0.024 * s),
            // As big as the chin that has to go under it.
            e(h(0.068 + 0.028 * big, -0.100 - 0.014 * big, 0.0), r(0.026 + 0.004 * big, 0.022 + 0.012 * big, 0.030 * j.max(1.0)), 0.020 * s),
        ];
        let clear = |q: Part| {
            let q = q.cut(Cut::Outside(e(h(0.092, -0.024, 0.0), r(0.060, 0.026, 0.050), 0.0)));
            q.cut(Cut::Outside(e(h(0.104, -0.0665, 0.0), r(0.024, 0.0070, 0.024), 0.0))).cut(self.below(h(0.0, -0.014, 0.0).y))
        };
        let strand = Bump::Hair(1.0, 75.0);
        let bp = || Part::new(mat::BEARD).group(105).cell(0.0060 * s).bump(strand, id, o);
        let mut add: Vec<Part> = vec![];
        if l.has("beard") || l.has("goatee") {
            let mut q = clear(bp().shell(&jawline, 0.010 * s));
            for i in 0..7 {
                let a = (i as f32 - 3.0) / 3.0 * 1.30;
                let l = if i & 1 == 0 { 0.152 } else { 0.134 };
                blade(&mut q.prims, h(0.018 + 0.050 * a.cos(), -0.070, 0.054 * a.sin()), h(0.038 + 0.046 * a.cos(), -l, 0.034 * a.sin()), v3(a.cos(), 0.0, a.sin()), 0.0200 * s, 0.0110 * s, 0.004 * s);
            }
            if l.has("goatee") {
                q = q.cut(Cut::Inside(e(h(0.085, -0.085, 0.0), r(0.055, 0.060, 0.032 * j.clamp(1.0, 1.4)), 0.0)));
            }
            add.push(q);
        }
        let sea = l.has("seabeard");
        if sea {
            // What stays on the jaw, for the rest to hang from.
            let mut q = clear(bp().shell(&jawline, 0.019 * s));
            for sd in [1.0f32, -1.0] {
                blade(&mut q.prims, h(-0.004, -0.004, 0.070 * sd), h(0.022, -0.128, 0.076 * sd), v3(0.2, 0.0, sd), 0.0300 * s, 0.0170 * s, 0.006 * s);
                blade(&mut q.prims, h(0.036, -0.050, 0.052 * sd), h(0.062, -0.176, 0.066 * sd), v3(0.7, 0.0, sd), 0.0300 * s, 0.0180 * s, 0.006 * s);
            }
            // A short full beard of its own, down to the collar bone: when the
            // long one is blown aside this is what is under it, not a chin.
            for (z, x, y, w) in [(0.0f32, 0.084f32, -0.268f32, 0.040f32), (0.036, 0.070, -0.232, 0.034), (-0.036, 0.070, -0.232, 0.034)] {
                blade(&mut q.prims, h(0.050, -0.086, z), h(x, y, z * 0.8), v3(1.0, 0.0, z * 12.0).norm(), w * s, 0.0300 * s, 0.008 * s);
            }
            // All of it is ink: a beard is white over black, not a second face.
            add.push(q.bump(Bump::Under, id, o));
        }
        if l.has("bigbeard") {
            let mut q = clear(bp().shell(&jawline, 0.017 * s));
            // It grows right up under the moustache; the shader opens a mouth in it.
            add.push(bp().add(e(h(0.072, -0.074, 0.0), r(0.034, 0.024, 0.040), 0.0)).bump(Bump::Under, id, o));
            // Slabs like a thatch, parting into a fork at the bottom.
            for (i, (a, y)) in [(-1.0f32, -0.150), (-0.66, -0.205), (-0.30, -0.262), (0.0, -0.190), (0.30, -0.250), (0.66, -0.212), (1.0, -0.146)].into_iter().enumerate() {
                let x = 0.070 - 0.046 * a * a;
                let top = h(x, -0.058, 0.060 * a);
                let end = h(x + 0.062 + 0.012 * (i & 1) as f32, y, 0.066 * a + 0.012 * a.signum() * (a.abs() < 0.5) as i32 as f32);
                blade(&mut q.prims, top, end, v3(1.0, 0.0, a * 0.9).norm(), 0.0330 * s, 0.0220 * s, 0.005 * s);
            }
            add.push(q);
        }
        if l.has("chops") {
            // Mutton chops, joined to whatever is under the nose.
            let mut q = bp();
            for sd in [1.0f32, -1.0] {
                blade(&mut q.prims, h(0.000, 0.022, 0.076 * sd), h(0.030, -0.092, (0.040 + 0.026 * j) * sd), v3(0.2, 0.0, sd), 0.0240 * s, 0.0100 * s, 0.004 * s);
                blade(&mut q.prims, h(0.022, -0.060, (0.038 + 0.024 * j) * sd), h(0.092, -0.066, 0.026 * sd), v3(0.6, 0.0, sd), 0.0180 * s, 0.0095 * s, 0.004 * s);
            }
            add.push(q);
        }
        if l.has("moustache") || l.has("bigbeard") || sea || l.has("handlebar") || l.has("walrus") || l.has("bolt") {
            let mut q = bp();
            q.line_group = 106;
            for sd in [1.0f32, -1.0] {
                let drop = if l.has("handlebar") { 0.010 } else { -0.020 };
                if l.has("walrus") {
                    // Two tusks of hair that hang past the jaw.
                    blade(&mut q.prims, h(0.106, -0.0360, 0.000), h(0.088, -0.0900, 0.060 * sd), v3(1.0, 0.3, 0.6 * sd), 0.0290 * s, 0.0170 * s, 0.004 * s);
                    blade(&mut q.prims, h(0.099, -0.0600, 0.032 * sd), h(0.092, -0.2300, 0.078 * sd), v3(1.0, 0.1, 0.5 * sd), 0.0300 * s, 0.0150 * s, 0.006 * s);
                    continue;
                }
                if l.has("bolt") {
                    // Waxed into forked lightning.
                    let p = [h(0.102, -0.0430, 0.002 * sd), h(0.093, -0.0560, 0.034 * sd), h(0.088, -0.0370, 0.040 * sd), h(0.070, -0.0540, 0.076 * sd), h(0.066, -0.0320, 0.084 * sd), h(0.050, -0.0360, 0.118 * sd)];
                    for (i, w) in [0.0125f32, 0.0085, 0.0110, 0.0070, 0.0080, 0.0014].windows(2).enumerate() {
                        q.prims.push(cone(p[i], p[i + 1], w[0] * s, w[1] * s, 0.0));
                    }
                    continue;
                }
                if sea {
                    // Two breakers, rolling away from the nose.
                    lock(&mut q, &[h(0.102, -0.0440, 0.004 * sd), h(0.103, -0.0540, 0.028 * sd), h(0.088, -0.0730, 0.056 * sd), h(0.070, -0.0760, 0.086 * sd), h(0.062, -0.0560, 0.108 * sd)], 0.0190 * s, 0.0030 * s, 0.006 * s);
                    continue;
                }
                lock(&mut q, &[h(0.098, -0.0465, 0.003 * sd), h(0.094, -0.0520, 0.024 * sd), h(0.078, -0.0600, 0.044 * sd), h(0.072, -0.0600 + drop, 0.060 * sd)], 0.0125 * s, 0.0035 * s, 0.006 * s);
            }
            add.push(q);
        }

        if l.has("wisps") {
            // What some men call a beard: a few long strings, no two alike.
            let mut q = bp();
            for (z, x, y, w) in [(0.000f32, 0.052f32, -0.250f32, 0.0190f32), (0.017, 0.034, -0.205, 0.0165), (-0.017, 0.040, -0.215, 0.0165), (0.034, 0.010, -0.168, 0.0135), (-0.034, 0.012, -0.172, 0.0135)] {
                let a = h(0.066 - 0.5 * z.abs(), -0.092 + 0.4 * z.abs(), z);
                lock(&mut q, &[a, h(0.082 - 0.5 * z.abs(), -0.120, z * 1.2), h(0.066 + x * 0.35, y * 0.78, z * 1.35), h(0.050 + x, y, z * 0.9)], w * s, 0.0030 * s, 0.006 * s);
            }
            for sd in [1.0f32, -1.0] {
                lock(&mut q, &[h(0.100, -0.0440, 0.004 * sd), h(0.097, -0.0500, 0.026 * sd), h(0.084, -0.0680, 0.046 * sd), h(0.090, -0.1050, 0.054 * sd)], 0.0105 * s, 0.0026 * s, 0.005 * s);
            }
            add.push(q);
        }
        add
    }

    /// A tail of hair as long as whoever wears it, bound where it would
    /// spread, so that it swells between the ties; then one loaded brush.
    pub(super) fn whip(&mut self, pts: &[V3], r0: f32, z: u8) {
        let s = self.s;
        let n = pts.len() - 1;
        let at = |t: f32| {
            let x = clamp(t, 0.0, 1.0) * n as f32;
            let i = (x as usize).min(n - 1);
            pts[i].lerp(pts[i + 1], x - i as f32)
        };
        // Eight plaits out of one knot, no two of a length, and a bead on the
        // end of each: black hair is lost on a black page, and the beads are not.
        let mut p = Part::new(mat::HAIR).group(120).cell(0.0074 * s);
        let mut q = Part::new(mat::ACCENT).group(121).cell(0.0074 * s);
        (p.free, q.free) = (true, true);
        for j in 0..8 {
            let a = j as f32 * 0.7854 + 0.3;
            let end = [1.0f32, 0.84, 0.93, 0.78, 0.97, 0.80, 0.90, 0.86][j];
            let way = |t: f32| {
                let x = clamp(t, 0.0, 1.0) * n as f32;
                let i = (x as usize).min(n - 1);
                let d = (pts[i + 1] - pts[i]).norm();
                let side = v3(0.0, 0.0, 1.0);
                let out = side.cross(d).norm();
                // Out of the knot together, and each hangs as it likes.
                let w = r0 * (0.30 + 0.62 * smoothstep(0.02, 0.35, t) + 0.30 * smoothstep(0.55, 1.0, t));
                at(t) + (out * a.sin() * 0.8 + side * a.cos() * 1.15) * (w * (1.0 + 0.22 * (t * 9.0 + j as f32 * 2.1).sin()))
            };
            let m = 24;
            let r = |t: f32| r0 * (0.300 - 0.105 * t) * (1.0 + 0.15 * (t * m as f32 * std::f32::consts::PI).cos());
            for i in 0..m {
                let (u, v) = (end * i as f32 / m as f32, end * (i + 1) as f32 / m as f32);
                p.prims.push(cone(way(u), way(v), r(i as f32 / m as f32), r((i + 1) as f32 / m as f32), 0.0006 * s));
            }
            let (u, v) = (way(end - 0.045), way(end));
            q.prims.push(cone(u, v + (v - u) * 0.35, 0.0165 * s, 0.0150 * s, 0.0));
        }
        self.put(p.zone(z));
        for i in 0..2 {
            let (a, b) = (i as f32 * 0.055, (i + 1) as f32 * 0.055);
            q.prims.push(cone(at(a), at(b), r0 * 0.66, r0 * 0.70, 0.0));
        }
        self.put(q.zone(z));
    }

    /// White water: nine long locks that leave the chin together, break over
    /// the chest, and end each at its own height.
    pub(super) fn seabeard(&mut self, pts: &[V3], r0: f32, z: u8) {
        let s = self.s;
        let n = pts.len() - 1;
        let mut p = Part::new(mat::BEARD).group(105).cell(0.0096 * s);
        p.free = true;
        // It lies on a chest, not in it.
        let at = |t: f32, side: f32, out: f32| {
            let x = clamp(t, 0.0, 1.0) * n as f32;
            let i = (x as usize).min(n - 1);
            let d = (pts[i + 1] - pts[i]).norm();
            let fore = (v3(1.0, 0.0, 0.0) - d * d.x).norm();
            pts[i].lerp(pts[i + 1], x - i as f32) + fore * out + v3(0.0, 0.0, side)
        };
        for (j, (q, end)) in [(0.0f32, 0.80f32), (0.36, 1.0), (-0.36, 0.92), (0.72, 0.82), (-0.72, 0.76), (1.02, 0.66), (-1.02, 0.60), (1.18, 0.46), (-1.18, 0.42)].into_iter().enumerate() {
            let m = 7;
            let lane = |u: f32| {
                let t = u * end;
                // Out to the full width a hand below the chin, then in again,
                // and every tip flicks to its own side.
                let w = r0 * (0.55 + 0.95 * (t * 2.9 + 0.25).sin().max(0.0)) * q + 0.030 * s * q.signum() * (q != 0.0) as i32 as f32 * smoothstep(0.72, 1.0, u);
                at(t, w, 0.034 * s - 0.085 * s * q * q + 0.018 * s * (u * 5.0 + j as f32).sin() * u + 0.036 * s * smoothstep(0.80, 1.0, u))
            };
            let r = |u: f32| r0 * (0.46 - 0.04 * q.abs()) * (1.0 - u * u * u).max(0.0) + 0.0028 * s;
            for i in 0..m {
                let (a, b) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
                p.prims.push(cone(lane(a), lane(b), r(a), r(b), 0.0045 * s));
            }
        }
        self.put(p.bump(Bump::Hair(1.0, 75.0), M3::ID, self.k.head).zone(z));
    }
}
