//! What the Workshop can ask for while the game runs.

use crate::app::*;
use crate::env;
use haymaker_core::art as list;
use haymaker_core::data::*;
use haymaker_core::kit::Kit;
use haymaker_forge::bake::Sprite;
use haymaker_forge::color::Palette;
use haymaker_forge::pak::{self, Pak, Set};
use haymaker_synth::song::{perform, Band, Song};
use serde_json::{json, Value};
use std::rc::Rc;

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("")
}
fn files(v: &Value) -> Files {
    let mut f = Files::default();
    for (k, t) in v.get("files").and_then(|f| f.as_object()).into_iter().flatten() {
        match t.as_str() {
            Some(t) => f.0.insert(k.clone(), t.to_string()),
            None => f.0.remove(k),
        };
    }
    f
}

/// A still of a sprite in plain colour, for the Workshop's buttons.
fn thumb(s: &Sprite, p: &Palette, step: usize) -> Value {
    use std::fmt::Write;
    let mut o = String::new();
    let (w, h) = (s.w.div_ceil(step), s.h.div_ceil(step));
    for y in 0..h {
        for x in 0..w {
            let px = s.px[y * step * s.w + x * step];
            if px[3] == 0 {
                o.push_str("00000000");
                continue;
            }
            let (m, line) = ((px[0] & 31) as usize, px[0] >> 5);
            let n = [(px[1] as f32 - 128.0) / 127.0, (px[2] as f32 - 128.0) / 127.0];
            let nz = (1.0 - n[0] * n[0] - n[1] * n[1]).max(0.0).sqrt();
            let v = (n[0] * -0.35 + n[1] * 0.72 + nz * 0.6) * 0.5 + 0.5;
            let i = match line {
                1 | 2 if step < 3 => 0,
                _ => 1 + (v > 0.30) as usize + (v > 0.545) as usize + (v > 0.835) as usize,
            };
            let c = p.0[m * 8 + i];
            let _ = write!(o, "{:02x}{:02x}{:02x}ff", c[0], c[1], c[2]);
        }
    }
    json!({"w":w,"h":h,"ox":s.ox / step as i32,"oy":s.oy / step as i32,"px":o})
}

/// Work for a background copy of this program: songs and sprites.
pub fn job(v: &Value) -> Value {
    match text(v, "do") {
        "song" => {
            let r = || -> Result<Value, String> {
                let g = GameData::load(&files(v))?;
                let band: Band = serde_json::from_value(g.band.clone()).map_err(|e| format!("band: {e}"))?;
                let name = text(v, "name");
                let s: Song = serde_json::from_value(g.songs.get(name).cloned().ok_or(format!("no song called \"{name}\""))?).map_err(|e| format!("songs/{name}: {e}"))?;
                let t = perform(&s, &band).map_err(|e| format!("songs/{name}: {e}"))?;
                env::sound_put(0, &t.base[0], &t.base[1], 32000);
                env::sound_put(1, &t.battle[0], &t.battle[1], 32000);
                Ok(json!({"ok":true,"name":name,"back":t.back as f32 / 32000.0,"once":t.once,"title":s.title,"levels":t.levels}))
            };
            r().unwrap_or_else(|e| json!({ "err": e }))
        }
        "bake" => {
            let r = || -> Result<Value, String> {
                let g = GameData::load(&files(v))?;
                let want: Vec<&str> = v.get("keys").and_then(|k| k.as_array()).into_iter().flatten().filter_map(|k| k.as_str()).collect();
                let all = list::everything(&g)?;
                let mut n = 0;
                // Several copies of this program can share one character: each
                // draws every n-th frame.
                let num = |k: &str, d: u64| v.get(k).and_then(|x| x.as_u64()).unwrap_or(d) as usize;
                let (part, of) = (num("part", 0), num("of", 1).max(1));
                for b in all.iter().filter(|b| want.contains(&b.key.as_str())) {
                    let frames = b.jobs.iter().skip(part).step_by(of).map(|j| j.run(1)).collect();
                    env::reply(&pak::write(&[Set { key: format!("{}#{part}/{of}", b.key), stamp: b.stamp, frames }]));
                    n += 1;
                }
                Ok(json!({"ok":true,"baked":n}))
            };
            r().unwrap_or_else(|e| json!({ "err": e }))
        }
        x => json!({"err":format!("no background job called \"{x}\"")}),
    }
}

impl App {
    /// Swaps in edited data without stopping the fight.
    pub fn reload(&mut self) -> Result<Vec<String>, String> {
        let g = GameData::load(&self.files)?;
        let kits = build_kits(&g)?;
        // Which sprites no longer match their recipe?
        let mut stale = vec![];
        for b in list::everything(&g)? {
            if self.art.pak.stamp(&b.key) != Some(b.stamp) || self.art.pak.count(&b.key) != b.jobs.len() {
                stale.push(b.key.clone());
            }
        }
        // Poses may have shifted: put everyone back on the same clip by name.
        let old = self.kits.clone();
        let find = |k: &str| kits.iter().position(|x: &Kit| x.id == k);
        for a in &mut self.world.actors {
            let was = &old[a.kit];
            let Some(k) = find(&was.id) else { return Err(format!("{} is in the ring and cannot be removed now", was.id)) };
            let name = was.clips.get(a.clip).map(|c| c.name.clone()).unwrap_or_default();
            a.kit = k;
            let mv = was.move_ix.iter().find(|(_, i)| **i == a.mv).map(|(n, _)| n.clone()).unwrap_or_default();
            a.mv = kits[k].move_ix.get(&mv).copied().unwrap_or(0);
            a.clip = kits[k].clip(&name);
            a.ct = a.ct.min(kits[k].clips[a.clip].total as f32 - 1.0).max(0.0);
        }
        self.kits = Rc::new(kits);
        self.data = Rc::new(g);
        self.world.kits = self.kits.clone();
        self.world.data = Rc::new(tuned(&self.data, self.opts.level));
        self.art.repaint();
        self.snd.load(&self.data);
        Ok(stale)
    }
    /// Reloads the stage underneath the fight.
    fn relay(&mut self) {
        let Some(def) = self.world.data.stages.get(&self.stage_id).cloned() else { return };
        let was = &self.world.run.def;
        let looks = |s: &Stage| json!([s.wall, s.front, s.floor, s.far, s.mid, s.sky, s.length, s.depth]).to_string();
        let same = looks(was) == looks(&def);
        if was.props != def.props {
            let fresh = haymaker_core::World::new(self.world.data.clone(), self.kits.clone(), &self.stage_id, &[], 1);
            self.world.props = fresh.props;
            self.world.things = fresh.things;
        }
        if same {
            self.world.run.def = def;
            return;
        }
        self.set.free();
        // Old drawings pile up while you try things; start from a clean sheet.
        self.art.reset();
        let keep = std::mem::take(&mut self.world.run.def.encounters);
        self.world.run.def = Stage { encounters: if def.encounters.len() == keep.len() { def.encounters.clone() } else { keep }, ..def };
        self.set = crate::art::StageArt::load(&mut self.art, &self.world.run.def);
    }
}

pub fn run(a: &mut App, v: &Value) -> Value {
    let done = json!({"ok":true});
    match text(v, "do") {
        "files" => json!(a.files.0),
        "write" => {
            // {"files":{name:text}}: all of them take, or none do.
            let old = a.files.0.clone();
            let mut stage = false;
            for (k, t) in v.get("files").and_then(|f| f.as_object()).into_iter().flatten() {
                stage |= k.starts_with("stages/");
                match t.as_str() {
                    Some(t) => a.files.0.insert(k.clone(), t.to_string()),
                    None => a.files.0.remove(k),
                };
            }
            match a.reload() {
                Ok(stale) => {
                    if stage {
                        a.relay();
                    }
                    let missing = std::mem::take(&mut a.art.missing);
                    json!({"ok":true,"stale":stale,"missing":missing})
                }
                Err(e) => {
                    a.files.0 = old;
                    json!({ "err": e })
                }
            }
        }
        "names" => {
            let g = &a.data;
            json!({
                "fighters": a.roll().iter().map(|k| { let f = &g.fighters[k]; json!({"id":k,"name":f.name,"hero":f.hero,"boss":f.brain.boss,"tints":f.tints.keys().collect::<Vec<_>>(),"base":f.base}) }).collect::<Vec<_>>(),
                "first": g.story.nodes.iter().find(|n| n.kind == "stage").map(|n| n.stage.clone()),
                "stages": g.stages.iter().map(|(k, s)| json!({"id":k,"name":s.name})).collect::<Vec<_>>(),
                "pictures": g.scenes.keys().collect::<Vec<_>>(),
                "talks": g.story.scenes.keys().collect::<Vec<_>>(),
                "nodes": g.story.nodes.iter().map(|n| json!({"id":n.id,"kind":n.kind})).collect::<Vec<_>>(),
                "songs": g.songs.iter().map(|(k, s)| json!({"id":k,"name":s.get("title").and_then(|t| t.as_str()).unwrap_or(k)})).collect::<Vec<_>>(),
                "sounds": g.sfx.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()),
                "items": g.items.iter().map(|(k, i)| json!({"id":k,"name":i.name,"kind":i.kind})).collect::<Vec<_>>(),
                "clips": g.anims.clips.keys().collect::<Vec<_>>(),
                "kits": haymaker_forge::sets::KITS, "perks": g.perks.keys().collect::<Vec<_>>(),
            })
        }
        // The finished record, with every default filled in.
        "get" => {
            let (g, id) = (&a.data, text(v, "id"));
            let r = match text(v, "what") {
                "fighter" => g.fighters.get(id).map(|f| json!(f)),
                "stage" => g.stages.get(id).map(|f| json!(f)),
                "picture" => g.scenes.get(id).map(|f| json!(f)),
                "tuning" => Some(json!(g.tuning)),
                "items" => Some(json!(g.items)),
                "perks" => Some(json!(g.perks)),
                "story" => Some(json!(g.story)),
                "sound" => g.sfx.get(id).cloned(),
                "song" => g.songs.get(id).cloned(),
                "hit" => Some(json!(Hit::default())),
                "move" => Some(json!(Move { speed: 1.0, ..Move::default() })),
                _ => None,
            };
            r.unwrap_or_else(|| json!({"err":format!("nothing called \"{id}\"")}))
        }
        "portrait" => {
            let who = text(v, "who");
            match (a.data.fighters.get(who), a.art.pak.sprite(&format!("mini/{who}"), 0)) {
                (Some(d), Some(s)) => {
                    let mut p = d.look.palette.clone();
                    p.extend(d.tints.get(text(v, "tint")).cloned().unwrap_or_default());
                    thumb(&s, &Palette::build(|n| p.get(n).cloned()), 1)
                }
                _ => json!({"err":"not drawn yet"}),
            }
        }
        "scenery" => {
            let Ok(p) = serde_json::from_value::<Piece>(v.get("piece").cloned().unwrap_or_default()) else { return json!({"err":"not a piece"}) };
            let b = list::piece(&p);
            if a.art.pak.sprite(&b.key, 0).is_none() {
                a.art.pak.fresh.insert(b.key.clone(), b.bake(1));
            }
            let step = v.get("step").and_then(|x| x.as_u64()).unwrap_or(4) as usize;
            match a.art.pak.sprite(&b.key, 0) {
                Some(s) => thumb(&s, &Palette::set(&p), step.max(1)),
                None => json!({"err":"no such kit"}),
            }
        }
        "rehearse" => {
            let who = Some(text(v, "who").to_string()).filter(|w| !w.is_empty()).unwrap_or_else(|| a.extra());
            let ok = matches!(a.scr, Scr::Play(_)) && a.world.rehearse(text(v, "name"), &who);
            a.art.need(&format!("fighter/{who}"));
            a.hud.cutin = 0.0;
            json!({ "ok": ok })
        }
        "room" => {
            let on = |k: &str, was: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(was);
            a.world.calm = on("calm", a.world.calm);
            a.world.still = on("still", a.world.still);
            a.world.tough = on("tough", a.world.tough);
            done
        }
        "heat" => {
            a.heat = v.get("on").and_then(|x| x.as_bool()).map(|x| x as u8 as f32);
            done
        }
        "missing" => json!(std::mem::take(&mut a.art.missing)),
        "state" => {
            let w = &a.world;
            let p = w.actors.iter().find(|x| x.player == Some(0));
            json!({
                "screen": match &a.scr { Scr::Title{..}=>"title", Scr::Select{..}=>"select", Scr::Panels{..}=>"panels", Scr::Choice{..}=>"choice", Scr::Perk{..}=>"perk", Scr::Play(Mode::Lab)=>"lab", Scr::Play(Mode::Train)=>"train", Scr::Play(Mode::Demo)=>"demo", Scr::Play(_)=>"play", Scr::Tally{..}=>"tally", Scr::Continue{..}=>"continue", Scr::Over=>"over", Scr::Cast{..}=>"credits" },
                "menu": a.menu != Menu::None, "dialog": a.dlg.is_some(), "wipe": a.wipe.is_some(),
                "stage": a.stage_id, "tick": w.tick, "cam": w.cam, "foes": w.foes().count(), "song": a.song, "phase": format!("{:?}", w.run.phase),
                "hero": p.map(|p| json!({"x":p.x,"z":p.z,"y":p.y,"hp":p.hp,"green":p.green,"meter":p.meter,"combo":p.combo,"clip":a.kits[p.kit].clips[p.clip].name,"ct":p.ct,"frames":a.kits[p.kit].clips[p.clip].total,"lives":p.lives,"score":p.score})),
                "calm": w.calm, "still": w.still, "tough": w.tough, "boxes": a.boxes, "rate": a.rate, "bot": !a.bots.is_empty(),
                "move": p.filter(|p| p.st == haymaker_core::St::Attack).map(|p| a.kits[p.kit].move_ix.iter().find(|(_, i)| **i == p.mv).map(|(n, _)| n.clone())),
                "hash": w.hash().to_string(), "full": a.art.full,
            })
        }
        // {"stage":id,"heroes":[..],"at":x}
        "stage" => {
            let hs: Vec<String> = v.get("heroes").and_then(|h| h.as_array()).into_iter().flatten().filter_map(|h| h.as_str().map(|s| s.to_string())).collect();
            let hs = if hs.is_empty() { vec![a.lead()] } else { hs };
            a.camp = Camp { heroes: hs.iter().map(|h| Hero { e: haymaker_core::stage::Entry { fighter: h.clone(), lives: 9, meter: 100.0, ..Default::default() }, ..Hero::default() }).collect(), stages: 1, ..Camp::default() };
            let id = text(v, "stage").to_string();
            if !a.data.stages.contains_key(&id) {
                return json!({"err":format!("no stage called \"{id}\"")});
            }
            a.wipe = None;
            a.start_stage(&id, if v.get("train").is_some() { Mode::Train } else { Mode::Lab }, 7);
            if let Some(x) = v.get("at").and_then(|x| x.as_f64()) {
                a.world.jump(x as f32);
            }
            let m = a.world.run.def.music.clone();
            a.music(&m);
            done
        }
        "goto" => {
            let id = text(v, "node").to_string();
            if a.camp.heroes.is_empty() {
                a.camp.heroes = vec![Hero { e: haymaker_core::stage::Entry { fighter: a.lead(), lives: 3, ..Default::default() }, ..Hero::default() }];
            }
            a.wipe = None;
            a.enter(match id.as_str() {
                "title" => Go::Title,
                "select" => Go::Select { two: v.get("two").is_some(), train: false },
                "demo" => Go::Demo,
                "over" => Go::Over,
                "tally" => Go::Tally,
                "continue" => {
                    a.scr = Scr::Continue { t: 0.0 };
                    a.t = 0.0;
                    return done;
                }
                _ => Go::Node(id),
            });
            done
        }
        "scene" => {
            a.world.paused = true;
            a.scene_start(text(v, "name"));
            done
        }
        "spawn" => {
            let n = v.get("n").and_then(|n| n.as_u64()).unwrap_or(1);
            let who = text(v, "who").to_string();
            if !a.data.fighters.contains_key(&who) {
                return json!({"err":format!("nobody called \"{who}\"")});
            }
            a.art.need(&format!("fighter/{who}"));
            for i in 0..n {
                a.world.spawn(&Spawn { who: who.clone(), tint: text(v, "tint").into(), from: text(v, "from").into(), x: 420.0 + i as f32 * 30.0, z: 40.0 + (i * 27 % 80) as f32, ..Spawn::default() });
            }
            done
        }
        "clear" => {
            a.world.actors.retain(|x| x.team == 0);
            done
        }
        "rate" => {
            a.rate = v.get("rate").and_then(|x| x.as_f64()).unwrap_or(1.0) as f32;
            done
        }
        "step" => {
            a.rate = 0.0;
            a.step_once = true;
            done
        }
        "boxes" => {
            a.boxes = v.get("on").and_then(|x| x.as_bool()).unwrap_or(!a.boxes);
            done
        }
        "heal" => {
            for x in a.world.actors.iter_mut().filter(|x| x.team == 0) {
                x.hp = x.max_hp;
                x.green = 0.0;
                x.meter = 100.0;
            }
            done
        }
        "calm" => {
            a.world.calm = v.get("on").and_then(|x| x.as_bool()).unwrap_or(!a.world.calm);
            done
        }
        "sound" => {
            a.snd.play(text(v, "name"), 1.0, 0.0);
            done
        }
        "song" => {
            a.song.clear();
            a.music(text(v, "name"));
            done
        }
        "move" => {
            // Performs a named move, to see an edit at once.
            let m = text(v, "name").to_string();
            let i = a.world.actors.iter().position(|x| x.player == Some(0));
            match i {
                Some(i) if a.world.kits[a.world.actors[i].kit].def.moves.contains_key(&m) => {
                    a.world.actors[i].meter = 100.0;
                    json!({"ok":a.world.perform(i, &m)})
                }
                _ => json!({"err":"no such move"}),
            }
        }
        "frames" => {
            // The frame data of a fighter, as a table.
            let who = text(v, "who");
            let Some(k) = a.kits.iter().find(|k| k.id == who) else { return json!({"err":"nobody by that name"}) };
            let rows: Vec<Value> = k
                .def
                .moves
                .iter()
                .map(|(n, m)| {
                    let c = &k.clips[k.clip(&m.clip)];
                    let first = m.hits.iter().map(|h| h.at).min();
                    let last = m.hits.iter().map(|h| h.to.max(h.at)).max();
                    json!({"move":n,"name":m.name,"clip":m.clip,"startup":first,"active":first.zip(last).map(|(a,b)| b.saturating_sub(a)+1),"total":c.total,"damage":m.hits.iter().map(|h| h.dmg).sum::<f32>(),"hits":m.hits.len(),"health":m.cost_hp,"meter":m.cost_meter})
                })
                .collect();
            json!(rows)
        }
        "look" => {
            // Opens a set in the pak, for the sprite viewer.
            let key = text(v, "key").to_string();
            let i = v.get("i").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
            json!({"count":a.art.pak.count(&key),"i":i})
        }
        "opts" => {
            if let Ok(o) = serde_json::from_value::<Opts>(v.get("set").cloned().unwrap_or_default()) {
                a.opts = o;
                a.apply_opts();
            }
            json!(a.opts)
        }
        "warp" => {
            a.world.jump(v.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32);
            done
        }
        "bot" => {
            a.bots = v.get("skill").and_then(|s| s.as_f64()).map(|s| vec![haymaker_core::bot::Bot::new(s as f32), haymaker_core::bot::Bot::new(s as f32)]).unwrap_or_default();
            done
        }
        x => json!({"err":format!("no command called \"{x}\"")}),
    }
}

/// Freshly baked sprites coming back from the workers, a share at a time.
pub fn receive(a: &mut App, bytes: Vec<u8>) -> usize {
    let Ok(p) = Pak::open(bytes) else { return 0 };
    let mut n = 0;
    for s in p.sets() {
        let Some((key, share)) = s.key.split_once('#') else { continue };
        let Some((i, of)) = share.split_once('/').and_then(|(i, n)| Some((i.parse::<usize>().ok()?, n.parse::<usize>().ok()?))) else { continue };
        let e = a.parts.entry(key.to_string()).or_insert((s.stamp, vec![None; of]));
        if e.0 != s.stamp || e.1.len() != of {
            *e = (s.stamp, vec![None; of]);
        }
        e.1[i.min(of - 1)] = Some(s.frames);
        if e.1.iter().all(|x| x.is_some()) {
            let (stamp, parts) = a.parts.remove(key).unwrap();
            let mut its: Vec<_> = parts.into_iter().map(|p| p.unwrap().into_iter()).collect();
            let mut frames = vec![];
            'all: loop {
                for it in &mut its {
                    match it.next() {
                        Some(f) => frames.push(f),
                        None => break 'all,
                    }
                }
            }
            a.art.replace(Set { key: key.to_string(), stamp, frames });
            n += 1;
        }
    }
    n
}
