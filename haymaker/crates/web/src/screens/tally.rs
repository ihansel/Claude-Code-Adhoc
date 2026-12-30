//! After a fight: its best moments as a page of the comic, and the reckoning.

use super::*;

pub const SCREEN: Screen = Screen { name: "tally", tick, view, draw, ..BLANK };
/// Ticks between one picture landing on the page and the next.
pub const PASTE: f32 = 13.0;

pub fn enter(a: &mut App) {
    a.scr = Scr::Tally { done: 0.0 };
}
fn tick(a: &mut App, _: [u16; 2], any: u16) {
    a.world_tick([Input::default(); 2]);
    a.tally_tick(any);
}
fn view(_: &mut App, v: &mut View) {
    v.tint = [0.45; 3];
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    let Scr::Tally { done } = a.scr else { return };
    a.d_tally(done, out);
    if a.night.len() > 2 {
        bare(v);
    }
}

impl App {
    /// Chooses the moments that make the page of this fight, and words for them.
    pub(crate) fn bind(&mut self) {
        let mut used = std::mem::take(&mut self.asides);
        self.night = self.album.best(4).into_iter().map(|s| (crate::leaf::aside(&self.data, &s, &mut used), s)).map(|(l, s)| (s, l)).collect();
        self.asides = used;
        self.laid = crate::leaf::spread(&self.night.iter().map(|n| &n.0).collect::<Vec<_>>(), |i, p| App::blurb(&self.ty, &self.night[i].1, p).1);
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
    /// The lines of what is said in a panel of that page, and the size of the box.
    pub fn blurb(ty: &Type, l: &str, p: &Pane) -> (Vec<String>, [f32; 2]) {
        let lines = ty.wrap(Face::Small, l, (p.at[2] - 26.0).min(170.0));
        let bw = lines.iter().map(|l| ty.width(Face::Small, l)).fold(0.0, f32::max) + 13.0;
        let bh = lines.len() as f32 * 12.0 + 6.5;
        (lines, [bw, bh])
    }
    /// The night so far, as a page: its best moments, and what was said of them.
    /// Hands back the layer the figures go on.
    fn d_night<'a>(ty: &'a Type, night: &[(crate::leaf::Shot, String)], at: &[(Pane, crate::leaf::Laid)], t: f32, k: f32, name: &str, out: &mut Vec<Page>) -> Ui<'a> {
        let mut u = Ui::new(ty);
        u.rect(0.0, 0.0, W, H, PAPER, 1.0);
        out.push(Page::Flat(std::mem::take(&mut u.q)));
        // They land one after another, the last with the most weight.
        let land = |i: usize| ((t - 4.0 - i as f32 * PASTE) / 7.0).clamp(0.0, 1.0);
        out.push(Page::Cuts(night.iter().zip(at).enumerate().filter(|(i, _)| land(*i) > 0.0).map(|(i, ((s, _), (p, f)))| {
            (*p, s.slot, 1.0 + (1.0 - ease(land(i))) * 0.35, f.k, f.mid)
        }).collect()));
        for (i, ((_, l), (p, f))) in night.iter().zip(at).enumerate() {
            let e = ((t - 14.0 - i as f32 * PASTE) / 8.0).clamp(0.0, 1.0);
            if e <= 0.0 || l.is_empty() {
                continue;
            }
            let ((lines, [bw, bh]), [bx, by]) = (App::blurb(ty, l, p), f.words);
            caption(&mut u, bx, by - (1.0 - ease(e)) * 5.0, bw, bh, 0.0);
            for (j, l) in lines.iter().enumerate() {
                u.text(Face::Small, bx + 6.5, by + 11.6 + j as f32 * 12.0 - (1.0 - ease(e)) * 5.0, l, Al::L, ink(INK).bare());
            }
        }
        // The heading of the column beside it.
        let z = (200.0 / ty.width(Face::Head, name)).min(1.35);
        u.fill(Fin::Brush, 408.0, 13.0, 236.0 * k, 34.0, al4(INK, 1.0), al4(INK, 1.0), 0.0, 0.0);
        u.scaled(Face::Head, 418.0, 35.0, name, Al::L, WHITE.alpha(k), z);
        u
    }
    fn d_tally(&mut self, done: f32, out: &mut Vec<Page>) {
        let t = self.t;
        let k = ease((t / 18.0).min(1.0));
        let run = self.world.run.time;
        let sec = run / 60;
        let par = if self.camp.long.is_some() { 70 } else { 150 + 30 * self.camp.stages };
        // A bonus round is marked on the job, not on the fighting.
        let job = self.world.run.def.bonus.clone().map(|b| (self.world.run.won, self.world.run.clock / 60, b));
        // The mark, and what the next one up still asked for.
        let story = self.data.clone();
        let falls = self.world.run.falls;
        let grade = |a: &haymaker_core::sim::Actor| -> (String, String) {
            let (mark, next) = if let Some((won, left, b)) = &job {
                let at = |k: f32| (b.seconds * k) as u32 + 1;
                let need = |m: &str, k: f32| Some((m.to_string(), vec![fill("{} SECONDS LEFT", &[&at(k)])]));
                if !won { ("C", Some(("B".to_string(), vec![say("THE JOB DONE").to_string()]))) } else if *left >= at(0.40) { ("S", None) } else if *left >= at(0.15) { ("A", need("S", 0.40)) } else { ("B", need("A", 0.15)) }
            } else {
                let f = haymaker_core::data::Fought { taken: a.taken, bar: a.max_hp, falls: falls[a.player.unwrap_or(0).min(1)], sec, par, combo: a.best };
                let (m, n) = story.story.rank(&f);
                (match m.as_str() { "S" => "S", "A" => "A", "B" => "B", _ => "C" }, n)
            };
            // Two things are enough to be told at once.
            let next = next.map_or(String::new(), |(m, n)| {
                let what = n[..n.len().min(2)].join(say(" AND "));
                let mark = format!("{} {m}", say(if m == "B" { "A" } else { "AN" }));
                fill(if n.len() > 2 { "{} IS {}, TO BEGIN WITH." } else { "{} IS {}." }, &[&mark, &what])
            });
            (mark.to_string(), next)
        };
        let heroes: Vec<_> = self.world.actors.iter().filter(|a| a.team == 0).cloned().collect();
        let two = heroes.len() > 1;
        // A page of the fight itself, when there was enough of one.
        let comic = self.night.len() > 2;
        let r = ((t - 120.0) / 7.0).clamp(0.0, 1.0);
        let marks: Vec<_> = heroes
            .iter()
            .map(|a| {
                let w = grade(a);
                let lamps = vec![Light { at: v3((self.clock * 0.045).sin() * 1.2, 0.9, 1.0), r: 2.6, c: [2.4, 2.0, 1.3], cone: 0.0 }];
                let (w, next) = w;
                (w.clone(), self.word(&w, if comic && two { 40.0 } else if comic { 60.0 } else { 74.0 }, [(self.clock * 0.05).sin() * 0.35, 0.0], [1.0, 0.6, 0.2], lamps, 1.0 - r), next)
            })
            .collect();
        // Alone, the hero stands beside the page and has an opinion of the mark.
        let face = (!two && !heroes.is_empty() && !comic).then(|| {
            let a = &heroes[0];
            let kit = &self.kits[a.kit];
            let c = trail_color(&kit.def);
            let mood = if t < 122.0 { Mood::Calm } else { match marks[0].0.as_str() { "S" | "A" => Mood::Laugh, "B" => Mood::Calm, _ => Mood::Hurt } };
            let id = kit.id.clone();
            (self.studio.star(&mut self.art, &self.data, &self.kits, &id, &a.tint, "tally", mood, "idle", None, c, Framing::bust(1.0), 268.0, 268.0), c)
        });
        let mut u = Ui::new(&self.ty);
        let (pw, ph) = if comic { (208.0, if two { 142.0 } else { 222.0 }) } else { (if two { 292.0 } else { 372.0 }, 232.0) };
        let name = self.world.run.def.name.clone();
        if comic {
            u = App::d_night(&self.ty, &self.night, &self.laid, t, k, &name, out);
        } else {
        let nw = self.ty.width(Face::Head, &name) * 1.3 + 30.0;
        caption(&mut u, 18.0 - (1.0 - k) * (nw + 40.0), 14.0, nw, 27.0, 0.12);
        u.scaled(Face::Head, 18.0 - (1.0 - k) * (nw + 40.0) + nw * 0.5, 33.6, &name, Al::C, ink(INK).bare(), 1.3);
        }
        if let Some((pic, c)) = face {
            u.fill(Fin::Brush, -30.0, 132.0, 330.0 * k, 190.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.pic(&pic, -14.0 - (1.0 - k) * 120.0, H - 268.0, 268.0, 268.0, [1.0; 3], 1.0, [0.0; 4]);
        }
        let (dark, red) = (ink(INK).bare(), ink(BLOOD).bare());
        for (p, a) in heroes.iter().enumerate().take(2) {
            let kits = self.kits.clone();
            let kit = &kits[a.kit];
            let c = trail_color(&kit.def);
            let x = if comic { W - pw - 14.0 } else if two { 20.0 + 308.0 * p as f32 } else { W - pw - 26.0 };
            let y = if comic { if two { 56.0 + 156.0 * p as f32 } else { 92.0 } } else { 74.0 } + (1.0 - k) * 300.0;
            panel(&mut u, x, y, pw, ph, PAPER, 0.0, 0.0);
            let hw = self.ty.width(Face::Big, &kit.def.name) * 0.9 + 42.0;
            u.fill(Fin::Brush, x - 12.0, y - 12.0, hw * k, 36.0, al4(c, 1.0), al4(c, 1.0), 0.0, 0.0);
            u.scaled(Face::Big, x + 14.0, y + 15.0, &kit.def.name, Al::L, WHITE, 0.9);
            let rows: Vec<(&str, String, u32)> = match &job {
                Some((won, left, b)) => vec![
                    (say("THE JOB"), say(if *won { "DONE" } else { "NOT TODAY" }).into(), if *won { b.score } else { 0 }),
                    (say("TIME LEFT"), fill("{} S", &[left]), if *won { left * b.spare } else { 0 }),
                ],
                None => vec![
                    (say("TIME"), format!("{}:{:02}", sec / 60, sec % 60), par.saturating_sub(sec) * 40),
                    (say("KNOCKOUTS"), a.kos.to_string(), a.kos * 60),
                    (say("BEST COMBO"), a.best.to_string(), a.best * 50),
                    (say("DAMAGE TAKEN"), (a.taken as i32).to_string(), (300.0 - a.taken).max(0.0) as u32 * 10),
                    (say("LIVES LEFT"), a.lives.max(0).to_string(), a.lives.max(0) as u32 * 500),
                ],
            };
            // Two people share the column, so their figures stand closer.
            let tight = comic && two;
            let gap = if job.is_some() { 32.0 } else if tight { 13.5 } else { 20.5 };
            let mut total = 0;
            for (i, (n, v, pts)) in rows.iter().enumerate() {
                let r = ((t - 20.0 - i as f32 * 14.0) / 26.0).clamp(0.0, 1.0);
                if r <= 0.0 {
                    continue;
                }
                let yy = y + if tight { 33.0 } else { 48.0 } + i as f32 * gap;
                let side = if comic { 9.0 } else { 16.0 };
                u.rect(x + side - 2.0, yy + if tight { 3.0 } else { 5.5 }, pw - side * 2.0 + 4.0, 0.8, INK, 0.22);
                u.text(Face::Small, x + side, yy, n, Al::L, dark);
                u.scaled(Face::Head, x + pw * if comic { 0.70 } else { 0.66 }, yy + if tight { 0.6 } else { 2.0 }, v, Al::R, dark, if tight { 0.74 } else { 1.0 });
                u.text(Face::Small, x + pw - side, yy, &format!("+{}", (*pts as f32 * r) as u32), Al::R, red);
                total += (*pts as f32 * r) as u32;
            }
            // The round paid for itself as it ended.
            if job.is_some() {
                total = 0;
            }
            let foot = y + ph;
            u.text(if tight { Face::Small } else { Face::Head }, x + if comic { 9.0 } else { 16.0 }, foot - if tight { 24.0 } else { 46.0 }, say("SCORE"), Al::L, dark);
            u.scaled(Face::Big, x + if comic { 8.0 } else { 15.0 }, foot - if tight { 7.0 } else { 18.0 }, &(a.score + total).to_string(), Al::L, red, if tight { 0.62 } else { 0.9 });
            // What was missing for a better one, where the figures end.
            let k = ease(((t - 136.0) / 9.0).clamp(0.0, 1.0));
            if k > 0.0 && !marks[p].2.is_empty() {
                let side = if comic { 9.0 } else { 16.0 };
                let wrap = |z: f32| self.ty.wrap(Face::Small, &marks[p].2, (pw - side * 2.0 + if tight { -46.0 } else { 0.0 }) / z);
                // Two lines of it have the room of one and a half.
                let z = if tight { 0.86 } else { 1.0 };
                let (z, up) = if wrap(z).len() > 1 { (z * 0.86, if tight { 2.0 } else { 5.0 }) } else { (z, 0.0) };
                let y = if tight { foot - 41.0 } else { foot - if job.is_some() { 104.0 } else { 72.0 } } - up;
                for (i, l) in wrap(z).iter().take(2).enumerate() {
                    u.scaled(Face::Small, x + side - (1.0 - k) * 8.0, y + i as f32 * 11.0 * z, l, Al::L, Ink { a: k, ..red }, z);
                }
            }
            if t > 120.0 {
                let (pic, w, h) = marks[p].1;
                let z = 1.0 + (1.0 - ease(r)) * 2.0;
                if comic {
                    // Stamped across the corner of the sheet.
                    let (cx, cy) = (x + pw - if two { 30.0 } else { 40.0 }, foot - if two { 25.0 } else { 23.0 });
                    let b = if two { 28.0 } else { 46.0 };
                    u.fill(Fin::Brush, cx - b * 1.15, cy - b * 0.5, b * 2.3 * r, b, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    u.pic(&pic, cx - w * z / 2.0, cy - h * z / 2.0, w * z, h * z, [1.0; 3], r, [0.0; 4]);
                } else {
                    u.fill(Fin::Brush, x + pw - 150.0, y + 166.0, 146.0 * r, 52.0, al4(BLOOD, 1.0), al4(BLOOD, 1.0), 0.0, 0.0);
                    u.pic(&pic, x + pw - 70.0 - w * z / 2.0, y + 190.0 - h * z / 2.0, w * z, h * z, [1.0; 3], r, [0.0; 4]);
                }
            }
            if done == 0.0 && t == 125.0 {
                self.camp.heroes.get_mut(p).map(|h| h.e.score = a.score + total);
            }
        }
        if t > 140.0 && self.wipe.is_none() && (self.clock / 24.0) as i32 % 3 != 2 {
            // Beside two sheets there is no room for it but under the pictures.
            let (x, al) = if comic && two { (12.0, Al::L) } else { (W - 16.0, Al::R) };
            u.text(Face::Small, x, if comic && two { 358.0 } else if comic { 351.0 } else { 330.0 }, say("PRESS HIT TO GO ON"), al, if comic { dark } else { WHITE });
        }
        out.push(Page::Flat(u.q));
    }
}
