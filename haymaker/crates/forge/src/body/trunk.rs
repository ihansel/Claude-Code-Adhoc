//! What everybody has: a trunk, arms and legs, and what is worn on the feet.

use super::*;

impl Tailor<'_> {
    pub(super) fn trunk(&mut self) {
        let (b, s) = (self.b, self.s);
        let (cw, ww, hw, mu, tl) = (b.chest, b.waist, b.hips, b.muscle, b.torso_len);
        let fem = b.bust > 0.0;
        let mut t = vec![
            // Rib cage, shoulder girdle, waist, pelvis.
            e(self.ch(-0.006, 0.026, 0.0), self.v(0.128 * cw, 0.160 * tl, 0.156 * cw), 0.0),
            e(self.ch(-0.024, 0.112 * tl, 0.0), self.v(0.088 * cw, 0.066, 0.200 * b.shoulders), 0.050 * s),
            er(self.k.pelvis.lerp(self.k.chest, 0.42), self.v(0.094 * ww, 0.150, 0.114 * ww), M3::ID, 0.070 * s),
            e(self.pe(-0.004, 0.002, 0.0), self.v(0.104, 0.088, 0.136 * hw), 0.060 * s),
        ];
        for sd in [1.0f32, -1.0] {
            // Lats, flaring up into the armpit.
            t.push(er(self.ch(-0.040, 0.000, 0.126 * cw * (0.8 + 0.2 * mu) * sd), self.v(0.062, 0.142, 0.046), M3::rot_x(-0.20 * sd), 0.040 * s));
            if fem {
                let r = 0.058 * (0.7 + 0.5 * b.bust);
                t.push(e(self.ch(0.076 * cw + 0.012, 0.020, 0.066 * sd), self.v(r, r * 0.96, r * 1.04), 0.026 * s));
            } else {
                // Pectorals are slabs: flat in front, square underneath.
                let f = M3::rot_y(-0.36 * sd).mul(&M3::rot_z(0.10)).mul(&M3::rot_x(0.12 * sd));
                t.push(block(self.ch(0.080 * cw, 0.066, 0.078 * cw * sd), self.v(0.034, 0.056, 0.082 * cw), 0.026 * s, f, 0.017 * s / (0.45 + 0.55 * mu)));
            }
            // Glutes, trapezius.
            t.push(e(self.pe(-0.050, -0.050, 0.068 * hw * sd), self.v(0.078, 0.090, 0.076), 0.045 * s));
            let sh = if sd > 0.0 { self.k.arm_r.a } else { self.k.arm_l.a };
            let m = 0.55 + 0.45 * mu;
            t.push(cone(self.k.neck + self.v(-0.034, 0.058 + 0.016 * m, 0.024 * sd), sh + self.v(-0.014, 0.036, -0.024 * sd), 0.052 * s * m * if fem { 0.56 } else { 1.0 }, if fem { 0.032 } else { 0.040 } * s, 0.040 * s));
        }
        if b.belly > 0.0 {
            let q = b.belly;
            t.push(e(self.k.pelvis.lerp(self.k.chest, 0.46) + self.v(0.028 + 0.048 * q, -0.010 * q, 0.0), self.v(0.115 + 0.068 * q, 0.140 + 0.035 * q, 0.140 + 0.050 * q), 0.090 * s));
        }
        // Detail that would only push through cloth is left off under cloth.
        let tight = matches!(self.l.top.as_str(), "bare" | "crop" | "none" | "tank" | "singlet") || self.l.has("tight");
        let mut p = Part::new(mat::SKIN).cell(0.0110 * s);
        if self.l.top == "bare" && !fem && b.belly >= 0.4 {
            p = p.bump(Bump::Gut(s * 0.5, self.l.has("loadline")), M3::ID, self.k.chest);
        }
        if self.l.top == "bare" && !fem && b.belly < 0.4 {
            p = p.bump(Bump::Chest(s * 0.25 * (1.0 + cw), if fem { -1.0 } else { 1.0 }), M3::ID, self.k.chest);
        }
        if mu > 0.4 && b.belly < 0.4 && tight && !fem {
            // Abdominals in three rows, obliques, serratus, the line of the back.
            for sd in [1.0f32, -1.0] {
                for (i, y) in [0.26, 0.45, 0.64].iter().enumerate() {
                    let c = self.k.pelvis.lerp(self.k.chest, *y) + self.v(0.082 * ww + 0.008 * i as f32, 0.0, 0.034 * sd);
                    p.prims.push(block(c, self.v(0.020 * mu.min(1.2), 0.029, 0.029), 0.013 * s, M3::rot_y(-0.30 * sd), 0.008 * s));
                }
                p.prims.push(cone(self.pe(0.044, 0.060, 0.092 * ww * sd), self.ch(0.044, -0.090, 0.106 * cw * sd), 0.038 * s, 0.030 * s, 0.012 * s));
                // Serratus: three teeth under the arm.
                for i in 0..3 {
                    let q = i as f32;
                    p.prims.push(er(self.ch(0.066 * cw - 0.006 * q, -0.014 - 0.036 * q, 0.132 * cw * sd - 0.005 * q * sd), self.v(0.032, 0.013, 0.016), M3::rot_y(-0.5 * sd).mul(&M3::rot_z(-0.45)), 0.007 * s));
                }
                p.prims.push(cone(self.pe(-0.078, 0.070, 0.030 * sd), self.ch(-0.095, 0.040, 0.040 * sd), 0.030 * s, 0.036 * s, 0.020 * s));
                p.prims.push(er(self.ch(-0.092, 0.060, 0.088 * cw * sd), self.v(0.040, 0.075, 0.055), M3::rot_x(0.3 * sd), 0.022 * s));
                p.prims.push(cone(self.ch(0.075, 0.128, 0.020 * sd), if sd > 0.0 { self.k.arm_r.a } else { self.k.arm_l.a } + self.v(0.02, 0.020, -0.040 * sd), 0.012 * s, 0.013 * s, 0.014 * s));
            }
        }
        t.extend(std::mem::take(&mut p.prims));
        self.torso = t.clone();
        p.prims = t;
        if self.l.hat == "diver" {
            self.put(p.group(1));
            return;
        }
        // Neck, with the two straps that run to the breastbone.
        let r = if fem { 0.043 } else { 0.061 } * s * b.neck;
        let top = self.k.head + self.v(-0.028, -0.050, 0.0);
        p.prims.push(cone(self.k.neck + self.v(-0.022, -0.030, 0.0), top, r * 1.14, (r * 0.96).min((0.034 + 0.026 * b.jaw) * s * b.head), 0.028 * s));
        for sd in [1.0f32, -1.0] {
            if sd > 0.0 {
                p.prims.push(cone(self.k.neck + self.v(0.028, -0.020, 0.0), self.k.head + self.v(0.006, -0.086, 0.0), if fem { 0.022 } else { 0.030 } * s * b.neck.min(1.3), if fem { 0.018 } else { 0.024 } * s * b.neck.min(1.3), 0.020 * s));
            }
            p.prims.push(cone(self.k.neck + self.v(0.046, -0.012, 0.014 * sd), self.k.head + self.v(-0.030, -0.040, if fem { 0.040 } else { 0.056 } * sd * b.neck.min(1.05)), if fem { 0.009 } else { 0.013 } * s, if fem { 0.012 } else { 0.018 } * s, 0.012 * s));
        }
        if self.l.has("turtle") {
            let q = Part::new(mat::TOP).shell(&p.prims[p.prims.len() - 4..], 0.0055 * s).slab(self.k.neck, (top - self.k.neck).norm(), -0.050 * s, 0.052 * s);
            self.put(q.group(43).zone(zone::CHEST).cell(0.0080 * s));
        }
        self.put(p.group(1));
    }

    pub(super) fn arms(&mut self) {
        let (l, b, s) = (self.l, self.b, self.s);
        let mu = b.muscle;
        let q = 0.45 + 0.55 * mu;
        for (i, (a, sd)) in [(self.k.arm_r, 1.0f32), (self.k.arm_l, -1.0)].into_iter().enumerate() {
            let z = zone::ARM + i as u8;
            let (ar, fr) = (b.arms, b.forearms);
            let up = (a.b - a.a).norm();
            let lo = (a.c - a.b).norm();
            let (lu, lf) = ((a.b - a.a).len(), (a.c - a.b).len());
            let front = (v3(1.0, 0.0, 0.0) - up * up.x).norm();
            let out = (v3(0.0, 0.0, sd) - up * (up.z * sd)).norm();
            let on = |t: f32, f: f32, o: f32| a.a + up * (lu * t) + front * (f * s) + out * (o * s);
            let fo = |t: f32, f: f32, o: f32| a.b + lo * (lf * t) + front * (f * s) + out * (o * s);
            let along = |r: V3| (r * s, M3::along(up, front));
            let el = |c: V3, r: V3, k: f32| {
                let (r, m) = along(r);
                er(c, r, m, k)
            };
            let upper = vec![
                // Deltoid cap in three heads, humerus, biceps, triceps.
                el(on(0.06, 0.0, 0.014), v3(0.072 * ar, 0.090 * ar, 0.066 * ar), 0.0),
                el(on(0.12, 0.032 * ar, 0.006), v3(0.040 * ar, 0.078 * ar, 0.046 * ar), 0.012 * s),
                el(on(0.12, -0.034 * ar, 0.006), v3(0.042 * ar, 0.076 * ar, 0.046 * ar), 0.014 * s),
                cone(a.a, a.b, 0.048 * ar * s, 0.036 * ar * s, 0.022 * s),
                el(on(0.62, 0.026 * ar * q, -0.004), v3(0.044 * ar * q, 0.076, 0.042 * ar * q), 0.011 * s),
                el(on(0.53, -0.028 * ar * q, 0.012), v3(0.040 * ar * q, 0.090, 0.036 * ar * q), 0.012 * s),
                el(on(0.56, -0.022 * ar * q, -0.018), v3(0.035 * ar * q, 0.084, 0.030 * ar * q), 0.012 * s),
            ];
            let fore = vec![
                cone(a.b, a.c, 0.038 * fr * s, 0.026 * fr * s, 0.016 * s),
                // The meat of the forearm sits high and drops away to the wrist.
                er(fo(0.20, 0.016, 0.016), v3(0.041 * fr, 0.092, 0.040 * fr) * s, M3::along(lo, front), 0.013 * s),
                er(fo(0.28, -0.002, -0.016), v3(0.040 * fr, 0.086, 0.036 * fr) * s, M3::along(lo, front), 0.014 * s),
                er(fo(0.0, -0.030, 0.0), v3(0.020, 0.028, 0.022) * s, M3::along(lo, front), 0.014 * s),
                er(fo(0.97, 0.0, 0.0), v3(0.030, 0.030, 0.023) * (s * fr), M3::along(lo, front), 0.016 * s),
            ];
            let g = 2 + i as u8;
            let mut p = Part::new(mat::SKIN).all(&upper).all(&fore).zone(z).group(g).cell(0.0095 * s);
            if l.has("anchor") && sd > 0.0 {
                p = p.bump(Bump::Anchor(s * 0.5, sd), M3::along(up, front), a.a);
            } else if mu > 0.7 || b.belly > 1.0 {
                p = p.bump(Bump::Sinew(s * 0.5, sd), M3::along(up, front), a.a);
            }
            if (l.has("tattoo") || l.has("blackwork")) && sd > 0.0 {
                p = p.bump(Bump::Ink(if l.has("blackwork") { 0.06 } else { 0.05 }), M3::along(up, front), a.a);
            }
            self.put(p);
            let mitt = l.hands == "boxing" || sd > 0.0 && l.has("mitt");
            if mitt {
                self.mitt(&a, sd, i as u8, g);
            } else {
                self.hand(&a, sd, i as u8, g);
            }

            let cuff = |m: u8, from: f32, to: f32, grow: f32| Part::new(m).shell(&fore, grow * s).slab(a.b, lo, lf * from, lf * to).zone(z).group(g + 20).cell(0.009 * s);
            match l.hands.as_str() {
                "wraps" => self.put(cuff(mat::GLOVE, if l.has("longwraps") { 0.12 } else { 0.50 }, if mitt { 0.70 } else { 1.06 }, 0.006).bump(Bump::Wrap(0.026), M3::along(lo, front), a.b)),
                "gloves" => {
                    self.put(cuff(mat::GLOVE, 0.72, 1.05, 0.010));
                    self.put(cuff(mat::GLOVE, 0.66, 0.76, 0.016));
                }
                "gauntlets" => {
                    self.put(cuff(mat::METAL, 0.30, 1.0, 0.016));
                    self.put(cuff(mat::LEATHER, 0.26, 0.36, 0.021));
                    self.put(cuff(mat::LEATHER, 0.80, 0.90, 0.021));
                }
                "opera" => {
                    // To the middle of the upper arm, and not a crease in it.
                    self.put(Part::new(mat::GLOVE).shell(&fore, 0.0045 * s).shell(&upper, 0.0045 * s).cut(Cut::Plane(-up, -(a.a.dot(up) + lu * 0.52))).cut(Cut::Plane(lo, a.b.dot(lo) + lf * 1.04)).zone(z).group(g + 20).cell(0.009 * s));
                    self.put(Part::new(mat::GLOVE).shell(&upper, 0.0085 * s).slab(on(0.54, 0.0, 0.0), up, -0.008 * s, 0.008 * s).zone(z).group(g + 21).cell(0.008 * s));
                }
                "fingerless" => self.put(cuff(mat::GLOVE, 0.86, 1.05, 0.007)),
                _ => {}
            }
            if l.has("bracers") && l.hands != "gauntlets" {
                self.put(cuff(mat::METAL, 0.30, 0.92, 0.014));
                self.put(cuff(mat::LEATHER, 0.44, 0.52, 0.018));
                self.put(cuff(mat::LEATHER, 0.72, 0.80, 0.018));
            }
            if l.has("armband") && sd > 0.0 {
                self.put(Part::new(mat::ACCENT).shell(&upper, 0.007 * s).slab(a.a, up, lu * 0.46, lu * 0.62).zone(z).group(g + 21).cell(0.009 * s));
            }

            // Sleeves: 0 none, 0.5 to the elbow, 1 to the wrist.
            let sleeve = |m: u8, len: f32, grow: f32, pat: Bump, loose: f32| -> Vec<Part> {
                let mut v = vec![];
                let f = M3::along(up, front);
                let mut p = Part::new(m).shell(&upper, grow * s);
                if len > 0.5 {
                    let fl = (len - 0.5) * 2.0;
                    p = p.shell(&fore, (grow * 0.92) * s);
                    let mut r = vec![];
                    // Clear of the elbow, where they would tangle when it bends:
                    // the folds that belong there are drawn.
                    rucks(&mut r, a.a, a.b, (0.066 * ar * s + grow * s, 0.050 * ar.sqrt() * s + grow * s), (0.44, 0.76), 2, loose * 0.55 * s, 3 + i as u32, z);
                    rucks(&mut r, a.b, a.c, (0.054 * fr.powf(0.8) * s + grow * s, 0.040 * fr.powf(0.6) * s + grow * s), ((fl * 0.92 - 0.62).max(0.28), fl * 0.92), if fl > 0.6 { 3 } else { 1 }, loose * s, 9 + i as u32, z);
                    p = p.all(&r).cut(Cut::Plane(lo, a.b.dot(lo) + lf * fl));
                } else {
                    // Short sleeves stand off the arm at the hem.
                    let t = len * 2.0;
                    p.prims.push(Prim { k: 0.03 * s, ..cone(on(t * 0.4, 0.0, 0.0), on(t * 1.15, 0.0, 0.004), 0.060 * ar * s, (0.056 * ar + grow + 0.008) * s, 0.0) });
                    p = p.cut(Cut::Plane(up, a.a.dot(up) + lu * t));
                }
                v.push(p.zone(z).bump(pat, f, a.a).group(if l.has("tight") && m == mat::TOP { 40 } else { g + 30 }).cell(0.0105 * s));
                if len <= 0.5 {
                    let t = len * 2.0;
                    v.push(Part::new(m).add(cone(on(t * 0.4, 0.0, 0.0), on(t * 1.15, 0.0, 0.004), 0.060 * ar * s, (0.060 * ar + grow + 0.010) * s, 0.0)).shell(&upper[..4], (grow + 0.003) * s).slab(on(t, 0.0, 0.0), up, -0.018 * s, 0.004 * s).zone(z).group(g + 31).cell(0.009 * s));
                } else if len < 0.95 {
                    // Pushed up over the forearm.
                    let c = a.b + lo * (lf * (len - 0.5) * 2.0);
                    let mut r = vec![];
                    rucks(&mut r, a.b, a.c, (0.056 * fr.powf(0.8) * s + grow * s, 0.046 * fr.powf(0.6) * s + grow * s), ((len - 0.5) * 2.0 - 0.18, (len - 0.5) * 2.0), 3, (loose + 0.004) * s, 21, z);
                    v.push(Part::new(m).shell(&fore, (grow + 0.010) * s).all(&r).slab(c, lo, -0.045 * s, 0.012 * s).zone(z).group(g + 40).cell(0.009 * s));
                } else {
                    v.push(Part::new(if m == mat::OVER { mat::OVER2 } else { m }).shell(&fore, (grow + 0.006) * s).slab(a.c, lo, -0.050 * s, -0.004 * s).zone(z).group(g + 40).cell(0.009 * s));
                }
                v
            };
            let folds = |a: f32| if a > 0.5 { Bump::Crook(lu, sd) } else { Bump::Folds(a, 15.0) };
            let pat = self.top_pattern();
            // Nobody sees a sleeve inside a sleeve.
            let covered = matches!(l.over.as_str(), "jacket" | "coat" | "robe" | "oilskin") && l.sleeve >= if l.top == "tee" { 0.40 } else { 0.95 };
            let v = match l.top.as_str() {
                _ if covered => vec![],
                "tee" => sleeve(mat::TOP, 0.30, 0.012, pat.unwrap_or(Bump::Folds(0.6, 15.0)), 0.004),
                "longsleeve" => sleeve(mat::TOP, if l.hands == "gauntlets" { 0.64 } else { 0.98 }, if l.has("tight") { 0.0050 } else { 0.009 } + 0.016 * (ar - 1.0).max(0.0), pat.unwrap_or(folds(if l.has("tight") { 0.2 } else { 0.6 })), if l.has("tight") { 0.002 } else { 0.006 }),
                "hoodie" => sleeve(mat::TOP, 0.98, 0.018, pat.unwrap_or(folds(0.8)), 0.009),
                "mail" => sleeve(mat::TOP, if l.hands == "gauntlets" { 0.64 } else { 0.90 }, 0.0115, Self::mail_print(), 0.004),
                "shirt" => sleeve(mat::TOP, 0.74, 0.014, pat.unwrap_or(folds(0.8)), 0.007),
                _ => vec![],
            };
            self.out.extend(v);
            if matches!(l.over.as_str(), "jacket" | "coat" | "robe" | "oilskin") && l.sleeve > 0.0 {
                let pat = if l.sleeve > 0.5 && l.has("bands") { Bump::Banded(lu, sd, l.sleeve > 0.9) } else if l.sleeve > 0.5 { folds(0.9) } else { Bump::Folds(0.9, 15.0) };
                let v = sleeve(mat::OVER, l.sleeve, 0.021, pat, 0.010);
                self.out.extend(v);
            }
            if (sd > 0.0 && l.has("padr")) || (sd < 0.0 && l.has("padl")) {
                // A dome over the ball of the shoulder and a rolled edge under it,
                // as big as the arm that has to go through them.
                let g2 = 0.46 + 0.78 * ar;
                let tip = M3::rot_x(0.34 * sd);
                let c = a.a + self.v(0.0, 0.038 * g2, 0.026 * g2 * sd);
                let ax = tip.apply(v3(0.0, 1.0, 0.0));
                self.put(Part::new(mat::METAL).add(er(c, self.v(0.100, 0.086, 0.094) * g2, tip, 0.0)).cut(Cut::Plane(-ax, -(c.dot(ax) - 0.022 * g2 * s))).zone(zone::PAD + i as u8).group(g + 50).cell(0.0115 * s));
                self.put(Part::new(mat::METAL).add(er(c, self.v(0.108, 0.094, 0.102) * g2, tip, 0.0)).slab(c, ax, -0.036 * g2 * s, -0.018 * g2 * s).zone(zone::PAD + i as u8).group(g + 51).cell(0.0115 * s));
            }
            if l.has("spikes") {
                // A leather cap on each shoulder, and three reasons to keep off it.
                let g2 = 0.42 + 0.60 * ar;
                let c = a.a + self.v(0.0, 0.030 * g2, 0.018 * g2 * sd);
                let r = self.v(0.094, 0.084, 0.090) * g2;
                let ax = v3(0.0, 0.94, 0.34 * sd);
                self.put(Part::new(mat::LEATHER).add(e(c, r, 0.0)).cut(Cut::Plane(-ax, -(c.dot(ax) - 0.004 * s))).zone(zone::PAD + i as u8).group(g + 50).cell(0.0145 * s));
                let mut q = Part::new(mat::METAL).zone(zone::PAD + i as u8).group(g + 51).cell(0.0076 * s);
                for (x, y, w) in [(0.62f32, 0.72f32, 0.42f32), (-0.56, 0.80, 0.30), (0.04, 0.62, 0.86)] {
                    let d = v3(x, y, w * sd).norm();
                    let p = c + d.mul_el(r);
                    q.prims.push(cone(p - d * (0.012 * s), p + d * (0.086 * s), 0.0225 * s, 0.0050 * s, 0.0).of(zone::PAD + i as u8));
                }
                self.put(q);
            }
        }
    }

    pub(super) fn legs(&mut self) {
        let (l, b, s, k) = (self.l, self.b, self.s, *self.k);
        let kind = l.legs.as_str();
        let loose: f32 = match kind {
            "cargo" => 0.021,
            "tights" => 0.004,
            "shorts" | "trunks" => 0.022,
            "overalls" => 0.019,
            "baggy" => 0.034,
            _ => 0.0125,
        };
        let short = matches!(kind, "shorts" | "trunks");
        let bells = kind == "bells";
        let tuck: f32 = match l.shoes.as_str() {
            _ if bells => 1.02,
            "boots" => 0.50,
            "waders" => 0.12,
            _ => 0.94,
        };
        let folds = match kind {
            "tights" => Bump::None,
            "camo" => Bump::Camo(0.11),
            _ => Bump::Trews(0.0, 1.0),
        };
        let folds = if l.has("legcamo") { Bump::Camo(0.11) } else if l.has("legplaid") { Bump::Plaid(0.092) } else { folds };
        let mut seat = Part::new(mat::LEGS).shell(&self.torso[2..4], loose.max(0.010) * s).cell(0.0115 * s);
        let glutes: Vec<Prim> = self.torso.iter().filter(|p| matches!(p.shape, Shape::Ellipsoid(r) if (r.y - 0.090 * s).abs() < 1e-5 && (r.x - 0.078 * s).abs() < 1e-5)).copied().collect();
        seat = seat.shell(&glutes, loose.max(0.010) * s);
        let mu = 0.45 + 0.55 * b.muscle;
        for (i, (g, sd)) in [(k.leg_r, 1.0f32), (k.leg_l, -1.0)].into_iter().enumerate() {
            let z = zone::LEG + i as u8;
            let gid = 60 + i as u8;
            let (t, c) = (b.thighs, b.calves);
            let up = (g.b - g.a).norm();
            let lo = (g.c - g.b).norm();
            let (lu, lf) = ((g.b - g.a).len(), (g.c - g.b).len());
            let on = |u: f32, x: f32, o: f32| g.a + up * (lu * u) + v3(x, 0.0, o * sd) * s;
            let sh = |u: f32, x: f32, o: f32| g.b + lo * (lf * u) + v3(x, 0.0, o * sd) * s;
            let thigh = vec![
                cone(g.a, g.b, 0.082 * t * s, 0.052 * t * s, 0.0),
                e(on(0.44, 0.040 * t, 0.012), self.v(0.050 * t * mu, 0.150, 0.054 * t), 0.018 * s),
                e(on(0.74, 0.030 * t, -0.024), self.v(0.036 * t * mu, 0.066, 0.034 * t), 0.014 * s),
                e(on(0.52, 0.010, 0.040 * t), self.v(0.050 * t, 0.140, 0.036 * t * mu), 0.024 * s),
                e(on(0.44, -0.040 * t, 0.0), self.v(0.048 * t, 0.135, 0.056 * t), 0.026 * s),
            ];
            let calf = vec![
                cone(g.b, g.c, 0.046 * c * s, 0.031 * c * s, 0.018 * s),
                e(sh(0.27, -0.030 * c, 0.015), self.v(0.042 * c * mu, 0.092, 0.036 * c * mu), 0.012 * s),
                e(sh(0.32, -0.027 * c, -0.015), self.v(0.041 * c * mu, 0.086, 0.033 * c * mu), 0.012 * s),
                e(sh(0.0, 0.024, 0.0), self.v(0.030 * t, 0.040, 0.034 * t), 0.018 * s),
                e(sh(0.97, 0.0, 0.0), self.v(0.034, 0.028, 0.038), 0.014 * s),
            ];
            let peg = i == 0 && l.has("peg");
            self.put(if peg { Part::new(mat::SKIN).all(&thigh) } else { Part::new(mat::SKIN).all(&thigh).all(&calf) }.zone(z).group(gid).cell(0.0115 * s));
            // The seat borrows the top of each thigh.
            seat = seat.add(Prim { grow: loose * s, k: 0.030 * s, ..cone(g.a, on(0.36, 0.0, 0.0), 0.084 * t * s, 0.074 * t * s, 0.0) }.of(z));

            let mut p = Part::new(mat::LEGS).shell(&thigh, loose * s);
            if short {
                let e1 = if kind == "trunks" { 0.42 } else { 0.86 };
                p.prims.push(Prim { k: 0.030 * s, ..cone(on(0.10, 0.0, 0.0), on(e1 + 0.05, 0.0, 0.004), 0.092 * t * s, 0.100 * t * s, 0.0) });
                p = p.cut(Cut::Plane(up, on(e1, 0.0, 0.0).dot(up)));
                self.put(Part::new(mat::LEGS2).add(cone(on(0.10, 0.0, 0.0), on(e1 + 0.05, 0.0, 0.004), (0.092 * t + 0.003) * s, (0.100 * t + 0.003) * s, 0.0)).shell(&thigh, (loose + 0.003) * s).slab(on(e1, 0.0, 0.0), up, -0.024 * s, 0.003 * s).zone(z).group(64).cell(0.0105 * s));
            } else {
                if !peg {
                    p = p.shell(&calf, loose * 1.05 * s);
                }
                if kind != "tights" && !peg {
                    let mut r = vec![];
                    let w = loose + 0.004;
                    // Behind the knee and stacked on the boot, where they show in the
                    // outline. The long folds between are drawn.
                    rucks(&mut r, g.a, g.b, ((0.080 * t + w) * s, (0.056 * t + w) * s), (0.80, 0.99), 2, 0.009 * s, 31 + i as u32, z);
                    rucks(&mut r, g.b, g.c, ((0.060 * c + w) * s, (0.052 * c + w) * s), ((tuck - 0.34).max(0.0), tuck - 0.02), 3, 0.014 * s, 43 + i as u32, z);
                    if bells {
                        // Tight to the knee, and then a sail to each foot.
                        r.push(cone(sh(0.24, 0.0, 0.004), sh(1.06, -0.004, 0.006), (0.050 * c + loose) * s, 0.112 * s, 0.030 * s));
                    }
                    if kind == "baggy" {
                        r.push(e(sh(tuck - 0.20, -0.004, 0.006), self.v(0.082, 0.100, 0.080), 0.030 * s));
                    }
                    p = p.all(&r);
                }
                p = p.cut(if peg { Cut::Plane(up, on(0.93, 0.0, 0.0).dot(up)) } else { Cut::Plane(lo, sh(tuck, 0.0, 0.0).dot(lo)) });
            }
            let folds = if let Bump::Trews(..) = folds { Bump::Trews(lu, sd) } else { folds };
            self.put(p.zone(z).bump(if l.has("stripe") { Bump::Piping(0.022) } else { folds }, M3::along(up, v3(1.0, 0.0, 0.0)), g.a).group(62).cell(0.0115 * s));
            if kind == "cargo" || l.has("pockets") {
                let c0 = on(0.62, 0.004, 0.084 * t + loose * 0.6);
                let f = M3::along(-up, v3(1.0, 0.0, 0.0));
                self.put(Part::new(mat::LEGS).add(block(c0, self.v(0.050, 0.058, 0.022), 0.012 * s, f, 0.0)).zone(z).group(63).cell(0.009 * s));
                self.put(Part::new(mat::LEGS2).add(block(c0 - up * (0.046 * s), self.v(0.053, 0.016, 0.027), 0.008 * s, f, 0.0)).zone(z).group(64).cell(0.008 * s));
            }
            if l.has("kneepads") {
                let c0 = sh(0.0, 0.040 + loose * 0.6, 0.0);
                self.put(Part::new(mat::METAL).add(e(c0, self.v(0.032, 0.060, 0.050), 0.0)).add(e(c0 + self.v(-0.004, 0.050, 0.0), self.v(0.026, 0.030, 0.044), 0.010 * s)).zone(z).group(65).cell(0.008 * s));
                for y in [-0.040, 0.040] {
                    self.put(Part::new(mat::LEATHER).shell(&calf, (loose + 0.006) * s).shell(&thigh[..1], (loose + 0.004) * s).slab(sh(0.0, 0.0, 0.0) + v3(0.0, y * s, 0.0), v3(0.0, 1.0, 0.0), -0.010 * s, 0.010 * s).zone(z).group(66).cell(0.009 * s));
                }
            }
            if peg {
                self.peg(&g, up, t, z);
                continue;
            }
            self.shoe(&g, &calf, lo, lf, z, i as u8);
        }
        let y = self.waist();
        let pat = if let Bump::Trews(..) = folds { Bump::None } else { folds };
        self.put(seat.cut(self.below(y)).bump(pat, M3::ID, k.pelvis).group(62));
        if l.has("hull") {
            // Chest waders on a man who fills them: one great ball of rubber.
            let (c, top) = (k.pelvis.lerp(k.chest, 0.46), self.ch(0.0, 0.012, 0.0).y);
            let grow = loose.max(0.014);
            let q = self.cloth(mat::LEGS, grow).cut(self.below(top)).cut(self.above(k.pelvis.y - 0.06 * s));
            self.put(q.bump(Bump::Cloth(s * 0.5 * (0.60 + 0.20 * b.belly), l.printed()), M3::ID, c).group(62));
            self.put(self.cloth(mat::LEGS, grow + 0.012).slab(v3(0.0, top, 0.0), v3(0.0, 1.0, 0.0), -0.016 * s, 0.012 * s).group(63).cell(0.0095 * s));
            for sd in [1.0f32, -1.0] {
                let at = self.onto(v3(0.6 * s, top - 0.022 * s, 0.088 * b.chest * sd * s), v3(-1.0, 0.0, 0.0), grow + 0.014);
                self.put(Part::new(mat::METAL).add(e(at, self.v(0.012, 0.024, 0.024), 0.0)).group(81).cell(0.0060 * s));
            }
        }
        if kind == "overalls" {
            let q = self.cloth(mat::LEGS, 0.0165).cut(self.below(self.ch(0.0, 0.060, 0.0).y)).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(k.chest.x - 0.03 * s)));
            self.put(q.slab(k.chest, v3(0.0, 0.0, 1.0), -0.126 * s * b.chest, 0.126 * s * b.chest).bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()), M3::ID, k.chest).group(62));
            let pk = block(self.ch(0.126 * b.chest + 0.016 + b.belly * 0.050, 0.0, 0.0), self.v(0.014, 0.036, 0.050), 0.008 * s, M3::ID, 0.0);
            self.put(Part::new(mat::LEGS).add(pk).group(63).cell(0.009 * s));
            for sd in [1.0f32, -1.0] {
                let q = self.cloth(mat::LEGS, 0.0180).slab(self.ch(0.0, 0.0, 0.092 * sd), v3(0.0, 0.0, 1.0), -0.021 * s, 0.021 * s);
                self.put(q.cut(self.above(y)).group(72));
                self.put(Part::new(mat::METAL).add(e(self.ch(0.134 * b.chest + 0.018 + b.belly * 0.016, 0.050, 0.092 * sd), self.v(0.012, 0.017, 0.017), 0.0)).group(71).cell(0.006 * s));
            }
        }
        if l.has("belt") {
            let grow = loose.max(0.010) + 0.007;
            self.put(self.cloth(mat::BELT, grow).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.022 * s, 0.018 * s).group(73).zone(zone::HIPS).cell(0.010 * s));
            let x = 0.106 * b.waist.max(0.95) + grow + if b.belly > 0.0 { 0.046 * b.belly } else { 0.0 };
            let bk = v3(x * s, y - 0.002 * s, 0.0);
            if l.has("title") {
                // The champion's plate: a gold shield and two bars beside it.
                let mut q = Part::new(mat::METAL).add(er(bk + self.v(0.006, 0.006, 0.0), self.v(0.016, 0.058, 0.066), M3::ID, 0.0)).add(block(bk + self.v(0.004, 0.006, 0.0), self.v(0.010, 0.040, 0.066), 0.010 * s, M3::ID, 0.008 * s));
                q.prims.push(ring(bk + self.v(0.018, 0.006, 0.0), v3(1.0, 0.0, 0.0), 0.030 * s, 0.006 * s, 0.003 * s));
                self.put(q.zone(zone::HIPS).group(74).cell(0.0060 * s));
                for sd in [1.0f32, -1.0] {
                    let q = self.cloth(mat::METAL, grow + 0.012).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.030 * s, 0.030 * s).slab(v3(0.0, 0.0, 0.098 * s * sd), v3(0.0, 0.0, 1.0), -0.020 * s, 0.020 * s).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), 0.0));
                    self.put(q.zone(zone::HIPS).group(76).cell(0.007 * s));
                }
            }
            if l.has("disc") {
                // A ship's button the size of a fist.
                let q = Part::new(mat::METAL).add(er(bk + self.v(0.002, 0.0, 0.0), self.v(0.014, 0.036, 0.036), M3::ID, 0.0));
                self.put(q.zone(zone::HIPS).group(74).cell(0.0055 * s));
                self.put(Part::new(mat::METAL).add(ring(bk + self.v(0.008, 0.0, 0.0), v3(1.0, 0.0, 0.0), 0.034 * s, 0.0065 * s, 0.0)).zone(zone::HIPS).group(76).cell(0.0055 * s));
            } else if l.has("clasp") {
                // Two leaves that hook into each other.
                for sd in [1.0f32, -1.0] {
                    let c = bk + self.v(0.002, 0.0, 0.024 * sd);
                    self.put(Part::new(mat::METAL).add(er(c, self.v(0.012, 0.030, 0.027), M3::ID, 0.0)).add(block(c + self.v(-0.004, 0.0, 0.026 * sd), self.v(0.008, 0.013, 0.024), 0.005 * s, M3::ID, 0.006 * s)).zone(zone::HIPS).group(if sd > 0.0 { 74 } else { 76 }).cell(0.0055 * s));
                }
            } else if l.has("studs") {
                let mut q = Part::new(mat::METAL).zone(zone::HIPS).group(74).cell(0.0050 * s);
                for i in 0..9 {
                    let (sn, cs) = ((i as f32 - 4.0) * 0.36).sin_cos();
                    let at = self.onto(v3(0.0, y - 0.002 * s, 0.0) + v3(cs, 0.0, sn) * (0.4 * s), v3(-cs, 0.0, -sn), grow + 0.004);
                    q.prims.push(e(at, self.v(0.010, 0.010, 0.010), 0.0));
                }
                self.put(q);
            } else if !l.has("title") {
            self.put(Part::new(mat::METAL).add(block(bk, self.v(0.012, 0.027, 0.036), 0.007 * s, M3::ID, 0.0)).cut(Cut::Outside(block(bk + self.v(0.012, 0.0, 0.0), self.v(0.008, 0.015, 0.022), 0.003 * s, M3::ID, 0.0))).zone(zone::HIPS).group(74).cell(0.0055 * s));
            }
            for z in [0.062f32, -0.062, 0.115, -0.115] {
                let q = self.cloth(mat::LEGS, grow + 0.003).slab(v3(0.0, y, 0.0), v3(0.0, 1.0, 0.0), -0.030 * s, 0.022 * s).slab(v3(0.0, 0.0, z * s), v3(0.0, 0.0, 1.0), -0.007 * s, 0.007 * s);
                self.put(q.zone(zone::HIPS).group(75).cell(0.007 * s));
            }
        }
        if l.has("pouches") {
            for (x, z) in [(0.070, 0.128), (-0.020, 0.158), (-0.090, 0.110), (0.070, -0.128)] {
                let c = v3(x * s, y - 0.040 * s, z * s * b.hips.max(0.95));
                let rot = M3::rot_y(-(z.signum()) * (1.5708 - (z.abs() * 9.0).min(1.5)) * x.signum());
                self.put(Part::new(mat::LEATHER).add(block(c, self.v(0.030, 0.034, 0.022), 0.010 * s, rot, 0.0)).zone(zone::HIPS).group(76).cell(0.008 * s));
                self.put(Part::new(mat::BELT).add(block(c + self.v(0.0, 0.020, 0.0), self.v(0.033, 0.014, 0.026), 0.008 * s, rot, 0.0)).zone(zone::HIPS).group(77).cell(0.008 * s));
            }
        }
    }

    /// A leg of bone, in `sole`: a socket of leather laced to the thigh, a long
    /// jawbone out of the sea, waisted like a table leg, and an iron shoe.
    pub(super) fn peg(&mut self, g: &Limb, up: V3, t: f32, z: u8) {
        let s = self.s;
        let end = g.c + g.end.apply(v3(-0.004, -0.074, 0.0) * (self.b.feet * s));
        let ax = (end - g.b).norm();
        let l = (end - g.b).len();
        let at = |u: f32| g.b + ax * (l * u);
        let cup = Part::new(mat::LEATHER)
            .add(cone(g.b - up * (0.105 * s), g.b, 0.072 * t * s, 0.062 * t * s, 0.0))
            .add(cone(g.b, at(0.17), 0.062 * t * s, 0.046 * s, 0.016 * s));
        self.put(cup.zone(z).group(67).cell(0.0095 * s));
        for u in [-0.082f32, -0.030] {
            let c = g.b + up * (u * s);
            self.put(Part::new(mat::METAL).add(ring(c, up, (0.071 - u.abs() * -0.02) * t * s, 0.0085 * s, 0.0)).zone(z).group(73).cell(0.0070 * s));
        }
        let bone = Part::new(mat::SOLE)
            .add(cone(at(0.15), at(0.52), 0.054 * s, 0.0330 * s, 0.0))
            .add(cone(at(0.50), at(0.92), 0.0330 * s, 0.0430 * s, 0.030 * s))
            .add(e(at(0.17), self.v(0.060, 0.034, 0.060), 0.020 * s));
        self.put(bone.zone(z).group(68).cell(0.0080 * s));
        self.put(Part::new(mat::METAL).add(cone(at(0.88), at(0.985), 0.0490 * s, 0.0360 * s, 0.0)).zone(z).group(69).cell(0.0075 * s));
    }

    pub(super) fn shoe(&mut self, g: &Limb, calf: &[Prim], lo: V3, lf: f32, z: u8, i: u8) {
        let (l, s) = (self.l, self.s);
        let fs = self.b.feet * s;
        let f = &g.end;
        let at = |x: f32, y: f32, z: f32| g.c + f.apply(v3(x, y, z) * fs);
        let kind = l.shoes.as_str();
        let foot = [
            cone(at(-0.034, -0.034, 0.0), at(0.086, -0.044, 0.0), 0.038 * fs, 0.031 * fs, 0.0),
            er(at(0.108, -0.046, 0.002), v3(0.060, 0.024, 0.042) * fs, *f, 0.020 * fs),
            cone(at(-0.004, 0.02, 0.0), at(0.060, -0.022, 0.0), 0.039 * fs, 0.034 * fs, 0.028 * fs),
        ];
        if kind == "bare" {
            let mut p = Part::new(mat::SKIN).all(&foot).cell(0.008 * fs);
            for j in 0..5 {
                let zz = -0.034 + 0.017 * j as f32;
                let r = if (j == 0 && z & 1 == 0) || (j == 4 && z & 1 == 1) { 0.015 } else { 0.0105 };
                p.prims.push(er(at(0.166 - 0.5 * zz.abs(), -0.056, zz), v3(0.022, r, 0.0095) * fs, *f, 0.005 * fs));
            }
            self.put(p.zone(z).group(60 + i));
            return;
        }
        if kind == "heels" {
            // The foot in its stocking, arched as `heel` in the body asks, and
            // the toes flat on the ground beyond the ball.
            let down = clamp(-f.x.y, 0.0, 0.94).asin();
            let (t, ball) = (f.mul(&M3::rot_z(down * 0.92)), at(0.088, -0.052, 0.0));
            let on = |x: f32, y: f32, z: f32| ball + t.apply(v3(x, y, z) * fs);
            let arch = [
                cone(at(-0.030, -0.030, 0.0), at(0.020, -0.030, 0.0), 0.034 * fs, 0.026 * fs, 0.010 * fs),
                cone(at(0.010, -0.018, 0.0), on(0.0, 0.010, 0.0), 0.030 * fs, 0.029 * fs, 0.026 * fs),
                cone(on(-0.004, 0.004, 0.0), on(0.052, -0.006, 0.0), 0.030 * fs, 0.017 * fs, 0.016 * fs),
            ];
            self.put(Part::new(if l.legs == "tights" { mat::LEGS } else { mat::SKIN }).all(&arch).zone(z).group(60 + i).cell(0.0080 * fs));
            // A pump cut low, pointed like a pen, on a heel like a nail.
            let toe = cone(on(0.020, 0.000, 0.0), on(0.104, -0.014, 0.0), 0.030 * fs, 0.006 * fs, 0.014 * fs);
            let rim = (f.y * 0.90 - f.x * 0.44).norm();
            let floor = Cut::Plane(v3(0.0, -1.0, 0.0), -0.008 * fs);
            self.put(Part::new(mat::SHOE).shell(&arch, 0.0065 * fs).add(toe).cut(Cut::Plane(rim, at(0.058, -0.030, 0.0).dot(rim))).cut(floor).zone(z).group(67 + i).cell(0.0075 * fs));
            let seat = at(-0.046, -0.050, 0.0);
            let nail = v3(seat.x + 0.004 * fs, 0.005 * fs, seat.z);
            self.put(Part::new(mat::SHOE).add(cone(at(-0.038, -0.046, 0.0), seat.lerp(nail, 0.35), 0.024 * fs, 0.0105 * fs, 0.0)).add(cone(seat.lerp(nail, 0.30), nail, 0.0110 * fs, 0.0065 * fs, 0.006 * fs)).zone(z).group(69).cell(0.0062 * fs));
            self.put(Part::new(mat::SOLE).add(block(on(0.030, -0.0245, 0.0), v3(0.052, 0.0050, 0.024) * fs, 0.004 * fs, t, 0.0)).zone(z).group(70).cell(0.0070 * fs));
            return;
        }
        let top = match kind {
            "boots" => 0.56,
            "waders" => 0.92,
            "ankle" => 0.24,
            _ => 0.10,
        };
        let soft = kind == "sneakers";
        let g0 = if soft { 0.011 } else { 0.010 };
        let shaft = g0 + if kind == "waders" { 0.016 } else { 0.007 };
        let wf = if self.b.bust > 0.0 { 0.84 } else { 1.0 };
        let sd = if z & 1 == 0 { 1.0 } else { -1.0 };
        let mut p = Part::new(mat::SHOE);
        if soft {
            p = p.shell(&foot, g0 * fs).shell(calf, shaft * s);
        } else {
            // Cut from blocks: a heel that stands up straight, an instep that
            // falls to a square toe, and a shaft with a crease at the ankle.
            p = p.shell(calf, shaft * s);
            p.prims.push(cone(at(-0.030, -0.040, 0.0), at(-0.010, 0.040, 0.0), 0.043 * fs, 0.043 * fs, 0.014 * fs));
            p.prims.push(block(at(0.044, -0.022, 0.001), v3(0.066, 0.027, 0.037 * wf) * fs, 0.012 * fs, f.mul(&M3::rot_z(-0.36)), 0.012 * fs));
            p.prims.push(block(at(0.114, -0.042, 0.002), v3(0.056, 0.0235, 0.046 * wf) * fs, 0.013 * fs, f.mul(&M3::rot_z(-0.07)), 0.006 * fs));
            let mut r = vec![];
            rucks(&mut r, g.b, g.c, (0.062 * s, 0.056 * s), (0.82, 1.00), 2, 0.009 * s, 51 + i as u32, z);
            p = p.all(&r);
        }
        // The upper ends where the sole begins, or it bulges through it.
        p = p.cut(Cut::Plane(-lo, -(g.c.dot(lo) - lf * top))).cut(Cut::Plane(-f.y, -at(0.0, -0.0500, 0.0).dot(f.y)));
        self.put(p.zone(z).bump(if soft { Bump::None } else { Bump::Boot(fs * 0.5, sd) }, M3::ID, g.c).group(67 + i).cell(0.0095 * fs));
        // A heel, an arch that clears the ground, and a tread.
        let mut q = Part::new(mat::SOLE);
        if soft {
            q.prims.push(block(at(0.094, -0.0610, 0.002), v3(0.082, 0.0150, 0.0545) * fs, 0.007 * fs, *f, 0.0));
            q.prims.push(block(at(-0.028, -0.0535, 0.0), v3(0.048, 0.0230, 0.0520) * fs, 0.006 * fs, *f, 0.004 * fs));
            q.prims.push(block(at(0.050, -0.063, 0.0), v3(0.060, 0.014, 0.048) * fs, 0.010 * fs, *f, 0.008 * fs));
        } else {
            q.prims.push(block(at(0.114, -0.0620, 0.002), v3(0.068, 0.0140, 0.0540 * wf) * fs, 0.004 * fs, *f, 0.0));
            q.prims.push(block(at(-0.030, -0.0590, 0.0), v3(0.050, 0.0170, 0.0510 * wf) * fs, 0.003 * fs, *f, 0.0));
            q.prims.push(block(at(0.040, -0.0530, 0.0), v3(0.060, 0.0075, 0.0480 * wf) * fs, 0.004 * fs, *f, 0.0));
            if l.has("toecaps") {
                let q = Part::new(mat::METAL).add(block(at(0.120, -0.0400, 0.002), v3(0.056, 0.0270, 0.0495 * wf) * fs, 0.014 * fs, f.mul(&M3::rot_z(-0.07)), 0.0)).add(er(at(0.122, -0.0250, 0.002), v3(0.058, 0.0340, 0.0500 * wf) * fs, *f, 0.004 * fs));
                self.put(q.cut(Cut::Plane(-f.x, -at(0.108, 0.0, 0.0).dot(f.x))).cut(Cut::Plane(-f.y, -at(0.0, -0.0500, 0.0).dot(f.y))).zone(z).group(72).cell(0.0090 * fs));
            }
        }
        self.put(q.zone(z).bump(if soft { Bump::None } else { Bump::Boot(fs * 0.5, sd) }, M3::ID, g.c).group(69).cell(0.0085 * fs));
        if soft {
            self.put(Part::new(mat::SOLE).shell(&foot, (g0 + 0.0035) * fs).cut(Cut::Plane(-f.x, -at(0.126, 0.0, 0.0).dot(f.x))).cut(Cut::Plane(f.y, at(0.0, -0.026, 0.0).dot(f.y))).zone(z).group(70).cell(0.0085 * fs));
            for (x, w) in [(0.030, 0.010), (0.062, 0.010)] {
                let ax = (f.x * 0.9 + f.y * 0.45).norm();
                self.put(Part::new(mat::ACCENT).shell(&foot, (g0 + 0.003) * fs).slab(at(x, -0.02, 0.0), ax, -w * fs, w * fs).cut(Cut::Plane(f.y, at(0.0, 0.004, 0.0).dot(f.y))).zone(z).group(71).cell(0.0075 * fs));
            }
        }
        // Laces. On a boot they are drawn.
        for j in 0..if soft { 3 } else { 0 } {
            let c = at(0.088 - 0.028 * j as f32, -0.004 + 0.016 * j as f32 + g0 - 0.010, 0.0);
            self.put(Part::new(mat::SOLE).add(block(c, v3(0.0055, 0.0055, 0.022) * fs, 0.004 * fs, f.mul(&M3::rot_z(0.6)), 0.0)).zone(z).group(72 + (j as u8 & 1)).cell(0.0052 * fs));
        }
        if !soft {
            let c0 = g.c - lo * (lf * (top - 0.03));
            self.put(Part::new(if kind == "waders" { mat::SOLE } else { mat::SHOE }).shell(calf, (shaft + 0.013) * s).slab(c0, lo, -0.034 * s, 0.022 * s).zone(z).group(70).cell(0.0095 * s));
            if kind == "boots" {
                let c1 = g.c - lo * (lf * 0.16);
                self.put(Part::new(mat::BELT).shell(calf, (shaft + 0.010) * s).slab(c1, (lo + v3(0.25, 0.0, 0.0)).norm(), -0.011 * s, 0.011 * s).zone(z).group(71).cell(0.008 * s));
                self.put(Part::new(mat::METAL).add(block(c1 + v3(0.012, 0.0, if z & 1 == 0 { 0.050 } else { -0.050 }) * s, self.v(0.016, 0.013, 0.012), 0.004 * s, M3::ID, 0.0)).zone(z).group(73).cell(0.0055 * s));
            }
        }
    }
}
