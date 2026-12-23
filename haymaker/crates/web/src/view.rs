//! Turns the state of the world into a picture of it.

use crate::art::*;
use crate::fx::Fx;
use crate::render::*;
use haymaker_core::data::*;
use haymaker_core::kit::Kit;
use haymaker_core::sim::*;
use haymaker_forge::color::{hex, Rgb};
use haymaker_forge::math::*;

/// How bright a lamp is this instant.
pub fn flicker(mode: &str, t: f32, seed: f32) -> f32 {
    match mode {
        "buzz" => {
            let k = noise2(t * 0.02 + seed * 7.0, seed, 3);
            if k > 0.72 && noise2(t * 0.45, seed, 5) > 0.42 {
                0.22
            } else {
                0.95 + 0.05 * (t * 0.9).sin()
            }
        }
        "flame" | "ember" => 0.72 + 0.4 * noise2(t * 0.13, seed * 3.0, 7),
        "pulse" => 0.62 + 0.38 * (t * 0.05 + seed).sin(),
        _ => 1.0,
    }
}

pub fn trail_color(id: &str) -> Rgb {
    match id {
        "juno" => hex("#3fe0d0"),
        "bosun" => hex("#ffd05a"),
        "rook" => hex("#ff8a4a"),
        _ => hex("#ff5a6a"),
    }
}

/// Which baked frame an actor is showing.
pub fn frame_of(kit: &Kit, a: &Actor) -> (usize, haymaker_forge::clip::Joints) {
    let c = &kit.clips[a.clip.min(kit.clips.len() - 1)];
    let i = if c.name == "tumble" { ((a.spin / 30.0).round() as i32).rem_euclid(12) as usize % c.frames.len() } else { c.at(a.ct) };
    (c.frames[i].sprite as usize, c.frames[i].j)
}

/// Joint position on screen (world x).
fn joint(a: &Actor, j: [i16; 2]) -> [f32; 2] {
    [a.x + j[0] as f32 * a.face, FLOOR_Y + a.z - a.y - j[1] as f32]
}

/// Records trails; call once per world tick.
pub fn trace(w: &World, fx: &mut Fx) {
    for a in &w.actors {
        if a.st != St::Attack || a.stop > 0 {
            continue;
        }
        let kit = &w.kits[a.kit];
        let Some(m) = kit.moves.get(a.mv) else { continue };
        let Some(t) = m.trail else { continue };
        // Only the fast middle of a move leaves a mark.
        let live = m.hits.iter().any(|h| a.ct + 2.0 >= h.at as f32 && a.ct <= h.to as f32 + 1.0);
        if !live {
            continue;
        }
        let (_, j) = frame_of(kit, a);
        let (piv, tip) = match t {
            Joint::HandR => (j.chest, j.hand_r),
            Joint::HandL => (j.chest, j.hand_l),
            Joint::FootR => (j.hip, j.foot_r),
            Joint::FootL => (j.hip, j.foot_l),
            Joint::Item => {
                let an = (j.item as f32).to_radians();
                let r = held(w, a).and_then(|i| w.data.items.get(&i)).map(|d| d.reach.max(30.0) * 0.86).unwrap_or(34.0);
                (j.hand_r, [j.hand_r[0] + (an.cos() * r) as i16, j.hand_r[1] + (an.sin() * r) as i16])
            }
            _ => continue,
        };
        fx.trail(a.id, joint(a, piv), joint(a, tip), trail_color(&kit.id));
    }
}

pub fn held(w: &World, a: &Actor) -> Option<String> {
    if let Some(h) = &a.item {
        return Some(h.item.clone());
    }
    let d = &w.kits[a.kit].def.wields;
    (!d.is_empty() && a.alive()).then(|| d.clone())
}

pub fn turn(set: usize, art: &Art, deg: f32) -> Slot {
    let n = art.len(set).max(1);
    let i = if n >= 12 { (deg / (360.0 / n as f32)).round() as i32 } else { 0 };
    art.slot(set, i.rem_euclid(n as i32) as usize)
}

/// Loads the sets a stage will want.
pub fn preload(art: &mut Art, w: &World) {
    let mut ids: Vec<usize> = w.actors.iter().map(|a| a.kit).collect();
    for e in &w.run.def.encounters {
        for s in e.waves.iter().flatten() {
            ids.push(w.kit_of(&s.who));
        }
    }
    for k in w.kits.iter() {
        for (_, who, _) in &k.def.brain.calls {
            if ids.iter().any(|i| w.kits[*i].id == k.id) {
                ids.push(w.kit_of(who));
            }
        }
    }
    ids.sort();
    ids.dedup();
    for i in ids {
        art.need(&format!("fighter/{}", w.kits[i].id));
        art.need(&format!("mini/{}", w.kits[i].id));
    }
    for k in w.data.items.keys() {
        art.need(&format!("item/{k}"));
    }
    art.need("item/plank");
    art.need("item/shard");
}

pub fn build(w: &World, art: &mut Art, st: &StageArt, fx: &mut Fx, t: f32) -> View {
    let def = &w.run.def;
    let m = &def.mood;
    let mut v = View { cam: w.cam, t: t / 60.0, tone: Tone::of(m), storm: m.storm, ..View::default() };
    v.shake = fx.shake_xy();
    v.flash = fx.bolt * 0.9;
    v.white = fx.white;
    v.kick = fx.kick;
    v.moon = def.sky.num("moon", 0.0);
    v.stars = def.sky.num("stars", 0.3);
    v.drift = m.drift * t;
    v.sky_kind = match def.sky.kit.as_str() {
        "stormsky" => 1,
        "void" => 2,
        _ => 0,
    };
    v.sea = def.far.iter().find(|p| p.kit == "sea").map(|p| hex(p.str("color", "#1f3a5a")));

    // Lamps.
    for (i, l) in def.lamps.iter().enumerate() {
        if (l.x - w.cam - 320.0).abs() > 320.0 + l.r * 1.3 {
            continue;
        }
        let k = flicker(&l.mode, t, i as f32 * 1.7) * l.power;
        let c = hex(&l.color);
        v.lights.push(Light { at: [l.x, l.y, l.z], r: l.r, c: mul(c, k * 1.15) });
        let y = WALL_Y - l.y * 0.98 - l.z * 0.2;
        let r = if l.cone { 22.0 } else { 58.0 };
        let mut p = Prim::new(Sh::Halo, l.x, y, r * if l.cone { 1.0 } else { 1.7 }, r, [c[0], c[1], c[2], k * if l.cone { 0.45 } else { 0.22 }]);
        p.add = 1.0;
        p.glow = 0.25;
        v.behind.push(p);
        if l.cone {
            let mut p = Prim::new(Sh::Cone, l.x, y + l.y * 0.5 + 6.0, 76.0, l.y * 0.56, [c[0], c[1], c[2], 0.34 * k]);
            p.add = 1.0;
            p.p = 0.10;
            v.behind.push(p);
        }
        if l.mode == "flame" {
            for q in 0..2 {
                let mut p = Prim::new(Sh::Flame, l.x + q as f32 * 2.0 - 1.0, y - 5.0, 7.0, 12.0, [1.0, 0.55, 0.15, 1.0]);
                p.seed = i as f32 + q as f32 * 0.4;
                p.glow = 1.2;
                v.behind.push(p);
            }
        }
    }
    // Steam from the alleys, spray from the sea.
    for p in &def.wall {
        if p.flag("steam") && (p.x - w.cam - 320.0).abs() < 460.0 {
            for i in 0..7 {
                let ph = (t * 0.011 + i as f32 / 7.0).fract();
                let x = p.x + p.w * 0.5 - 8.0 + (ph * 5.0 + i as f32).sin() * 9.0 * ph + ph * 14.0 * m.wind;
                let mut q = Prim::new(Sh::Halo, x, WALL_Y - 4.0 - ph * 120.0, 9.0 + ph * 30.0, 7.0 + ph * 24.0, [0.62, 0.68, 0.86, 0.34 * (1.0 - ph) * (ph * 6.0).min(1.0)]);
                q.add = 0.8;
                v.behind.push(q);
            }
        }
    }
    if v.sea.is_some() {
        for i in 0..4 {
            let per = 210.0 + i as f32 * 37.0;
            let c = (t / per + i as f32 * 0.31).floor();
            let ph = (t / per + i as f32 * 0.31).fract() * 3.2;
            if ph < 1.0 {
                let x = (hash2(c as i32, i, 3) * st.len).max(20.0);
                for k in 0..9 {
                    let a = (k as f32 - 4.0) * 0.24;
                    let h = (ph * 3.1416).sin() * (74.0 - a.abs() * 34.0);
                    let r = 5.0 + 9.0 * ph + (k % 3) as f32 * 2.0;
                    let mut q = Prim::new(Sh::Puff, x + a * 62.0 * (0.6 + ph), WALL_Y - 40.0 - h, r, r * 1.2, [0.80, 0.90, 0.97, 1.0]);
                    q.life = ph;
                    q.seed = k as f32 * 0.17 + i as f32;
                    v.behind.push(q);
                }
            }
        }
    }

    // Hazards.
    for h in &def.hazards {
        let (on, soon) = w.hazard_on(h);
        if (h.x - w.cam - 320.0).abs() > 480.0 {
            continue;
        }
        let y = FLOOR_Y + h.z;
        let cy = hex("#7fe9ff");
        let mut p = Prim::new(Sh::Halo, h.x, y, h.w * 0.62, h.d * 0.40, [cy[0], cy[1], cy[2], if on { 0.6 } else if soon { 0.22 + 0.2 * (t * 0.5).sin() } else { 0.05 }]);
        p.add = 1.0;
        p.glow = 0.4;
        v.under.push(p);
        let n = if on { 9 } else if soon { 3 } else { 1 };
        if on || soon || (t as i32 / 6) % 9 == 0 {
            for i in 0..n {
                let k = t as i32 / 3 + i * 5;
                let mut p = Prim::new(Sh::Zap, h.x + (hash2(k, i, 5) - 0.5) * h.w, y + (hash2(k, i, 6) - 0.5) * h.d * 0.8 - if on { 5.0 } else { 0.0 }, 14.0 + 20.0 * hash2(k, i, 7), 6.0, [cy[0], cy[1], cy[2], 1.0]);
                p.rot = (hash2(k, i, 8) - 0.5) * 1.6;
                p.add = 1.0;
                p.glow = 1.1;
                p.seed = hash2(k, i, 9);
                v.under.push(p);
            }
        }
        if on {
            v.lights.push(Light { at: [h.x, 26.0, h.z], r: 170.0, c: mul(cy, 1.1 + 0.6 * noise2(t * 0.6, 1.0, 1)) });
        }
        // The cable that caused all this.
        let mut p = Prim::new(Sh::Box, h.x, y - h.d * 0.32, h.w * 0.5, 1.0, [0.05, 0.05, 0.08, 1.0]);
        p.rot = 0.03;
        v.under.push(p);
    }
    for (i, f) in w.fires.iter().enumerate() {
        let k = (f.ttl as f32 / 24.0).min(1.0);
        let n = (f.r / 4.0) as i32;
        for j in 0..n {
            let a = j as f32 / n as f32 * 2.0 - 1.0;
            let row = (j * 7 % 3) as f32 - 1.0;
            let mut p = Prim::new(Sh::Flame, f.x + a * f.r * 0.9, FLOOR_Y + f.z + row * 4.0 - 10.0 * k, 7.0, (11.0 + 6.0 * hash2(j, i as i32, 3)) * k, [1.0, 0.48, 0.12, 1.0]);
            p.seed = j as f32 * 0.37 + i as f32;
            p.glow = 1.1;
            v.under.push(p);
        }
        v.lights.push(Light { at: [f.x, 22.0, f.z + 6.0], r: 150.0, c: mul([1.0, 0.5, 0.18], (0.9 + 0.5 * noise2(t * 0.17, i as f32, 2)) * k * 1.3) });
    }

    // Props, pickups, missiles.
    let mut list: Vec<Quad> = vec![];
    for p in w.props.iter().chain(&w.things) {
        if p.gone || (p.x - w.cam - 320.0).abs() > 420.0 {
            continue;
        }
        let set = art.need(&format!("item/{}", p.item));
        let pal = art.item_pal(&w.data, &p.item);
        let d = w.data.items.get(&p.item);
        let mut q = Quad::new(turn(set, art, -p.spin), pal, p.x, FLOOR_Y + p.z);
        q.z = p.z;
        q.h = p.y;
        if p.jolt > 0 {
            q.x += if p.jolt / 2 % 2 == 0 { 2.0 } else { -2.0 };
            q.flash = if p.jolt > 5 { 0.6 } else { 0.0 };
        }
        if let Some(d) = d {
            if d.kind != "prop" && p.team == 9 {
                q.h += 1.0 + (t * 0.08 + p.x).sin().abs() * 3.0;
                if (t as i32 + p.id as i32 * 13) % 50 < 12 {
                    let k = ((t as i32 + p.id as i32 * 13) % 50) as f32 / 12.0;
                    let mut s = Prim::new(Sh::Star, p.x + 6.0, FLOOR_Y + p.z - 16.0 - q.h, 7.0 * (k * 3.14).sin(), 7.0 * (k * 3.14).sin(), [1.0, 0.95, 0.7, 1.0]);
                    s.add = 1.0;
                    s.glow = 0.8;
                    v.over.push(s);
                }
            }
            if let Some((c, r)) = &d.light {
                v.lights.push(Light { at: [p.x, p.y + 14.0, p.z + 6.0], r: *r * 1.5, c: mul(hex(c), 1.1) });
            }
        }
        list.push(q);
    }
    for s in &fx.scraps {
        let set = art.need(s.set);
        let pal = art.item_pal(&w.data, &s.pal);
        let mut q = Quad::new(turn(set, art, s.rot * 57.3), pal, s.x, FLOOR_Y + s.z);
        q.z = s.z;
        q.h = s.y;
        q.alpha = clamp((90.0 - s.t) / 24.0, 0.0, 1.0);
        list.push(q);
    }

    // The cast.
    let mut low = false;
    for a in &w.actors {
        if a.gone || (a.x - w.cam - 320.0).abs() > 440.0 {
            continue;
        }
        let kit = &w.kits[a.kit];
        let set = art.need(&format!("fighter/{}", kit.id));
        let pal = art.fighter_pal(&w.data, &kit.id, &a.tint);
        let (i, j) = frame_of(kit, a);
        let mut q = Quad::new(art.slot(set, i), pal, a.x, FLOOR_Y + a.z);
        q.flip = a.face < 0.0;
        q.z = a.z + match a.st {
            St::Attack | St::Hold => 0.4,
            St::Thrown | St::Held => -0.2,
            St::Down | St::Dead => -3.0,
            _ => 0.0,
        };
        q.h = a.y;
        if a.stop > 0 && a.jolt != 0.0 {
            q.x += if a.stop / 2 % 2 == 0 { a.jolt } else { -a.jolt };
        }
        if a.flash > 0 {
            q.flash = 0.85;
        }
        if a.tell > 0 {
            let k = (a.tell as f32 * 0.55).sin().abs();
            q.add = [0.55 * k, 0.12 * k, 0.05 * k];
        }
        if a.st == St::Dead {
            q.alpha = 1.0 - a.fade;
            if a.t > 20 && a.t / 3 % 2 == 0 {
                q.alpha = 0.0;
            }
        } else if a.player.is_some() && a.inv > 24 && a.st != St::Attack && a.inv / 4 % 2 == 0 {
            q.alpha = 0.45;
        }
        if a.player.is_some() {
            if a.charge > 34 && a.charge < 900 {
                let k = 0.5 + 0.5 * (t * 0.6).sin();
                q.add = plus(q.add, mul(trail_color(&kit.id), 0.22 * k));
            }
            if a.meter >= 100.0 {
                let k = 0.5 + 0.5 * (t * 0.10).sin();
                q.add = plus(q.add, mul(trail_color(&kit.id), 0.07 * k));
            }
            if w.hush > 0 && w.super_by == a.id {
                q.add = plus(q.add, mul(trail_color(&kit.id), 0.30));
            }
            low |= a.hp > 0.0 && a.hp < a.max_hp * 0.25;
        }
        let base = q;
        if let Some(it) = held(w, a) {
            let set = art.need(&format!("item/{it}"));
            let pal = art.item_pal(&w.data, &it);
            let an = j.item as f32;
            let mut g = Quad::new(turn(set, art, an), pal, a.x + j.hand_r[0] as f32 * a.face, q.y);
            g.flip = q.flip;
            g.h = a.y + j.hand_r[1] as f32;
            g.z = q.z + 0.1;
            g.flash = q.flash;
            g.alpha = q.alpha;
            g.x += q.x - a.x;
            if let Some((c, r)) = w.data.items.get(&it).and_then(|d| d.light.as_ref()) {
                let r2 = an.to_radians();
                v.lights.push(Light { at: [g.x + r2.cos() * 44.0 * a.face, g.h + r2.sin() * 44.0, a.z + 8.0], r: *r * 1.6, c: mul(hex(c), 1.0 + 0.4 * noise2(t * 0.5, 3.0, 1)) });
            }
            // Behind the body when it is swung over the shoulder.
            if (100.0..260.0).contains(&an.rem_euclid(360.0)) {
                g.z = q.z - 0.1;
            }
            list.push(g);
        }
        list.push(base);
    }
    list.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap());
    v.sprites = list;
    fx.draw(&mut v);
    if m.rain > 0.0 {
        fx.rain(&mut v, m.rain, m.wind);
    }
    // Speed lines on a moving train.
    if m.drift > 0.0 {
        for i in 0..14 {
            let sp = m.drift * (2.6 + hash2(i, 1, 4));
            let x = 760.0 - (t * sp + hash2(i, 2, 4) * 5000.0) % (1400.0 + 300.0 * hash2(i, 3, 4));
            let mut p = Prim::new(Sh::Box, w.cam + x, 30.0 + hash2(i, 4, 4) * 150.0, 26.0, 0.5, [1.0, 0.85, 0.7, 0.16]);
            p.add = 1.0;
            v.behind.push(p);
        }
        // Signal gantries whip past.
        let x = 900.0 - (t * m.drift * 2.2) % 2600.0;
        for (dx, wd) in [(0.0, 7.0), (30.0, 3.0)] {
            v.over.push(Prim::new(Sh::Box, w.cam + x + dx, 180.0, wd, 190.0, [0.05, 0.04, 0.09, 1.0]));
        }
    }
    // What passes in front of the lens.
    for p in &st.fronts {
        let x = (p.x - w.cam - 320.0) * 1.35 + 320.0;
        if (-340.0..980.0).contains(&x) {
            // Nobody should lose their hero behind the scenery.
            let near = w.actors.iter().filter(|a| a.player.is_some()).any(|a| (a.x - w.cam - x - 6.0).abs() < 58.0);
            v.fronts.push(Quad { z: 150.0, alpha: if near && p.solid { 0.38 } else { 1.0 }, ..Quad::new(art.slot(p.set, 0), p.pal, x + v.shake[0], 372.0 + v.shake[1]) });
        }
    }
    if w.hush > 0 {
        v.grey = 0.75;
        v.tint = [0.55, 0.55, 0.72];
    }
    if low {
        v.danger = 0.55 + 0.35 * (t * 0.12).sin();
    }
    // The brightest, nearest two dozen.
    let c = w.cam + 320.0;
    v.lights.sort_by(|a, b| {
        let k = |l: &Light| (l.at[0] - c).abs() - l.r * l.c[0].max(l.c[1]).max(l.c[2]);
        k(a).partial_cmp(&k(b)).unwrap()
    });
    v.lights.truncate(24);
    v
}
