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
    /// Which limb it belongs to, for the skinning.
    pub zone: u8,
}

impl Prim {
    pub fn new(shape: Shape, rot: M3, pos: V3, k: f32) -> Prim {
        Prim { shape, rot, pos, k, grow: 0.0, zone: 0 }
    }
    pub fn of(self, zone: u8) -> Prim {
        Prim { zone, ..self }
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
    /// How much faster than one moves can the distance change? Not at all, but
    /// for ellipsoids, whose distance is an estimate; none in either game
    /// outruns this.
    pub fn pace(&self) -> f32 {
        match self.shape {
            Shape::Ellipsoid(r) if r.x.min(r.y).min(r.z) < r.x.max(r.y).max(r.z) * 0.98 => 2.2,
            _ => 1.0001,
        }
    }
    /// The slope of a tapered capsule's side: sine and cosine. They are the
    /// same wherever one asks from, and half the price of asking.
    pub fn slope(&self) -> [f32; 2] {
        let Shape::Cone(h, r1, r2) = self.shape else { return [0.0; 2] };
        let b = (r1 - r2) / h;
        [b, (1.0 - b * b).max(0.0).sqrt()]
    }
    #[inline]
    pub fn dist(&self, p: V3) -> f32 {
        self.dist_on(p, self.slope())
    }
    #[inline]
    fn dist_on(&self, p: V3, [b, a]: [f32; 2]) -> f32 {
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

impl Prim {
    /// Distance and the direction it grows in.
    pub fn grad(&self, p: V3) -> (f32, V3) {
        self.grad_on(p, self.slope())
    }
    fn grad_on(&self, p: V3, [b, a]: [f32; 2]) -> (f32, V3) {
        let q = self.rot.unapply(p - self.pos);
        let (d, g) = match self.shape {
            Shape::Ellipsoid(r) => {
                let a = v3(q.x / r.x, q.y / r.y, q.z / r.z);
                let b = v3(a.x / r.x, a.y / r.y, a.z / r.z);
                let (k0, k1) = (a.len(), b.len());
                if k1 < 1e-6 { (-r.x.min(r.y).min(r.z), v3(0.0, 1.0, 0.0)) } else { (k0 * (k0 - 1.0) / k1, b * (1.0 / k1)) }
            }
            Shape::Cone(h, r1, r2) => {
                let qx = (q.x * q.x + q.z * q.z).sqrt().max(1e-9);
                let k = qx * -b + q.y * a;
                if k < 0.0 {
                    let l = q.len().max(1e-9);
                    (l - r1, q * (1.0 / l))
                } else if k > a * h {
                    let e = v3(q.x, q.y - h, q.z);
                    let l = e.len().max(1e-9);
                    (l - r2, e * (1.0 / l))
                } else {
                    (qx * a + q.y * b - r1, v3(q.x / qx * a, b, q.z / qx * a))
                }
            }
            Shape::Box(h, r) => {
                let d = v3(q.x.abs() - h.x + r, q.y.abs() - h.y + r, q.z.abs() - h.z + r);
                let o = v3(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0));
                let l = o.len();
                let s = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
                if l > 0.0 {
                    (l - r, v3(o.x * s(q.x), o.y * s(q.y), o.z * s(q.z)) * (1.0 / l))
                } else if d.x > d.y && d.x > d.z {
                    (d.x - r, v3(s(q.x), 0.0, 0.0))
                } else if d.y > d.z {
                    (d.y - r, v3(0.0, s(q.y), 0.0))
                } else {
                    (d.z - r, v3(0.0, 0.0, s(q.z)))
                }
            }
            Shape::Torus(a, b) => {
                let r = (q.x * q.x + q.z * q.z).sqrt().max(1e-9);
                let l = r - a;
                let m = (l * l + q.y * q.y).sqrt().max(1e-9);
                (m - b, v3(q.x / r * l / m, q.y / m, q.z / r * l / m))
            }
            Shape::Cyl(h, r, e) => {
                let l = (q.x * q.x + q.z * q.z).sqrt().max(1e-9);
                let (dx, dy) = (l - r + e, q.y.abs() - h + e);
                let sy = if q.y < 0.0 { -1.0 } else { 1.0 };
                let (ox, oy) = (dx.max(0.0), dy.max(0.0));
                let o = (ox * ox + oy * oy).sqrt();
                let (gx, gy) = if o > 0.0 { (ox / o, oy / o) } else if dx > dy { (1.0, 0.0) } else { (0.0, 1.0) };
                (o + dx.max(dy).min(0.0) - e, v3(q.x / l * gx, gy * sy, q.z / l * gx))
            }
        };
        (d - self.grow, self.rot.apply(g))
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
    /// Scoops a volume out with a rounded lip this wide.
    Carve(Prim, f32),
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
    // ---- prints and weaves, in the part's own frame ----
    /// Hoops across the body: pitch.
    Stripes(f32),
    /// Heavy twill with stitching: fold strength.
    Denim(f32),
    /// Bandage or cord turns along Y: pitch.
    Wrap(f32),
    /// Padded channels: pitch.
    Quilt(f32),
    Camo(f32),
    Plaid(f32),
    Floral(f32),
    /// A stripe of the second colour down the outside seam: width.
    Piping(f32),
    Curls(f32),
    /// Tattoos: size.
    Ink(f32),
    /// The back of a hand in pen: half its size, and which hand.
    Fist(f32, f32),
    /// The muscles of a bare arm in pen: half its size, and which arm.
    Sinew(f32, f32),
    /// A bare chest in pen: half its size, below zero for a woman's.
    Chest(f32, f32),
    /// Folds that burst from the crook of a sleeve: metres down to the elbow,
    /// and which arm.
    Crook(f32, f32),
    /// A bare belly in pen: half its size, and whether a load line is
    /// tattooed on it.
    Gut(f32, bool),
    /// Teeth painted on a welder's mask: half its size.
    Maw(f32),
    /// `Sinew`, with an anchor on the forearm.
    Anchor(f32, f32),
    /// A trouser leg in pen: metres from hip to knee, and which leg.
    Trews(f32, f32),
    /// A boot in pen: half its size, and which foot.
    Boot(f32, f32),
    /// The body of a garment in pen: half its size, and a mark printed on it
    /// (0 none, 1 rook, 2 moon, 3 undertow, 4 fishbone, 5 load line).
    Cloth(f32, u8),
    /// `Fist`, in bandages.
    Taped(f32, f32),
    /// `Crook`, with bands of the partner colour round the sleeve: two on the
    /// upper arm, or three at the cuff.
    Banded(f32, f32, bool),
    /// Hair set in waves, drawn on the map of the head.
    Waves(f32),
    /// Fish scales down a tight dress, dying out towards the hem: half its size.
    Scales(f32),
    /// The glass of a lantern, with a flame in it, and a pair of eyes.
    Lamp,
    /// Spectacles that show nothing of the eyes behind them, and all of the mood.
    Specs,
    /// The seams, creases and shine of a boxing glove: half its size, and
    /// which hand.
    Mitt(f32, f32),
    /// The skin of a great fish: its head, on the map of the head of whoever
    /// wears it, or, above zero, what hangs down their back.
    Fish(f32),
    /// The window of a diver's helmet, which has to do for a face.
    Pane,
    /// What lies in the shadow under a great beard: solid ink from the cheek
    /// down.
    Under,
}
impl Bump {
    /// How the shader is told: a pattern number and one byte of size.
    pub fn code(&self) -> [u8; 2] {
        let b = |x: f32| clamp(x, 0.0, 255.0).round() as u8;
        let two = |w: f32, h: f32| (clamp((w / 0.04).round(), 1.0, 15.0) as u8) << 4 | clamp((h / 0.04).round(), 1.0, 15.0) as u8;
        match *self {
            Bump::None => [0, 0],
            Bump::Folds(a, _) => [1, b(a * 128.0)],
            Bump::Ribs(_, f) => [2, b(f)],
            Bump::Hair(a, _) => [3, b(a * 128.0)],
            Bump::Brick(w, h) => [4, two(w, h)],
            Bump::Tile(w, h) => [5, two(w, h)],
            Bump::Board(w) => [6, b(w * 100.0)],
            Bump::Slat(h, _) => [7, b(h * 100.0)],
            Bump::Corr(w) => [8, b(w * 100.0)],
            Bump::Rough(a, _) => [9, b(a * 64.0)],
            Bump::Stripes(p) => [10, b(p * 1000.0)],
            Bump::Denim(a) => [11, b(a * 128.0)],
            Bump::Wrap(p) => [12, b(p * 1000.0)],
            Bump::Quilt(p) => [13, b(p * 1000.0)],
            Bump::Camo(p) => [14, b(p * 1000.0)],
            Bump::Plaid(p) => [15, b(p * 1000.0)],
            Bump::Floral(p) => [16, b(p * 1000.0)],
            Bump::Piping(p) => [17, b(p * 1000.0)],
            Bump::Curls(p) => [18, b(p * 1000.0)],
            Bump::Ink(p) => [19, b(p * 1000.0)],
            // 20 is woven cloth.
            Bump::Fist(a, sd) => [21, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Sinew(a, sd) => [22, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Chest(a, sd) => [23, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Crook(a, sd) => [24, b(clamp(a * 200.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Gut(a, mark) => [25, b(clamp(a * 100.0, 1.0, 127.0)) + if mark { 128 } else { 0 }],
            Bump::Maw(a) => [26, b(clamp(a * 100.0, 1.0, 127.0))],
            Bump::Anchor(a, sd) => [27, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Trews(a, sd) => [28, b(clamp(a * 200.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Boot(a, sd) => [29, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Cloth(a, m) => [30, b(clamp(a * 20.0, 1.0, 31.0)) + m * 32],
            Bump::Taped(a, sd) => [31, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Waves(a) => [34, b(a * 100.0)],
            Bump::Scales(a) => [35, b(clamp(a * 100.0, 1.0, 127.0))],
            Bump::Lamp => [36, 0],
            Bump::Specs => [38, 0],
            Bump::Mitt(a, sd) => [37, b(clamp(a * 100.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
            Bump::Fish(a) => [38, b(a)],
            Bump::Pane => [39, 0],
            Bump::Under => [40, 0],
            Bump::Banded(a, sd, cuff) => [if cuff { 33 } else { 32 }, b(clamp(a * 200.0, 1.0, 127.0)) + if sd > 0.0 { 0 } else { 128 }],
        }
    }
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
    /// The same for each primitive.
    pub balls: Vec<(V3, f32)>,
    /// Grid size when meshed, metres.
    pub cell: f32,
    /// Outline weight, 1 is normal.
    pub line: f32,
    /// Moves on its own, so it cannot be trusted to hide what is under it.
    pub free: bool,
    /// Grid size for a thing with something printed on it, 0 for whatever suits its size.
    pub fine: f32,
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
            balls: vec![],
            cell: 0.011,
            line: 1.0,
            free: false,
            fine: 0.0,
        }
    }
    pub fn fine(mut self, c: f32) -> Part {
        self.fine = c;
        self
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
    pub fn cell(mut self, c: f32) -> Part {
        self.cell = c;
        self
    }
    pub fn zone(mut self, z: u8) -> Part {
        for p in &mut self.prims {
            p.zone = z;
        }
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
        self.balls = self.prims.iter().map(|p| p.bound()).collect();
    }
    #[inline]
    pub fn dist(&self, p: V3) -> f32 {
        self.trim(p, self.prims.iter().fold(f32::MAX, |d, q| if d == f32::MAX { q.dist(p) } else { smin(d, q.dist(p), q.k) }))
    }
    #[inline]
    fn trim(&self, p: V3, mut d: f32) -> f32 {
        for c in &self.cuts {
            d = d.max(match c {
                Cut::Plane(n, k) => n.dot(p) - k,
                Cut::Inside(q) => q.dist(p),
                Cut::Outside(q) => -q.dist(p),
                Cut::Carve(q, k) => -smin(-d, q.dist(p), *k),
            });
        }
        d
    }
    /// The same distance, asking only the primitives that matter there. It is
    /// exact below `far`; above, it is only known to be more than that.
    #[inline]
    pub fn dist_of(&self, near: &Near, p: V3, far: f32) -> f32 {
        let t = (p - near.c).len();
        let mut d = f32::MAX;
        for l in &near.list {
            let q = &self.prims[l.i as usize];
            // Too far behind what is there to show, or to melt into it.
            if l.off - t * l.pace >= d.min(far + near.k) + near.k {
                continue;
            }
            let e = q.dist_on(p, l.slope);
            d = if d == f32::MAX { e } else { smin(d, e, q.k) };
        }
        if d == f32::MAX { d } else { self.trim(p, d) }
    }
    /// The two surfaces that meet nearest to `p` where a cut goes through
    /// the form, or through another cut: distances and directions.
    fn meet(&self, near: &Near, p: V3) -> [(f32, V3); 2] {
        let far = (f32::MIN, V3::ZERO);
        let mut top = [self.grad_with(near, p, false), far];
        for c in &self.cuts {
            let e = match c {
                Cut::Plane(n, k) => (n.dot(p) - k, *n),
                Cut::Inside(q) => q.grad(p),
                Cut::Outside(q) => {
                    let (e, f) = q.grad(p);
                    (-e, -f)
                }
                Cut::Carve(..) => continue,
            };
            if e.0 > top[0].0 {
                top = [e, top[0]];
            } else if e.0 > top[1].0 {
                top[1] = e;
            }
        }
        top
    }
    /// The nearest point on a cut edge, if there is one within `reach`.
    pub fn edge(&self, near: &Near, p: V3, reach: f32) -> Option<V3> {
        if self.cuts.is_empty() {
            return None;
        }
        let mut q = p;
        for i in 0..4 {
            let [(d, g), (e, f)] = self.meet(near, q);
            if e < -reach * 1.5 {
                return None;
            }
            let c = g.dot(f);
            // Surfaces that all but line up have no edge between them.
            if c.abs() > 0.985 {
                return None;
            }
            let k = 1.0 / (1.0 - c * c);
            let m = g * ((c * e - d) * k) + f * ((c * d - e) * k);
            if i == 0 && m.len() > reach * 1.6 {
                return None;
            }
            q += m;
        }
        ((q - p).len() < reach).then_some(q)
    }
    pub fn grad_of(&self, near: &Near, p: V3) -> (f32, V3) {
        self.grad_with(near, p, true)
    }
    fn grad_with(&self, near: &Near, p: V3, cut: bool) -> (f32, V3) {
        let (mut d, mut g) = (f32::MAX, V3::ZERO);
        let t = (p - near.c).len();
        for l in &near.list {
            let q = &self.prims[l.i as usize];
            if l.off - t * l.pace >= d + near.k {
                continue;
            }
            let (e, f) = q.grad_on(p, l.slope);
            if d == f32::MAX {
                (d, g) = (e, f);
                continue;
            }
            let h = if q.k > 0.0 { (q.k - (d - e).abs()).max(0.0) / q.k } else { 0.0 };
            let m = d.min(e) - h * h * q.k * 0.25;
            g = if d < e { g * (1.0 - h * 0.5) + f * (h * 0.5) } else { f * (1.0 - h * 0.5) + g * (h * 0.5) };
            d = m;
        }
        for c in &self.cuts {
            if let Cut::Carve(q, k) = c {
                let (e, f) = q.grad(p);
                let (e, f) = (-e, -f);
                let h = (*k - (d - e).abs()).max(0.0) / *k;
                g = if d > e { g * (1.0 - h * 0.5) + f * (h * 0.5) } else { f * (1.0 - h * 0.5) + g * (h * 0.5) };
                d = d.max(e) + h * h * *k * 0.25;
                continue;
            }
            let (e, f) = match c {
                Cut::Plane(n, k) => (n.dot(p) - k, *n),
                Cut::Inside(q) => q.grad(p),
                Cut::Outside(q) => {
                    let (e, f) = q.grad(p);
                    (-e, -f)
                }
                Cut::Carve(..) => continue,
            };
            if cut && e > d {
                (d, g) = (e, f);
            }
        }
        (d, g.norm())
    }
    /// Primitives that matter within `r` of `c`.
    pub fn close(&self, c: V3, r: f32, near: &mut Near) {
        near.c = c;
        near.k = 0.0;
        near.list.clear();
        for (i, q) in self.balls.iter().enumerate() {
            let k = self.prims[i].k;
            let l = r + q.1 + k;
            let e = c - q.0;
            if e.dot(e) < l * l {
                let (q, slope) = (&self.prims[i], self.prims[i].slope());
                near.list.push(Listed { i: i as u16, off: q.dist_on(c, slope), pace: q.pace(), slope });
                near.k = near.k.max(k);
            }
        }
    }
}

/// What can matter round one place, and how far off each of it is from there.
/// A distance changes no faster than one moves, near enough, so a step away
/// from `c` most of a list can be told to be too far without asking it: balls
/// round long limbs overlap a great deal more than the limbs do.
#[derive(Default)]
pub struct Near {
    pub c: V3,
    /// The widest any of them melts.
    pub k: f32,
    pub list: Vec<Listed>,
}
/// One primitive in it, with what need not be worked out twice.
pub struct Listed {
    i: u16,
    /// How far from `c`.
    off: f32,
    pub pace: f32,
    slope: [f32; 2],
}
