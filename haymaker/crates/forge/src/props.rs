//! Sculpts for things: weapons, crates, food, the odd frozen fish.

use crate::arms;
use crate::look::mat;
use crate::math::*;
use crate::sdf::*;

fn part(m: u8) -> Part {
    Part::new(m)
}
fn ell(x: f32, y: f32, z: f32) -> Shape {
    Shape::Ellipsoid(v3(x, y, z))
}
fn at(s: Shape, x: f32, y: f32, z: f32) -> Prim {
    Prim::new(s, M3::ID, v3(x, y, z), 0.0)
}
fn rod(a: V3, b: V3, r1: f32, r2: f32) -> Prim {
    Prim::bone(a, b, r1, r2, 0.0)
}

/// The number a model's name ends in.
fn worn(model: &str) -> usize {
    model.bytes().last().map_or(0, |b| if b.is_ascii_digit() { (b - b'0') as usize } else { 0 })
}

/// How far a round thing may be from round, in metres: what is made of a hundred
/// others doesn't have to be as fine as one that is held up to the light.
pub fn fine(model: &str) -> f32 {
    if matches!(model, "net" | "heap") { 0.016 } else { 0.006 }
}

/// Every model there is.
pub const MODELS: [&str; 87] = [
    "pipe", "oar", "knife", "bottle", "swordfish", "baton", "mic", "note", "anchor", "hatch", "hatch1", "hatch2",
    "harpoon", "iron", "coil0", "coil1", "coil2", "coil3", "flare", "crate", "barrel", "drum", "pot", "net", "heap",
    "fish", "winch", "drumwheel", "press", "press_jaw", "tin", "bigtin", "matin", "tinlid", "blown", "filleter",
    "redglove", "car0", "car1", "car2", "car3", "car4", "hubcap", "fender", "icebox", "bin", "chips", "dumplings",
    "apple", "purse", "star", "i_fist", "i_heart", "i_boot", "i_star", "i_ring", "i_flame", "i_bomb", "i_clock",
    "i_shield", "i_spike", "i_pipe", "i_wind", "plank", "shard", "gallows", "gibbet", "wrecklamp", "darklamp", "link",
    "puddle", "sword", "greatsword", "dagger", "axe", "mace", "spear", "halberd", "torch", "shield", "shield1",
    "shield2", "roundshield", "roundshield1", "roundshield2", "chest", "ham",
];

/// Weapons lie along +X with the grip at the origin; everything else stands on
/// the ground.
pub fn parts(model: &str) -> Vec<Part> {
    named(model).unwrap_or_else(|| vec![part(mat::ACCENT).add(at(ell(0.1, 0.1, 0.1), 0.0, 0.1, 0.0))])
}
/// The same, or nothing if there is no such thing.
pub fn named(model: &str) -> Option<Vec<Part>> {
    let x = v3(1.0, 0.0, 0.0);
    Some(match model {
        "pipe" => vec![
            part(mat::METAL).add(rod(v3(-0.10, 0.0, 0.0), v3(0.62, 0.0, 0.0), 0.024, 0.024)),
            part(mat::METAL).add(Prim::new(Shape::Cyl(0.045, 0.040, 0.008), M3::rot_z(-1.5708), v3(0.60, 0.0, 0.0), 0.0)).group(2),
            part(mat::METAL).add(rod(v3(0.60, 0.0, 0.0), v3(0.60, 0.09, 0.0), 0.030, 0.030)).group(3),
            part(mat::LEATHER).add(rod(v3(-0.08, 0.0, 0.0), v3(0.09, 0.0, 0.0), 0.030, 0.030)).bump(Bump::Ribs(0.006, 200.0), M3::along(x, x), V3::ZERO).group(4),
        ],
        "oar" => vec![
            part(mat::WOOD).add(rod(v3(-0.18, 0.0, 0.0), v3(0.72, 0.0, 0.0), 0.022, 0.024)),
            part(mat::WOOD).add(Prim::new(ell(0.20, 0.072, 0.018), M3::ID, v3(0.84, 0.0, 0.0), 0.0)).group(1),
            part(mat::ACCENT).add(Prim::new(ell(0.205, 0.075, 0.021), M3::ID, v3(0.84, 0.0, 0.0), 0.0)).slab(v3(0.93, 0.0, 0.0), x, -0.03, 0.03).group(2),
            part(mat::LEATHER).add(rod(v3(-0.10, 0.0, 0.0), v3(0.10, 0.0, 0.0), 0.028, 0.028)).group(3),
        ],
        "knife" => vec![
            part(mat::METAL).add(at(Shape::Box(v3(0.15, 0.026, 0.008), 0.005), 0.20, 0.004, 0.0)).cut(Cut::Plane(v3(0.45, 0.9, 0.0).norm(), 0.155)),
            part(mat::LEATHER).add(rod(v3(-0.06, 0.0, 0.0), v3(0.05, 0.0, 0.0), 0.021, 0.019)).group(1),
            part(mat::ACCENT).add(at(Shape::Box(v3(0.010, 0.036, 0.016), 0.006), 0.055, 0.0, 0.0)).group(2),
        ],
        "bottle" => vec![
            part(mat::GLOW).add(rod(v3(0.06, 0.0, 0.0), v3(0.22, 0.0, 0.0), 0.046, 0.046)).add(Prim { k: 0.05, ..rod(v3(-0.06, 0.0, 0.0), v3(0.06, 0.0, 0.0), 0.018, 0.022) }),
            part(mat::TOP).add(rod(v3(0.09, 0.0, 0.0), v3(0.19, 0.0, 0.0), 0.049, 0.049)).slab(v3(0.14, 0.0, 0.0), x, -0.045, 0.045).group(1),
        ],
        // Stiff as a board and held by the tail.
        "swordfish" => {
            let body = Prim::new(ell(0.52, 0.145, 0.10), M3::ID, v3(0.62, 0.0, 0.0), 0.0);
            vec![
                part(mat::LEGS)
                    .add(body)
                    .add(Prim { k: 0.10, ..rod(v3(0.05, 0.0, 0.0), v3(0.40, 0.0, 0.0), 0.034, 0.10) })
                    .decal(at(Shape::Box(v3(0.7, 0.10, 0.4), 0.0), 0.62, -0.115, 0.0), mat::TOP)
                    .decal(at(ell(0.026, 0.026, 0.3), 0.98, 0.030, 0.0), mat::EYE)
                    .decal(at(ell(0.013, 0.013, 0.3), 0.985, 0.030, 0.0), mat::PUPIL)
                    .group(1),
                part(mat::METAL).add(rod(v3(1.06, 0.005, 0.0), v3(1.62, 0.02, 0.0), 0.038, 0.007)).group(2),
                part(mat::LEGS2).add(Prim::new(ell(0.13, 0.20, 0.013), M3::rot_z(0.55), v3(0.80, 0.16, 0.0), 0.0)).cut(Cut::Plane(v3(0.0, -1.0, 0.0), -0.08)).group(3),
                part(mat::LEGS2).add(Prim::new(ell(0.055, 0.17, 0.014), M3::rot_z(-0.65), v3(-0.05, 0.10, 0.0), 0.0)).add(Prim::new(ell(0.055, 0.17, 0.014), M3::rot_z(0.65), v3(-0.05, -0.10, 0.0), 0.0)).group(4),
                part(mat::LEGS2).add(Prim::new(ell(0.13, 0.035, 0.012), M3::rot_z(0.9), v3(0.70, -0.13, 0.08), 0.0)).group(5),
                part(mat::GLOW).add(Prim::new(ell(0.10, 0.045, 0.05), M3::rot_z(0.2), v3(0.55, 0.11, 0.05), 0.0)).add(Prim::new(ell(0.06, 0.04, 0.05), M3::ID, v3(0.30, 0.06, 0.06), 0.0)).group(6),
            ]
        }
        "baton" => vec![
            part(mat::INK).add(rod(v3(-0.12, 0.0, 0.0), v3(0.12, 0.0, 0.0), 0.028, 0.026)).bump(Bump::Ribs(0.006, 160.0), M3::along(x, x), V3::ZERO),
            part(mat::METAL).add(rod(v3(0.12, 0.0, 0.0), v3(0.62, 0.0, 0.0), 0.020, 0.018)).group(1),
            part(mat::GLOW).add(at(ell(0.05, 0.040, 0.040), 0.66, 0.0, 0.0)).add(at(Shape::Torus(0.030, 0.012), 0.44, 0.0, 0.0)).group(2),
        ],
        // Held by the middle, the heavy end out in front.
        "mic" => vec![
            part(mat::METAL).add(rod(v3(-0.66, 0.0, 0.0), v3(0.76, 0.0, 0.0), 0.015, 0.018)),
            part(mat::INK).add(rod(v3(-0.10, 0.0, 0.0), v3(0.10, 0.0, 0.0), 0.024, 0.024)).add(rod(v3(-0.36, 0.0, 0.0), v3(-0.30, 0.0, 0.0), 0.028, 0.028)).group(1),
            part(mat::METAL).add(Prim::new(Shape::Cyl(0.155, 0.022, 0.012), M3::rot_z(-1.5708), v3(0.78, 0.0, 0.0), 0.0)).group(2).cell(0.010),
            part(mat::ACCENT).add(Prim::new(Shape::Cyl(0.110, 0.012, 0.008), M3::rot_z(-1.5708), v3(0.806, 0.0, 0.0), 0.0)).group(3).cell(0.010),
            part(mat::METAL).add(rod(v3(-0.66, 0.0, 0.0), v3(-0.72, 0.035, 0.0), 0.020, 0.026)).group(4).cell(0.007),
            part(mat::TOP).add(Prim::new(ell(0.062, 0.046, 0.046), M3::rot_z(-0.5), v3(-0.755, 0.060, 0.0), 0.0)).bump(Bump::Ribs(0.007, 130.0), M3::rot_z(-0.5), V3::ZERO).group(5).cell(0.007),
        ],
        // A note, held.
        "note" => vec![
            part(mat::GLOW).add(at(ell(0.105, 0.075, 0.060), -0.05, 0.08, 0.0)).add(rod(v3(0.040, 0.09, 0.0), v3(0.040, 0.40, 0.0), 0.020, 0.018)).add(Prim { k: 0.02, ..rod(v3(0.040, 0.40, 0.0), v3(0.150, 0.30, 0.0), 0.030, 0.012) }).add(Prim { k: 0.02, ..rod(v3(0.150, 0.30, 0.0), v3(0.140, 0.20, 0.0), 0.016, 0.006) }),
        ],
        "anchor" => {
            let mut v = vec![part(mat::METAL)
                .add(rod(v3(0.02, 0.0, 0.0), v3(0.98, 0.0, 0.0), 0.046, 0.058))
                .add(Prim { k: 0.04, ..rod(v3(0.98, 0.0, 0.0), v3(0.84, 0.30, 0.0), 0.062, 0.044) })
                .add(Prim { k: 0.04, ..rod(v3(0.98, 0.0, 0.0), v3(0.84, -0.30, 0.0), 0.062, 0.044) })
                .group(1)];
            for s in [1.0f32, -1.0] {
                v.push(part(mat::METAL).add(Prim::new(ell(0.13, 0.075, 0.035), M3::rot_z(1.05 * s), v3(0.78, 0.34 * s, 0.0), 0.0)).group(2));
            }
            v.push(part(mat::WOOD).add(rod(v3(0.17, -0.22, 0.0), v3(0.17, 0.22, 0.0), 0.034, 0.034)).group(3));
            v.push(part(mat::ACCENT).add(rod(v3(0.40, 0.0, 0.0), v3(0.62, 0.0, 0.0), 0.062, 0.062)).slab(v3(0.51, 0.0, 0.0), x, -0.07, 0.07).group(4));
            v
        }
        // A watertight door with the wheel still on it: carried like a shield,
        // upright when the grip points up, its face turned to the enemy.
        "hatch" | "hatch1" | "hatch2" => {
            // What has been done to it: nothing, dents and a bent wheel, stove in.
            let bad = model.as_bytes().get(5).map_or(0, |b| b - b'0');
            let y = M3::rot_z(-1.5708);
            // Local: X along the door, N out of its face, S across it.
            let (n, s) = (v3(0.0, -0.80, 0.60), v3(0.0, 0.60, 0.80));
            let f = M3 { x, y: n, z: s };
            // Far enough out for a fist behind it.
            let c = n * 0.130 + v3(0.05, 0.0, 0.0);
            let bite = |p: Part, k: usize| {
                // Fists, and where they went in.
                let at = [(0.27, 0.10, 0.115), (-0.24, -0.13, 0.125), (0.05, -0.24, 0.105), (-0.36, 0.14, 0.12), (0.40, -0.12, 0.13)];
                at.iter().take(k).fold(p, |p, (dx, ds, r)| p.cut(Cut::Carve(Prim::new(Shape::Ellipsoid(v3(*r, 0.052, r * 0.86)), f, c + x * *dx + s * *ds + n * 0.030, 0.0), 0.014)))
            };
            let slab = |hx: f32, hz: f32, th: f32, off: f32, r: f32| Prim::new(Shape::Box(v3(hx, th, hz), r), f, c + n * off, 0.0);
            let mut v = vec![
                bite(part(mat::ACCENT).add(slab(0.50, 0.30, 0.020, 0.0, 0.018)), [0, 2, 5][bad as usize]).cut(Cut::Inside(Prim::new(Shape::Ellipsoid(v3(0.60, 0.9, 0.37)), f, c, 0.0))).cell(0.012),
                part(mat::METAL).add(Prim::new(Shape::Ellipsoid(v3(0.535, 0.045, 0.325)), f, c, 0.0)).cut(Cut::Outside(Prim::new(Shape::Ellipsoid(v3(0.470, 0.9, 0.262)), f, c, 0.0))).group(1).cell(0.012),
                part(mat::METAL).add(Prim::new(Shape::Torus(0.150, 0.026), f.mul(&M3::rot_x(0.34 * bad as f32)), c + n * 0.100 + x * 0.04, 0.0)).group(3).cell(0.009),
            ];
            let hub = c + x * 0.04;
            for i in 0..3 - bad as usize {
                let a = i as f32 * 1.0472 + 0.3;
                let d = x * a.cos() + s * a.sin();
                v.push(part(mat::METAL).add(rod(hub + n * 0.100 - d * 0.145, hub + n * 0.100 + d * 0.145, 0.016, 0.016)).group(4).cell(0.008));
            }
            v.push(part(mat::METAL).add(rod(hub, hub + n * 0.115, 0.044, 0.038)).group(5).cell(0.009));
            for (dx, ds) in [(0.36, 0.17), (0.36, -0.17), (-0.36, 0.17), (-0.36, -0.17), (0.0, 0.27), (0.0, -0.27)].into_iter().skip(2 * bad as usize) {
                v.push(part(mat::METAL).add(Prim::new(ell(0.026, 0.020, 0.026), f, c + x * dx + s * ds + n * 0.020, 0.0)).group(6).cell(0.008));
            }
            // The handle behind it.
            v.push(part(mat::LEATHER).add(rod(v3(-0.09, 0.0, 0.0), v3(0.09, 0.0, 0.0), 0.024, 0.024)).group(7));
            let _ = y;
            v
        }
        "harpoon" => {
            let mut v = vec![
                part(mat::WOOD).add(rod(v3(-0.55, 0.0, 0.0), v3(0.52, 0.0, 0.0), 0.021, 0.021)),
                part(mat::METAL).add(rod(v3(0.50, 0.0, 0.0), v3(0.86, 0.0, 0.0), 0.017, 0.013)).group(1),
                part(mat::METAL).add(at(Shape::Box(v3(0.12, 0.055, 0.010), 0.004), 0.90, 0.0, 0.0)).cut(Cut::Plane(v3(0.42, 0.91, 0.0).norm(), 0.418)).cut(Cut::Plane(v3(0.42, -0.91, 0.0).norm(), 0.418)).group(2).cell(0.008),
                part(mat::METAL).add(rod(v3(0.84, 0.0, 0.0), v3(0.73, 0.085, 0.0), 0.014, 0.006)).add(rod(v3(0.84, 0.0, 0.0), v3(0.73, -0.085, 0.0), 0.014, 0.006)).group(3).cell(0.007),
                part(mat::METAL).add(Prim::new(Shape::Torus(0.034, 0.009), M3::rot_x(1.5708), v3(-0.60, 0.0, 0.0), 0.0)).group(4).cell(0.006),
            ];
            for (a, b) in [(0.36, 0.50), (-0.10, 0.10)] {
                v.push(part(mat::ACCENT).add(rod(v3(a, 0.0, 0.0), v3(b, 0.0, 0.0), 0.028, 0.028)).bump(Bump::Ribs(0.006, 160.0), M3::along(x, x), V3::ZERO).group(5));
            }
            v
        }
        // Longer than whoever throws it: a blade like an oar, and one great barb.
        "iron" => {
            let mut v = vec![
                part(mat::WOOD).add(rod(v3(-0.90, 0.0, 0.0), v3(0.86, 0.0, 0.0), 0.021, 0.024)),
                part(mat::METAL).add(rod(v3(0.82, 0.0, 0.0), v3(1.12, 0.0, 0.0), 0.034, 0.020)).group(1),
                part(mat::METAL)
                    .add(at(Shape::Box(v3(0.21, 0.085, 0.013), 0.004), 1.24, 0.0, 0.0))
                    .cut(Cut::Plane(v3(0.30, 0.954, 0.0).norm(), 0.440))
                    .cut(Cut::Plane(v3(0.30, -0.954, 0.0).norm(), 0.440))
                    .cut(Cut::Plane(v3(-0.80, 0.60, 0.0).norm(), -0.812))
                    .cut(Cut::Plane(v3(-0.80, -0.60, 0.0).norm(), -0.812))
                    .group(2)
                    .cell(0.008),
                part(mat::METAL).add(rod(v3(1.10, 0.02, 0.0), v3(0.90, 0.155, 0.0), 0.027, 0.004)).group(3).cell(0.007),
                part(mat::METAL).add(rod(v3(-0.90, 0.0, 0.0), v3(-0.98, 0.0, 0.0), 0.031, 0.024)).group(4),
            ];
            for (a, b, g) in [(0.62, 0.84, 5), (-0.14, 0.12, 6), (-0.86, -0.74, 7)] {
                v.push(part(mat::ACCENT).add(rod(v3(a, 0.0, 0.0), v3(b, 0.0, 0.0), 0.032, 0.032)).bump(Bump::Ribs(0.007, 130.0), M3::along(x, x), V3::ZERO).group(g));
            }
            v
        }
        // Forty fathoms of line, and what is left of it: a wheel as tall as a
        // child, flat against the back. The middle is where the back is.
        "coil0" | "coil1" | "coil2" | "coil3" => {
            let left = 3 - (model.as_bytes()[4] - b'0') as usize;
            let turn = |r: f32, z: f32, y: f32, x: f32| Prim::new(Shape::Torus(r, 0.0190), M3::rot_z(-1.5708), v3(z, y, x), 0.0);
            // No two turns the same, and none quite round the same middle.
            let lay = [(0.212, 0.0, 0.0, 0.0), (0.186, 0.012, 0.012, -0.010), (0.230, 0.010, -0.020, 0.006), (0.200, -0.032, -0.014, 0.012), (0.222, -0.030, 0.006, -0.014), (0.178, -0.020, 0.022, 0.006), (0.244, -0.016, -0.034, -0.004)];
            let mut v: Vec<Part> = lay.iter().take([1, 3, 5, 7][left]).enumerate().map(|(i, (r, z, y, x))| part(mat::ACCENT).add(turn(*r, *z, *y, *x)).group(1 + i as u8).cell(0.0085)).collect();
            for i in 0..2 {
                // Stopped with tarred twine, as a coil has to be.
                let a = i as f32 * 2.7 + 0.5;
                let k = [0.022, 0.036, 0.046, 0.052][left];
                let m = M3::rot_x(a);
                v.push(part(mat::LEATHER).add(Prim::new(Shape::Box(v3(0.030 + k * 0.2, k, 0.020), 0.010), m, m.apply(v3(-0.008, 0.212, 0.0)), 0.0)).group(20 + i));
            }
            if left == 3 {
                // The end of it hangs out, as the end always does.
                let p = [v3(-0.020, -0.215, 0.050), v3(-0.030, -0.300, 0.075), v3(-0.026, -0.385, 0.060), v3(-0.034, -0.455, 0.082)];
                let mut q = part(mat::ACCENT).group(30).cell(0.0085);
                for w in p.windows(2) {
                    q = q.add(rod(w[0], w[1], 0.0180, 0.0180));
                }
                v.push(q);
                v.push(part(mat::LEATHER).add(rod(p[3], p[3] + v3(-0.004, -0.028, 0.004), 0.021, 0.019)).group(31));
            }
            v
        }
        "flare" => vec![
            part(mat::ACCENT).add(rod(v3(-0.10, 0.0, 0.0), v3(0.12, 0.0, 0.0), 0.028, 0.028)),
            part(mat::GLOW).add(at(ell(0.065, 0.055, 0.055), 0.17, 0.0, 0.0)).group(1),
        ],
        "crate" => {
            let mut v = vec![part(mat::WOOD).add(at(Shape::Box(v3(0.235, 0.215, 0.20), 0.012), 0.0, 0.215, 0.0))];
            for y in [0.035, 0.395] {
                v.push(part(mat::LEATHER).add(at(Shape::Box(v3(0.25, 0.035, 0.215), 0.008), 0.0, y, 0.0)).group(1));
            }
            for s in [1.0f32, -1.0] {
                v.push(part(mat::LEATHER).add(at(Shape::Box(v3(0.032, 0.18, 0.212), 0.006), 0.215 * s, 0.215, 0.0)).group(2));
            }
            v.push(part(mat::LEATHER).add(Prim::new(Shape::Box(v3(0.24, 0.030, 0.206), 0.006), M3::rot_z(0.70), v3(0.0, 0.215, 0.0), 0.0)).cut(Cut::Inside(at(Shape::Box(v3(0.20, 0.17, 0.3), 0.0), 0.0, 0.215, 0.0))).group(3));
            v
        }
        "barrel" => {
            let b = Prim::new(ell(0.235, 0.52, 0.235), M3::ID, v3(0.0, 0.33, 0.0), 0.0);
            let y = v3(0.0, 1.0, 0.0);
            let mut v = vec![part(mat::WOOD).add(b).slab(v3(0.0, 0.33, 0.0), y, -0.33, 0.32).bump(Bump::Hair(0.02, 60.0), M3::rot_y(0.4), V3::ZERO)];
            for (h, w) in [(0.09, 0.025), (0.24, 0.02), (0.44, 0.02), (0.59, 0.025)] {
                v.push(part(mat::METAL).shell(&[b], 0.010).slab(v3(0.0, h, 0.0), y, -w, w).group(1));
            }
            v
        }
        "drum" => {
            let mut v = vec![part(mat::ACCENT)
                .add(at(Shape::Cyl(0.34, 0.215, 0.015), 0.0, 0.34, 0.0))
                .decal(at(Shape::Box(v3(0.5, 0.075, 0.5), 0.0), 0.0, 0.36, 0.0), mat::TOP)
                .decal(Prim::new(Shape::Box(v3(0.05, 0.05, 0.5), 0.0), M3::rot_z(0.785), v3(0.0, 0.36, 0.0), 0.0), mat::INK)];
            for h in [0.02, 0.23, 0.46, 0.67] {
                v.push(part(mat::ACCENT).add(at(Shape::Torus(0.212, 0.016), 0.0, h, 0.0)).group(1));
            }
            v
        }
        "pot" => {
            // Lobster pot: a netted half-cylinder.
            let b = Prim::new(Shape::Cyl(0.27, 0.21, 0.01), M3::rot_z(1.5708), v3(0.0, 0.10, 0.0), 0.0);
            let up = v3(0.0, 1.0, 0.0);
            let mut v = vec![part(mat::INK).add(b).cut(Cut::Plane(-up, 0.0)).bump(Bump::Ribs(0.04, 90.0), M3::rot_z(0.8), V3::ZERO)];
            for i in 0..4 {
                let q = -0.27 + 0.18 * i as f32;
                v.push(part(mat::WOOD).shell(&[b], 0.014).slab(v3(q, 0.0, 0.0), x, -0.018, 0.018).cut(Cut::Plane(-up, 0.0)).group(1));
            }
            v.push(part(mat::WOOD).add(at(Shape::Box(v3(0.30, 0.022, 0.22), 0.006), 0.0, 0.022, 0.0)).group(2));
            v.push(part(mat::ACCENT).add(at(ell(0.07, 0.055, 0.055), 0.10, 0.35, 0.05)).group(3));
            v
        }
        "net" => crate::catch::net(),
        "heap" => crate::catch::heap(),
        "fish" => crate::catch::one(),
        "winch" => crate::catch::winch(),
        "drumwheel" => crate::catch::drum(),
        "press" => crate::press::head(),
        "press_jaw" => crate::press::jaw(),
        "tin" => crate::press::tin(),
        "bigtin" => crate::tins::bigtin(),
        "matin" => crate::tins::matin(),
        "tinlid" => crate::tins::lid(),
        "blown" => crate::tins::blown(),
        "filleter" => crate::tins::filleter(),
        "redglove" => crate::tins::glove(),
        "car0" => crate::car::car(0),
        "car1" => crate::car::car(1),
        "car2" => crate::car::car(2),
        "car3" => crate::car::car(3),
        "car4" => crate::car::car(4),
        // What comes off it.
        "hubcap" => vec![part(mat::TOP).add(Prim::new(Shape::Cyl(0.020, 0.20, 0.012), M3::rot_x(1.5708), V3::ZERO, 0.0)), part(mat::METAL).add(Prim::new(ell(0.13, 0.13, 0.05), M3::ID, V3::ZERO, 0.0)).group(1)],
        "fender" => vec![
            part(mat::ACCENT).add(at(ell(0.42, 0.20, 0.10), 0.0, 0.0, 0.0)).cut(Cut::Outside(Prim::new(ell(0.40, 0.18, 0.12), M3::ID, v3(0.0, -0.06, -0.06), 0.0))),
            part(mat::METAL).add(rod(v3(-0.36, 0.02, 0.07), v3(0.36, 0.02, 0.07), 0.014, 0.014)).group(1),
        ],
        "icebox" => vec![
            part(mat::TOP).add(at(Shape::Box(v3(0.30, 0.17, 0.19), 0.02), 0.0, 0.17, 0.0)).decal(at(Shape::Box(v3(0.20, 0.05, 0.5), 0.0), 0.0, 0.18, 0.0), mat::LEGS),
            part(mat::GLOW).add(at(ell(0.09, 0.07, 0.08), -0.14, 0.35, 0.0)).add(at(ell(0.09, 0.08, 0.08), 0.02, 0.36, 0.02)).add(at(ell(0.08, 0.06, 0.08), 0.16, 0.35, -0.02)).group(1),
            part(mat::LEGS).add(Prim::new(ell(0.17, 0.05, 0.03), M3::rot_z(0.25), v3(-0.05, 0.41, 0.07), 0.0)).add(Prim::new(ell(0.03, 0.07, 0.015), M3::rot_z(0.3), v3(-0.22, 0.37, 0.07), 0.01)).group(2),
        ],
        "bin" => vec![
            part(mat::METAL).add(rod(v3(0.0, 0.0, 0.0), v3(0.0, 0.52, 0.0), 0.175, 0.21)).slab(V3::ZERO, v3(0.0, 1.0, 0.0), 0.0, 0.50).bump(Bump::Hair(0.03, 70.0), M3::ID, V3::ZERO),
            part(mat::METAL).add(at(ell(0.235, 0.07, 0.235), 0.0, 0.51, 0.0)).group(1),
            part(mat::METAL).add(at(Shape::Box(v3(0.05, 0.018, 0.018), 0.01), 0.0, 0.60, 0.0)).group(2),
        ],
        // Food and loot.
        "chips" => vec![
            part(mat::TOP).add(rod(v3(0.0, 0.0, 0.0), v3(0.0, 0.16, 0.0), 0.055, 0.12)).slab(V3::ZERO, v3(0.0, 1.0, 0.0), 0.0, 0.15).decal(at(Shape::Box(v3(0.3, 0.018, 0.3), 0.0), 0.0, 0.07, 0.0), mat::ACCENT),
            part(mat::WOOD).add(Prim::new(ell(0.13, 0.055, 0.06), M3::rot_z(0.35), v3(0.02, 0.21, 0.03), 0.0)).bump(Bump::Folds(0.02, 40.0), M3::ID, V3::ZERO).group(1),
            part(mat::GLOW).all(&(0..7).map(|i| { let a = i as f32 * 0.9; rod(v3(-0.07 + 0.025 * i as f32, 0.13, -0.02), v3(-0.10 + 0.036 * i as f32, 0.25 + 0.02 * a.sin(), -0.03), 0.015, 0.015) }).collect::<Vec<_>>()).group(2),
        ],
        "dumplings" => vec![
            part(mat::WOOD).add(at(Shape::Cyl(0.045, 0.17, 0.01), 0.0, 0.05, 0.0)).bump(Bump::Ribs(0.02, 150.0), M3::ID, V3::ZERO),
            part(mat::TOP).add(at(ell(0.065, 0.055, 0.06), -0.08, 0.12, 0.02)).add(at(ell(0.065, 0.055, 0.06), 0.07, 0.12, 0.04)).add(at(ell(0.065, 0.055, 0.06), 0.0, 0.13, -0.05)).group(1),
        ],
        "apple" => vec![
            part(mat::ACCENT).add(at(ell(0.085, 0.078, 0.085), 0.0, 0.08, 0.0)),
            part(mat::WOOD).add(rod(v3(0.0, 0.14, 0.0), v3(0.02, 0.19, 0.0), 0.009, 0.008)).group(1),
            part(mat::LEGS).add(Prim::new(ell(0.045, 0.012, 0.022), M3::rot_z(0.4), v3(0.06, 0.18, 0.0), 0.0)).group(2),
        ],
        "purse" => vec![
            part(mat::LEATHER).add(at(ell(0.12, 0.10, 0.08), 0.0, 0.10, 0.0)).add(Prim { k: 0.03, ..rod(v3(0.0, 0.16, 0.0), v3(0.0, 0.22, 0.0), 0.03, 0.05) }),
            part(mat::GLOW).add(at(Shape::Torus(0.034, 0.012), 0.0, 0.185, 0.0)).add(at(ell(0.035, 0.03, 0.02), 0.13, 0.03, 0.03)).add(at(ell(0.035, 0.03, 0.02), -0.12, 0.03, 0.05)).group(1),
        ],
        "star" => {
            let mut v = vec![];
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                v.push(Prim { k: 0.03, ..rod(v3(0.0, 0.16, 0.0), v3(a.sin() * 0.14, 0.16 + a.cos() * 0.14, 0.0), 0.06, 0.012) });
            }
            vec![part(mat::GLOW).all(&v)]
        }
        // Charms: one per trick, centred on the origin so they can spin.
        "i_fist" => {
            let mut v = vec![part(mat::ACCENT).add(at(Shape::Box(v3(0.095, 0.085, 0.10), 0.05), -0.02, 0.01, 0.0))];
            for i in 0..4 {
                let z = 0.075 - 0.05 * i as f32;
                v.push(part(mat::ACCENT).add(rod(v3(0.055, 0.045, z), v3(0.075, -0.035, z), 0.036, 0.032)).group(2 + i as u8));
            }
            v.push(part(mat::ACCENT).add(rod(v3(-0.03, -0.02, 0.10), v3(0.06, -0.055, 0.105), 0.036, 0.032)).group(7));
            v.push(part(mat::TOP).add(rod(v3(-0.13, -0.01, 0.0), v3(-0.20, -0.02, 0.0), 0.078, 0.088)).group(8));
            v.push(part(mat::GLOW).add(Prim::new(Shape::Torus(0.082, 0.015), M3::rot_z(1.5708), v3(-0.135, -0.01, 0.0), 0.0)).group(9));
            v
        }
        "i_heart" => vec![part(mat::ACCENT)
            .add(Prim::new(ell(0.085, 0.13, 0.075), M3::rot_z(0.62), v3(-0.055, 0.02, 0.0), 0.0))
            .add(Prim::new(ell(0.085, 0.13, 0.075), M3::rot_z(-0.62), v3(0.055, 0.02, 0.0), 0.04))
            .decal(at(ell(0.028, 0.042, 0.3), -0.085, 0.065, 0.0), mat::TOP)],
        "i_boot" => vec![
            part(mat::ACCENT).add(rod(v3(-0.05, 0.15, 0.0), v3(-0.05, -0.05, 0.0), 0.062, 0.058)).add(Prim { k: 0.05, ..rod(v3(-0.04, -0.085, 0.0), v3(0.10, -0.10, 0.0), 0.055, 0.045) }),
            part(mat::TOP).add(at(Shape::Box(v3(0.115, 0.018, 0.058), 0.012), 0.03, -0.145, 0.0)).group(1),
            part(mat::TOP).add(Prim::new(Shape::Cyl(0.022, 0.072, 0.01), M3::ID, v3(-0.05, 0.155, 0.0), 0.0)).group(2),
            part(mat::GLOW).add(Prim::new(ell(0.085, 0.028, 0.012), M3::rot_z(-0.45), v3(-0.135, 0.02, 0.06), 0.0)).add(Prim::new(ell(0.065, 0.022, 0.012), M3::rot_z(-0.3), v3(-0.135, -0.03, 0.06), 0.0)).add(Prim::new(ell(0.085, 0.028, 0.012), M3::rot_z(-0.45), v3(-0.135, 0.02, -0.06), 0.0)).group(3),
        ],
        "i_star" => {
            let mut v = vec![];
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                v.push(Prim { k: 0.04, ..rod(V3::ZERO, v3(a.sin() * 0.16, a.cos() * 0.16, 0.0), 0.075, 0.012) });
            }
            vec![part(mat::GLOW).all(&v)]
        }
        "i_ring" => {
            let r = M3::rot_z(-0.75);
            vec![
                part(mat::GLOW).add(at(Shape::Torus(0.165, 0.014), 0.0, -0.13, 0.0)).add(at(Shape::Torus(0.105, 0.012), 0.0, -0.13, 0.0)),
                part(mat::WOOD).add(rod(v3(-0.02, -0.03, 0.0), v3(0.15, 0.15, 0.0), 0.021, 0.024)).group(1),
                part(mat::METAL).add(Prim::new(Shape::Box(v3(0.055, 0.115, 0.058), 0.012), r.mul(&M3::rot_z(1.5708)), v3(-0.025, -0.035, 0.0), 0.0)).group(2),
                part(mat::ACCENT).add(Prim::new(Shape::Box(v3(0.062, 0.030, 0.066), 0.012), r.mul(&M3::rot_z(1.5708)), v3(-0.025, -0.035, 0.0), 0.0)).group(3),
            ]
        }
        "i_flame" => vec![
            part(mat::ACCENT).add(rod(v3(0.0, -0.08, 0.0), v3(0.02, 0.17, 0.0), 0.10, 0.004)).add(Prim { k: 0.04, ..rod(v3(-0.06, -0.06, 0.0), v3(-0.10, 0.08, 0.0), 0.06, 0.004) }).add(Prim { k: 0.04, ..rod(v3(0.06, -0.06, 0.0), v3(0.115, 0.05, 0.0), 0.06, 0.004) }),
            part(mat::GLOW).add(rod(v3(0.0, -0.09, 0.055), v3(0.0, 0.05, 0.065), 0.062, 0.004)).add(rod(v3(0.0, -0.09, -0.055), v3(0.0, 0.05, -0.065), 0.062, 0.004)).group(1),
        ],
        "i_bomb" => vec![
            part(mat::INK).add(at(ell(0.125, 0.125, 0.125), 0.0, -0.03, 0.0)),
            part(mat::METAL).add(Prim::new(Shape::Cyl(0.025, 0.045, 0.006), M3::rot_z(-0.4), v3(0.05, 0.095, 0.0), 0.0)).group(1),
            part(mat::WOOD).add(rod(v3(0.055, 0.11, 0.0), v3(0.10, 0.155, 0.0), 0.011, 0.011)).group(2),
            part(mat::GLOW).add(at(ell(0.035, 0.035, 0.035), 0.115, 0.17, 0.0)).group(3),
        ],
        "i_clock" => {
            let face = M3::rot_x(1.5708);
            vec![
                part(mat::ACCENT).add(Prim::new(Shape::Cyl(0.032, 0.15, 0.012), face, V3::ZERO, 0.0)),
                part(mat::TOP).add(Prim::new(Shape::Cyl(0.037, 0.122, 0.004), face, V3::ZERO, 0.0)).group(1),
                part(mat::INK).add(rod(v3(0.0, 0.0, 0.040), v3(0.0, 0.085, 0.040), 0.011, 0.008)).add(rod(v3(0.0, 0.0, 0.040), v3(0.055, -0.03, 0.040), 0.011, 0.008)).add(rod(v3(0.0, 0.0, -0.040), v3(0.0, 0.085, -0.040), 0.011, 0.008)).add(rod(v3(0.0, 0.0, -0.040), v3(0.055, -0.03, -0.040), 0.011, 0.008)).group(2),
                part(mat::GLOW).add(at(ell(0.03, 0.03, 0.03), 0.0, 0.175, 0.0)).group(3),
            ]
        }
        "i_shield" => {
            let b = [at(Shape::Box(v3(0.125, 0.075, 0.030), 0.03), 0.0, 0.065, 0.0), Prim { k: 0.02, ..Prim::new(ell(0.125, 0.19, 0.032), M3::ID, v3(0.0, -0.005, 0.0), 0.0) }];
            vec![
                part(mat::METAL).all(&b),
                part(mat::ACCENT).add(Prim::new(ell(0.092, 0.14, 0.046), M3::ID, v3(0.0, 0.01, 0.0), 0.0)).group(1),
                part(mat::GLOW).all(&[(0.05f32, 1.0f32), (0.05, -1.0), (-0.02, 1.0), (-0.02, -1.0)].iter().flat_map(|(y, s)| [0.044f32, -0.044].map(|z| rod(v3(0.0, y - 0.035, z), v3(0.055 * s, y + 0.015, z * 0.8), 0.013, 0.013))).collect::<Vec<_>>()).group(2),
            ]
        }
        "i_spike" => {
            let mut v = vec![part(mat::ACCENT).add(at(ell(0.10, 0.09, 0.10), 0.0, -0.02, 0.0))];
            for i in 0..13 {
                let a = i as f32 * 2.399;
                let y = 1.0 - (i as f32 + 0.5) / 13.0 * 1.7;
                let r = (1.0 - y * y).max(0.0).sqrt();
                let d = v3(a.cos() * r, y, a.sin() * r);
                v.push(part(mat::TOP).add(rod(d * 0.075 - v3(0.0, 0.02, 0.0), d * 0.18 - v3(0.0, 0.02, 0.0), 0.030, 0.003)).group(1 + i as u8));
            }
            v
        }
        "i_pipe" => vec![
            part(mat::METAL).add(rod(v3(-0.12, -0.13, 0.0), v3(0.10, 0.11, 0.0), 0.030, 0.030)),
            part(mat::METAL).add(rod(v3(0.10, 0.11, 0.0), v3(0.04, 0.17, 0.0), 0.036, 0.036)).group(1),
            part(mat::ACCENT).add(rod(v3(-0.13, -0.14, 0.0), v3(-0.05, -0.055, 0.0), 0.037, 0.037)).bump(Bump::Ribs(0.006, 200.0), M3::rot_z(-0.8), V3::ZERO).group(2),
            part(mat::ACCENT).add(rod(v3(0.12, -0.13, 0.03), v3(-0.10, 0.11, 0.03), 0.022, 0.016)).group(3),
        ],
        "i_wind" => {
            let mut v = vec![];
            for (i, (y, l, r)) in [(0.075f32, 0.05f32, 0.050f32), (0.0, 0.095, 0.040), (-0.085, 0.02, 0.045)].iter().enumerate() {
                let up = if i == 2 { -1.0 } else { 1.0 };
                let mut q = vec![rod(v3(-0.17, *y, 0.0), v3(*l, *y, 0.0), 0.012, 0.020)];
                for k in 0..7 {
                    let a = |k: i32| k as f32 * 0.62 - 1.57;
                    let pt = |k: i32| v3(l + a(k).cos() * r, y + up * (r + a(k).sin() * r), 0.0);
                    q.push(Prim { k: 0.01, ..rod(pt(k), pt(k + 1), 0.020, 0.016) });
                }
                v.push(part(if i == 1 { mat::GLOW } else { mat::ACCENT }).all(&q).group(1 + i as u8));
            }
            v
        }
        "sword" => arms::sword(),
        "greatsword" => arms::greatsword(),
        "dagger" => arms::dagger(),
        "axe" => arms::axe(),
        "mace" => arms::mace(),
        "spear" => arms::spear(),
        "halberd" => arms::halberd(),
        "torch" => arms::torch(),
        // Carried like a door. The number is how much of a fight they have seen.
        "shield" | "shield1" | "shield2" => arms::shield(false, worn(model)),
        "roundshield" | "roundshield1" | "roundshield2" => arms::shield(true, worn(model)),
        "chest" => arms::chest(),
        "ham" => arms::ham(),
        "plank" => vec![part(mat::WOOD).add(at(Shape::Box(v3(0.14, 0.022, 0.03), 0.006), 0.0, 0.0, 0.0)).bump(Bump::Hair(0.02, 80.0), M3::ID, V3::ZERO)],
        "shard" => vec![part(mat::METAL).add(at(ell(0.07, 0.035, 0.03), 0.0, 0.0, 0.0))],
        "gallows" => crate::gallows::gallows(false),
        "gibbet" => crate::gallows::gallows(true),
        "wrecklamp" => crate::gallows::lamp(true),
        "darklamp" => crate::gallows::lamp(false),
        "link" => crate::gallows::link(),
        "puddle" => crate::hull::puddle(),
        // `bow HOPE`: the front of a ship of that name.
        m if m.starts_with("bow") => crate::hull::bow(m[3..].trim()),
        // Not a name but the thing itself, in a line of data.
        m if m.starts_with(':') => m[1..].split(';').filter_map(|p| written(p, &mat::NAMES, V3::ZERO, 1.0)).collect(),
        _ => return None,
    })
}

/// A part written out in data: a colour slot, a shape and its numbers.
/// `metal rod x y z x y z r r`, `metal box|ball x y z hx hy hz turn tilt`,
/// `metal disc|ring x y z half_height|r r 0 turn tilt` (angles in degrees).
/// It stands at `o` and is `s` times as big as it says.
pub fn written(p: &str, slots: &[&str], o: V3, s: f32) -> Option<Part> {
    let w: Vec<&str> = p.split_whitespace().collect();
    let m = slots.iter().position(|s| Some(s) == w.first())? as u8;
    let n = |i: usize| w.get(i + 2).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
    let (a, b, turn) = (o + v3(n(0), n(1), n(2)) * s, v3(n(3), n(4), n(5)) * s, M3::rot_z(n(6).to_radians()).mul(&M3::rot_x(n(7).to_radians())));
    Some(part(m).group(m).add(match *w.get(1)? {
        "rod" => rod(a, o + b, n(6) * s, n(7) * s),
        "box" => Prim::new(Shape::Box(b, b.x.min(b.y).min(b.z).min(0.012)), turn, a, 0.0),
        "disc" => Prim::new(Shape::Cyl(b.x, b.y, 0.006), turn, a, 0.0),
        "ring" => Prim::new(Shape::Torus(b.x, b.y), turn, a, 0.0),
        "ball" => Prim::new(Shape::Ellipsoid(b), turn, a, 0.0),
        _ => return None,
    }))
}
/// The first part of a list like that which would be left out: a slot or a
/// shape nobody knows, or too few numbers to stand anywhere.
pub fn unread<'a>(parts: impl Iterator<Item = &'a str>, slots: &[&str]) -> Option<&'a str> {
    parts.map(|p| p.trim()).find(|p| {
        let nums: Vec<_> = p.split_whitespace().skip(2).map(|n| n.parse::<f32>()).collect();
        nums.len() < 5 || nums.iter().any(|n| n.is_err()) || written(p, slots, V3::ZERO, 1.0).is_none()
    })
}
