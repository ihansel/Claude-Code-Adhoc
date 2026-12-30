//! The game around the fights: screens, story, saves, input.

use crate::art::*;
use crate::env;
use crate::fx::Fx;
use crate::hud::*;
use crate::inset::{Insets, Kind};
use crate::render::*;
use crate::snd::Snd;
use crate::studio::Studio;
use crate::text::*;
use crate::view;
use haymaker_core::bot::Bot;
use haymaker_core::data::*;
use haymaker_core::kit::Kit;
use haymaker_core::sim::*;
use haymaker_core::stage::{Entry, Phase};
use haymaker_forge::math::*;
use serde::{Deserialize, Serialize};
use std::rc::Rc;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opts {
    pub sfx: u32,
    pub music: u32,
    pub level: usize,
    /// Picture quality: 0 looks after itself, 1 to 3 are fixed.
    pub quality: usize,
    pub shake: u32,
    pub rumble: u32,
    pub flash: bool,
    pub hi: u32,
    pub cleared: u32,
    /// How many stories have been begun: the number on the cover.
    pub issue: u32,
    /// How many fights the longest night had in it.
    pub night: u32,
    /// A story put down half way: everybody as they came to the page they were
    /// last on.
    pub run: Option<Camp>,
}
impl Default for Opts {
    fn default() -> Self {
        Opts { sfx: 8, music: 7, level: 1, quality: 0, shake: 10, rumble: 8, flash: true, hi: 50000, cleared: 0, issue: 0, night: 0, run: None }
    }
}
pub const LEVELS: [&str; 3] = ["EASY", "NORMAL", "HARD"];

/// One player's run through the story.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hero {
    pub e: Entry,
    pub perks: Vec<String>,
    pub kos: u32,
    pub best: u32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Camp {
    pub heroes: Vec<Hero>,
    pub node: String,
    pub credits: u32,
    pub stages: u32,
    pub time: u32,
    /// In the long night: which one, and how many fights of it are won.
    pub long: Option<(u32, u32)>,
    /// Played from the title on, not jumped into from the Workshop: worth
    /// remembering.
    pub kept: bool,
    /// Whose trade they know already.
    pub met: Vec<String>,
    /// Which number of the comic this is.
    pub issue: u32,
    /// The second of them looks after themselves.
    pub pal: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Story,
    Demo,
    Train,
    /// Started from the Workshop.
    Lab,
}

pub enum Scr {
    Title { menu: bool, sel: usize },
    Select { cur: [usize; 2], lock: [u32; 2], two: bool, train: bool },
    /// The front of the issue, and what is under it.
    Cover { to: Go },
    Panels { i: usize, shown: f32 },
    Choice { sel: usize },
    Perk { who: usize, picks: Vec<String>, sel: usize, done: f32 },
    Play(Mode),
    Tally { done: f32 },
    Continue { t: f32 },
    Over,
    Cast { i: usize },
}

pub struct Dialog {
    pub lines: Vec<Line>,
    pub i: usize,
    pub shown: f32,
    pub t: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu {
    None,
    Pause(usize),
    Options(usize, bool),
    /// Which row, whose page, where from, and whether it waits for a key.
    Keys(usize, usize, bool, bool),
    Moves(usize),
}

/// Where a turned page leads.
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Title,
    /// The next page of the same story.
    Page(usize),
    Select { two: bool, train: bool },
    /// The front of a new issue, then this.
    Cover(Box<Go>),
    Node(String),
    /// The next fight of the long night, and a trick between two of them.
    Night,
    Trick,
    Stage(String, bool),
    Tally,
    Over,
    Credits,
    Demo,
    Train(String),
}

/// A page being turned: first it is lifted, with everything on it, then what
/// comes next is set up under it, then it goes.
#[derive(Clone, Debug)]
pub struct Turn {
    pub t: f32,
    pub to: Option<Go>,
    /// Whether there is a picture of the old page to turn.
    pub have: bool,
}
/// Ticks a page takes to turn.
pub const TURN: f32 = 27.0;

pub struct App {
    pub gfx: Gfx,
    pub art: Art,
    pub ty: Type,
    pub files: Files,
    pub data: Rc<GameData>,
    pub kits: Rc<Vec<Kit>>,
    pub opts: Opts,
    pub scr: Scr,
    /// Ticks on this screen, and since boot.
    pub t: f32,
    pub clock: f32,
    held: [u16; 2],
    was: [u16; 2],
    /// The heroes being picked are for the long night.
    pub long: bool,
    pub world: World,
    pub set: StageArt,
    pub fx: Fx,
    pub crew: view::Crew,
    pub studio: Studio,
    pub hud: Hud,
    pub insets: Insets,
    pub camp: Camp,
    pub wipe: Option<Turn>,
    /// The splashes the comic has already: what of, in which stage, and whose.
    pub printed: Vec<(&'static str, u32, u32)>,
    /// How many pages the comic has so far.
    pub leaves: u32,
    /// The story page on the table: which node, and its first panel.
    pub sheet: Option<(String, usize)>,
    /// The panel wanted next, and since when: this one has to dry first.
    pub ahead: Option<(usize, u32)>,
    /// Every panel before this one is printed at once.
    pub upto: usize,
    pub dry: bool,
    /// Which panel the moving one is.
    pub fresh: Option<(String, usize)>,
    /// The best moments of this fight, and what is said beside them.
    pub album: crate::leaf::Album,
    /// How far the lens has gone to whoever is talking: across, up and closer.
    pub lean: [f32; 3],
    /// Which card's trick is being played.
    pub playing: Option<usize>,
    pub night: Vec<(crate::leaf::Shot, String)>,
    /// Where each of them lies on the page, and its words.
    pub laid: Vec<(crate::leaf::Pane, crate::leaf::Laid)>,
    asides: Vec<String>,
    pub snd: Snd,
    pub dlg: Option<Dialog>,
    pub menu: Menu,
    pub bots: Vec<Bot>,
    /// Whoever goes along with a player who came alone, and whether that was asked for.
    pub mate: Bot,
    pub pal: bool,
    /// What is written on the keys for each action: four pages of ten.
    pub keys: Vec<Vec<String>>,
    /// What they are playing on: 0 the keyboard, 1 a pad, 2 a touch screen,
    /// where the buttons say it themselves.
    pub hands: u8,
    /// How long each player was frozen by the last blow they had a hand in.
    felt: [u32; 2],
    /// Up and down the street by itself, so that somebody can watch: whether at
    /// a run, and since when. Any button ends it.
    pub pacing: Option<(bool, u32)>,
    /// Freezes the world for a card.
    pub hold: f32,
    pub beam: f32,
    acc: f64,
    pub song: String,
    /// Workshop: playback rate and single steps.
    pub rate: f32,
    phase: f32,
    pub step_once: bool,
    pub boxes: bool,
    /// The Workshop forces the battle stem on or off.
    pub heat: Option<f32>,
    /// When each player last changed their mind on the select screen.
    pub moved: [f32; 2],
    /// How far each panel of the line-up has opened.
    pub wide: Vec<f32>,
    pace: haymaker_core::pace::Pace,
    pub stage_id: String,
    pub demo_n: u32,
}

pub fn tuned(g: &GameData, level: usize) -> GameData {
    let mut g = g.clone();
    let t = &mut g.tuning;
    match level {
        0 => {
            t.enemy_damage *= 0.60;
            t.enemy_hp *= 0.85;
            t.attackers = 1;
            t.aggression *= 0.7;
            t.parry_window += 4;
        }
        2 => {
            t.enemy_damage *= 1.3;
            t.enemy_hp *= 1.12;
            t.attackers += 1;
            t.aggression *= 1.4;
        }
        _ => {}
    }
    g
}
pub fn build_kits(g: &GameData) -> Result<Vec<Kit>, String> {
    g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims)).collect()
}

impl App {
    pub fn new(saved: &str) -> App {
        let files = Files::default();
        let data = Rc::new(GameData::load(&files).expect("shipped data"));
        let kits = Rc::new(build_kits(&data).expect("shipped fighters"));
        let mut gfx = Gfx::new(&data.style);
        let (ty, font) = Type::new();
        gfx.font = font;
        let art = Art::new(gfx.pals);
        let opts: Opts = serde_json::from_str(saved).unwrap_or_default();
        let world = World::picture(data.clone(), kits.clone(), Stage::default());
        let mut a = App {
            long: false,
            gfx,
            art,
            ty,
            files,
            data,
            kits,
            opts,
            scr: Scr::Title { menu: false, sel: 0 },
            t: 0.0,
            clock: 0.0,
            held: [0; 2],
            was: [0; 2],
            world,
            set: StageArt::default(),
            fx: Fx::new(),
            crew: view::Crew::default(),
            studio: Studio::default(),
            hud: Hud::default(),
            insets: Insets::new(),
            camp: Camp::default(),
            wipe: None,
            printed: vec![],
            leaves: 0,
            sheet: None,
            ahead: None,
            upto: 0,
            dry: false,
            fresh: None,
            album: Default::default(),
            lean: [0.0; 3],
            playing: None,
            night: vec![],
            laid: vec![],
            asides: vec![],
            snd: Snd::default(),
            dlg: None,
            menu: Menu::None,
            bots: vec![],
            mate: Bot::pal(0.72),
            pal: false,
            keys: vec![],
            hands: 0,
            felt: [0; 2],
            pacing: None,
            hold: 0.0,
            beam: 0.0,
            acc: 0.0,
            song: String::new(),
            rate: 1.0,
            phase: 0.0,
            step_once: false,
            boxes: false,
            heat: None,
            moved: [0.0; 2],
            wide: vec![],
            pace: Default::default(),
            stage_id: String::new(),
            demo_n: 0,
        };
        a.snd.load(&a.data);
        a.apply_opts();
        a
    }
    pub fn apply_opts(&mut self) {
        self.gfx.scale = [1.0, 0.5, 0.75, 1.0][self.opts.quality.min(3)];
        env::mix(self.opts.sfx as f32 / 10.0, self.opts.music as f32 / 10.0);
    }
    /// The story somebody put down, if everything in it is still there.
    pub fn half_way(&self) -> Option<&Camp> {
        let r = self.opts.run.as_ref()?;
        let known = |h: &Hero| self.data.fighters.get(&h.e.fighter).is_some_and(|f| f.hero);
        (!r.heroes.is_empty() && r.heroes.len() <= 2 && r.heroes.iter().all(known) && self.node(&r.node).is_some()).then_some(r)
    }
    /// Nobody is looking: a fight waits for them.
    pub fn away(&mut self) {
        if matches!(self.scr, Scr::Play(Mode::Story | Mode::Train)) && self.menu == Menu::None && self.wipe.is_none() && self.dlg.is_none() && self.pacing.is_none() && self.bots.is_empty() {
            self.menu = Menu::Pause(0);
        }
    }
    /// The graphics card has been taken away and given back, empty. Everything on
    /// it is made again; the fight never knew. People are sculpted by the
    /// helpers, as at the start, and `refit` follows once those on stage are back.
    pub fn restored(&mut self) {
        crate::gl::forget();
        let (out, scale) = (self.gfx.out, self.gfx.scale);
        self.gfx = Gfx::new(&self.data.style);
        (self.gfx.out, self.gfx.scale) = (out, scale);
        (self.ty, self.gfx.font) = Type::new();
        self.art = Art::new(self.gfx.pals);
        self.studio.clear();
        self.set = StageArt::default();
        // Its pictures were nowhere else.
        self.album = Default::default();
        self.night.clear();
        self.away();
    }
    pub fn refit(&mut self) {
        view::preload(&mut self.art, &self.world);
        self.set = StageArt::load(&mut self.art, &self.world.run.def);
        self.gfx.ready();
    }
    pub fn save(&self) {
        env::save("opts", &serde_json::to_string(&self.opts).unwrap_or_default());
    }

    // ---- moving between screens ------------------------------------------------

    pub fn go(&mut self, g: Go) {
        if self.wipe.is_none() {
            self.wipe = Some(Turn { t: 0.0, to: Some(g), have: false });
        }
    }
    pub fn sfx(&mut self, n: &str) {
        self.snd.play(n, 1.0, 0.0);
    }
    pub fn music(&mut self, n: &str) {
        let n = if self.data.songs.contains_key(n) { n } else { "" };
        if self.song != n {
            self.song = n.into();
            env::song(n, 0.6);
        }
    }

    /// Loads a picture and shows it.
    pub fn picture(&mut self, name: &str) {
        let mut def = self.data.scene(name);
        if name == "select" {
            // However many heroes there are, each gets a spot and a lamp.
            let ids = self.hero_ids();
            let lamp = def.lamps.first().cloned().unwrap_or_default();
            let at = def.cast.first().cloned().unwrap_or_default();
            let x = |i| crate::screens::spot(i, ids.len());
            def.cast = ids.iter().enumerate().map(|(i, k)| Cast { who: k.clone(), x: x(i), ..at.clone() }).collect();
            def.lamps = ids.iter().enumerate().map(|(i, k)| Lamp { x: x(i), color: self.data.fighters[k].color.clone(), ..lamp.clone() }).collect();
        }
        self.scene(def);
    }
    fn scene(&mut self, mut def: Stage) {
        self.billed(&mut def.cast);
        self.stand(World::picture(self.data.clone(), self.kits.clone(), def));
        self.crew.calm = true;
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
    }
    fn stand(&mut self, world: World) {
        self.art.reset();
        self.world = world;
        self.set = StageArt::load(&mut self.art, &self.world.run.def);
        for i in 0..self.world.actors.len() {
            let id = self.world.kits[self.world.actors[i].kit].id.clone();
            self.art.who(&self.data, &id);
        }
        self.fx = Fx::new();
        self.crew.clear();
        self.hud = Hud::default();
        self.insets = Insets::new();
        self.dlg = None;
        self.beam = 0.0;
        self.stage_id.clear();
    }

    pub fn start_stage(&mut self, id: &str, mode: Mode, seed: u32) {
        let mut def = self.data.stages.get(id).cloned().unwrap_or_default();
        if mode == Mode::Train {
            def.encounters.clear();
            def.props.clear();
            def.length = def.length.min(1400.0);
        }
        self.begin(id, def, 0.0, mode, seed);
    }
    /// Starts any stage at all, written down or not, `at` some way along it.
    pub fn begin(&mut self, id: &str, def: Stage, at: f32, mode: Mode, seed: u32) {
        self.art.reset();
        self.pacing = None;
        let level = if matches!(mode, Mode::Demo) { 1 } else { self.opts.level };
        let data = Rc::new(tuned(&self.data, level));
        let es: Vec<Entry> = self.camp.heroes.iter().map(|h| h.e.clone()).collect();
        self.world = World::with(data, self.kits.clone(), def, &es, seed);
        if at > 0.0 {
            self.world.open(at);
        }
        // The long night fills one page an hour.
        if self.camp.long.is_none_or(|(_, n)| n == 0 || self.data.night.strikes(n - 1)) {
            self.album = Default::default();
        }
        self.night.clear();
        self.world.calm = mode == Mode::Train;
        view::preload(&mut self.art, &self.world);
        self.set = StageArt::load(&mut self.art, &self.world.run.def);
        self.fx = Fx::new();
        self.crew.clear();
        self.hud = Hud::default();
        self.insets = Insets::new();
        self.dlg = None;
        self.menu = Menu::None;
        self.hold = 0.0;
        self.beam = 0.0;
        self.stage_id = id.into();
        self.scr = Scr::Play(mode);
        self.t = 0.0;
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
    }

    /// Reads ahead in the story and says which songs it could reach next.
    fn read_ahead(&self) {
        let mut out: Vec<String> = vec![];
        let mut add = |s: &str| {
            if self.data.songs.contains_key(s) && !out.iter().any(|o| o == s) {
                out.push(s.into());
            }
        };
        if matches!(self.scr, Scr::Title { .. }) {
            add("select");
        }
        if let Some((seed, n)) = self.camp.long {
            for k in n..(n + 3).min(self.data.night.fights()) {
                let (_, d) = self.data.night.fight(&self.data, seed, k, self.camp.heroes.len());
                add(&d.music);
                if self.data.night.strikes(k) {
                    add(&d.boss_music);
                    add("clear");
                }
            }
            add("select");
            out.truncate(6);
            env::songs_ahead(&out.join(" "));
            return;
        }
        let start = if self.camp.node.is_empty() { self.data.story.start.clone() } else { self.camp.node.clone() };
        let mut road = std::collections::VecDeque::from([start]);
        let mut seen = 0;
        while let Some(n) = road.pop_front().and_then(|id| self.node(&id)) {
            match n.kind.as_str() {
                "panels" => add(if self.camp.stages == 0 && seen < 2 { "story" } else { "dawn" }),
                "stage" => {
                    if let Some(d) = self.data.stages.get(&n.stage) {
                        add(&d.music);
                        for m in d.encounters.iter().flat_map(|e| e.start.iter().chain(&e.end)).filter_map(|c| c.strip_prefix("music:")) {
                            add(if m == "boss" { &d.boss_music } else { m });
                        }
                        add("clear");
                    }
                }
                "choice" | "perk" => add("select"),
                _ => add("dawn"),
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

    pub fn enter(&mut self, g: Go) {
        self.arrive(g);
        self.read_ahead();
    }
    fn arrive(&mut self, g: Go) {
        self.t = 0.0;
        self.menu = Menu::None;
        self.rate = 1.0;
        match g {
            Go::Title => {
                self.picture("title");
                self.world.tick = 200;
                self.camp = Camp::default();
                self.scr = Scr::Title { menu: false, sel: 0 };
                self.music("title");
            }
            Go::Select { two, train } => {
                self.picture("select");
                self.scr = Scr::Select { cur: [0, 1], lock: [0; 2], two, train };
                self.moved = [self.clock; 2];
                self.music("select");
            }
            Go::Cover(to) => {
                self.picture("select");
                if self.camp.issue == 0 {
                    self.opts.issue += 1;
                    self.camp.issue = self.opts.issue;
                    self.save();
                }
                env::page("new", &self.camp.issue.to_string());
                self.leaves = 0;
                self.printed.clear();
                self.scr = Scr::Cover { to: *to };
                self.music("story");
                self.sfx("thunder");
            }
            Go::Node(n) => self.enter_node(&n),
            Go::Night => self.next_fight(),
            Go::Trick => self.trick(),
            Go::Page(i) => self.panel(i),
            Go::Stage(s, fresh) => {
                let _ = fresh;
                let m = self.data.stages.get(&s).map(|d| d.music.clone()).unwrap_or_default();
                self.start_stage(&s, Mode::Story, 1 + self.clock as u32);
                let d = &self.world.run.def;
                self.camp.stages += d.bonus.is_none() as u32;
                self.hud.card(CardKind::Stage(if d.bonus.is_some() { "BONUS ROUND".into() } else { format!("STAGE {}", self.camp.stages) }, if d.bonus.is_some() { d.name.clone() } else { String::new() }, d.place.clone(), d.clock.clone()));
                let (name, brink) = (d.name.clone(), d.brink);
                if d.bonus.is_none() {
                    self.letters(&name, brink);
                }
                self.music(&m);
            }
            Go::Tally => {
                self.scr = Scr::Tally { done: 0.0 };
            }
            Go::Over => {
                let dawn = match self.camp.long {
                    Some((seed, n)) => self.last_page(seed, n),
                    None => {
                        self.picture("ferry");
                        Rc::make_mut(&mut self.world.run.def).lamps.clear();
                        false
                    }
                };
                self.scr = Scr::Over;
                self.music(if dawn { "dawn" } else { "over" });
            }
            Go::Credits => {
                self.picture("dawn");
                self.scr = Scr::Cast { i: 0 };
                self.music("dawn");
            }
            Go::Demo => {
                self.demo_n += 1;
                let ids = self.hero_ids();
                let mut on: Vec<String> = self.data.story.nodes.iter().filter(|n| n.kind == "stage").map(|n| n.stage.clone()).collect();
                on.truncate(3);
                let st = on.get((self.demo_n as usize + 2) % on.len().max(1)).cloned().unwrap_or_default();
                let h = |i: usize| Hero { e: Entry { fighter: ids[i % ids.len()].clone(), lives: 3, meter: 60.0, ..Entry::default() }, ..Hero::default() };
                self.camp = Camp { heroes: vec![h(self.demo_n as usize), h(self.demo_n as usize + 1)], ..Camp::default() };
                self.bots = vec![Bot::new(0.85), Bot::new(0.75)];
                self.start_stage(&st, Mode::Demo, self.demo_n * 7 + 3);
                let m = self.world.run.def.music.clone();
                self.music(&m);
            }
            Go::Train(st) => {
                self.start_stage(&st, Mode::Train, 4);
                self.dummy();
                self.music("select");
            }
        }
    }
    /// The first hero, and the first person who is not one: stand-ins for
    /// when nobody was named.
    pub fn lead(&self) -> String {
        self.hero_ids().first().cloned().unwrap_or_default()
    }
    pub fn extra(&self) -> String {
        self.roll().into_iter().find(|k| !self.data.fighters[k].hero).unwrap_or_else(|| self.lead())
    }
    pub fn dummy(&mut self) {
        let x = self.world.cam;
        self.world.run.left = x;
        let id = self.world.spawn(&Spawn { who: self.extra(), from: "wait".into(), x: 400.0, z: 60.0, hp: 6.0, ..Spawn::default() });
        if let Some(i) = self.world.find(id) {
            self.world.actors[i].face = -1.0;
        }
    }
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.data.story.nodes.iter().find(|n| n.id == id)
    }
    fn enter_node(&mut self, id: &str) {
        let Some(n) = self.node(id).cloned() else {
            self.enter(Go::Title);
            return;
        };
        self.camp.node = id.into();
        if self.camp.kept && id != self.data.story.start {
            self.opts.run = (n.kind != "credits").then(|| self.camp.clone());
            self.save();
        }
        match n.kind.as_str() {
            "panels" => {
                (self.sheet, self.fresh) = (None, None);
                self.upto = self.upto.min(n.panels.len().saturating_sub(1));
                self.panel((0..=self.upto).rev().find(|k| n.panels[*k].turn).unwrap_or(0));
                self.music(if self.camp.stages == 0 { "story" } else { "dawn" });
            }
            "choice" => {
                self.sheet = None;
                self.scr = Scr::Choice { sel: 0 };
                self.choice_view(0);
                self.music("select");
            }
            "perk" => self.trick(),
            "stage" => self.enter(Go::Stage(n.stage.clone(), true)),
            "credits" => self.enter(Go::Credits),
            _ => self.enter(Go::Title),
        }
    }
    fn trick(&mut self) {
        self.picture("select");
        self.world.actors.clear();
        Rc::make_mut(&mut self.world.run.def).cast.clear();
        self.offer(0);
        self.music("select");
    }

    // ---- the long night --------------------------------------------------------

    /// Midnight, with whoever is here.
    pub fn midnight(&mut self, seed: u32) {
        let lives = self.data.night.lives;
        for h in &mut self.camp.heroes {
            *h = Hero { e: Entry { fighter: h.e.fighter.clone(), tint: h.e.tint.clone(), lives, meter: 30.0, ..Entry::default() }, ..Hero::default() };
        }
        self.camp = Camp { heroes: std::mem::take(&mut self.camp.heroes), long: Some((seed, 0)), ..Camp::default() };
    }
    fn next_fight(&mut self) {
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
        self.hud.card(CardKind::Stage(if twist.is_empty() { night.name.clone() } else { twist }, String::new(), place, format!("FIGHT {}", n + 1)));
        self.letters(&name, brink);
        self.music(&song);
    }
    /// How a night ends: whoever is left at dawn, or the street they fell in,
    /// and the hour over them. Says whether it was dawn.
    fn last_page(&mut self, seed: u32, n: u32) -> bool {
        let night = self.data.night.clone();
        let dawn = n >= night.fights();
        let mut def = if dawn { self.data.scene("dawn") } else { night.fight(&self.data, seed, n, 1).1 };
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
    /// What is painted on the road for newcomers, with the keys they have.
    fn teach(&mut self) {
        let def = &self.world.run.def;
        if def.lessons.is_empty() || self.camp.long.is_some() || matches!(self.scr, Scr::Play(Mode::Demo)) {
            return;
        }
        // Not under the name of the place: one thing to read at a time.
        if self.hud.cards.iter().any(|c| matches!(c.kind, CardKind::Stage(..)) && c.t < 150.0) {
            return;
        }
        let pages: Vec<usize> = if self.people() > 1 { vec![1, 2] } else if self.hands == 1 { vec![3] } else if self.hands == 2 { vec![] } else { vec![0] };
        let keys: Vec<Vec<String>> = pages.iter().filter_map(|p| self.keys.get(*p).cloned()).collect();
        if self.fx.road.is_empty() && self.fx.road_keys.is_empty() || self.fx.road_keys != keys && self.world.tick < 400 {
            const ACTS: [&str; 5] = ["hit", "jump", "special", "dodge", "super"];
            self.fx.road = def.lessons.iter().map(|l| {
                let k: Vec<String> = match ACTS.iter().position(|a| *a == l.deed) {
                    Some(i) => keys.iter().filter_map(|k| k.get(4 + i)).map(|k| k.split(" / ").next().unwrap_or("").to_string()).collect(),
                    None => vec![],
                };
                crate::bill::Bill::paint(&l.deed, &k, &l.say, l.x * crate::render::M, l.z * crate::render::DEPTH)
            }).collect();
            self.fx.road_keys = keys;
            if self.fx.road_keys.is_empty() {
                self.fx.road_keys.push(vec![]);
            }
        }
        let mut road = std::mem::take(&mut self.fx.road);
        for b in &mut road {
            for (s, k, x) in b.step(&self.world, &mut self.fx) {
                self.snd.play(s, k, clamp((x - self.world.cam) / W * 2.0 - 1.0, -0.8, 0.8));
            }
        }
        road.retain(|b| !b.over());
        self.fx.road = road;
    }
    /// Sets a name in the street, clear of whoever stands at the left.
    fn letters(&mut self, name: &str, brink: [f32; 2]) {
        let (mid, wide) = if brink[1] > brink[0] { ((brink[0] + brink[1]) * 0.5 + 30.0, brink[1] - brink[0] - 60.0) } else { (376.0, 416.0) };
        self.fx.bill = Some(crate::bill::Bill::new(name, (self.world.cam + mid) * crate::render::M, wide * crate::render::M));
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

    /// Starts on a panel of the story page.
    pub fn panel(&mut self, i: usize) {
        let Some(p) = self.node(&self.camp.node).and_then(|n| n.panels.get(i)).cloned() else { return };
        let mut def = self.data.scenes.get(&p.art).cloned().unwrap_or_default();
        if p.cam[2] > 0.0 {
            // A slow drift, or the picture looks dead.
            def.pan = [p.cam[0] - 326.0, p.cam[0] - 314.0, 700.0];
        }
        if !p.cast.is_empty() {
            def.cast = p.cast.clone();
        }
        self.scene(def);
        self.scr = Scr::Panels { i, shown: 0.0 };
        self.t = 0.0;
        self.ahead = (i < self.upto).then_some((i + 1, 0));
        self.dry = false;
        if !p.sfx.is_empty() {
            self.sfx(&p.sfx);
        }
    }
    /// The highlighted road, with somebody on it.
    pub fn choice_view(&mut self, sel: usize) {
        let to = self.node(&self.camp.node).and_then(|n| n.choices.get(sel)).map(|c| c.1.clone()).unwrap_or_default();
        let st = self.node(&to).map(|n| n.stage.clone()).unwrap_or_default();
        let mut def = self.data.stages.get(&st).cloned().unwrap_or_default();
        let see = self.node(&self.camp.node).and_then(|n| n.views.get(sel)).cloned().unwrap_or_default();
        let x = if see.cam[2] > 0.0 { see.cam[0] } else { 580.0 };
        def.pan = [x - 326.0, x - 314.0, 700.0];
        def.front.clear();
        def.cast = see.cast;
        self.scene(def);
    }
    /// Puts whoever plays, and whoever does not, where a picture wants them.
    fn billed(&self, cast: &mut Vec<Cast>) {
        let on: Vec<String> = self.camp.heroes.iter().map(|h| h.e.fighter.clone()).collect();
        let on = if on.is_empty() { vec![self.lead()] } else { on };
        let mut rest = self.hero_ids().into_iter().filter(|h| !on.contains(h));
        for c in cast.iter_mut().filter(|c| haymaker_core::data::PLAYING.contains(&c.who.as_str())) {
            let i = (c.who == "second") as usize;
            c.who = if c.who == "other" { rest.next() } else { on.get(i).cloned() }.unwrap_or_default();
            c.tint = self.camp.heroes.get(i).filter(|h| h.e.fighter == c.who).map_or(String::new(), |h| h.e.tint.clone());
        }
        cast.retain(|c| !c.who.is_empty());
    }
    /// What is said in a panel, and by whom.
    pub fn said(&self, p: &haymaker_core::data::Panel) -> Vec<(String, String)> {
        let all = self.camp.heroes.iter().take(2).map(|h| h.e.fighter.clone()).collect::<Vec<_>>();
        let all = if all.is_empty() { vec![self.lead()] } else { all };
        all.into_iter().filter_map(|h| Some((self.data.story.lead_lines.get(&h)?.get(&p.say)?.clone(), h))).map(|(s, h)| (h, s)).collect()
    }
    pub fn offer(&mut self, who: usize) {
        let have = self.camp.heroes.get(who).map(|h| h.perks.clone()).unwrap_or_default();
        let mut pool: Vec<String> = self.data.perks.keys().filter(|k| !have.contains(k)).cloned().collect();
        let mut r = Rng::new(self.clock as u32 * 31 + 7 + who as u32);
        let mut picks = vec![];
        while picks.len() < 3 && !pool.is_empty() {
            picks.push(pool.swap_remove(r.int(pool.len() as u32) as usize));
        }
        for p in &picks {
            let icon = self.data.perks[p].icon.clone();
            self.art.thing(&format!("i_{icon}"));
        }
        self.scr = Scr::Perk { who, picks, sel: 1, done: 0.0 };
        (self.playing, self.sheet) = (None, None);
        self.t = 0.0;
    }
    /// The trick on one of the cards, from its beginning.
    pub fn show(&mut self, i: usize) {
        let Scr::Perk { who, picks, .. } = &self.scr else { return };
        let (Some(p), Some(h)) = (picks.get(i).and_then(|p| self.data.perks.get(p)).cloned(), self.camp.heroes.get(*who)) else { return };
        let world = World::trick(self.data.clone(), self.kits.clone(), &h.e, &p);
        self.stand(world);
        self.crew.calm = false;
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
        self.phase = 0.0;
        self.hold = 0.0;
        self.heat = None;
        self.playing = Some(i);
    }
    /// One tick of it; it goes round and round.
    pub fn show_tick(&mut self) {
        let Scr::Perk { picks, sel, .. } = &self.scr else { return };
        let (sel, s) = (*sel, picks.get(*sel).and_then(|p| self.data.perks.get(p)).map(|p| p.shown()).unwrap_or_default());
        if self.playing != Some(sel) {
            return;
        }
        if self.world.tick >= s.long as u64 {
            self.show(sel);
        }
        let i = self.world.cue(&s);
        self.snd.soft = 0.45;
        self.world_tick([i, Input::default()]);
        self.snd.soft = 1.0;
    }
    pub fn hero_ids(&self) -> Vec<String> {
        self.roll().into_iter().filter(|k| self.data.fighters[k].hero).collect()
    }
    /// Everybody, in order of appearance.
    pub fn roll(&self) -> Vec<String> {
        let mut v: Vec<String> = self.data.fighters.keys().cloned().collect();
        v.sort_by_key(|k| self.data.fighters[k].order);
        v
    }

    // ---- input ------------------------------------------------------------------

    pub fn input(&mut self, p: usize, held: u16) {
        self.held[p.min(1)] = held;
    }
    /// Two keyboards' worth of players on this machine?
    pub fn players(&self) -> u32 {
        match &self.scr {
            Scr::Select { two, .. } => 1 + (*two && !self.pal) as u32,
            Scr::Title { .. } => 1,
            _ => self.people() as u32,
        }
    }
    /// How many of the heroes have somebody behind them.
    pub fn people(&self) -> usize {
        if self.camp.pal { 1 } else { self.camp.heroes.len().max(1) }
    }

    pub fn frame(&mut self, dt: f64, w: f32, h: f32) {
        self.gfx.out = [w, h];
        if self.opts.quality == 0 {
            self.pace.watch(dt as f32);
            self.gfx.scale = self.pace.scale;
        }
        // Displays near 60 Hz get exactly one tick a frame, and faster ones
        // see the moments in between.
        let even = (dt - 16.667).abs() < 2.4;
        let dt = if even { 16.6667 } else { dt.min(100.0) };
        self.acc += dt;
        let mut n = 0;
        while self.acc >= 16.6 && n < 6 {
            self.acc -= 16.6667;
            self.tick();
            n += 1;
        }
        if even {
            self.acc = self.acc.clamp(-0.1, 0.1);
        }
        let part = if even || n == 6 { 1.0 } else { clamp(self.acc as f32 / 16.6667, 0.0, 1.0) };
        self.draw(self.instant(part));
    }
    /// How far the picture is from the world's last tick to its next, when
    /// `part` of a displayed tick has passed.
    pub fn instant(&self, part: f32) -> f32 {
        let slow = self.world.slow > 0 && matches!(self.scr, Scr::Play(_));
        let rate = self.rate * if slow { 0.34 } else { 1.0 };
        if self.hold > 0.0 || self.menu != Menu::None || self.dlg.is_some() {
            return 1.0;
        }
        if rate >= 0.999 { part } else { clamp(self.phase + rate * part, 0.0, 1.0) }
    }

    pub fn tick(&mut self) {
        self.t += 1.0;
        self.clock += 1.0;
        let press = [self.held[0] & !self.was[0], self.held[1] & !self.was[1]];
        self.was = self.held;
        let any = press[0] | press[1];
        self.snd.tick();
        let mut next = None;
        if let Some(w) = &mut self.wipe {
            w.t += 1.0;
            // Nobody may be drawing, so do not wait for the picture for ever.
            if w.to.is_some() && (w.have || w.t >= 6.0) {
                w.t = 0.0;
                next = w.to.take();
            } else if w.to.is_none() && w.t >= TURN {
                self.wipe = None;
            }
        }
        if let Some(g) = next {
            self.enter(g);
            self.sfx("turn");
        }
        let busy = self.wipe.as_ref().is_some_and(|w| w.to.is_some() || w.t < 9.0);
        let (press, any) = if busy { ([0, 0], 0) } else { (press, any) };
        if self.menu != Menu::None {
            self.menu_tick(any);
            return;
        }
        match self.scr {
            Scr::Play(m) => self.play_tick(m, press),
            Scr::Continue { .. } => self.continue_tick(any),
            Scr::Tally { .. } => {
                self.world_tick([Input::default(); 2]);
                self.tally_tick(any);
            }
            Scr::Perk { .. } => {
                self.show_tick();
                self.menu_screens(press, any);
            }
            _ => {
                self.world.live();
                self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
                self.fx.step(self.world.run.def.mood.storm);
                if self.fx.bolt >= 0.99 && matches!(self.scr, Scr::Title { .. } | Scr::Panels { .. }) {
                    self.snd.play("thunder", 0.5, 0.0);
                }
                self.menu_screens(press, any);
            }
        }
    }

    fn play_tick(&mut self, mode: Mode, press: [u16; 2]) {
        if mode == Mode::Demo {
            if press[0] | press[1] != 0 || self.t > 60.0 * 48.0 || self.world.run.over {
                self.go(Go::Title);
            }
            let i = [0, 1].map(|p| self.bots.get_mut(p).map(|b| b.play(&self.world, p)).unwrap_or_default());
            self.dlg = None;
            self.world.paused = false;
            self.world_tick(i);
            return;
        }
        if self.dlg.is_some() {
            self.dialog_tick(press[0] | press[1]);
            self.crew.step(&self.world, &mut self.art, &mut self.fx, true);
            self.fx.step(self.world.run.def.mood.storm);
            // A name waits until its owner has said what they came to say.
            if self.hud.cards.is_empty() {
                self.hud.tick();
            }
            return;
        }
        if press[0] & btn::START != 0 && self.wipe.is_none() {
            self.menu = Menu::Pause(0);
            self.sfx("pause");
            env::music_level(0.0, 1.0);
            return;
        }
        // A second player can walk in at any time, or take over from nobody.
        if self.camp.pal && press[1] & btn::START != 0 {
            self.camp.pal = false;
            self.sfx("start");
            return;
        }
        if press[1] & btn::START != 0 && self.camp.heroes.len() == 1 && self.world.run.phase != Phase::Done {
            let ids = self.hero_ids();
            let taken = self.camp.heroes[0].e.fighter.clone();
            let id = ids.iter().find(|i| **i != taken).cloned().unwrap_or(taken);
            let e = Entry { fighter: id.clone(), lives: 3, meter: 50.0, ..Entry::default() };
            self.camp.heroes.push(Hero { e: e.clone(), ..Hero::default() });
            self.art.who(&self.data, &id);
            self.world.add_hero(1, &e, true);
            self.sfx("start");
        } else if press[1] & btn::START != 0 && self.camp.heroes.len() == 2 {
            self.menu = Menu::Pause(0);
            self.sfx("pause");
            return;
        }
        if !self.bots.is_empty() {
            let i = [0, 1].map(|p| self.bots.get_mut(p).map(|b| b.play(&self.world, p)).unwrap_or_default());
            self.world_tick(i);
            self.after(mode);
            return;
        }
        let mut i = [Input { held: self.held[0], pressed: press[0] }, Input { held: self.held[1], pressed: press[1] }];
        if i.iter().any(|b| b.held != 0) {
            self.pacing = None;
        }
        if self.camp.pal {
            i[1] = self.mate.play(&self.world, 1);
        }
        if let Some((run, t)) = &mut self.pacing {
            // Two taps and hold is a run.
            let (there, n) = (*t / 110 % 2 == 0, *t % 110);
            let held = if n > 96 || *run && (3..6).contains(&n) { 0 } else if there { btn::RIGHT } else { btn::LEFT };
            i[0] = Input { held, pressed: if n == 0 || *run && n == 6 { held } else { 0 } };
            *t += 1;
        }
        self.world_tick(i);
        if mode == Mode::Train {
            for a in &mut self.world.actors {
                if a.team == 0 {
                    a.hp = a.max_hp;
                    a.green = 0.0;
                    if a.meter < 100.0 {
                        a.meter = (a.meter + 0.5).min(100.0);
                    }
                }
            }
            if self.world.foes().filter(|f| f.hp > 0.0).count() == 0 && self.world.tick % 60 == 0 {
                self.dummy();
            }
        }
        self.after(mode);
    }
    fn after(&mut self, mode: Mode) {
        if self.world.run.phase == Phase::Done && mode == Mode::Story && self.wipe.is_none() {
            self.keep();
            let to = self.onward(&Go::Stage(String::new(), false));
            if to == Go::Tally {
                self.bind();
            }
            self.go(to);
        } else if self.world.run.phase == Phase::Done && mode == Mode::Lab {
            let id = self.stage_id.clone();
            self.start_stage(&id, Mode::Lab, self.clock as u32);
        }
    }

    /// Chooses the moments that make the page of this fight, and words for them.
    fn bind(&mut self) {
        let mut used = std::mem::take(&mut self.asides);
        self.night = self.album.best(4).into_iter().map(|s| (crate::leaf::aside(&self.data, &s, &mut used), s)).map(|(l, s)| (s, l)).collect();
        self.asides = used;
        self.laid = crate::leaf::spread(&self.night.iter().map(|n| &n.0).collect::<Vec<_>>(), |i, p| App::blurb(&self.ty, &self.night[i].1, p).1);
    }

    /// Runs the world for one displayed tick, at whatever speed it is owed.
    pub fn world_tick(&mut self, i: [Input; 2]) {
        self.hud.tick();
        if self.lean != [0.0; 3] {
            self.listen();
        }
        if self.insets.tick() {
            self.sfx("stamp");
        }
        self.album.step();
        if let Some(l) = self.hud.last {
            // Two strips land, then the street comes back with a bang.
            if l.t == 5.0 || l.t == 10.0 {
                self.sfx("stamp");
            } else if l.t == l.long() {
                self.sfx("hit_super");
                self.fx.shake = self.fx.shake.max(9.0 * self.opts.shake as f32 / 10.0);
            }
        }
        if self.hold > 0.0 {
            self.hold -= 1.0;
            // Once the last blow is in print nobody nods in their portrait.
            if self.hud.last.is_none_or(|l| l.t < 13.0 || l.t >= l.long()) {
                self.crew.step(&self.world, &mut self.art, &mut self.fx, true);
            }
            self.fx.step(false);
            return;
        }
        let mut rate = self.rate;
        if self.world.slow > 0 {
            self.world.slow -= 1;
            rate *= 0.34;
        }
        self.phase += rate;
        if self.step_once {
            self.phase = 1.0;
            self.step_once = false;
        }
        if self.phase < 1.0 {
            return;
        }
        self.phase -= 1.0;
        self.world.step(&i);
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
        for (n, x) in std::mem::take(&mut self.crew.treads) {
            self.snd.play(&n, 0.5, ((x - self.world.cam) / 320.0 - 1.0).clamp(-1.0, 1.0) * 0.7);
        }
        if let Some(s) = self.fx.lift.step(&self.world) {
            self.sfx(s);
            if s != "landing" {
                self.fx.shake = self.fx.shake.max(7.0);
            }
        }
        if let Some(mut b) = self.fx.bill.take() {
            for (s, k, x) in b.step(&self.world, &mut self.fx) {
                self.snd.play(s, k, clamp((x - self.world.cam) / W * 2.0 - 1.0, -0.8, 0.8));
            }
            self.fx.bill = (!b.over()).then_some(b);
        }
        self.teach();
        if let Some(s) = self.fx.dark.step(&self.world) {
            self.sfx(s);
        }
        let storm = self.world.run.def.mood.storm;
        self.fx.taken = self.world.finisher();
        if self.fx.step(storm) {
            self.snd.play("thunder", 0.7, 0.0);
        }
        self.hud.step(&self.world);
        self.insets.watch(&self.world, self.world.data.tuning.insets);
        if self.camp.long.is_none() && self.dlg.is_none() && matches!(self.scr, Scr::Play(Mode::Story | Mode::Lab)) {
            if let Some(id) = self.insets.newcomer(&self.world, &self.camp.met, self.world.data.tuning.insets) {
                self.camp.met.push(id);
            }
        }
        self.events();
        self.knock();
        let hot = match self.world.run.phase {
            Phase::Fight => 1.0,
            _ => 0.0,
        };
        env::music_level(self.heat.unwrap_or(hot), 0.0);
    }

    /// Blows are felt as well as seen: as long as the freeze, as hard as the
    /// blow, and harder by whoever takes it.
    fn knock(&mut self) {
        let k = self.opts.rumble as f32 / 10.0;
        for p in 0..2 {
            let Some(a) = self.world.actors.iter().find(|a| a.player == Some(p)) else { continue };
            let (was, stop) = (std::mem::replace(&mut self.felt[p], a.stop), a.stop);
            if stop <= was || k <= 0.0 {
                continue;
            }
            let took = matches!(a.st, St::Hit | St::Fly | St::Stun | St::Reel | St::Down);
            let hard = (stop as f32 / 12.0).min(1.3);
            let (s, w) = if took { (0.35 + 0.65 * hard, 0.5) } else { (0.85 * hard * hard, 0.18 + 0.45 * hard) };
            env::rumble(p, (s * k).min(1.0), (w * k).min(1.0), 34.0 + stop as f32 * if took { 22.0 } else { 12.0 });
        }
    }

    fn events(&mut self) {
        self.snd.combo = self.world.actors.iter().map(|a| a.combo).max().unwrap_or(0);
        for e in std::mem::take(&mut self.world.events) {
            if !matches!(self.scr, Scr::Perk { .. }) {
                self.album.see(&e, &self.world);
            }
            let cam = self.world.cam;
            let pan = |x: f32| ((x - cam) / 320.0 - 1.0).clamp(-1.0, 1.0) * 0.7;
            match e {
                Ev::Hit { x, y, z, dir, fx, power, dmg, team } => {
                    let k = if self.opts.flash { 1.0 } else { 0.3 };
                    self.fx.flashy = self.opts.flash;
                    self.fx.hit(&self.world, x, y, z, dir, &fx, power);
                    self.fx.white *= k;
                    if team == 1 && dmg >= 2.0 && matches!(fx.as_str(), "spark" | "bang" | "slash" | "ice" | "") {
                        self.fx.ouch(x, y, z, dir, power);
                    }
                }
                Ev::Sfx(n, x) => self.snd.play(&n, 1.0, pan(x)),
                Ev::Cry(id, what) => {
                    if let Some(a) = self.world.actors.iter().find(|a| a.id == id) {
                        let (who, x) = (self.world.kits[a.kit].id.clone(), a.x);
                        self.snd.cry(what, &who, self.world.data.tuning.voices, pan(x));
                    }
                }
                Ev::Dust { x, z, big } => self.fx.dust(x, z, big, self.world.run.def.mood.wet),
                Ev::Break { x, y, z, item } => {
                    let blast = self.world.data.items.get(&item).is_some_and(|d| d.blast > 0.0);
                    self.fx.smash(x, y, z, &item, blast);
                    if self.world.data.items.get(&item).is_some_and(|d| d.half[0] > 0.0) {
                        self.fx.scrap("shard", &item, x, y + 10.0, z, 14);
                        self.fx.scrap("hubcap", &item, x, y, z + 6.0, 1);
                        self.fx.scrap("fender", &item, x, y + 24.0, z + 4.0, 2);
                        // The last of it goes up.
                        if let Some(p) = self.world.props.iter().find(|p| p.item == item && p.hp <= 0.0) {
                            let (x, z) = (p.x + 60.0, p.z + 6.0);
                            self.fx.smash(x, 50.0, z, &item, true);
                        }
                    }
                }
                Ev::Ashore { x, .. } => {
                    self.fx.shouts.clear();
                    self.fx.shake = self.fx.shake.max(1.3 * self.opts.shake as f32);
                    for (dx, z) in [(-46.0, 6.0), (0.0, 20.0), (46.0, 6.0)] {
                        self.fx.splash(x + dx, z);
                        self.fx.scrap("plank", "crate", x + dx, 60.0, z, 5);
                        self.fx.dust(x + dx * 1.6, z, true, 0.0);
                    }
                }
                Ev::Dropped { n, x, z, got } => {
                    let call = self.world.run.def.hoists.get(n).map(|h| h.call.clone()).unwrap_or_default();
                    let at = x.clamp(self.world.cam + 150.0, self.world.cam + 490.0);
                    if got >= 2 {
                        self.fx.word(crate::render::world(at, 170.0, z), format!("{call} x{got}"), [1.0, 0.82, 0.23], 0.62, 70.0);
                    } else {
                        self.fx.shout(at, 150.0, z, "SPLATCH!", haymaker_forge::color::hex("#bfe6f5"), 1.0);
                    }
                    self.fx.shake = self.fx.shake.max(1.1 * self.opts.shake as f32);
                    for dx in [-44.0, 0.0, 44.0] {
                        self.fx.splash(x + dx, z);
                        self.fx.dust(x + dx * 1.5, z, true, 0.0);
                    }
                    self.fx.ring(x, 1.0, z, 230.0, haymaker_forge::color::hex("#dff2f0"), 20.0, true);
                    self.fx.scrap("shard", "icebox", x, 40.0, z, 12);
                }
                Ev::Tinned { x, z, out, boss } => {
                    let (say, big, edge) = if boss { ("KA-CHUNNNK!", 1.25, 230.0) } else { ("KA-CHUNK!", 1.0, 130.0) };
                    self.fx.shout(x.clamp(self.world.cam + edge, self.world.cam + 640.0 - edge), if boss { 146.0 } else { 176.0 }, z, say, haymaker_forge::color::hex("#ffd23a"), big);
                    self.fx.shake = self.fx.shake.max(0.9 * self.opts.shake as f32);
                    self.fx.scrap("shard", "tin", x + 30.0 * out, 30.0, z, 6);
                    self.fx.dust(x + 40.0 * out, z, true, 0.0);
                }
                Ev::Shake(k) => {
                    self.fx.shake = self.fx.shake.max(k * self.opts.shake as f32 / 10.0);
                    if k >= 8.0 && self.opts.rumble > 0 {
                        for p in 0..self.people().min(2) {
                            env::rumble(p, (k / 14.0).min(1.0) * self.opts.rumble as f32 / 10.0, 0.4, 60.0 + 16.0 * k);
                        }
                    }
                }
                Ev::Slow(n) => self.world.slow = self.world.slow.max(n),
                Ev::Flash(k) => self.fx.white = self.fx.white.max(if self.opts.flash { 0.75 * k } else { 0.2 }),
                Ev::Text { x, y, z, text, kind } => self.fx.pop(x, y, z, text, kind),
                Ev::Beat(what, who, by) => {
                    let kind = if what == Beat::Deflect { Kind::Eyes } else { Kind::Fell };
                    // Somebody on the way down a tower is the picture, and so is a finisher.
                    let falls = self.world.finisher() || self.world.actors.iter().any(|a| a.lost && !a.gone);
                    if !falls {
                        self.insets.see(kind, who, by, self.world.data.tuning.insets);
                    }
                }
                Ev::Tell(id) => {
                    if let Some(i) = self.world.find(id) {
                        if self.world.actors[i].boss {
                            self.insets.see(Kind::Glare, id, 0, self.world.data.tuning.insets);
                        }
                        let a = &self.world.actors[i];
                        let h = self.world.kits[a.kit].tall;
                        self.fx.glint(a.x + a.face * 6.0, a.y + h * 0.92, a.z, true);
                        self.snd.play("tell", 0.8, pan(a.x));
                    }
                }
                Ev::Swept { by, n } => {
                    // A super has its own word for it.
                    if let Some(i) = self.world.find(by).filter(|_| self.world.hush == 0) {
                        let a = &self.world.actors[i];
                        let (say, size) = match n {
                            3 => ("SWEPT!", 0.62),
                            4 => ("BROADSIDE!", 0.62),
                            _ => ("ALL HANDS!", 0.74),
                        };
                        let at = crate::render::world(a.x, a.y + 176.0, a.z);
                        self.fx.word(at, say.into(), haymaker_forge::color::hex("#ffd23a"), size, 40.0);
                    }
                }
                Ev::Overboard(_) => self.fx.shake = self.fx.shake.max(2.0),
                Ev::Sunk { x, z } => {
                    let y = -crate::peril::sinking(haymaker_core::sim::SEA / 80.0).0 * 80.0;
                    self.fx.plip(x, y, z);
                }
                Ev::Splat(x) => {
                    self.fx.shouts.clear();
                    self.fx.word(crate::render::world(x, -6.0, 60.0), "SPLAT!".into(), haymaker_forge::color::hex("#ffd23a"), 1.0, 26.0);
                }
                Ev::Warn { x, y, z } => self.fx.glint(x, y, z, false),
                Ev::Last { by, who, x, y, z, boss } => {
                    // Only a person's own blow gets the page; fire and falls do not.
                    let near = |id| self.world.find(id).map(|i| (self.world.actors[i].x - x).abs() < 130.0).unwrap_or(false);
                    if self.opts.flash && near(by) && near(who) {
                        self.hud.lasts += 1;
                        let l = crate::hud::Last { by, who, at: crate::render::world(x, y, z), boss, n: self.hud.lasts, t: 0.0 };
                        self.hold = self.hold.max(l.long());
                        self.hud.last = Some(l);
                    }
                }
                Ev::Super(id) => {
                    self.hud.cutin = 27.0;
                    self.hud.cut_id = id;
                    self.sfx("super");
                }
                Ev::Say { by, n, text, loud } => {
                    if let Some(i) = self.world.find(by) {
                        let a = &self.world.actors[i];
                        let kit = &self.world.kits[a.kit];
                        // Words land left, right and in between, never twice in one place.
                        let count = text.chars().count() < 3;
                        let (dx, dy) = [(0.0, 0.0), (74.0, 20.0), (-58.0, 34.0), (30.0, 46.0), (104.0, -10.0)][n % 5];
                        // A count is one number changing; a leap needs its own space.
                        let (dx, dy) = if count { (84.0, 26.0) } else if a.vy > 2.0 { (-190.0, 44.0) } else { (dx, dy) };
                        self.fx.shouts.retain(|s| s.text.chars().count() > 2);
                        let at = crate::render::world(a.x + a.face * (26.0 + dx), a.y.min(70.0) + kit.tall * 0.95 + 26.0 + dy * 0.8, a.z);
                        self.fx.word(at, text, crate::view::trail_color(&kit.def), 0.78 * loud, if loud > 1.4 { 24.0 } else { 20.0 });
                    }
                }
                Ev::Shot(id, s) => self.crew.angle(id, s),
                Ev::Ring { x, y, z, r } => self.fx.ring(x, y, z, r, [1.0, 0.9, 0.7], 16.0, y < 8.0),
                Ev::Burst { x, y, z, r } => {
                    if r < 4.0 {
                        self.fx.splash(x, z);
                    } else {
                        self.fx.ring(x, y.max(1.0), z, r * 1.6, [1.0, 0.85, 0.5], 15.0, false);
                    }
                }
                Ev::Bark(id, s) => {
                    self.hud.barks.retain(|b| b.0 != id);
                    self.hud.barks.push((id, s, 0.0));
                    self.snd.play("bark", 0.7, 0.0);
                }
                Ev::Scene(s) => self.scene_start(&s),
                Ev::Flag(f) => {
                    if let Some(m) = f.strip_prefix("music:") {
                        let m = if m == "boss" { self.world.run.def.boss_music.clone() } else { m.to_string() };
                        self.music(&m);
                    } else if f == "lamp" {
                        self.beam = 1.0;
                        self.fx.white = 0.9;
                        self.sfx("lamp");
                    } else if f == "brake" && self.world.run.def.brake.is_some() {
                        let (x, z) = (self.world.cam + 320.0, self.world.depth());
                        self.fx.word(crate::render::world(x - 40.0, -14.0, z), "SKREEEEEE!".into(), [1.0, 0.80, 0.24], 1.0, 46.0);
                    } else if f == "parted" {
                        let x = self.world.cam + 320.0 + self.world.run.hung.side * 130.0;
                        self.fx.word(crate::render::world(x, 170.0, 40.0), self.world.run.def.sling.as_ref().map_or(String::new(), |s| s.gone.clone()), [1.0, 0.80, 0.24], 1.0, 40.0);
                        self.fx.white = 0.35;
                    } else if f == "bore" {
                        let way = self.world.run.def.sluice.as_ref().map_or(1.0, |s| s.way());
                        let x = self.world.cam + 320.0 - way * 190.0;
                        self.fx.word(crate::render::world(x, 150.0, 40.0), "FWOOOSH!".into(), [0.86, 0.96, 0.94], 1.0, 40.0);
                    } else if f == "jolt" {
                        // Everything on the page goes on without it.
                        let way = self.world.run.def.brake.as_ref().map_or(1.0, |b| b.push.signum());
                        self.fx.stops(self.world.cam, self.world.depth(), way);
                    } else if f == "lens" {
                        self.fx.white = 0.9;
                        self.sfx("lamp");
                    } else if let Some(s) = self.fx.lift.cue(&f, &self.world) {
                        self.sfx(s);
                    } else if let Some(s) = self.fx.dark.cue(&f) {
                        self.sfx(s);
                    }
                }
                Ev::BossIntro(id) => {
                    let first = !self.hud.cards.iter().any(|c| matches!(c.kind, CardKind::Boss(_)));
                    if first && self.world.actors.iter().any(|a| a.id == id) {
                        self.hud.card(CardKind::Boss(id));
                        self.hold = 68.0;
                        self.sfx("boss");
                    }
                }
                Ev::Ko { boss } => {
                    if boss {
                        self.sfx("ko");
                    }
                }
                Ev::Go => {
                    self.hud.card(CardKind::Go);
                    self.sfx("go");
                }
                Ev::Clear => {
                    self.hud.card(CardKind::Clear);
                    self.music("");
                    env::song("clear", 0.05);
                }
                Ev::Over => {
                    if matches!(self.scr, Scr::Play(Mode::Story)) && self.camp.long.is_some() {
                        // Nobody gets a second go at a night.
                        self.keep();
                        self.go(Go::Over);
                    } else if matches!(self.scr, Scr::Play(Mode::Story)) {
                        self.scr = Scr::Continue { t: 0.0 };
                        self.t = 0.0;
                        env::music_level(0.0, 1.0);
                    } else {
                        self.world.revive(3);
                    }
                }
                Ev::Pickup(_, _) => {}
            }
        }
    }

    pub fn scene_start(&mut self, s: &str) {
        let lead = self.camp.heroes.first().map(|h| h.e.fighter.clone()).unwrap_or_else(|| self.lead());
        let story = &self.data.story;
        let lines: Vec<Line> = story
            .scenes
            .get(s)
            .into_iter()
            .flatten()
            .map(|l| {
                let mut l = l.clone();
                if l.who == "lead" {
                    l.who = lead.clone();
                    if let Some(k) = l.text.strip_prefix('@') {
                        // A newcomer borrows the words of whoever they are based on.
                        let kin = self.data.fighters.get(&lead).and_then(|f| f.base.clone()).unwrap_or_default();
                        l.text = [&lead, &kin].iter().find_map(|w| story.lead_lines.get(*w)).or(story.lead_lines.values().next()).and_then(|m| m.get(k)).cloned().unwrap_or_default();
                    }
                }
                l
            })
            .filter(|l| !l.text.is_empty())
            .collect();
        for l in &lines {
            if self.data.fighters.contains_key(&l.who) {
                self.art.who(&self.data, &l.who);
            }
        }
        if lines.is_empty() {
            self.world.paused = false;
        } else {
            self.dlg = Some(Dialog { lines, i: 0, shown: 0.0, t: 0.0 });
        }
    }

    /// While people talk the lens goes to whoever has the word, as far as they
    /// are in the street, and comes back afterwards.
    fn listen(&mut self) {
        let mut to = [0.0; 3];
        if let Some(d) = &self.dlg {
            let l = &d.lines[d.i];
            let who = self.world.actors.iter().find(|a| !a.gone && self.world.kits[a.kit].id == l.who && a.x > self.world.cam - 60.0 && a.x < self.world.cam + 700.0);
            to = self.lean;
            to[2] = 0.22;
            if let Some(a) = who {
                let mut cam = self.crew.cam(&self.world, 1.0);
                // Whoever they say it to belongs in the picture, and so do both
                // their hats.
                let hero = self.world.heroes().filter(|h| h.alive() && (h.x - a.x).abs() < 330.0).min_by(|p, q| (p.x - a.x).abs().total_cmp(&(q.x - a.x).abs()));
                let tall = |a: &Actor| self.world.kits[a.kit].tall * 1.08;
                let head = tall(a).max(hero.map_or(0.0, tall));
                let fits = 226.0 / (head * crate::render::M * cam.project(crate::render::world(a.x, 0.0, a.z))[2]);
                to[2] = (fits - 1.0).clamp(-0.18, 0.22);
                cam.zoom *= 1.0 + to[2];
                let q = cam.project(crate::render::world(a.x, 0.0, a.z));
                let (mut x, y): (f32, f32) = (if l.side == "right" { 290.0 } else { 376.0 }, 262.0);
                if let Some(h) = hero {
                    let o = cam.project(crate::render::world(h.x, 0.0, h.z))[0] - q[0];
                    x = if l.side == "right" { x.max(74.0 - o).min(420.0) } else { x.min(566.0 - o).max(220.0) };
                }
                // Never past an end of the street.
                let (lo, hi) = (320.0 / q[2] - cam.at.x, self.world.run.def.length * crate::render::M - 320.0 / q[2] - cam.at.x);
                to[0] = ((q[0] - x) / q[2]).clamp(-2.4, 2.4).min(hi).max(lo);
                to[1] = ((y - q[1]) / q[2]).clamp(-0.6, 0.6);
            }
        }
        for (v, t) in self.lean.iter_mut().zip(to) {
            *v = if (t - *v).abs() < 0.002 { t } else { *v + (t - *v) * 0.14 };
        }
    }

    fn dialog_tick(&mut self, any: u16) {
        self.listen();
        let Some(d) = &mut self.dlg else { return };
        d.t += 1.0;
        let l = &d.lines[d.i];
        let n = l.text.chars().count() as f32;
        let hit = any & (btn::HIT | btn::JUMP | btn::START) != 0;
        // A sound for every mouth that opens.
        let open = |t: f32| crate::studio::lips(&l.text, t - 6.0).is_some_and(|k| k > 0.4);
        if open(d.t) && !open(d.t - 1.0) {
            let v = self.data.fighters.get(&l.who).map(|f| f.voice).unwrap_or(0.0);
            self.snd.voice(if v > 0.0 { v } else { 1.0 });
        }
        if d.shown < n {
            d.shown += 0.75;
            if hit && d.t > 6.0 {
                d.shown = n;
            }
        } else if hit {
            d.i += 1;
            d.shown = 0.0;
            d.t = 0.0;
            self.snd.play("tick", 0.8, 0.0);
            if d.i >= d.lines.len() {
                self.dlg = None;
                self.world.paused = false;
            }
        }
        if any & btn::SUPER != 0 {
            self.dlg = None;
            self.world.paused = false;
        }
    }

    /// Carries what a stage changed back into the run.
    fn keep(&mut self) {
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

    fn tally_tick(&mut self, any: u16) {
        let Scr::Tally { done } = &mut self.scr else { return };
        let hit = any & (btn::HIT | btn::JUMP | btn::START) != 0;
        if self.t as i32 % 5 == 0 && self.t > 20.0 && self.t < 110.0 {
            self.snd.play("tick", 0.5, 0.0);
        }
        if self.t == 126.0 {
            self.snd.play("stamp", 1.0, 0.0);
        }
        if hit && self.t > 30.0 {
            if self.t < 125.0 {
                self.t = 125.0;
            } else if *done == 0.0 {
                *done = 1.0;
                let to = self.onward(&Go::Tally);
                self.sfx("start");
                self.go(to);
            }
        }
    }

    fn continue_tick(&mut self, any: u16) {
        self.fx.step(false);
        let Scr::Continue { t } = &mut self.scr else { return };
        let before = (*t / 66.0) as i32;
        *t += 1.0;
        if any & (btn::HIT | btn::JUMP) != 0 && *t > 20.0 {
            *t = (before + 1) as f32 * 66.0;
        }
        let now = (*t / 66.0) as i32;
        let (t, now2) = (*t, now);
        if any & btn::START != 0 && t > 20.0 {
            self.camp.credits += 1;
            self.world.revive(3);
            self.scr = Scr::Play(Mode::Story);
            self.sfx("start");
            return;
        }
        if now2 != before && now2 < 10 {
            self.sfx("count");
        }
        if now2 >= 10 {
            self.keep();
            self.go(Go::Over);
        }
    }
}
