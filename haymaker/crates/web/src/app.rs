//! The game around the fights: screens, story, saves, input.

use crate::art::*;
use crate::env;
use crate::fx::Fx;
use crate::house::{self, fill, say};
use crate::hud::*;
use crate::inset::Insets;
use crate::render::*;
use crate::screens::{ending, select, tally, title, trick};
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
    Stage(String),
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
/// How fast the world goes in slow motion. One step in three ticks, and not
/// nearly that: the picture goes through each step in equal parts and arrives.
const SLOW: f32 = 1.0 / 3.0;
/// A press this many ticks before a card lets go of the world still counts.
const LATE: f32 = 6.0;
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
    pub(crate) held: [u16; 2],
    pub(crate) was: [u16; 2],
    /// Pressed since the last tick, let go of again or not, and pressed since
    /// the world last moved: in slow motion that is every third tick.
    pub(crate) taps: [u16; 2],
    pub(crate) due: [u16; 2],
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
    pub(crate) asides: Vec<String>,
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
    pub(crate) felt: [u32; 2],
    /// Up and down the street by itself, so that somebody can watch: whether at
    /// a run, and since when. Any button ends it.
    pub pacing: Option<(bool, u32)>,
    /// Freezes the world for a card.
    pub hold: f32,
    pub beam: f32,
    beat: haymaker_core::beat::Beat,
    pub song: String,
    /// Workshop: playback rate and single steps.
    pub rate: f32,
    pub(crate) phase: f32,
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
/// A page of the story. Whoever wants to change the app as they read one holds
/// on to the data, which costs nothing, and not to a copy of the page.
pub fn page_of<'a>(g: &'a GameData, id: &str) -> Option<&'a Node> {
    g.story.nodes.iter().find(|n| n.id == id)
}
pub fn build_kits(g: &GameData) -> Result<Vec<Kit>, String> {
    g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims)).collect()
}

impl App {
    pub fn new(saved: &str) -> App {
        let files = Files::default();
        let data = Rc::new(GameData::load(&files).expect("shipped data"));
        let kits = Rc::new(build_kits(&data).expect("shipped fighters"));
        house::settle(&data.shell);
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
            taps: [0; 2],
            due: [0; 2],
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
            beat: Default::default(),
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
        if name == house::scene("select") {
            // However many heroes there are, each gets a spot and a lamp.
            let ids = self.hero_ids();
            let lamp = def.lamps.first().cloned().unwrap_or_default();
            let at = def.cast.first().cloned().unwrap_or_default();
            let x = |i| select::spot(i, ids.len());
            def.cast = ids.iter().enumerate().map(|(i, k)| Cast { who: k.clone(), x: x(i), ..at.clone() }).collect();
            def.lamps = ids.iter().enumerate().map(|(i, k)| Lamp { x: x(i), color: self.data.fighters[k].color.clone(), ..lamp.clone() }).collect();
        }
        self.scene(def);
    }
    pub(crate) fn scene(&mut self, mut def: Stage) {
        self.billed(&mut def.cast);
        self.stand(World::picture(self.data.clone(), self.kits.clone(), def));
        self.crew.calm = true;
        self.crew.step(&self.world, &mut self.art, &mut self.fx, false);
    }
    pub(crate) fn stand(&mut self, world: World) {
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

    pub fn enter(&mut self, g: Go) {
        self.arrive(g);
        self.read_ahead();
        // However long that took, nothing happened in the meantime.
        self.beat.forgive();
    }
    fn arrive(&mut self, g: Go) {
        self.t = 0.0;
        self.menu = Menu::None;
        self.rate = 1.0;
        match g {
            Go::Title => title::enter(self),
            Go::Select { two, train } => select::enter(self, two, train),
            Go::Cover(to) => crate::cover::enter(self, *to),
            Go::Node(n) => self.enter_node(&n),
            Go::Night => self.next_fight(),
            Go::Trick => trick::enter(self),
            Go::Page(i) => self.panel(i),
            Go::Stage(s) => {
                let m = self.data.stages.get(&s).map(|d| d.music.clone()).unwrap_or_default();
                self.start_stage(&s, Mode::Story, 1 + self.clock as u32);
                let d = &self.world.run.def;
                self.camp.stages += d.bonus.is_none() as u32;
                self.hud.card(CardKind::Stage(if d.bonus.is_some() { say("BONUS ROUND").into() } else { fill("STAGE {}", &[&self.camp.stages]) }, if d.bonus.is_some() { d.name.clone() } else { String::new() }, d.place.clone(), d.clock.clone()));
                let (name, brink) = (d.name.clone(), d.brink);
                if d.bonus.is_none() {
                    self.letters(&name, brink);
                }
                self.music(&m);
            }
            Go::Tally => tally::enter(self),
            Go::Over => ending::enter_over(self),
            Go::Credits => ending::enter_cast(self),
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
                self.music(house::song("select"));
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
    pub fn node(&self, id: &str) -> Option<&Node> {
        page_of(&self.data, id)
    }

    // ---- the long night --------------------------------------------------------

    /// Sets a name in the street, clear of whoever stands at the left.
    pub(crate) fn letters(&mut self, name: &str, brink: [f32; 2]) {
        let (mid, wide) = if brink[1] > brink[0] { ((brink[0] + brink[1]) * 0.5 + 30.0, brink[1] - brink[0] - 60.0) } else { (376.0, 416.0) };
        self.fx.bill = Some(crate::bill::Bill::new(name, (self.world.cam + mid) * crate::render::M, wide * crate::render::M));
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

    /// What a player holds down, and in the upper half what went down since the
    /// last time, even if it is up again: a quick tap may fall between two
    /// frames, and two frames may fall between two ticks.
    pub fn input(&mut self, p: usize, keys: u32) {
        let (p, held) = (p.min(1), keys as u16);
        self.taps[p] |= (keys >> 16) as u16 | held & !self.held[p];
        self.held[p] = held;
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
        let (n, part) = self.beat.frame(dt);
        for _ in 0..n {
            self.tick();
        }
        self.draw(self.instant(part));
    }
    /// How far the picture is from the world's last tick to its next, when
    /// `part` of a displayed tick has passed.
    pub fn instant(&self, part: f32) -> f32 {
        let slow = self.world.slow > 0 && matches!(self.scr, Scr::Play(_));
        let rate = self.rate * if slow { SLOW } else { 1.0 };
        if self.hold > 0.0 || self.menu != Menu::None || self.dlg.is_some() {
            return 1.0;
        }
        if rate >= 0.999 { part } else { clamp(self.phase + rate * part, 0.0, 1.0) }
    }

    pub fn tick(&mut self) {
        self.t += 1.0;
        self.clock += 1.0;
        let taps = std::mem::take(&mut self.taps);
        let press = [0, 1].map(|p| self.held[p] & !self.was[p] | taps[p]);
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
            self.due = [0; 2];
            self.menu_tick(any);
            return;
        }
        (self.scr.screen().tick)(self, press, any);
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
            if self.hold > LATE {
                self.due = [0; 2];
            }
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
            rate *= SLOW;
        }
        self.phase += rate;
        if self.step_once {
            self.phase = 1.0;
            self.step_once = false;
        }
        if self.phase < 0.9999 {
            return;
        }
        self.phase = (self.phase - 1.0).max(0.0);
        self.world.step(&i);
        self.due = [0; 2];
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
}
