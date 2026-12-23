//! Distance-field primitives and the part tree they are grouped into.
//!
//! A sculpt is a flat list of [`Part`]s. Primitives inside one part melt into
//! each other (smooth union); parts meet with a hard edge, which is where the
//! baker inks its interior lines. That split is what makes the result read as
//! drawn anatomy and clothing instead of clay.

use crate::math::*;

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Ellipsoid(V3),
    /// Tapered capsule from the local origin up local +Y: length, r1, r2.
    Cone(f32, f32, f32),
    /// Half extents and corner radius.
    Box(V3, f32),
    /// Ring around local Y: major radius, minor radius.
    Torus(f32, f32),
    /// Vertical cylinder: half height, radius, edge rounding.
    Cyl(f32, f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Prim {
    pub shape: Shape,
    pub rot: M3,
    pub pos: V3,
    /// Smooth-union radius against what came before it in the part.
    pub k: f32,
    /// Uniform growth, used for clothing shells.
    pub grow: f32,
}

impl Prim {
    pub fn new(shape: Shape, rot: M3, pos: V3, k: f32) -> Prim {
        Prim { shape, rot, pos, k, grow: 0.0 }
    }
    /// Capsule between two world points.
    pub fn bone(a: V3, b: V3, r1: f32, r2: f32, k: f32) -> Prim {
        let d = b - a;
        Prim::new(Shape::Cone(d.len().max(1e-4), r1, r2), M3::along(d, v3(1.0, 0.0, 0.0)), a, k)
    }
    pub fn bound(&self) -> (V3, f32) {
        let g = self.grow + self.k * 0.3;
        match self.shape {
            Shape::Ellipsoid(r) => (self.pos, r.x.max(r.y).max(r.z) + g),
            Shape::Cone(h, a, b) => (self.pos + self.rot.y * (h * 0.5), h * 0.5 + a.max(b) + g),
            Shape::Box(h, _) => (self.pos, h.len() + g),
            Shape::Torus(a, b) => (self.pos, a + b + g),
            Shape::Cyl(h, r, _) => (self.pos, (h * h + r * r).sqrt() + g),
        }
    }
    #[inline]
    pub fn dist(&self, p: V3) -> f32 {
        let q = self.rot.unapply(p - self.pos);
        let d = match self.shape {
            Shape::Ellipsoid(r) => {
                let a = v3(q.x / r.x, q.y / r.y, q.z / r.z);
                let b = v3(a.x / r.x, a.y / r.y, a.z / r.z);
                let k0 = a.len();
                let k1 = b.len();
                if k1 < 1e-6 {
                    -r.x.min(r.y).min(r.z)
                } else {
                    k0 * (k0 - 1.0) / k1
                }
            }
            Shape::Cone(h, r1, r2) => {
                let b = (r1 - r2) / h;
                let a = (1.0 - b * b).max(0.0).sqrt();
                let qx = (q.x * q.x + q.z * q.z).sqrt();
                let k = qx * -b + q.y * a;
                if k < 0.0 {
                    (qx * qx + q.y * q.y).sqrt() - r1
                } else if k > a * h {
                    (qx * qx + (q.y - h) * (q.y - h)).sqrt() - r2
                } else {
                    qx * a + q.y * b - r1
                }
            }
            Shape::Box(h, r) => {
                let d = v3(q.x.abs() - h.x + r, q.y.abs() - h.y + r, q.z.abs() - h.z + r);
                let o = v3(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0)).len();
                o + d.x.max(d.y).max(d.z).min(0.0) - r
            }
            Shape::Torus(a, b) => {
                let l = (q.x * q.x + q.z * q.z).sqrt() - a;
                (l * l + q.y * q.y).sqrt() - b
            }
            Shape::Cyl(h, r, e) => {
                let dx = (q.x * q.x + q.z * q.z).sqrt() - r + e;
                let dy = q.y.abs() - h + e;
                let o = (dx.max(0.0) * dx.max(0.0) + dy.max(0.0) * dy.max(0.0)).sqrt();
                o + dx.max(dy).min(0.0) - e
            }
        };
        d - self.grow
    }
}

#[inline]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Trims a part: keeps only what is on the wanted side.
#[derive(Clone, Copy, Debug)]
pub enum Cut {
    /// Keep the half space `n . p <= d`.
    Plane(V3, f32),
    Inside(Prim),
    Outside(Prim),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bump {
    None,
    /// Fabric folds: amplitude, frequency.
    Folds(f32, f32),
    /// Knit or corduroy ribs along local Y rotation: amplitude, frequency.
    Ribs(f32, f32),
    /// Hair strands: amplitude, frequency.
    Hair(f32, f32),
    // ---- building materials, laid out on whichever face is seen ----
    /// Brickwork: width, height.
    Brick(f32, f32),
    /// Glazed tile: width, height.
    Tile(f32, f32),
    /// Vertical boards: width.
    Board(f32),
    /// Horizontal boards or shutter slats: height, roundness.
    Slat(f32, f32),
    /// Corrugated iron: pitch.
    Corr(f32),
    /// Rough cast: amplitude, frequency.
    Rough(f32, f32),
}

/// Recolours the surface wherever it passes through a volume: eyes, stripes,
/// tattoos, printed logos.
#[derive(Clone, Copy, Debug)]
pub struct Decal {
    pub vol: Prim,
    pub mat: u8,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub mat: u8,
    pub prims: Vec<Prim>,
    pub cuts: Vec<Cut>,
    pub decals: Vec<Decal>,
    pub bump: Bump,
    /// Orientation for bump patterns.
    pub frame: M3,
    pub origin: V3,
    /// Parts sharing a line group do not get an ink line where they meet.
    pub line_group: u8,
    pub bound: (V3, f32),
}

impl Part {
    pub fn new(mat: u8) -> Part {
        Part {
            mat,
            prims: vec![],
            cuts: vec![],
            decals: vec![],
            bump: Bump::None,
            frame: M3::ID,
            origin: V3::ZERO,
            line_group: 0,
            bound: (V3::ZERO, 0.0),
        }
    }
    pub fn add(mut self, p: Prim) -> Part {
        self.prims.push(p);
        self
    }
    pub fn all(mut self, ps: &[Prim]) -> Part {
        self.prims.extend_from_slice(ps);
        self
    }
    /// Adds copies grown outwards: a shell of cloth over a body.
    pub fn shell(mut self, ps: &[Prim], grow: f32) -> Part {
        self.prims.extend(ps.iter().map(|p| Prim { grow: p.grow + grow, ..*p }));
        self
    }
    pub fn cut(mut self, c: Cut) -> Part {
        self.cuts.push(c);
        self
    }
    /// Keeps the slab between two planes perpendicular to `axis` through `at`.
    pub fn slab(self, at: V3, axis: V3, lo: f32, hi: f32) -> Part {
        let c = at.dot(axis);
        self.cut(Cut::Plane(axis, c + hi)).cut(Cut::Plane(-axis, -(c + lo)))
    }
    pub fn decal(mut self, vol: Prim, mat: u8) -> Part {
        self.decals.push(Decal { vol, mat });
        self
    }
    pub fn bump(mut self, b: Bump, frame: M3, origin: V3) -> Part {
        self.bump = b;
        self.frame = frame;
        self.origin = origin;
        self
    }
    pub fn group(mut self, g: u8) -> Part {
        self.line_group = g;
        self
    }
    pub fn finish(&mut self) {
        let mut c = V3::ZERO;
        for p in &self.prims {
            c += p.bound().0;
        }
        c = c * (1.0 / self.prims.len().max(1) as f32);
        let mut r = 0.0f32;
        for p in &self.prims {
            let (pc, pr) = p.bound();
            r = r.max((pc - c).len() + pr);
        }
        self.bound = (c, r);
    }
    #[inline]
    pub fn dist(&self, p: V3) -> f32 {
        let mut d = f32::MAX;
        for q in &self.prims {
            d = if d == f32::MAX { q.dist(p) } else { smin(d, q.dist(p), q.k) };
        }
        for c in &self.cuts {
            d = d.max(match c {
                Cut::Plane(n, k) => n.dot(p) - k,
                Cut::Inside(q) => q.dist(p),
                Cut::Outside(q) => -q.dist(p),
            });
        }
        d
    }
    /// Normal plus any line the surface pattern draws on itself.
    pub fn surface(&self, p: V3) -> (V3, u8) {
        let n = self.normal(p);
        if !matches!(self.bump, Bump::Brick(..) | Bump::Tile(..) | Bump::Board(_) | Bump::Slat(..) | Bump::Corr(_) | Bump::Rough(..)) {
            return (n, 0);
        }
        let q = self.frame.unapply(p - self.origin);
        let m = self.frame.unapply(n);
        let (u, v) = if m.x.abs() > 0.7 { (q.z, q.y) } else if m.y.abs() > 0.7 { (q.x, q.z) } else { (q.x, q.y) };
        let (mut a, mut b, mut line) = (0.0f32, 0.0f32, 0u8);
        match self.bump {
            Bump::Brick(w, h) | Bump::Tile(w, h) => {
                let brick = matches!(self.bump, Bump::Brick(..));
                let row = (v / h).floor();
                let uu = u / w + if brick && row as i32 & 1 == 0 { 0.5 } else { 0.0 };
                let col = uu.floor();
                let (fu, fv) = ((uu - col) * w, v - row * h);
                let r = hash2(col as i32, row as i32, 11);
                let r2 = hash2(col as i32, row as i32, 29);
                let g = if brick { 0.55 } else { 0.22 };
                b = (r - 0.5) * g + 0.05;
                a = (r2 - 0.5) * g * 0.7;
                if fv < 0.0145 || fu < 0.0145 {
                    line = 3;
                    b -= 0.25;
                } else if fv > h - 0.018 {
                    b += 0.22;
                }
                if brick && r2 > 0.93 {
                    b -= 0.6;
                }
            }
            Bump::Board(w) => {
                let col = (u / w).floor();
                let f = u - col * w;
                let r = hash2(col as i32, 5, 3);
                b = (r - 0.5) * 0.34 + (noise2(u * 60.0, v * 3.0 + r * 40.0, 5) - 0.5) * 0.7;
                a = (r - 0.5) * 0.3;
                if f < 0.0145 {
                    line = 1;
                } else if f < 0.032 {
                    a -= 0.35;
                }
            }
            Bump::Slat(h, k) => {
                let row = (v / h).floor();
                let f = v / h - row;
                let r = hash2(row as i32, 5, 3);
                b = (f - 0.5) * k + (r - 0.5) * 0.2 + (noise2(u * 3.0 + r * 40.0, v * 60.0, 5) - 0.5) * 0.35;
                if f * h < 0.0145 {
                    line = 3;
                }
            }
            Bump::Corr(w) => {
                a = (u / w * std::f32::consts::TAU).sin() * 0.62;
                b = (noise2(u * 5.0, v * 1.3, 9) - 0.5) * 0.35;
            }
            Bump::Rough(k, f) => {
                a = (fbm2(u * f, v * f, 3, 3) - 0.5) * k;
                b = (fbm2(u * f + 40.0, v * f, 3, 7) - 0.5) * k;
            }
            _ => {}
        }
        let t = if m.x.abs() > 0.7 { v3(0.0, b, a) } else if m.y.abs() > 0.7 { v3(a, 0.0, b) } else { v3(a, b, 0.0) };
        ((n + self.frame.apply(t)).norm(), line)
    }
    pub fn normal(&self, p: V3) -> V3 {
        const E: f32 = 0.0016;
        let k = [v3(1.0, -1.0, -1.0), v3(-1.0, -1.0, 1.0), v3(-1.0, 1.0, -1.0), v3(1.0, 1.0, 1.0)];
        let mut n = V3::ZERO;
        for e in k {
            n += e * self.dist(p + e * E);
        }
        let mut n = n.norm();
        let bump = |f: &dyn Fn(V3) -> f32, n: V3| {
            let q = self.frame.unapply(p - self.origin);
            let h = 0.004;
            let b = f(q);
            let g = v3(f(q + v3(h, 0.0, 0.0)) - b, f(q + v3(0.0, h, 0.0)) - b, f(q + v3(0.0, 0.0, h)) - b) * (1.0 / h);
            let g = self.frame.apply(g);
            (n - (g - n * g.dot(n))).norm()
        };
        match self.bump {
            Bump::None => {}
            Bump::Folds(a, f) => {
                n = bump(
                    &|q| {
                        let w = noise3(v3(q.x * f * 0.55, q.y * f * 0.5, q.z * f * 0.55), 7) * 5.0;
                        ((q.y * f * 1.5 + q.x * f * 0.8 + w).sin() * 0.5 + 0.5).powi(2) * a
                    },
                    n,
                )
            }
            Bump::Ribs(a, f) => n = bump(&|q| (q.y * f).sin() * a, n),
            Bump::Hair(a, f) => {
                n = bump(
                    &|q| {
                        let w = noise3(q * 14.0, 3) * 2.2;
                        ((q.z * f + q.x * f * 0.35 + w).sin() * 0.6 + (q.z * f * 2.3 + w * 2.0).sin() * 0.4) * a
                    },
                    n,
                )
            }
            _ => {}
        }
        n
    }
}
