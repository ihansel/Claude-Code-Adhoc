//! The long night: fights nobody wrote. From a seed and a number comes a whole
//! stage: one screen of a street that exists, its lamps, crates and dangers, a
//! gang that costs what the hour allows, and now and then a twist. The same
//! seed gives the same night, so two people can be told to try the same one.
use crate::data::{Encounter, GameData, Hazard, PropAt, Spawn, Stage};
use crate::sim::Actor;
use crate::stage::Entry;
use haymaker_forge::math::Rng;
use serde::{Deserialize, Serialize};

/// Everything about the mode that can be changed: a game's `night.jsonc`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Night {
    pub name: String,
    /// Said under it, and at either end.
    pub line: String,
    pub lost: String,
    pub won: String,
    /// The first fight and the last, in minutes past midnight, and the time
    /// from one to the next.
    pub from: u32,
    pub to: u32,
    pub step: u32,
    /// What the first gang may cost, and how much more each one after it may.
    pub purse: f32,
    pub grow: f32,
    /// How many may come at once, first and last.
    pub crowd: [f32; 2],
    /// Added to everybody's health with every fight.
    pub harder: f32,
    /// Health won back after a fight, and after the last one of an hour, out
    /// of the whole.
    pub rest: f32,
    pub supper: f32,
    /// A trick is learned after every so many fights.
    pub trick: u32,
    /// One in how many fights has a twist.
    pub odds: f32,
    /// Lives to begin with, and on the hour.
    pub lives: i32,
    pub spare: i32,
    pub places: Vec<Place>,
    pub gang: Vec<Folk>,
    /// Who comes on each hour: one of these, `+` between two who come together.
    pub hours: Vec<Vec<String>>,
    pub twists: Vec<Twist>,
    /// What may be found in a crate.
    pub finds: Vec<String>,
}
impl Default for Night {
    fn default() -> Self {
        Night {
            name: String::new(),
            line: String::new(),
            lost: String::new(),
            won: String::new(),
            from: 15,
            to: 360,
            step: 15,
            purse: 4.0,
            grow: 0.5,
            crowd: [2.0, 5.0],
            harder: 0.02,
            rest: 0.12,
            supper: 0.5,
            trick: 2,
            odds: 0.4,
            lives: 3,
            spare: 1,
            places: vec![],
            gang: vec![],
            hours: vec![],
            twists: vec![],
            finds: vec![],
        }
    }
}

/// Somewhere a fight can be had: a stage, and how far along it.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Place {
    pub stage: String,
    pub at: Vec<f32>,
    /// Flags raised as it starts, and as it ends.
    pub start: Vec<String>,
    pub end: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Folk {
    pub who: String,
    pub tints: Vec<String>,
    pub cost: f32,
    /// The first fight they turn up for.
    pub from: u32,
    pub weight: f32,
    /// What they may be carrying; an empty name is nothing.
    pub items: Vec<String>,
}
impl Default for Folk {
    fn default() -> Self {
        Folk { who: String::new(), tints: vec![], cost: 1.0, from: 0, weight: 1.0, items: vec![] }
    }
}

/// Something wrong with one fight.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Twist {
    pub name: String,
    pub from: u32,
    pub weight: f32,
    /// Everybody carries one of these.
    pub items: Vec<String>,
    /// Nobody comes but these.
    pub only: Vec<String>,
    /// Times what the gang may cost.
    pub purse: f32,
    /// Things standing about, wherever there is room.
    pub props: Vec<String>,
    /// Dangers. `x` is counted from the left of the screen.
    pub hazards: Vec<Hazard>,
    pub start: Vec<String>,
    pub end: Vec<String>,
    /// Printed in ink and paper.
    pub stark: bool,
    pub rain: f32,
}
impl Default for Twist {
    fn default() -> Self {
        Twist { name: String::new(), from: 0, weight: 1.0, items: vec![], only: vec![], purse: 1.0, props: vec![], hazards: vec![], start: vec![], end: vec![], stark: false, rain: 0.0 }
    }
}

impl Night {
    /// How many fights there are until morning.
    pub fn fights(&self) -> u32 {
        (self.to.saturating_sub(self.from)) / self.step.max(1) + 1
    }
    pub fn minutes(&self, n: u32) -> u32 {
        self.from + n * self.step
    }
    /// Whether the n-th fight is on the hour.
    pub fn strikes(&self, n: u32) -> bool {
        self.minutes(n) % 60 == 0 && self.minutes(n) > 0
    }
    /// What a clock says at the n-th fight.
    pub fn clock(&self, n: u32) -> String {
        let m = self.minutes(n);
        format!("{}:{:02}", (m / 60 + 11) % 12 + 1, m % 60)
    }

    /// The n-th fight of the night called `seed`, and which stage it is on.
    pub fn fight(&self, g: &GameData, seed: u32, n: u32, players: usize) -> (String, Stage) {
        let mut r = Rng::new(seed.wrapping_mul(0x9E37_79B9) ^ (n + 1).wrapping_mul(0x85EB_CA6B));
        for _ in 0..4 {
            r.next();
        }
        let roll = |r: &mut Rng, w: &[f32]| -> usize {
            let mut k = r.range(0.0, w.iter().sum::<f32>().max(1e-6));
            w.iter().position(|q| {
                k -= q;
                k < 0.0
            })
            .unwrap_or(0)
        };
        // Never the same street twice running: each night is a shuffled deck.
        let deck = |k: u32| -> Vec<usize> {
            let mut q = Rng::new(seed ^ (k + 11).wrapping_mul(0xC2B2_AE35));
            let mut d: Vec<usize> = (0..self.places.len()).collect();
            for i in (1..d.len()).rev() {
                d.swap(i, q.int(i as u32 + 1) as usize);
            }
            d
        };
        let len = self.places.len().max(1) as u32;
        let mut hand = deck(n / len);
        if n >= len && len > 1 && hand[0] == *deck(n / len - 1).last().unwrap_or(&0) {
            hand.rotate_left(1);
        }
        let blank = Place::default();
        let place = hand.get((n % len) as usize).and_then(|i| self.places.get(*i)).unwrap_or(&blank);
        let mut def = g.stages.get(&place.stage).cloned().unwrap_or_default();
        let x = place.at.get(r.int(place.at.len().max(1) as u32) as usize).copied().unwrap_or(0.0);

        let hour = self.strikes(n);
        let k = n as f32 / (self.fights().max(2) - 1) as f32;
        let open: Vec<&Twist> = self.twists.iter().filter(|t| t.from <= n).collect();
        let plain = Twist::default();
        let twist = if !hour && !open.is_empty() && r.chance(self.odds) { open[roll(&mut r, &open.iter().map(|t| t.weight).collect::<Vec<_>>())] } else { &plain };

        // Who comes.
        let hp = 1.0 + self.harder * n as f32;
        let mut purse = (self.purse + self.grow * n as f32) * twist.purse * if players > 1 { 1.5 } else { 1.0 };
        let mut waves: Vec<Vec<Spawn>> = vec![];
        if hour {
            let list = &self.hours[..];
            let who = list.get((self.minutes(n) / 60) as usize - 1).or(list.last()).filter(|l| !l.is_empty()).map(|l| l[r.int(l.len() as u32) as usize].clone()).unwrap_or_default();
            // Two who come together are each a little less than they are alone.
            let hp = hp * if who.contains('+') { 0.72 } else { 1.0 };
            waves.push(who.split('+').filter(|w| !w.is_empty()).enumerate().map(|(i, w)| Spawn { who: w.trim().into(), from: if i % 2 == 0 { "right" } else { "left" }.into(), z: 60.0 - 26.0 * i as f32, delay: i as u32 * 40, hp, ..Spawn::default() }).collect());
            purse *= 0.34;
        }
        let most = (self.crowd[0] + (self.crowd[1] - self.crowd[0]) * k).round().max(1.0) as usize + (players > 1) as usize;
        let rank: Vec<&Folk> = self.gang.iter().filter(|f| if twist.only.is_empty() { f.from <= n } else { twist.only.contains(&f.who) }).collect();
        let mut left = purse;
        let mut wave: Vec<Spawn> = vec![];
        let mut side = r.chance(0.5);
        while let Some(f) = {
            let can: Vec<&&Folk> = rank.iter().filter(|f| f.cost <= left).collect();
            // Not a crowd of one trade: whoever is here already is less likely.
            let w: Vec<f32> = can.iter().map(|f| f.weight / (1 + 2 * wave.iter().filter(|s| s.who == f.who).count()) as f32).collect();
            if can.is_empty() { None } else { Some(*can[roll(&mut r, &w)]) }
        } {
            left -= f.cost;
            side = !side;
            let pick = |r: &mut Rng, l: &[String]| if l.is_empty() { String::new() } else { l[r.int(l.len() as u32) as usize].clone() };
            wave.push(Spawn {
                who: f.who.clone(),
                tint: pick(&mut r, &f.tints),
                item: if twist.items.is_empty() { pick(&mut r, &f.items) } else { pick(&mut r, &twist.items) },
                from: if side { "right" } else { "left" }.into(),
                z: r.range(14.0, def.depth.max(40.0) - 14.0).round(),
                delay: wave.len() as u32 * 12,
                hp,
                ..Spawn::default()
            });
            if wave.len() >= most {
                waves.push(std::mem::take(&mut wave));
            }
        }
        if !wave.is_empty() {
            waves.push(wave);
        }

        // Where: one screen of the street, and only what stands in it.
        let shown = |at: f32, wide: f32| at + wide > x - 30.0 && at < x + 670.0;
        // Nothing as big as a car: there would be no room left to fight in.
        def.props.retain(|p| shown(p.x, 0.0) && g.items.get(&p.item).is_none_or(|d| d.half[0] <= 0.0));
        // Nor anything close to the lens in the middle of it.
        def.front.retain(|p| p.x < x + 60.0 || p.x > x + 620.0);
        def.hazards.retain(|h| shown(h.x, h.w) && h.when.is_empty());
        for h in &twist.hazards {
            def.hazards.push(Hazard { x: h.x + x, ..h.clone() });
        }
        if !self.finds.is_empty() {
            for p in def.props.iter_mut().filter(|p| !p.holds.is_empty()) {
                p.holds = self.finds[r.int(self.finds.len() as u32) as usize].clone();
            }
        }
        for item in &twist.props {
            for _ in 0..8 {
                let (px, pz) = (x + r.range(90.0, 550.0).round(), r.range(8.0, def.depth.max(30.0) - 20.0).round());
                if def.props.iter().all(|p| (p.x - px).abs() > 46.0 || (p.z - pz).abs() > 34.0) {
                    def.props.push(PropAt { item: item.clone(), x: px, z: pz, holds: String::new() });
                    break;
                }
            }
        }
        if twist.rain > 0.0 {
            def.mood.rain = def.mood.rain.max(twist.rain);
            def.mood.wet = def.mood.wet.max(0.6);
        }
        def.stark |= twist.stark;
        let mut start: Vec<String> = place.start.iter().chain(&twist.start).cloned().collect();
        if hour {
            start.push("music:boss".into());
        }
        def.encounters = vec![Encounter { x, waves, overlap: 1, boss: hour, start, end: place.end.iter().chain(&twist.end).cloned().collect(), wait: 130, ..Encounter::default() }];
        def.bonus = None;
        def.brief = true;
        def.name = self.clock(n);
        def.clock = twist.name.clone();
        (place.stage.clone(), def)
    }

    /// Takes somebody from the n-th fight to the next: a breather, and supper
    /// on the hour.
    pub fn carry(&self, e: &mut Entry, a: &Actor, n: u32) {
        let hour = self.strikes(n);
        let back = a.max_hp * if hour { self.supper } else { self.rest };
        e.hp = if a.hp > 0.0 { (a.hp + back).min(a.max_hp) } else { a.max_hp };
        e.lives = a.lives.max(1) + if hour { self.spare } else { 0 };
        e.meter = a.meter;
        e.score = a.score;
    }

    /// Says what is wrong with the file, if anything is.
    pub fn check(&self, g: &GameData) -> Result<(), String> {
        let who = |w: &str| if g.fighters.contains_key(w) { Ok(()) } else { Err(format!("night: nobody called \"{w}\"")) };
        let item = |i: &str| if i.is_empty() || g.items.contains_key(i) { Ok(()) } else { Err(format!("night: no item called \"{i}\"")) };
        for p in &self.places {
            if !g.stages.contains_key(&p.stage) {
                return Err(format!("night: no stage called \"{}\"", p.stage));
            }
        }
        for f in &self.gang {
            who(&f.who)?;
            f.items.iter().try_for_each(|i| item(i))?;
            if let Some(t) = f.tints.iter().find(|t| !t.is_empty() && !g.fighters[&f.who].tints.contains_key(*t)) {
                return Err(format!("night: {} has no tint called \"{t}\"", f.who));
            }
            if f.cost < 0.25 {
                return Err(format!("night: {} is too cheap, and would never stop coming", f.who));
            }
        }
        self.hours.iter().flatten().flat_map(|h| h.split('+')).try_for_each(|w| who(w.trim()))?;
        self.finds.iter().try_for_each(|i| item(i))?;
        for t in &self.twists {
            t.only.iter().try_for_each(|w| who(w))?;
            t.items.iter().chain(&t.props).try_for_each(|i| item(i))?;
            if let Some(h) = t.hazards.iter().find(|h| !Hazard::KINDS.contains(&h.kind.as_str())) {
                return Err(format!("night: no hazard called \"{}\"", h.kind));
            }
        }
        Ok(())
    }
}
