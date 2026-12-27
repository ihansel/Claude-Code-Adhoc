//! A shaft that goes by. The platform and everybody on it stay where they are;
//! the tower comes down past them, one piece standing on the next, until the
//! top of it arrives.
use crate::render::Placed;
use haymaker_core::sim::World;
use haymaker_forge::math::*;
use haymaker_forge::sets::Piece;

/// Ticks from the word to the top.
pub const HOME: f32 = 250.0;

#[derive(Default)]
pub struct Lift {
    on: bool,
    /// Metres risen, now and a tick ago, and metres a tick.
    y: f32,
    was: f32,
    v: f32,
    /// The way home: where from, how fast it was then, where to, how long ago.
    home: Option<[f32; 4]>,
}

/// What a wall piece does besides standing there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trick {
    /// `shaft`: goes by, over and over. `top`: comes at the end.
    ride: String,
    /// There only once a flag has been raised, or only until one is.
    when: String,
    until: String,
    /// Turns with the great lamp.
    spin: bool,
    /// A lamp that rides along: place on the piece in stage units, and colour.
    pub lamp: Option<([f32; 3], String)>,
    turn: usize,
    /// Slides along the street, metres a second.
    go: f32,
}
impl Trick {
    pub fn of(p: &Piece, all: &[Piece]) -> Trick {
        let ride = p.str("ride", "").to_string();
        let before = all.iter().take_while(|q| !std::ptr::eq(*q, p)).filter(|q| q.str("ride", "") == "shaft").count();
        let lamp = p.args.get("glow").and_then(|v| v.as_array()).filter(|v| v.len() == 3).map(|v| std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0) as f32));
        Trick { when: p.str("when", "").into(), until: p.str("until", "").into(), spin: p.flag("spin"), lamp: lamp.map(|l| (l, p.str("glow_color", "#ffc46a").to_string())), turn: before, ride, go: p.num("go", 0.0) }
    }
}

impl Lift {
    /// Takes a cue if it is one of these, and says what is heard.
    pub fn cue(&mut self, f: &str, w: &World) -> Option<&'static str> {
        let [_, tall] = w.run.def.lift;
        match f {
            "rise" => {
                self.on = true;
                Some("hoist")
            }
            "top" if self.home.is_some() => None,
            "top" if self.on => {
                // The next joint that is still out of sight.
                let to = ((self.y + 4.9) / tall).ceil() * tall;
                self.home = Some([self.y, self.v, to, 0.0]);
                None
            }
            _ => None,
        }
    }
    /// Already there.
    pub fn arrived(&mut self) {
        *self = Lift { on: true, home: Some([0.0, 0.0, 0.0, HOME]), ..Lift::default() };
    }
    pub fn step(&mut self, w: &World) -> Option<&'static str> {
        let [speed, tall] = w.run.def.lift;
        self.was = self.y;
        if !self.on || tall <= 0.0 {
            return None;
        }
        if let Some(h) = &mut self.home {
            if h[3] >= HOME {
                return None;
            }
            h[3] += 1.0;
            let ([a, v, b, t], n) = (*h, HOME);
            let k = t / n;
            // Smoothly from the speed it had to none at all.
            self.y = a * (2.0 * k * k * k - 3.0 * k * k + 1.0) + v * n * (k * k * k - 2.0 * k * k + k) + b * (3.0 * k * k - 2.0 * k * k * k);
            return (t >= n).then_some("arrive");
        }
        self.v += (speed / 60.0 - self.v) * 0.02;
        self.y += self.v;
        ((self.y / tall).floor() > (self.was / tall).floor()).then_some("landing")
    }
    /// How far it has come, `alpha` of the way through this tick.
    pub fn at(&self, alpha: f32) -> f32 {
        mix(self.was, self.y, alpha)
    }
    /// A slow heave, and the jolt of a joint in the rails.
    pub fn sway(&self, t: f32) -> f32 {
        if self.home.is_some_and(|h| h[3] >= HOME) { 0.0 } else { (self.v * 60.0).min(2.0) * 0.004 * ((t * 0.21).sin() + 0.6 * (t * 0.37 + 1.0).sin()) }
    }

    /// Puts every piece where it is just now.
    pub fn place(&self, sets: &[Placed], tricks: &[Trick], w: &World, y: f32, turn: Option<f32>, hang: [f32; 4], out: &mut Vec<Placed>, mut lamp: impl FnMut(V3, &str)) {
        // `home`: the deck stands level with a floor, and has no edges.
        let raised = |f: &str| if f == "home" { w.run.brink != w.run.def.brink } else { w.run.raised.iter().any(|r| r == f) };
        let tall = w.run.def.lift[1].max(1.0);
        let n = tricks.iter().filter(|t| t.ride == "shaft").count().max(1) as i32;
        let top = self.home.map(|h| h[2]);
        for (s, t) in sets.iter().zip(tricks) {
            if !t.when.is_empty() && !raised(&t.when) || !t.until.is_empty() && raised(&t.until) {
                continue;
            }
            let mut put = |up: f32| {
                let mut s = *s;
                s.at.y += up;
                s.at.x += t.go * w.tick as f32 / 60.0;
                if !t.ride.is_empty() {
                    s.hang = hang;
                    s.passes = true;
                }
                if let (true, Some(a)) = (t.spin, turn) {
                    s.spin = [a.cos(), a.sin()];
                }
                if let Some((p, c)) = &t.lamp {
                    lamp(crate::render::world(p[0], p[1], p[2]) + v3(0.0, up, 0.0), c);
                }
                out.push(s);
            };
            match t.ride.as_str() {
                "shaft" => {
                    let k0 = ((y - 3.0) / tall).floor() as i32;
                    for k in k0..k0 + 3 {
                        let foot = k as f32 * tall - y;
                        if k.rem_euclid(n) == t.turn as i32 && foot < 5.4 && top.is_none_or(|t| (k as f32) * tall < t - 0.1) {
                            put(foot);
                        }
                    }
                }
                "top" => {
                    if let Some(t) = top.filter(|t| t - y < 5.4) {
                        put(t - y);
                    }
                }
                _ => put(0.0),
            }
        }
    }
}
