//! A head: the skull and the face drawn on it, and what is worn in front of it.

use super::*;

impl Tailor<'_> {
    pub(super) fn head(&mut self) {
        self.skull();
        self.hair();
        let mut worn = self.beard();
        worn.extend(self.face_gear());
        worn.extend(self.hat());
        self.out.extend(worn.into_iter().map(|p| p.zone(zone::HEAD)));
    }

    /// Skull, face, ears and neck.
    pub(super) fn skull(&mut self) {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let z = zone::HEAD;
        let (j, n) = (b.jaw, b.nose);
        let fem = b.bust > 0.0;
        let cell = 0.0056 * s;
        let mut p = Part::new(mat::FACE).group(1).cell(cell);
        p.origin = o;
        let br = b.brow * if fem { 0.45 } else { 1.0 };
        let gn = b.gaunt * if fem { 0.6 } else { 1.0 };
        let masked = l.has("mask") || l.has("kerchief") || l.has("gasmask") || matches!(l.hat.as_str(), "diver" | "welder" | "greathelm");
        // The crown grows from the ears up, the chin forwards and down.
        let (cr, ch) = (b.crown, b.chin - 1.0);
        p.prims.extend([
            // Cranium, and a forehead that leans back in one plane.
            e(h(-0.016, 0.036 + 0.050 * (cr - 1.0), 0.0), r(0.088, 0.094 + 0.050 * (cr - 1.0), 0.076), 0.0),
            block(h(0.040, 0.056 + 0.030 * (cr - 1.0), 0.0), r(0.030, 0.036 + 0.030 * (cr - 1.0), 0.047), 0.022 * s, M3::rot_z(0.20), 0.026 * s),
            // The muzzle, and the block of the chin.
            e(h(0.028, -0.034, 0.0), r(0.056, 0.058, 0.050), 0.030 * s),
            e(h(0.046, -0.056, 0.0), r(0.038, 0.028, 0.031), 0.020 * s),
            block(h(0.060 + 0.030 * ch, -0.098 - 0.014 * ch, 0.0), if fem { r(0.018, 0.015, 0.0165 * j) } else { r(0.022 + 0.004 * ch, 0.020 + 0.012 * ch, 0.030 * j) }, if fem { 0.012 } else { 0.010 + 0.010 * ch.max(0.0) } * s, M3::rot_z(-0.10), if fem { 0.016 } else { 0.016 + 0.006 * ch.max(0.0) } * s),
        ]);
        if b.jowls > 0.0 {
            // Fat under the jaw, wider than the head it hangs from, and rolls at
            // the nape where a neck used to be.
            let q = b.jowls;
            p.prims.push(e(h(0.030, -0.118 - 0.012 * q, 0.0), r(0.056 + 0.010 * q, 0.030 + 0.012 * q, 0.054 + 0.022 * q), 0.012 * s));
            p.prims.push(e(h(-0.072 - 0.008 * q, -0.040, 0.0), r(0.030, 0.022 + 0.004 * q, 0.056 + 0.010 * q), 0.010 * s));
            p.prims.push(e(h(-0.078 - 0.012 * q, -0.082, 0.0), r(0.036, 0.024 + 0.004 * q, 0.064 + 0.014 * q), 0.005 * s));
            for sd in [1.0f32, -1.0] {
                p.prims.push(e(h(0.026, -0.072 - 0.006 * q, (0.046 + 0.016 * q) * sd), r(0.044, 0.036 + 0.008 * q, 0.030 + 0.008 * q), 0.014 * s));
            }
        }
        if !masked {
          p.prims.extend([
            // Nose: a flat bridge with an edge each side, then the tip.
            cone(h(0.074, 0.018, 0.0), h(if fem { 0.094 } else { 0.100 } + 0.008 * n, -0.022, 0.0), 0.0080 * s, 0.0098 * s * n, 0.007 * s),
            block(h(if fem { 0.086 } else { 0.092 } + 0.004 * n, -0.004, 0.0), r(0.0085, 0.0230, 0.0058 * n), 0.0025 * s, M3::rot_z(0.44), if fem { 0.007 } else { 0.004 } * s),
            e(h(if fem && l.has("hooknose") { 0.088 } else if fem { 0.096 } else { 0.102 } + 0.008 * n, -0.0235, 0.0), r(0.0120 * n, 0.0095 * n, 0.0098 * n), if fem { 0.009 } else { 0.005 } * s),
            // Lips.
            e(h(if fem { 0.0865 } else { 0.0835 }, -0.0560, 0.0), r(0.0095, if fem { 0.0080 } else { 0.0050 }, if fem { 0.0175 } else { 0.0205 }), 0.005 * s),
            e(h(if fem { 0.0850 } else { 0.0815 + 0.012 * ch.max(0.0) }, -0.0680, 0.0), r(0.0110, if fem { 0.0095 } else { 0.0068 + 0.002 * ch.max(0.0) }, if fem { 0.0150 } else { 0.0175 + 0.004 * ch.max(0.0) }), 0.005 * s),
          ]);
          if l.has("hooknose") {
            // A beak: high at the bridge, and the tip hangs.
            let (x, w) = if fem { (0.099, 0.74) } else { (0.108, 1.0) };
            p.prims.push(cone(h(0.080, 0.014, 0.0), h(x + 0.008 * n, -0.004, 0.0), 0.0085 * w * s, 0.0092 * w * s, 0.006 * s));
            p.prims.push(cone(h(x + 0.008 * n, -0.004, 0.0), h(x + 0.003 + 0.010 * n, if fem { -0.0300 } else { -0.0325 }, 0.0), 0.0092 * w * s, 0.0080 * w * n * s, 0.004 * s));
          }
          if l.has("broadnose") {
            // Low in the bridge, and the wings as wide as an eye.
            p.prims.push(e(h(0.095, -0.0265, 0.0), r(0.0130, 0.0092, 0.0205), 0.006 * s));
          }
          if l.has("fulllips") {
            p.prims.push(e(h(0.0880, -0.0550, 0.0), r(0.0110, 0.0090, 0.0185), 0.004 * s));
            p.prims.push(e(h(0.0865, -0.0685, 0.0), r(0.0125, 0.0105, 0.0170), 0.004 * s));
          }
          if l.has("roundcheeks") {
            for sd in [1.0f32, -1.0] {
                p.prims.push(e(h(0.050, -0.030, 0.041 * sd), r(0.030, 0.027, 0.023), 0.014 * s));
            }
          }
          if l.has("bulbnose") {
            // Every penny of it paid for, a glass at a time.
            p.prims.push(e(h(0.106 + 0.010 * n, -0.0200, 0.0), r(0.0170 * n, 0.0155 * n, 0.0165 * n), 0.005 * s));
          }
          if l.has("brokennose") {
            // Set by somebody in a hurry: flat, wide, and round a corner.
            p.prims.push(cone(h(0.080, 0.014, 0.001), h(0.101, -0.002, 0.0065), 0.0095 * s, 0.0115 * s, 0.004 * s));
            p.prims.push(cone(h(0.101, -0.002, 0.0065), h(0.106, -0.0230, -0.002), 0.0115 * s, 0.0130 * s, 0.004 * s));
            p.prims.push(e(h(0.097, -0.0265, 0.0), r(0.0140, 0.0100, 0.0245 * n.min(1.3)), 0.005 * s));
          }
        }
        for sd in [1.0f32, -1.0] {
            p.prims.extend([
                // The jaw: down from the ear to a corner, then forward to the chin.
                cone(h(-0.012, -0.012, if fem { 0.060 } else { 0.066 } * sd), h(-0.004, if fem { -0.050 } else { -0.062 }, (0.034 + 0.026 * j) * sd), 0.0140 * s, if fem { 0.0135 } else { 0.0165 } * s, 0.018 * s),
                cone(h(-0.004, if fem { -0.052 } else { -0.064 }, (0.034 + 0.026 * j) * sd), h(0.058 + 0.026 * ch, if fem { -0.098 } else { -0.102 - 0.016 * ch }, if fem { 0.007 } else { 0.017 * j } * sd), if fem { 0.0135 } else { 0.0165 } * s, if fem { 0.0120 } else { 0.0150 } * s, 0.014 * s),
                // Cheekbone, running back to the ear as a ridge.
                cone(h(0.066, -0.014, 0.036 * sd), h(0.030, -0.008, 0.062 * sd), 0.0150 * s, 0.0125 * s, 0.012 * s),
                cone(h(0.030, -0.008, 0.062 * sd), h(-0.012, 0.000, 0.071 * sd), 0.0125 * s, 0.0080 * s, 0.010 * s),
                er(h(-0.020, -0.004, 0.082 * sd), r(0.0175, 0.0310, 0.0085), M3::rot_z(0.20).mul(&M3::rot_y(0.38 * sd)), 0.004 * s),
            ]);
            if !masked {
                p.prims.push(e(h(0.0920, -0.0285, 0.0125 * n * sd), r(0.0120, 0.0082, 0.0076 * n), 0.004 * s));
            }
            if b.gaunt > 0.8 {
                // Temples fall in on the old and the hungry.
                p.cuts.push(Cut::Carve(e(h(0.034, 0.040, 0.082 * sd), r(0.026, 0.026, 0.016), 0.0), 0.014 * s));
            }
            // Hollow cheek, then the socket, then the brow that roofs it.
            if fem && b.gaunt > 0.7 {
                p.cuts.push(Cut::Carve(er(h(0.040, -0.050, 0.064 * sd), r(0.030, 0.021, 0.0135), M3::rot_y(0.45 * sd), 0.0), 0.016 * s));
            }
            if !fem {
                p.cuts.push(Cut::Carve(er(h(0.044, -0.048, (0.066 + 0.022 * (j - 1.0).max(0.0) - 0.007 * gn) * sd), r(0.030, 0.024, 0.0110 + 0.0115 * gn), M3::rot_y(0.45 * sd), 0.0), 0.022 * s));
            }
            p.cuts.push(Cut::Carve(e(h(0.103 - 0.004 * br, 0.000, 0.037 * sd), r(0.0290, 0.0150, 0.0250), 0.0), 0.007 * s));
            p.cuts.push(Cut::Outside(er(h(-0.013, 0.000, 0.0935 * sd), r(0.0090, 0.0190, 0.0065), M3::rot_z(0.20), 0.0)));
        }
        // A dent under the lower lip keeps the chin apart.
        p.cuts.push(Cut::Carve(e(h(0.094, -0.0800, 0.0), r(0.0160, 0.0065, 0.0230), 0.0), 0.006 * s));
        // Behind the glass of a lantern there is a flame, and nobody.
        let nobody = l.hat == "lantern";
        if !nobody {
            self.put(p.zone(z));
        }
        // The brow is its own ridge, laid on after the sockets are cut.
        let mut p = Part::new(mat::FACE).group(1).cell(cell);
        p.origin = o;
        for sd in [1.0f32, -1.0] {
            let (a, q) = (0.0085 + 0.0045 * br, 0.0070 + 0.0035 * br);
            p.prims.extend([
                cone(h(0.074 + 0.004 * br, 0.022, 0.006 * sd), h(0.070 + 0.004 * br, 0.026, 0.032 * sd), a * s, a * s, 0.006 * s),
                cone(h(0.070 + 0.004 * br, 0.026, 0.032 * sd), h(0.044, 0.022, 0.058 * sd), a * s, q * s, 0.006 * s),
            ]);
        }
        if !fem && !nobody {
            p.prims.push(block(h(0.048, 0.044, 0.0), r(0.022, 0.024, 0.044), 0.018 * s, M3::rot_z(0.20), 0.014 * s));
            self.put(p.zone(z));
        }
    }

    /// Glasses, masks, earrings, a cigar.
    pub(super) fn face_gear(&mut self) -> Vec<Part> {
        let (l, b) = (self.l, self.b);
        let s = self.s * b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let id = M3::ID;
        let cap = |g: f32| Prim { grow: g * s, ..e(h(-0.016, 0.040, 0.0), r(0.095, 0.099, 0.084), 0.0) };
        let ch = b.chin - 1.0;
        let mut add: Vec<Part> = vec![];
        if l.has("cigar") {
            // Clamped in the near corner of the mouth, and lit.
            let (a, b) = (h(0.080 + 0.010 * ch.max(0.0), -0.0625, 0.016), h(0.190, -0.0500, 0.070));
            let d = (b - a).norm();
            add.push(Part::new(mat::WOOD).add(cone(a, b, 0.0082 * s, 0.0098 * s, 0.0)).cut(Cut::Plane(d, b.dot(d) - 0.004 * s)).group(125).cell(0.0072 * s));
            add.push(Part::new(mat::GLOW).add(er(b - d * (0.002 * s), r(0.0098, 0.0120, 0.0098), M3::along(d, v3(0.0, 1.0, 0.0)), 0.0)).group(126).cell(0.0066 * s));
        }
        if l.has("shades") {
            let mut q = Part::new(mat::INK).group(107).cell(0.0048 * s);
            for sd in [1.0f32, -1.0] {
                q.prims.push(block(h(0.092, 0.003, 0.034 * sd), r(0.0075, 0.0175, 0.0265), 0.007 * s, M3::rot_y(-0.30 * sd).mul(&M3::rot_z(-0.10)), 0.0));
                q.prims.push(cone(h(0.080, 0.012, 0.060 * sd), h(-0.012, 0.010, 0.082 * sd), 0.0042 * s, 0.0042 * s, 0.0));
            }
            q.prims.push(cone(h(0.097, 0.010, -0.010), h(0.097, 0.010, 0.010), 0.0042 * s, 0.0042 * s, 0.0));
            add.push(q);
        }
        if l.has("goggles") {
            let worn = l.has("mask") || l.has("gasmask");
            let y = if worn { 0.004 } else { 0.074 };
            let ax = v3(if worn { 0.0 } else { -0.24 }, 1.0, 0.0).norm();
            add.push(Part::new(mat::LEATHER).add(cap(0.013)).slab(h(0.0, y, 0.0), ax, -0.012 * s, 0.012 * s).group(107).cell(0.0062 * s));
            for sd in [1.0f32, -1.0] {
                let f = M3::rot_y(-0.36 * sd).mul(&M3::rot_z(-1.5708 + if worn { 0.0 } else { 0.42 }));
                let c = h(if worn { 0.090 } else { 0.072 }, y + 0.006, 0.034 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0150 * s, 0.0300 * s, 0.005 * s), f, c, 0.0)).group(108).cell(0.0055 * s));
                add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.010 * s), r(0.0235, 0.0090, 0.0235), f, 0.0)).group(109).cell(0.0055 * s));
            }
        }
        if l.has("eyepatch") {
            add.push(Part::new(mat::INK).add(er(h(0.082, 0.001, 0.036), r(0.0150, 0.0215, 0.0235), M3::rot_y(-0.30), 0.0)).group(107).cell(0.005 * s));
            let ax = v3(-0.05, 0.9, -0.34).norm();
            add.push(Part::new(mat::INK).add(cap(0.0095)).slab(h(0.080, 0.014, 0.034), ax, -0.0055 * s, 0.0055 * s).group(107).cell(0.005 * s));
        }
        if l.has("mask") || l.has("kerchief") {
            let jp = [
                e(h(0.026, -0.044, 0.0), r(0.064, 0.056, 0.062), 0.0),
                e(h(0.078, -0.046, 0.0), r(0.034, 0.034, 0.036), 0.028 * s),
                e(h(0.022, -0.090, 0.0), r(0.056, 0.036, 0.054), 0.028 * s),
                e(h(0.066, -0.098, 0.0), r(0.032, 0.028, 0.036), 0.014 * s),
            ];
            let mut q = Part::new(mat::ACCENT).shell(&jp, 0.009 * s).cut(self.below(h(0.0, -0.016, 0.0).y)).group(110).cell(0.0065 * s);
            if l.has("kerchief") {
                q.prims.push(cone(h(0.066, -0.090, 0.0), h(0.082, -0.168, 0.0), 0.046 * s, 0.010 * s, 0.030 * s));
            }
            add.push(q.bump(Bump::Folds(0.8, 26.0), id, o));
        }
        if l.has("gasmask") {
            let q = Part::new(mat::LEATHER).add(e(h(0.016, 0.006, 0.0), r(0.094, 0.090, 0.080), 0.0)).add(e(h(0.046, -0.058, 0.0), r(0.058, 0.060, 0.058), 0.030 * s));
            add.push(q.cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -h(0.002, 0.0, 0.0).x)).group(107).cell(0.0065 * s));
            add.push(Part::new(mat::BELT).add(cap(0.012)).slab(h(0.0, 0.010, 0.0), v3(0.0, 1.0, 0.0), -0.010 * s, 0.010 * s).group(112).cell(0.0065 * s));
            for sd in [1.0f32, -1.0] {
                let f = M3::rot_y(-0.50 * sd).mul(&M3::rot_z(-1.5708));
                let c = h(0.094, 0.010, 0.039 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0100 * s, 0.0310 * s, 0.004 * s), f, c, 0.0)).group(108).cell(0.0055 * s));
                add.push(Part::new(mat::GLOW).add(er(c + f.y * (0.006 * s), r(0.0240, 0.0110, 0.0240), f, 0.0)).group(109).cell(0.0055 * s));
                let f = M3::rot_y(-0.9 * sd).mul(&M3::rot_z(-1.95));
                let c = h(0.092, -0.070, 0.040 * sd);
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.0260 * s, 0.0290 * s, 0.006 * s), f, c, 0.0)).group(111).cell(0.006 * s));
                add.push(Part::new(mat::INK).add(Prim::new(Shape::Cyl(0.0050 * s, 0.0205 * s, 0.003 * s), f, c + f.y * (0.0265 * s), 0.0)).group(112).cell(0.005 * s));
            }
        }
        if l.has("earrings") {
            for sd in [1.0f32, -1.0] {
                add.push(Part::new(mat::METAL).add(Prim::new(Shape::Torus(0.0110 * s, 0.0030 * s), M3::rot_x(1.5708), h(-0.012, -0.044, 0.086 * sd), 0.0)).group(113).cell(0.0036 * s));
            }
        }
        add
    }
}
