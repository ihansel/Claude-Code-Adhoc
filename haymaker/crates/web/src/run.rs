//! A run through the story, or through the long night: where it goes next, and
//! what is carried from one fight to another.

use crate::app::*;
use crate::env;
use crate::house::{self, fill};
use crate::hud::CardKind;
use haymaker_core::data::*;
use haymaker_core::stage::Entry;

impl App {
    /// Reads ahead in the story and says which songs it could reach next.
    pub(crate) fn read_ahead(&self) {
        let mut out: Vec<String> = vec![];
        let mut add = |s: &str| {
            if !s.is_empty() && !out.iter().any(|o| o == s) {
                out.push(s.into());
            }
        };
        if matches!(self.scr, Scr::Title { .. }) {
            add(house::song("select"));
        }
        if let Some((seed, n)) = self.camp.long {
            for k in n..(n + 3).min(self.data.night.fights()) {
                let (_, d) = self.data.night.fight(&self.data, seed, k, self.camp.heroes.len());
                add(&d.music);
                if self.data.night.strikes(k) {
                    add(&d.boss_music);
                    add(house::song("clear"));
                }
            }
            add(house::song("select"));
            out.truncate(6);
            env::songs_ahead(&out.join(" "));
            return;
        }
        let start = if self.camp.node.is_empty() { self.data.story.start.clone() } else { self.camp.node.clone() };
        let mut road = std::collections::VecDeque::from([start]);
        let mut seen = 0;
        while let Some(n) = road.pop_front().and_then(|id| self.node(&id)) {
            match n.kind.as_str() {
                "panels" => add(house::song(if self.camp.stages == 0 && seen < 2 { "story" } else { "dawn" })),
                "stage" => {
                    if let Some(d) = self.data.stages.get(&n.stage) {
                        add(&d.music);
                        for m in d.encounters.iter().flat_map(|e| e.start.iter().chain(&e.end)).filter_map(|c| c.strip_prefix("music:")) {
                            add(if m == "boss" { &d.boss_music } else { m });
                        }
                        add(house::song("clear"));
                    }
                }
                "choice" | "perk" => add(house::song("select")),
                _ => add(house::song("dawn")),
            }
            road.extend(n.choices.iter().map(|c| c.1.clone()).chain((!n.next.is_empty()).then(|| n.next.clone())));
            seen += 1;
            if seen > 6 {
                break;
            }
        }
        out.truncate(6);
        env::songs_ahead(&out.join(" "));
    }
    pub(crate) fn enter_node(&mut self, id: &str) {
        let Some(n) = self.node(id).cloned() else {
            self.enter(Go::Title);
            return;
        };
        self.camp.node = id.into();
        if self.camp.kept && id != self.data.story.start {
            self.opts.run = (n.kind != "credits").then(|| self.camp.clone());
            self.save();
        }
        match crate::screens::KINDS.iter().find(|k| k.0 == n.kind) {
            Some((_, enter)) => enter(self, &n),
            None => self.enter(Go::Title),
        }
    }
    /// Midnight, with whoever is here.
    pub fn midnight(&mut self, seed: u32) {
        let lives = self.data.night.lives;
        for h in &mut self.camp.heroes {
            *h = Hero { e: Entry { fighter: h.e.fighter.clone(), tint: h.e.tint.clone(), lives, meter: 30.0, ..Entry::default() }, ..Hero::default() };
        }
        self.camp = Camp { heroes: std::mem::take(&mut self.camp.heroes), long: Some((seed, 0)), ..Camp::default() };
    }
    pub(crate) fn next_fight(&mut self) {
        let Some((seed, n)) = self.camp.long else { return self.enter(Go::Title) };
        let night = self.data.night.clone();
        if n >= night.fights() {
            return self.enter(Go::Over);
        }
        let (id, def) = night.fight(&self.data, seed, n, self.camp.heroes.len());
        let (x, twist, place, name) = (def.encounters[0].x, def.clock.clone(), def.place.clone(), def.name.clone());
        let brink = def.brink;
        let song = def.music.clone();
        self.begin(&id, def, x, Mode::Story, seed.wrapping_add(n * 7919));
        self.camp.stages = n + 1;
        self.hud.card(CardKind::Stage(if twist.is_empty() { night.name.clone() } else { twist }, String::new(), place, fill("FIGHT {}", &[&(n + 1)])));
        self.letters(&name, brink);
        self.music(&song);
    }
    /// How a night ends: whoever is left at dawn, or the street they fell in,
    /// and the hour over them. Says whether it was dawn.
    pub(crate) fn last_page(&mut self, seed: u32, n: u32) -> bool {
        let night = self.data.night.clone();
        let dawn = n >= night.fights();
        let mut def = if dawn { self.data.scenes.get(house::scene("dawn")).cloned().unwrap_or_default() } else { night.fight(&self.data, seed, n, 1).1 };
        let x = if dawn { def.pan[0].max(0.0) } else { def.encounters[0].x };
        def.pan = [x, x, 0.0];
        def.front.clear();
        def.props.clear();
        let many = self.camp.heroes.len();
        def.cast = self.camp.heroes.iter().enumerate().map(|(i, h)| {
            let side = if many > 1 { 110.0 * (i as f32 * 2.0 - 1.0) } else { 0.0 };
            Cast { who: h.e.fighter.clone(), tint: h.e.tint.clone(), clip: if dawn { "victory" } else { "down" }.into(), hold: if dawn { 0.0 } else { 60.0 }, x: x + if dawn { 150.0 + i as f32 * 340.0 } else { 330.0 + side }, z: 74.0, left: i > 0, ..Cast::default() }
        }).collect();
        if let Some(spot) = def.mood.page.get_mut(4).filter(|_| !dawn) {
            *spot = "#d3151c".into();
        }
        self.scene(def);
        let hour = night.clock(n.min(night.fights().max(1) - 1));
        self.fx.bill = Some(crate::bill::Bill::new(&hour, (x + 320.0) * crate::render::M, if dawn { 3.4 } else { 5.6 }));
        dawn
    }
    /// Where the page goes when this one is done with: after a fight, after the
    /// page about it, or after a trick.
    pub fn onward(&mut self, from: &Go) -> Go {
        let Some((seed, n)) = self.camp.long else {
            return match from {
                Go::Stage(..) => Go::Tally,
                _ => Go::Node(self.node(&self.camp.node).map(|n| n.next.clone()).unwrap_or_default()),
            };
        };
        let night = &self.data.night;
        let last = n + 1 >= night.fights();
        if matches!(from, Go::Stage(..)) && night.strikes(n) {
            return Go::Tally;
        }
        if !matches!(from, Go::Trick) && !last && (n + 1) % night.trick.max(1) == 0 {
            return Go::Trick;
        }
        self.camp.long = Some((seed, n + 1));
        self.opts.night = self.opts.night.max(n + 1);
        self.save();
        if last { Go::Over } else { Go::Night }
    }
    /// Carries what a stage changed back into the run.
    pub(crate) fn keep(&mut self) {
        for a in self.world.actors.iter().filter(|a| a.team == 0) {
            let Some(p) = a.player else { continue };
            if let Some(h) = self.camp.heroes.get_mut(p) {
                h.e.score = a.score;
                h.e.lives = a.lives.max(1);
                h.e.meter = a.meter;
                h.e.hp = 0.0;
                if let Some((_, n)) = self.camp.long {
                    self.data.night.carry(&mut h.e, a, n);
                }
                h.kos = a.kos;
                h.best = h.best.max(a.best);
                if self.camp.long.is_none() {
                    self.opts.hi = self.opts.hi.max(a.score);
                }
            }
        }
        self.camp.time += self.world.run.time;
        self.save();
    }
}
