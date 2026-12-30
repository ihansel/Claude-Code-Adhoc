//! Hands, bare, gloved and bandaged, and one boxing glove.

use super::*;

impl Tailor<'_> {
    /// A boxing glove, as big as a bucket: five pieces of leather and no
    /// fingers. Pairs are cut in the colour of gloves, a single one in the
    /// accent colour, with the cuff the other way about.
    pub(super) fn mitt(&mut self, a: &Limb, sd: f32, i: u8, g: u8) {
        let pair = self.l.hands == "boxing";
        let (skin, trim) = if pair { (mat::GLOVE, mat::TOP) } else { (mat::ACCENT, mat::GLOVE) };
        let hs = self.b.hands * self.s * if self.b.bust > 0.0 { 1.06 } else { 1.20 } * if pair { 0.80 } else { 0.92 };
        let f = &a.end;
        let at = |x: f32, y: f32, z: f32| a.c + f.apply(v3(x, y, z * sd) * hs);
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * hs;
        let pen = Bump::Mitt(hs * 0.5, sd);
        let (z, zw) = (zone::HAND + i, zone::ARM + i);
        // The fist inside is wide and flat; the padding makes it a loaf, full
        // over the knuckles and rolled under towards the palm.
        let loaf = Part::new(skin)
            .add(er(at(-0.004, 0.066, 0.002), r(0.069, 0.070, 0.056), *f, 0.0))
            .add(block(at(-0.004, 0.096, 0.004), r(0.065, 0.045, 0.053), 0.041 * hs, f.mul(&M3::rot_z(-0.10)), 0.020 * hs))
            .add(er(at(-0.006, 0.112, 0.034), r(0.056, 0.036, 0.034), *f, 0.012 * hs))
            .add(cone(at(0.0, -0.012, 0.0), at(0.0, 0.040, 0.0), 0.040 * hs, 0.052 * hs, 0.022 * hs));
        self.put(loaf.zone(z).bump(pen, *f, a.c).group(g + 10).cell(0.0100 * hs));
        let thumb = Part::new(skin)
            .add(cone(at(0.050, 0.022, 0.010), at(0.070, 0.070, 0.016), 0.0230 * hs, 0.0250 * hs, 0.0))
            .add(cone(at(0.070, 0.070, 0.016), at(0.060, 0.104, 0.026), 0.0250 * hs, 0.0205 * hs, 0.008 * hs));
        self.put(thumb.zone(z).bump(pen, *f, a.c).group(g + 12).cell(0.0086 * hs));
        // The cuff flares over the wrappings and ends in a roll.
        let lo = (a.c - a.b).norm();
        let on = |t: f32| a.c + lo * (t * hs);
        let cuff = Part::new(skin).add(cone(on(-0.074), on(0.004), 0.0520 * hs, 0.0420 * hs, 0.0)).slab(a.c, lo, -0.074 * hs, 0.016 * hs);
        self.put(cuff.zone(zw).bump(pen, *f, a.c).group(g + 13).cell(0.0096 * hs));
        self.put(Part::new(trim).add(cone(on(-0.080), on(-0.052), 0.0560 * hs, 0.0535 * hs, 0.0)).slab(a.c, lo, -0.084 * hs, -0.056 * hs).zone(zw).group(g + 14).cell(0.0086 * hs));
        self.put(Part::new(trim).add(ring(on(0.008), lo, 0.0400 * hs, 0.0090 * hs, 0.0)).zone(z).group(g + 15).cell(0.0076 * hs));
    }

    pub(super) fn hand(&mut self, a: &Limb, sd: f32, i: u8, g: u8) {
        let l = self.l;
        let hs = self.b.hands * self.s * if self.b.bust > 0.0 { 1.06 } else { 1.20 };
        let f = &a.end;
        let at = |p: V3| a.c + f.apply(p * hs);
        let z = zone::HAND + i;
        let gloved = matches!(l.hands.as_str(), "gloves" | "wraps" | "gauntlets" | "opera" | "rubbers");
        let m = if gloved { mat::GLOVE } else { mat::SKIN };
        let grow = match l.hands.as_str() {
            "gloves" | "gauntlets" | "opera" => 0.0035,
            "rubbers" => 0.0050,
            "wraps" => 0.002,
            _ => 0.0,
        } * hs;
        // Palm: heel, ball of the thumb, knuckle bridge.
        let mut p = Part::new(m)
            .add(block(at(v3(0.001, 0.045, 0.0)), v3(0.0445, 0.039, 0.0200) * hs, 0.013 * hs, *f, 0.0))
            .add(cone(at(v3(0.0, -0.012, 0.0)), at(v3(0.0, 0.020, 0.0)), 0.029 * hs, 0.032 * hs, 0.020 * hs))
            .add(er(at(v3(0.030, 0.034, 0.013 * sd)), v3(0.021, 0.034, 0.019) * hs, f.mul(&M3::rot_z(-0.5)), 0.010 * hs))
            .add(er(at(v3(-0.030, 0.040, 0.008 * sd)), v3(0.014, 0.034, 0.015) * hs, *f, 0.012 * hs));
        for q in &mut p.prims {
            q.zone = z;
        }
        let r = [0.0, 0.0132, 0.0138, 0.0132, 0.0118];
        for fi in 1..5 {
            let (j, _) = finger(fi, sd, 0.0);
            p.prims.push(block(at(j[0] - v3(0.0, 0.005, 0.0060 * sd)), v3(0.0112, 0.0150, 0.0185) * hs, 0.0060 * hs, *f, 0.003 * hs).of(z));
        }
        for q in &mut p.prims {
            q.grow = grow;
        }
        let half = self.b.hands * 0.5;
        p = p.bump(if l.hands == "wraps" { Bump::Taped(half, sd) } else { Bump::Fist(half, sd) }, *f, a.c);
        self.put(p.group(g).cell(0.0065 * hs));
        for fi in 0..5usize {
            let (j, _) = finger(fi, sd, 0.0);
            let zf = zone::FINGER + i * 10 + fi as u8 * 2;
            let (r0, r1) = if fi == 0 { (0.0182, 0.0152) } else { (r[fi], r[fi] * 0.90) };
            let mut q = Part::new(if l.hands == "wraps" { mat::SKIN } else { m }).group(200 + fi as u8).cell(0.0056 * hs);
            // Fingers are square in section, like a carpenter would cut them.
            for (n, w) in j.windows(2).enumerate() {
                let (a, b) = (w[0], w[1]);
                let d = b - a;
                let m3 = f.mul(&M3::along(d, v3(1.0, 0.0, 0.0)));
                let w = if n == 0 { r0 } else { r1 };
                q.prims.push(Prim { grow, ..block(at(a.lerp(b, 0.5)), v3(w * 1.02, d.len() * 0.5 + w * 0.75, w * 1.10) * hs, w * 0.50 * hs, m3, 0.002 * hs).of(zf + n as u8) });
            }
            self.put(q);
            if l.hands == "fingerless" {
                let d = (j[1] - j[0]).norm();
                let w = Part::new(mat::GLOVE).add(Prim { grow: 0.003 * hs, ..cone(at(j[0]), at(j[1]), r0 * hs, r0 * hs, 0.0) });
                self.put(w.slab(at(j[0]), f.apply(d), -0.02 * hs, 0.028 * hs).zone(zf).group(g + 11).cell(0.0058 * hs));
            }
        }
        if l.hands == "fingerless" {
            let w = Part::new(mat::GLOVE).add(Prim { grow: 0.0045 * hs, ..block(at(v3(0.001, 0.045, 0.0)), v3(0.0445, 0.036, 0.0200) * hs, 0.013 * hs, *f, 0.0) });
            self.put(w.add(Prim { grow: 0.004 * hs, ..cone(at(v3(0.0, -0.012, 0.0)), at(v3(0.0, 0.020, 0.0)), 0.029 * hs, 0.032 * hs, 0.020 * hs) }).zone(z).group(g + 11).cell(0.0065 * hs));
        }
        if matches!(l.hands.as_str(), "gauntlets") {
            for fi in 1..5 {
                let (j, _) = finger(fi, sd, 0.0);
                self.put(Part::new(mat::METAL).add(er(at(j[0] - v3(0.0, 0.004, 0.008 * sd)), v3(0.013, 0.016, 0.014) * hs, *f, 0.0)).zone(z).group(g + 12).cell(0.006 * hs));
            }
        }
        if l.has("rings") {
            for fi in 1..5 {
                let (j, _) = finger(fi, sd, 0.0);
                self.put(Part::new(mat::METAL).add(ring(at(j[0].lerp(j[1], 0.45)), f.apply(j[1] - j[0]), 0.0125 * hs, 0.0045 * hs, 0.0)).zone(zone::FINGER + i * 10 + fi as u8 * 2).group(g + 12).cell(0.0045 * hs));
            }
        }
    }
}
