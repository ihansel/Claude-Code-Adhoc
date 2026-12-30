//! What the fight says has happened, and what is seen, heard and felt of it.

use crate::app::*;
use crate::env;
use crate::hud::CardKind;
use crate::inset::Kind;
use haymaker_core::sim::*;

impl App {
    /// Blows are felt as well as seen: as long as the freeze, as hard as the
    /// blow, and harder by whoever takes it.
    pub(crate) fn knock(&mut self) {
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
    pub(crate) fn events(&mut self) {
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
                    if self.fx.looks.fx.contains_key(&f) {
                        self.fx.show(&f, self.world.cam + 320.0, 90.0, 40.0, 1.0, 1.0);
                    }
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
                    env::song(crate::house::song("clear"), 0.05);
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
        for (sound, shake) in std::mem::take(&mut self.fx.asks) {
            self.fx.shake = self.fx.shake.max(shake * self.opts.shake as f32 / 10.0);
            if !sound.is_empty() {
                self.sfx(&sound);
            }
        }
    }
}
