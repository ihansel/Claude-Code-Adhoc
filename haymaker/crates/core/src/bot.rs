//! A player made of rules: runs the attract mode and playtests stages headless.

use crate::sim::*;

#[derive(Clone, Debug, Default)]
pub struct Bot {
    t: u32,
    last: u16,
    plan: u32,
    /// 0 clumsy .. 1 sharp.
    pub skill: f32,
}

impl Bot {
    pub fn new(skill: f32) -> Bot {
        Bot { skill, ..Bot::default() }
    }
    pub fn play(&mut self, w: &World, player: usize) -> Input {
        self.t += 1;
        let Some(a) = w.actors.iter().find(|a| a.player == Some(player)) else { return Input::default() };
        let mut held = 0u16;
        let kit = &w.kits[a.kit];
        let foe = w
            .actors
            .iter()
            .filter(|f| f.team == 1 && f.alive() && !matches!(f.st, St::Enter))
            .min_by_key(|f| ((f.x - a.x).abs() + (f.z - a.z).abs() * 2.0 + if matches!(f.st, St::Down | St::GetUp) { 120.0 } else { 0.0 }) as i32);
        let h = w.tick.wrapping_mul(2654435761) >> 7;
        let roll = |n: u64| h % n;
        let toward = |x: f32, z: f32, near: f32, held: &mut u16| {
            let (dx, dz) = (x - a.x, z - a.z);
            if dx.abs() > near {
                *held |= if dx > 0.0 { btn::RIGHT } else { btn::LEFT };
            }
            if dz.abs() > 5.0 {
                *held |= if dz > 0.0 { btn::DOWN } else { btn::UP };
            }
            dx.abs() <= near && dz.abs() <= 9.0
        };
        // Danger: somebody is mid-swing at us.
        let danger = w.actors.iter().any(|f| {
            f.team == 1 && f.st == St::Attack && (f.x - a.x).abs() < 80.0 && (f.z - a.z).abs() < 16.0 && (a.x - f.x) * f.face > 0.0 && {
                let m = &w.kits[f.kit].moves[f.mv];
                m.hits.first().is_some_and(|q| f.t + 7 >= q.at + m.windup && f.t < q.at + m.windup)
            }
        });
        // Something low is coming along the floor.
        let wire = w.run.def.hazards.iter().filter(|h| h.kind == "wire").any(|h| {
            let p = w.peril(h);
            p.on >= 0.0 && (18.0..46.0).contains(&(p.x - a.x))
        });
        if wire && a.free() && a.y <= 0.0 && (roll(100) as f32) < 30.0 + 60.0 * self.skill {
            held |= btn::JUMP;
        } else if danger && a.free() && (roll(100) as f32) < 55.0 * self.skill {
            if roll(2) == 0 {
                held |= btn::DODGE;
            } else {
                held |= btn::DODGE | if a.z > w.depth() * 0.5 { btn::UP } else { btn::DOWN };
            }
        } else if let Some(food) = w.things.iter().find(|t| t.team == 9 && (t.x - w.cam - VIEW_W * 0.5).abs() < VIEW_W * 0.5 - 20.0 && w.data.items.get(&t.item).is_some_and(|d| d.kind == "food") && a.hp < a.max_hp * 0.7) {
            toward(food.x, food.z, 6.0, &mut held);
        } else if let Some(f) = foe {
            let reach = 40.0 + kit.half;
            let there = toward(f.x, f.z, reach, &mut held);
            if self.plan == 0 {
                self.plan = 40 + roll(60) as u32;
            }
            self.plan -= 1;
            if a.st == St::Hold {
                held &= !(btn::LEFT | btn::RIGHT);
                if self.t % 16 == 0 {
                    held |= btn::HIT | if roll(2) == 0 { btn::LEFT } else { btn::RIGHT };
                }
            } else if a.y > 6.0 {
                if self.t % 6 == 0 {
                    held |= btn::HIT;
                }
            } else if there || (f.x - a.x).abs() < reach && (f.z - a.z).abs() < 12.0 {
                held |= if f.x > a.x { btn::RIGHT } else { btn::LEFT };
                let crowd = w.foes().filter(|q| q.alive() && (q.x - a.x).abs() < 70.0 && (q.z - a.z).abs() < 24.0).count();
                if a.meter >= 100.0 && (crowd >= 2 || f.boss) {
                    held |= btn::SUPER;
                } else if crowd >= 3 && a.hp > a.max_hp * 0.4 && roll(3) == 0 {
                    held = btn::SPECIAL;
                } else if self.t % 7 == 0 {
                    held |= btn::HIT;
                } else if roll(300) == 0 {
                    held |= btn::JUMP;
                }
            }
        } else if let Some((p, half)) = w.props.iter().filter(|p| p.hp > 0.0).find_map(|p| w.data.items.get(&p.item).filter(|d| d.half[0] > 0.0).map(|d| (p, d.half))) {
            // Something big to take apart.
            let side = if a.x < p.x { -1.0 } else { 1.0 };
            let there = toward(p.x + side * (half[0] + 16.0), p.z + 6.0, 14.0, &mut held);
            if there || (a.x - p.x).abs() < half[0] + 34.0 && (a.z - p.z).abs() < half[1] {
                held &= !(btn::LEFT | btn::RIGHT);
                held |= if side < 0.0 { btn::RIGHT } else { btn::LEFT };
                if self.t % 7 == 0 {
                    held |= btn::HIT;
                }
            }
        } else {
            held |= btn::RIGHT;
            let mid = w.depth() * 0.55;
            if (a.z - mid).abs() > 12.0 {
                held |= if a.z < mid { btn::DOWN } else { btn::UP };
            }
        }
        let pressed = held & !self.last;
        self.last = held;
        Input { held, pressed }
    }
}
