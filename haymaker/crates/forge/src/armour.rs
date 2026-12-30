//! What is worn against a blade: mail, plate, helms, and the cloth over them
//! that says whose man it is. Steel is `metal`, its trim and crests `accent`,
//! livery `over` with its partner `over2`.

use super::*;
use crate::arms::Shield;

/// Rows of rings, as close as a pen can set them.
const MAIL: Bump = Bump::Quilt(0.019);
const UP: V3 = v3(0.0, 1.0, 0.0);

/// Hems that swing: three chains in front and three behind, for a sheet each.
pub(super) fn skirts(b: &Build) -> Vec<(V3, V3)> {
    let w = (0.94 * b.waist).max(1.0);
    let row = |fore: f32| [-0.118f32, 0.0, 0.118].map(|z| (v3((0.112 * b.waist.max(0.95) + 0.034 + 0.060 * b.belly * fore.max(0.0) - 1.4 * z * z) * fore, 0.055, z * w), v3(0.20 * fore, -1.0, z * 0.9)));
    [row(1.0), row(-1.0)].concat()
}

impl Tailor<'_> {
    pub(super) fn armour(&mut self) {
        match self.l.over.as_str() {
            "breastplate" => self.breastplate(),
            "tabard" => self.tabard(),
            _ => {}
        }
        if self.l.has("cape") {
            self.mantle();
        }
        for (gear, round) in [("shield", false), ("roundshield", true)] {
            if self.l.has(gear) {
                self.strapped(round);
            }
        }
        if self.l.has("greaves") {
            self.greaves();
        }
        if self.l.has("scabbard") {
            self.scabbard();
        }
    }

    /// A shirt of mail to the hips. Its sleeves are cut with the others.
    pub(super) fn mail(&mut self) {
        let s = self.s;
        let p = self.throat(self.yoke(self.cloth(mat::TOP, 0.0115), 0.0115), 0.074);
        self.put(p.cut(self.above(self.pe(0.0, -0.045, 0.0).y)).bump(MAIL, M3::ID, self.k.chest).group(40));
        let nc = self.k.neck + self.v(0.0, 0.018, 0.0);
        self.put(Part::new(mat::TOP).add(Prim::new(Shape::Torus(0.066 * s * self.b.neck.max(0.8), 0.014 * s), M3::rot_z(-0.30), nc, 0.0)).bump(MAIL, M3::ID, self.k.chest).zone(zone::CHEST).group(42).cell(0.0075 * s));
    }
    pub(super) fn mail_print() -> Bump {
        MAIL
    }

    /// One bowl of steel for the ribs with a keel down the front of it, and
    /// hoops below that open like a fan.
    fn breastplate(&mut self) {
        let (s, b, c) = (self.s, self.b, self.k.chest);
        let (o, r) = (self.ch(-0.006, 0.010, 0.0), self.v(0.136 * b.chest, 0.226, 0.164 * b.chest));
        let bowl = |g: f32, m: u8| {
            let q = r + v3(g, g, g) * s;
            Part::new(m).add(e(o, q, 0.0)).add(cone(o + v3(0.096 * b.chest + g, 0.090, 0.0) * s, o + v3(0.112 * b.chest + g, -0.110, 0.0) * s, 0.030 * s, 0.036 * s, 0.050 * s)).cell(0.0095 * s)
        };
        let holes = |t: &Self, p: Part, g: f32| t.neckline(p, 0.004 + g).cut(t.armhole(1.0, 0.066 + g)).cut(t.armhole(-1.0, 0.066 + g));
        let waist = c.y - 0.128 * s;
        self.put(holes(self, bowl(0.022, mat::METAL), 0.0).cut(self.above(waist)).group(44));
        // The edge is rolled over and gilded: at the neck and at each arm.
        let lip = |t: &Self, g: f32| holes(t, bowl(0.026, mat::ACCENT), g);
        let n = v3(0.38, 0.92, 0.0).norm();
        let y = (self.k.neck - v3(0.0, 0.004 * s, 0.0)).dot(n);
        self.put(lip(self, 0.0).cut(Cut::Plane(-n, -(y - 0.014 * s))).cut(self.above(c.y)).group(45).cell(0.0080 * s));
        for sd in [1.0f32, -1.0] {
            let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
            let rim = Cut::Inside(e(a.a + self.v(0.0, 0.006, 0.050 * sd), self.v(0.079 * 1.75, 0.079 * 1.55, 0.079), 0.0));
            self.put(lip(self, 0.0).cut(rim).cut(self.above(waist)).group(46).cell(0.0080 * s));
        }
        // Belted at the narrowest, under which it flares.
        let ww = b.waist.max(0.92) + 0.55 * b.belly;
        let hips = self.k.pelvis;
        let hoop = |y: f32, g: f32| e(hips + UP * (y * s), v3(0.110 * ww + g, 0.075, 0.130 * ww + g) * s, 0.0);
        for i in 0..3 {
            let (y, g) = (0.060 - 0.044 * i as f32, 0.026 + 0.013 * i as f32);
            let c = self.pe(0.0, y, 0.0);
            self.put(Part::new(mat::METAL).add(hoop(y, g)).slab(c, UP, -0.034 * s, 0.026 * s).zone(zone::HIPS).group(48 + (i as u8 & 1)).cell(0.0095 * s));
        }
        let c = self.pe(0.0, 0.092, 0.0);
        self.put(Part::new(mat::BELT).add(hoop(0.092, 0.024)).slab(c, UP, -0.015 * s, 0.017 * s).zone(zone::HIPS).group(50).cell(0.0085 * s));
        // A gorget: the neck goes down into steel.
        let nc = self.k.neck + self.v(-0.004, 0.0, 0.0);
        let nk = b.neck.max(0.85);
        self.put(Part::new(mat::METAL).add(cone(nc + self.v(0.0, -0.010, 0.0), nc + self.v(-0.006, 0.050, 0.0), 0.088 * nk * s, 0.071 * nk * s, 0.0)).slab(nc, v3(-0.16, 1.0, 0.0).norm(), -0.030 * s, 0.040 * s).zone(zone::CHEST).group(51).cell(0.0085 * s));
        self.put(Part::new(mat::ACCENT).add(Prim::new(Shape::Torus(0.076 * nk * s, 0.0095 * s), M3::rot_z(0.16), nc + self.v(-0.006, 0.040, 0.0), 0.0)).zone(zone::CHEST).group(52).cell(0.0070 * s));
    }

    /// A surcoat without sleeves, belted, in the colours of a house. What
    /// hangs below the belt is woven (`cloth`), in front and behind.
    fn tabard(&mut self) {
        let (l, s, b) = (self.l, self.s, self.b);
        let c = self.k.chest;
        let hem = self.pe(0.0, 0.040, 0.0).y;
        let shape = |t: &Self, m: u8, g: f32| t.throat(t.cloth(m, g), 0.082).cut(t.armhole(1.0, 0.062)).cut(t.armhole(-1.0, 0.062));
        let mut p = shape(self, mat::OVER, 0.0215).cut(self.above(hem));
        if l.has("pale") {
            // The band of the second colour that runs on down the skirt.
            p = p.decal(block(c, v3(2.0, 2.0, 0.046 * s), 0.0, M3::ID, 0.0), mat::OVER2);
        }
        self.put(p.bump(Bump::Cloth(s * 0.5 * (0.4 + 0.6 * b.chest), l.printed()), M3::ID, c).group(44));
        // Bound round the arms and the neck.
        for sd in [1.0f32, -1.0] {
            let a = if sd > 0.0 { &self.k.arm_r } else { &self.k.arm_l };
            let r = 0.062f32;
            let rim = Cut::Inside(e(a.a + self.v(0.0, 0.006, 0.050 * sd), self.v(r * 1.95, r * 1.75, r * 1.20), 0.0));
            self.put(shape(self, mat::OVER2, 0.0255).cut(rim).cut(self.above(c.y - 0.09 * s)).group(45).cell(0.0085 * s));
        }
        let nk = b.neck.max(0.8);
        self.put(Part::new(mat::OVER2).add(Prim::new(Shape::Torus(0.084 * s * nk, 0.0135 * s), M3::rot_z(-0.30), self.k.neck + self.v(0.002, -0.006, 0.0), 0.0)).zone(zone::CHEST).group(46).cell(0.0080 * s));
        let y = self.pe(0.0, 0.062, 0.0);
        self.put(self.cloth(mat::BELT, 0.0285).slab(y, UP, -0.019 * s, 0.019 * s).zone(zone::HIPS).group(47).cell(0.0090 * s));
        let at = self.onto(self.pe(0.5, 0.062, 0.0), v3(-1.0, 0.0, 0.0), 0.030);
        let ring = Prim::new(Shape::Torus(0.023 * s, 0.0065 * s), M3::rot_z(1.5708), at, 0.0);
        self.put(Part::new(mat::METAL).add(ring).zone(zone::HIPS).group(48).cell(0.0060 * s));
        // The end of the belt hangs from it.
        self.put(Part::new(mat::BELT).add(block(at + self.v(0.002, -0.080, 0.008), self.v(0.006, 0.070, 0.014), 0.004 * s, M3::rot_z(0.10), 0.0)).zone(zone::HIPS).group(49).cell(0.0070 * s));
    }

    /// What a cape hangs from: a yoke over both shoulders and a brooch at each
    /// end of it. The rest is woven.
    fn mantle(&mut self) {
        let (s, b) = (self.s, self.b);
        let over = matches!(self.l.over.as_str(), "breastplate" | "tabard");
        let g = if over { 0.040 } else { 0.026 };
        let nc = self.k.neck;
        let p = self.throat(self.yoke(self.cloth(mat::OVER, g), g), 0.086);
        // Open in front, down from the collar bones.
        let fork = Cut::Outside(e(self.ch(0.190, 0.060, 0.0), self.v(0.180, 0.240, 0.088 * b.chest), 0.0));
        let low = v3(-0.42, 0.90, 0.0).norm();
        self.put(p.cut(fork).cut(Cut::Plane(-low, -(self.ch(0.0, 0.070, 0.0).dot(low)))).bump(Bump::Folds(0.8, 13.0), M3::ID, nc).group(54).cell(0.0105 * s));
        // A roll of it round the neck.
        let nk = b.neck.max(0.85);
        self.put(Part::new(if self.l.has("fur") { mat::OVER2 } else { mat::OVER }).add(Prim::new(Shape::Torus(0.098 * nk * s, 0.026 * s), M3::rot_z(-0.38), nc + self.v(-0.014, 0.020, 0.0), 0.0)).cut(Cut::Plane(v3(1.0, 0.0, 0.0), nc.x + 0.058 * s)).bump(if self.l.has("fur") { Bump::Hair(0.7, 60.0) } else { Bump::Folds(0.9, 16.0) }, M3::ID, nc).zone(zone::CHEST).group(55).cell(0.0090 * s));
        let pins = [1.0f32, -1.0].map(|sd| self.onto(self.ch(0.5, 0.112, 0.092 * b.chest * sd), v3(-1.0, 0.0, 0.0), g));
        for at in pins {
            self.put(Part::new(mat::ACCENT).add(Prim::new(Shape::Cyl(0.010 * s, 0.027 * s, 0.005 * s), M3::rot_z(-1.10), at, 0.0)).zone(zone::CHEST).group(56).cell(0.0065 * s));
        }
        let mut chain = Part::new(mat::ACCENT).zone(zone::CHEST).group(57).cell(0.0060 * s);
        let link = |i: usize| {
            let t = i as f32 / 8.0;
            pins[0].lerp(pins[1], t) + self.v(0.022, -0.052, 0.0) * (4.0 * t * (1.0 - t))
        };
        for i in 0..8 {
            chain.prims.push(cone(link(i), link(i + 1), 0.0068 * s, 0.0068 * s, 0.0));
        }
        self.put(chain);
    }

    /// A shield on the far forearm, so that both hands are free of it.
    fn strapped(&mut self, round: bool) {
        let a = self.k.arm_l;
        let lo = (a.c - a.b).norm();
        // Turned to the page more than a soldier would: its face is what shows.
        let to = v3(0.62, 0.0, 0.78);
        let out = (to - lo * (to.dot(lo) * 0.8)).norm();
        // Upright when the fist is up, and leaning a little into the blow.
        let turn = M3::along(out, lo).mul(&M3::rot_y(-0.30));
        let at = a.b.lerp(a.c, 0.62) + out * (0.088 * self.s * self.b.forearms.max(1.0));
        let s = Shield { round, at, turn, size: 0.94 * self.s, worn: 0, field: mat::OVER, charge: mat::OVER2 };
        self.out.extend(s.parts().into_iter().enumerate().map(|(i, p)| {
            let g = 150 + p.line_group.max(1) + (i as u8 >> 7);
            p.zone(zone::HAND + 1).group(g)
        }));
        let up = turn.x * (0.070 * self.s);
        self.put(Part::new(mat::LEATHER).add(cone(a.b.lerp(a.c, 0.62) + up + out * (0.05 * self.s), a.b.lerp(a.c, 0.62) - up + out * (0.05 * self.s), 0.012 * self.s, 0.012 * self.s, 0.0)).zone(zone::HAND + 1).group(165).cell(0.0080 * self.s));
    }

    /// Steel down the shin, and a cup for the knee with a fan at its side.
    fn greaves(&mut self) {
        let (s, b) = (self.s, self.b);
        for (i, g) in [self.k.leg_r, self.k.leg_l].into_iter().enumerate() {
            let (z, sd) = (zone::LEG + i as u8, 1.0 - 2.0 * i as f32);
            let lo = (g.c - g.b).norm();
            let on = |t: f32, f: f32| g.b.lerp(g.c, t) + v3(f, 0.0, 0.0) * s;
            let cf = b.calves;
            let shin = |k: f32| Part::new(mat::METAL).add(cone(on(0.10, 0.004), on(0.46, -0.010), (0.070 * cf + k) * s, (0.076 * cf + k) * s, 0.0)).add(cone(on(0.46, -0.010), on(0.94, 0.0), (0.076 * cf + k) * s, (0.056 * cf + k) * s, 0.02 * s)).add(cone(on(0.12, 0.052 * cf), on(0.90, 0.036 * cf), (0.026 + k) * s, (0.020 + k) * s, 0.030 * s));
            self.put(shin(0.004).slab(g.b, lo, (g.c - g.b).len() * 0.15, (g.c - g.b).len() * 0.93).zone(z).group(140 + i as u8).cell(0.0095 * s));
            for t in [0.17f32, 0.90] {
                self.put(shin(0.0085).slab(g.b.lerp(g.c, t), lo, -0.010 * s, 0.010 * s).zone(z).group(142 + i as u8).cell(0.0085 * s));
            }
            let kn = g.b + self.v(0.028, 0.010, 0.0);
            self.put(Part::new(mat::METAL).add(e(kn, self.v(0.052, 0.072, 0.066) * b.thighs.max(0.9), 0.0)).cut(Cut::Plane(v3(-1.0, 0.0, 0.0), -(kn.x - 0.022 * s))).zone(z).group(144 + i as u8).cell(0.0085 * s));
            let fan = kn + self.v(-0.030, 0.0, 0.062 * b.thighs.max(0.9) * sd);
            self.put(Part::new(mat::METAL).add(e(fan, self.v(0.044, 0.050, 0.011), 0.0)).zone(z).group(146 + i as u8).cell(0.0080 * s));
        }
    }

    /// An empty scabbard on the far hip, its mouth forward.
    fn scabbard(&mut self) {
        let s = self.s;
        let (a, b) = (self.pe(0.080, 0.030, -0.180 * self.b.hips), self.pe(-0.420, -0.330, -0.240 * self.b.hips));
        let d = (b - a).norm();
        let f = M3::along(d, UP);
        self.put(Part::new(mat::LEATHER).add(block(a.lerp(b, 0.5), v3(0.034 * s, (b - a).len() * 0.5, 0.014 * s), 0.010 * s, f, 0.0)).zone(zone::HIPS).group(148).cell(0.0090 * s));
        for (t, w) in [(0.02f32, 0.030f32), (0.98, 0.036)] {
            self.put(Part::new(mat::ACCENT).add(block(a.lerp(b, t), v3(0.039 * s, w * s, 0.019 * s), 0.010 * s, f, 0.0)).zone(zone::HIPS).group(149).cell(0.0080 * s));
        }
    }

    /// Mail over the skull and down on to the shoulders, with the face left
    /// out. It goes under any helm.
    pub(super) fn coif(&mut self) {
        let s = self.s * self.b.head * HEAD;
        let o = self.k.head;
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        // Of a piece with the shirt, if that is mail as well.
        let q = Part::new(if self.l.top == "mail" { mat::TOP } else { mat::METAL })
            .add(e(h(-0.016, 0.030, 0.0), r(0.106, 0.114, 0.095), 0.0))
            .add(e(h(0.004, -0.070, 0.0), r(0.098, 0.074, 0.086), 0.030 * s))
            .add(e(h(-0.022, -0.128, 0.0), r(0.104, 0.058, 0.128), 0.040 * s));
        let q = q.cut(Cut::Outside(e(h(0.112, -0.012, 0.0), r(0.098, 0.092, 0.060), 0.0)));
        self.put(q.bump(MAIL, M3::ID, o).zone(zone::HEAD).group(114).cell(0.0080 * s));
    }

    /// Helms. Each is something hard that sits on the head and lets it look
    /// out in its own way; what is between that and the skin is a coif.
    pub(super) fn helm(&mut self) {
        let s = self.s * self.b.head * HEAD;
        let o = self.k.head;
        let cr = 0.030 * (self.b.crown - 1.0);
        let h = |x: f32, y: f32, z: f32| o + v3(x, y, z) * s;
        let r = |x: f32, y: f32, z: f32| v3(x, y, z) * s;
        let hat = |m: u8, g: u8| Part::new(m).group(g).cell(0.0072 * s).zone(zone::HEAD);
        let skull = |g: f32| e(h(-0.014, 0.046 + cr, 0.0), r(0.110 + g, 0.112 + g, 0.097 + g), 0.0);
        // Where a crest stands, front to back.
        let mut crest = 0.160 + cr;
        match self.l.hat.as_str() {
            "greathelm" => {
                // A bucket, flat on top, that has never been beautiful.
                let wall = |g: f32| [cone(h(-0.006, 0.076, 0.0), h(-0.004, -0.132, 0.0), (0.122 + g) * s, (0.112 + g) * s, 0.0)];
                let tilt = v3(0.10, 1.0, 0.0).norm();
                let (top, low) = (h(0.0, 0.136 + cr, 0.0), h(0.0, -0.138, 0.0));
                let shut = |p: Part| p.cut(Cut::Plane(tilt, top.dot(tilt))).cut(Cut::Plane(v3(-0.30, -0.954, 0.0), low.dot(v3(-0.30, -0.954, 0.0))));
                // It comes to an edge in front.
                let keel = cone(h(0.098, 0.090, 0.0), h(0.104, -0.120, 0.0), 0.018 * s, 0.016 * s, 0.050 * s);
                let slit = |z: f32| block(h(0.110, 0.012, 0.050 * z), r(0.070, 0.0085, 0.040), 0.002 * s, M3::rot_y(-0.30 * z), 0.0);
                self.put(shut(hat(mat::METAL, 115).all(&wall(0.0)).add(keel)).decal(slit(1.0), mat::INK).decal(slit(-1.0), mat::INK));
                self.put(hat(mat::METAL, 116).all(&wall(0.006)).add(Prim { grow: 0.006 * s, ..keel }).slab(top, tilt, -0.026 * s, 0.0).slab(top, tilt, -0.026 * s, 0.004 * s));
                // The cross on the front of it is there to hold it together.
                let iron = |p: Prim| hat(mat::ACCENT, 117).all(&wall(0.0055)).add(Prim { grow: 0.0055 * s, ..keel }).cut(Cut::Inside(p));
                self.put(shut(iron(block(h(0.12, -0.02, 0.0), r(0.09, 0.30, 0.0125), 0.0, M3::ID, 0.0))));
                self.put(iron(block(h(0.10, 0.034, 0.0), r(0.110, 0.0100, 0.30), 0.0, M3::ID, 0.0)));
                let mut holes = hat(mat::INK, 118).cell(0.0045 * s);
                for i in 0..6 {
                    let (x, y) = (i % 3, i / 3);
                    let at = v3(0.0, -0.048 - 0.026 * y as f32, 0.040 + 0.020 * x as f32);
                    let deep = (0.118f32.powi(2) - at.z * at.z).max(0.0).sqrt() - 0.004;
                    holes.prims.push(e(h(deep, at.y, at.z), r(0.0070, 0.0060, 0.0055), 0.0));
                }
                self.put(holes);
                crest = 0.136 + cr;
            }
            "nasal" => {
                let ax = v3(0.10, 1.0, 0.0).norm();
                let rim = h(0.0, 0.040, 0.0);
                self.put(hat(mat::METAL, 115).add(skull(0.004)).add(e(h(-0.014, 0.092 + cr, 0.0), r(0.076, 0.094, 0.070), 0.040 * s)).cut(Cut::Plane(-ax, -rim.dot(ax))));
                self.put(hat(mat::ACCENT, 116).add(skull(0.0095)).slab(rim, ax, -0.004 * s, 0.022 * s));
                self.put(hat(mat::ACCENT, 117).add(skull(0.0090)).add(Prim { grow: 0.005 * s, ..e(h(-0.014, 0.092 + cr, 0.0), r(0.076, 0.094, 0.070), 0.040 * s) }).slab(o, v3(0.0, 0.0, 1.0), -0.010 * s, 0.010 * s).cut(Cut::Plane(-ax, -(rim.dot(ax) + 0.012 * s))));
                self.put(hat(mat::METAL, 118).add(block(h(0.116, 0.004, 0.0), r(0.0065, 0.052, 0.0135), 0.004 * s, M3::rot_z(0.08), 0.0)).cell(0.0055 * s));
                crest = 0.192 + cr;
            }
            "kettle" => {
                // A pot with a brim: what a man is given, not what he buys.
                let c = h(-0.010, 0.056, 0.0);
                self.put(hat(mat::METAL, 115).add(skull(0.006)).cut(Cut::Plane(-UP, -c.y)));
                self.put(hat(mat::METAL, 116).add(e(c - r(0.0, 0.014, 0.0), r(0.186, 0.040, 0.170), 0.0)).cut(Cut::Outside(e(c - r(0.0, 0.030, 0.0), r(0.180, 0.040, 0.164), 0.0))));
                self.put(hat(mat::ACCENT, 117).add(skull(0.0105)).slab(c, UP, 0.004 * s, 0.024 * s));
            }
            "sallet" => {
                // Swept down over the neck, with a slot to see through and
                // nothing below it but a mouth that is not smiling.
                let tail = e(h(-0.104, -0.022, 0.0), r(0.090, 0.062, 0.088), 0.060 * s);
                let ax = v3(-0.34, 0.94, 0.0).norm();
                let low = h(0.100, -0.026, 0.0);
                let shell = |g: f32| [skull(0.008 + g), Prim { grow: g * s, ..tail }, Prim { grow: g * s, ..cone(h(0.050, 0.020, -0.030), h(0.050, 0.020, 0.030), 0.062 * s, 0.062 * s, 0.040 * s) }];
                let slit = block(h(0.120, 0.004, 0.0), r(0.090, 0.0075, 0.078), 0.002 * s, M3::ID, 0.0);
                self.put(hat(mat::METAL, 115).all(&shell(0.0)).cut(Cut::Plane(-ax, -low.dot(ax))).decal(slit, mat::INK));
                self.put(hat(mat::METAL, 116).all(&shell(0.007)).slab(low, ax, -0.002 * s, 0.013 * s));
                // The keel over the top, and the pin the visor turns on.
                self.put(hat(mat::ACCENT, 117).all(&shell(0.007)).slab(o, v3(0.0, 0.0, 1.0), -0.0075 * s, 0.0075 * s).cut(Cut::Plane(-UP, -h(0.0, 0.050, 0.0).y)));
                for sd in [1.0f32, -1.0] {
                    self.put(hat(mat::ACCENT, 118).add(e(h(-0.004, 0.040, 0.105 * sd), r(0.013, 0.013, 0.008), 0.0)).cell(0.0060 * s));
                }
                crest = 0.166 + cr;
            }
            "crown" => {
                let ax = v3(0.16, 1.0, 0.0).norm();
                let c = h(-0.012, 0.078, 0.0);
                let f = M3::along(ax, v3(1.0, 0.0, 0.0));
                let band = |g: f32| Prim::new(Shape::Cyl(0.060 * s, (0.104 + g) * s, 0.0), f, c + ax * (0.018 * s), 0.0);
                self.put(hat(mat::ACCENT, 115).add(band(0.004)).cut(Cut::Outside(band(-0.006))).cut(Cut::Plane(ax, c.dot(ax) + 0.030 * s)).cut(Cut::Plane(-ax, -(c.dot(ax) - 0.012 * s))).cell(0.0060 * s));
                let mut points = hat(mat::ACCENT, 115).cell(0.0060 * s);
                let mut gems = hat(mat::GLOW, 116).cell(0.0052 * s);
                for i in 0..8 {
                    let (sn, cs) = (i as f32 * 0.7854).sin_cos();
                    let d = f.apply(v3(cs, 0.0, sn));
                    let foot = c + d * (0.102 * s) + ax * (0.020 * s);
                    // Every other one is a tall one, and they come to a point.
                    let tall = if i % 2 == 0 { 0.072 } else { 0.044 };
                    points.prims.push(cone(foot, foot + (ax + d * 0.20) * (tall * s), 0.0230 * s, 0.0016 * s, 0.0));
                    gems.prims.push(e(c + d * (0.108 * s) + ax * (0.008 * s), r(0.0085, 0.0085, 0.0085), 0.0));
                }
                self.put(points);
                self.put(gems);
            }
            _ => return,
        }
        if self.l.has("plume") {
            // A brush of horsehair from brow to nape, taller behind.
            let mut q = Part::new(mat::ACCENT).group(119).cell(0.0080 * s).bump(Bump::Hair(0.8, 70.0), M3::ID, o);
            let foot = |a: f32| h(-0.014 + a.sin() * 0.104, 0.046 + a.cos() * (crest - 0.046), 0.0);
            for i in 0..9 {
                let a = mix(0.62, -1.50, i as f32 / 8.0);
                let d = v3(a.sin() * 0.9 - 0.25, a.cos(), 0.0).norm();
                let long = 0.050 + 0.030 * (i as f32 * 0.42).sin();
                blade(&mut q.prims, foot(a) - d * (0.012 * s), foot(a) + d * (long * s), v3(0.0, 0.0, 1.0), 0.0290 * s, 0.0190 * s, 0.012 * s);
            }
            self.put(q.zone(zone::HEAD));
        }
    }
}
