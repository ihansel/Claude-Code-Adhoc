//! What the Workshop can ask for while the game runs.

use crate::app::*;
use crate::env;
use crate::art::{sculpt, shape_key};
use haymaker_core::data::*;
use haymaker_core::kit::Kit;
use haymaker_forge::mesh::Mesh;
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

/// Work for a background copy of this program: songs and bodies.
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
        // {"names":[...]}: renders these sound effects and hands them over.
        "sfx" => {
            let names: Vec<String> = v.get("names").and_then(|n| n.as_array()).into_iter().flatten().filter_map(|n| n.as_str()).map(String::from).collect();
            match GameData::load(&files(v)) {
                Ok(g) => json!({"ok":true,"got":crate::snd::batch(&g, &names)}),
                Err(e) => json!({ "err": e }),
            }
        }
        // {"id":fighter}: sculpts a body and sends it back whole.
        "model" => {
            let r = || -> Result<Value, String> {
                let g = GameData::load(&files(v))?;
                let id = text(v, "id");
                let f = g.fighters.get(id).ok_or(format!("nobody called \"{id}\""))?;
                let m = sculpt(f);
                let mut o = vec![72u8, id.len() as u8];
                o.extend(id.as_bytes());
                o.extend(shape_key(f).to_le_bytes());
                m.mesh.pack(&mut o);
                env::reply(&o);
                Ok(json!({"ok":true,"id":id}))
            };
            r().unwrap_or_else(|e| json!({ "err": e }))
        }
        x => json!({"err":format!("no background job called \"{x}\"")}),
    }
}

impl App {
    /// Swaps in edited data without stopping the fight.
    /// Whoever is the same as before keeps their clips, since compiling them is
    /// most of the wait, unless the `shared` poses have changed under them.
    pub fn reload(&mut self, shared: bool) -> Result<Vec<String>, String> {
        let house = crate::house::read(&self.files)?;
        let g = GameData::load(&self.files)?;
        let kept = |k: &str, f: &Fighter| self.kits.iter().find(|o| !shared && o.id == k && o.def == *f).cloned();
        let kits = g.fighters.iter().map(|(k, f)| kept(k, f).map_or_else(|| Kit::build(k, f, &g.anims), Ok)).collect::<Result<Vec<Kit>, String>>()?;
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
        crate::house::settle(house);
        self.fx.looks = crate::house::now();
        self.kits = Rc::new(kits);
        self.data = Rc::new(g);
        self.world.kits = self.kits.clone();
        self.world.data = Rc::new(tuned(&self.data, self.opts.level));
        self.art.repaint();
        self.crew.clear();
        self.crew.calm = !matches!(self.scr, Scr::Play(_));
        self.studio.clear();
        self.snd.load(&self.data);
        Ok(self.art.stale(&self.data))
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
        // Old drawings pile up while you try things; start from a clean sheet.
        self.art.reset();
        let keep = std::mem::take(&mut self.world.run.def.encounters);
        self.world.run.def = Stage { encounters: if def.encounters.len() == keep.len() { def.encounters.clone() } else { keep }, ..def };
        self.set = crate::art::StageArt::load(&mut self.art, &self.world.run.def);
    }
}

pub fn run(a: &mut App, v: &Value) -> Value {
    let done = json!({"ok":true});
    if let Err(e) = crate::door::check(a, v) {
        return json!({ "err": e });
    }
    match text(v, "do") {
        "help" => crate::door::help(text(v, "name")),
        "game" => json!({"game": a.data.story.title, "line": a.data.story.subtitle}),
        "files" => json!(a.files.0),
        "write" => {
            // {"files":{name:text}}: all of them take, or none do.
            let old = a.files.0.clone();
            let (mut stage, mut shared) = (false, false);
            for (k, t) in v.get("files").and_then(|f| f.as_object()).into_iter().flatten() {
                stage |= k.starts_with("stages/");
                shared |= k.starts_with("anims");
                match t.as_str() {
                    Some(t) => a.files.0.insert(k.clone(), t.to_string()),
                    None => a.files.0.remove(k),
                };
            }
            match a.reload(shared) {
                Ok(stale) => {
                    if stage {
                        a.relay();
                    }
                    json!({"ok":true,"stale":stale})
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
                "kits": &haymaker_forge::sets::KITS[..], "perks": g.perks.keys().collect::<Vec<_>>(),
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
                "night" => Some(json!(g.night)),
                "story" => Some(json!(g.story)),
                "sound" => g.sfx.get(id).cloned(),
                "song" => g.songs.get(id).cloned(),
                "shell" => Some(json!(*crate::house::now())),
                "hit" => Some(json!(Hit::default())),
                "move" => Some(json!(Move { speed: 1.0, ..Move::default() })),
                _ => None,
            };
            r.unwrap_or_else(|| json!({"err":format!("nothing called \"{id}\"")}))
        }
        // {"who":[[fighter,tint],...]}: faces over the whole canvas, eight to a
        // row, for the page to copy.
        "portraits" => {
            let of = |x: &Value, i: usize| x.get(i).and_then(|s| s.as_str()).unwrap_or("").to_string();
            let who: Vec<_> = v.get("who").and_then(|w| w.as_array()).into_iter().flatten().map(|x| (of(x, 0), of(x, 1))).collect();
            json!({"ok":a.stills(&who)})
        }
        // {"who","clip","from","step","n","cols"}: a clip, frame by frame.
        "strip" => {
            let num = |k: &str, d: i64| v.get(k).and_then(|x| x.as_i64()).unwrap_or(d) as i32;
            json!({"ok":a.strip(text(v, "who"), text(v, "tint"), text(v, "clip"), num("from", 0), num("step", 2), num("n", 16) as usize, num("cols", 8) as usize)})
        }
        // {"who","acts":[["cross",4],...]}: a model sheet.
        "sheet" => {
            let acts: Vec<(String, i32)> = v.get("acts").and_then(|a| a.as_array()).into_iter().flatten().map(|x| (x[0].as_str().unwrap_or("jab").to_string(), x[1].as_i64().unwrap_or(4) as i32)).collect();
            json!({"ok":a.sheet(text(v, "who"), text(v, "tint"), &acts)})
        }
        // {"stage"}: the whole wall of a stage over the canvas.
        "wall" => json!({"ok":true,"wide":a.still_wall(text(v, "stage"))}),
        // Who still has to be sculpted: those on the first screen, then the rest.
        // Sound effects nobody has rendered yet, and a place for one that somebody has.
        "unheard" => json!({"names":a.snd.waiting()}),
        "heard" => json!({"first":a.snd.heard(text(v, "name"), v.get("n").and_then(|n| n.as_u64()).unwrap_or(1) as u32)}),
        "stale" => {
            let all = a.art.stale(&a.data);
            let title: Vec<&String> = a.data.scenes.get(crate::house::scene("title")).into_iter().flat_map(|s| &s.cast).map(|c| &c.who).collect();
            let (first, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|k| title.contains(&k));
            let (mut first, mut rest) = (first, rest);
            rest.sort_by_key(|k| (!a.data.fighters[k].hero, a.data.fighters[k].order));
            if first.is_empty() {
                first = rest.drain(..rest.len().min(3)).collect();
            }
            json!({"first":first,"rest":rest})
        }
        "rehearse" => {
            let who = Some(text(v, "who").to_string()).filter(|w| !w.is_empty()).unwrap_or_else(|| a.extra());
            let ok = matches!(a.scr, Scr::Play(_)) && a.world.rehearse(text(v, "name"), &who);
            a.hud.cutin = 0.0;
            a.pacing = None;
            json!({ "ok": ok })
        }
        "room" => {
            let on = |k: &str, was: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(was);
            a.world.calm = on("calm", a.world.calm);
            a.world.still = on("still", a.world.still);
            a.world.tough = on("tough", a.world.tough);
            a.camp.pal = on("pal", a.camp.pal) && a.camp.heroes.len() > 1;
            done
        }
        "heat" => {
            a.heat = v.get("on").and_then(|x| x.as_bool()).map(|x| x as u8 as f32);
            done
        }
        // Whether a moment waits to be kept, and what the album holds.
        "album" => json!({"ready": a.album.ready(), "shots": a.album.shots.iter().map(|s| format!("{} {} {} {}", s.tick, s.kind, s.who, s.foe)).collect::<Vec<_>>()}),
        "state" => {
            let w = &a.world;
            let p = w.actors.iter().find(|x| x.player == Some(0));
            let cam = a.crew.cam(w, 1.0);
            json!({
                "screen": match &a.scr { Scr::Title{..}=>"title", Scr::Select{..}=>"select", Scr::Cover{..}=>"cover", Scr::Panels{..}=>"panels", Scr::Choice{..}=>"choice", Scr::Perk{..}=>"perk", Scr::Play(Mode::Lab)=>"lab", Scr::Play(Mode::Train)=>"train", Scr::Play(Mode::Demo)=>"demo", Scr::Play(_)=>"play", Scr::Tally{..}=>"tally", Scr::Continue{..}=>"continue", Scr::Over=>"over", Scr::Cast{..}=>"credits" },
                "menu": a.menu != Menu::None, "dialog": a.dlg.is_some(), "lean": a.world.lean(1.0), "rope": a.world.run.hung.t, "loads": a.world.run.rigs.iter().map(|r| (r.load as u8, r.t)).collect::<Vec<_>>(), "wipe": a.wipe.is_some(),
                "stage": a.stage_id, "tick": w.tick, "cam": w.cam, "foes": w.foes().count(), "haul": w.haul.1, "song": a.song, "phase": format!("{:?}", w.run.phase),
                "hero": p.map(|p| json!({"x":p.x,"z":p.z,"y":p.y,"hp":p.hp,"green":p.green,"meter":p.meter,"combo":p.combo,"clip":a.kits[p.kit].clips[p.clip].name,"ct":p.ct,"frames":a.kits[p.kit].clips[p.clip].total,"lives":p.lives,"score":p.score})),
                "calm": w.calm, "duets": w.duets, "spite": w.actors.iter().map(|a| a.spite.0).max(), "pal": a.camp.pal, "still": w.still, "tough": w.tough, "boxes": a.boxes, "rate": a.rate, "bot": !a.bots.is_empty(),
                "move": p.filter(|p| p.st == haymaker_core::St::Attack).map(|p| a.kits[p.kit].move_ix.iter().find(|(_, i)| **i == p.mv).map(|(n, _)| n.clone())),
                "cast": w.actors.iter().filter(|x| x.id != 0).map(|x| json!([a.kits[x.kit].id, x.x.round(), x.z.round(), format!("{:?}", x.st), x.hp.round(), a.kits[x.kit].clips.get(x.clip).map(|c| c.name.clone()), x.stop, cam.project(crate::render::world(x.x, x.y + a.kits[x.kit].tall * 0.75, x.z)).map(|v| v.round())])).collect::<Vec<_>>(),
                "last": a.hud.last.map(|l| l.t), "card": a.hud.cards.last().map(|c| c.t), "inset": a.insets.open(), "hid": a.hud.hid, "words": a.fx.shouts.iter().map(|s| json!([s.text, s.t])).chain(a.fx.pops.iter().filter(|p| p.kind == 1 || p.kind == 2).map(|p| json!([p.text, p.t]))).collect::<Vec<_>>(), "lost": w.actors.iter().filter(|x| x.lost && !x.gone).count(), "fight": w.run.enc,
                "hash": w.hash().to_string(), "tinned": w.things.iter().filter(|t| t.item == "tin").count(),
            })
        }
        // {"stage":id,"heroes":[..],"at":x}
        "stage" => {
            let hs: Vec<String> = v.get("heroes").and_then(|h| h.as_array()).into_iter().flatten().filter_map(|h| h.as_str().map(|s| s.to_string())).collect();
            let hs = if hs.is_empty() { vec![a.lead()] } else { hs };
            a.camp = Camp { heroes: hs.iter().map(|h| Hero { e: haymaker_core::stage::Entry { fighter: h.clone(), lives: 9, meter: 100.0, ..Default::default() }, ..Hero::default() }).collect(), stages: 1, pal: hs.len() > 1 && v.get("pal").is_some(), ..Camp::default() };
            let id = text(v, "stage").to_string();
            if !a.data.stages.contains_key(&id) {
                return json!({"err":format!("no stage called \"{id}\"")});
            }
            a.wipe = None;
            a.start_stage(&id, if v.get("train").is_some() { Mode::Train } else { Mode::Lab }, 7);
            if let Some(x) = v.get("at").and_then(|x| x.as_f64()) {
                a.world.jump(x as f32);
            }
            if let Some(n) = v.get("fight").and_then(|x| x.as_u64()) {
                a.world.skip(n as usize);
                if a.world.run.raised.iter().any(|f| f == "top") {
                    a.fx.lift.arrived();
                }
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
            a.camp.kept = false;
            a.upto = v.get("panel").and_then(|p| p.as_u64()).unwrap_or(0) as usize;
            let to = match id.as_str() {
                "title" => Go::Title,
                "select" => Go::Select { two: v.get("two").is_some(), train: false },
                "demo" => Go::Demo,
                "over" => Go::Over,
                // {"node":"cover","heroes":["rook"]}
                "cover" => {
                    let who: Vec<String> = v.get("heroes").and_then(|h| h.as_array()).into_iter().flatten().filter_map(|h| h.as_str()).filter(|h| a.data.fighters.contains_key(*h)).map(String::from).collect();
                    if !who.is_empty() {
                        a.camp.heroes = who.into_iter().map(|h| Hero { e: haymaker_core::stage::Entry { fighter: h, lives: 3, ..Default::default() }, ..Hero::default() }).collect();
                    }
                    Go::Cover(Box::new(Go::Node(a.data.story.start.clone())))
                }
                "tally" => Go::Tally,
                "continue" => {
                    a.scr = Scr::Continue { t: 0.0 };
                    a.t = 0.0;
                    return done;
                }
                // {"node":"night","seed":7,"n":3}
                "night" => {
                    let num = |k: &str| v.get(k).and_then(|p| p.as_u64());
                    a.midnight(num("seed").unwrap_or(1) as u32);
                    a.camp.long = a.camp.long.map(|(s, _)| (s, num("n").unwrap_or(0) as u32));
                    Go::Night
                }
                _ => Go::Node(id),
            };
            a.enter(to);
            // One road looked down, or one trick held up.
            if let (Scr::Choice { sel }, Some(j)) = (&mut a.scr, v.get("sel").and_then(|p| p.as_u64())) {
                *sel = j.min(2) as usize;
                a.choice_view(j.min(2) as usize);
            }
            if let Scr::Perk { picks, .. } = &mut a.scr {
                let k = text(v, "perk");
                if a.data.perks.contains_key(k) && picks.len() > 1 {
                    picks.retain(|p| p != k);
                    picks.truncate(2);
                    picks.insert(1, k.to_string());
                    let icon = a.data.perks[k].icon.clone();
                    a.art.thing(&format!("i_{icon}"));
                }
            }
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
            for i in 0..n {
                let id = a.world.spawn(&Spawn { who: who.clone(), tint: text(v, "tint").into(), from: text(v, "from").into(), x: 420.0 + i as f32 * 30.0, z: 40.0 + (i * 27 % 80) as f32, ..Spawn::default() });
                // "near": straight into the hero's face, for trying things out.
                if let (Some(d), Some(k)) = (v.get("near").and_then(|x| x.as_f64()), a.world.find(id)) {
                    let h = a.world.actors.iter().find(|x| x.player == Some(0)).map(|h| (h.x, h.z, h.face)).unwrap_or((320.0, 60.0, 1.0));
                    let x = &mut a.world.actors[k];
                    (x.x, x.z, x.y, x.face, x.st) = (h.0 + h.2 * (d as f32 + i as f32 * 26.0), h.1 + i as f32 * 3.0, 0.0, -h.2, haymaker_core::sim::St::Idle);
                }
            }
            done
        }
        // {"item":id,"at":units}: something on the floor in front of the hero.
        "drop" => {
            let it = text(v, "item").to_string();
            let Some(d) = a.data.items.get(&it) else { return json!({"err":format!("nothing called \"{it}\"")}) };
            let (x, z, face) = a.world.heroes().next().map(|h| (h.x, h.z, h.face)).unwrap_or((320.0, 60.0, 1.0));
            let (x, prop) = (x + face * v.get("at").and_then(|x| x.as_f64()).unwrap_or(40.0) as f32, d.kind == "prop");
            let hp = d.hp;
            if prop {
                let id = a.world.id();
                a.world.props.push(haymaker_core::sim::Thing { id, item: it, x, z, hp, team: 9, ..Default::default() });
            } else {
                a.world.drop_item(&it, 0, x, z);
            }
            done
        }
        // {"set":{field:value,...}}: another light on this street, until it is left.
        "mood" => {
            let m = &mut a.world.run.def.mood;
            let mut old = serde_json::to_value(&*m).unwrap_or_default();
            if let (Some(o), Some(n)) = (old.as_object_mut(), v.get("set").and_then(|s| s.as_object())) {
                o.extend(n.clone());
            }
            match serde_json::from_value(old) {
                Ok(q) => {
                    *m = q;
                    done
                }
                Err(e) => json!({"err":e.to_string()}),
            }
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
        // {"cue"}: raises a cue, as a fight would.
        "cue" => {
            if let Some(f) = v.get("cue").and_then(|x| x.as_str()) {
                a.world.raise(f);
            }
            done
        }
        // Lays the boss, or the first of the gang, under the nearest press.
        "feed" => json!({"ok": a.world.serve()}),
        // {"who","kin","share"}: draws somebody as this one of the gang with
        // this much of their health, wherever they are; nobody, to stop.
        "wear" => {
            let who = text(v, "who").to_string();
            let share = v.get("share").and_then(|x| x.as_f64()).unwrap_or(1.0) as f32;
            a.art.trial = (!who.is_empty()).then(|| (who, v.get("kin").and_then(|x| x.as_u64()).unwrap_or(0) as u8, share));
            done
        }
        // {"share"}: every enemy standing is down to that much, to see what a
        // boss does next, and with "all" the heroes as well.
        "wound" => {
            let share = v.get("share").and_then(|x| x.as_f64()).unwrap_or(0.5) as f32;
            let all = v.get("all").is_some();
            for x in a.world.actors.iter_mut().filter(|x| all || x.team != 0) {
                x.hp = x.hp.min(x.max_hp * share.clamp(0.01, 1.0));
            }
            done
        }
        // {"kind":"eyes","who":"rook","by":"grit"}: one of the small panels, now.
        "inset" => {
            let find = |n: &str| a.world.actors.iter().find(|x| x.id != 0 && a.world.kits[x.kit].id == n).map_or(0, |x| x.id);
            let (who, by) = (find(text(v, "who")), find(text(v, "by")));
            let kind = match text(v, "kind") {
                "fell" => crate::inset::Kind::Fell,
                "glare" => crate::inset::Kind::Glare,
                "brink" => crate::inset::Kind::Brink,
                "turn" => crate::inset::Kind::Turn,
                "debut" => crate::inset::Kind::Debut,
                _ => crate::inset::Kind::Eyes,
            };
            a.insets = crate::inset::Insets::new();
            json!({"ok":a.insets.see(kind, who, by, 1.0)})
        }
        // {"who":"rook","all":[{"clip":"hook","t":6}]}: drawings for the last page of
        // a fight, side by side. No `all`, and they are gone.
        "proofs" => {
            let all = match v.get("all").map(|l| serde_json::from_value(l.clone())).transpose() {
                Ok(l) => l,
                Err(e) => return json!({"err": format!("proofs: all: {e}")}),
            };
            a.hud.proofs = all.map(|l| (text(v, "who").to_string(), l));
            json!({"ok": a.hud.proofs.is_some()})
        }
        "calm" => {
            a.world.calm = v.get("on").and_then(|x| x.as_bool()).unwrap_or(!a.world.calm);
            done
        }
        "sound" => {
            let lead = a.lead();
            a.snd.hear(text(v, "name"), text(v, "who"), &lead);
            done
        }
        "song" => {
            a.song.clear();
            a.music(text(v, "name"));
            done
        }
        // {"share"}: how much of their health the bosses have left.
        "tire" => {
            let k = v.get("share").and_then(|x| x.as_f64()).unwrap_or(0.4) as f32;
            a.world.actors.iter_mut().filter(|f| f.boss && f.alive()).for_each(|f| f.hp = f.max_hp * k.clamp(0.01, 1.0));
            done
        }
        // One of the ways to go down for good, to look at.
        "ko" => {
            let way = haymaker_core::sim::ENDS.iter().position(|e| e.0 == text(v, "way")).unwrap_or(0) as u8;
            match a.world.actors.iter().position(|f| f.team == 1 && f.alive() && !f.boss) {
                Some(i) => {
                    let mut f = std::mem::take(&mut a.world.actors[i]);
                    f.hp = 0.0;
                    let away = -f.face;
                    a.world.go_down(&mut f, way, away * 2.0);
                    a.world.actors[i] = f;
                    json!({"ok":true})
                }
                None => json!({"err":"nobody to put down"}),
            }
        }
        "move" => {
            // Performs a named move, to see an edit at once.
            let m = text(v, "name").to_string();
            // The hero does it, or with "who" the first fighter of that name.
            let who = text(v, "who").to_string();
            let i = a.world.actors.iter().position(|x| if who.is_empty() { x.player == Some(0) } else { x.id != 0 && a.world.kits[x.kit].id == who });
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
        "opts" => {
            if let Some(set) = v.get("set") {
                match serde_json::from_value::<Opts>(set.clone()) {
                    Ok(o) => a.opts = o,
                    Err(e) => return json!({"err": format!("opts: {e}")}),
                }
                a.apply_opts();
            }
            json!(a.opts)
        }
        "warp" => {
            a.world.jump(v.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32);
            done
        }
        "keys" => {
            if let Some(n) = v.get("names") {
                match serde_json::from_value(n.clone()) {
                    Ok(n) => a.keys = n,
                    Err(e) => return json!({"err": format!("keys: names: {e}")}),
                }
            }
            if let Some(h) = v.get("hands").and_then(|h| h.as_u64()) {
                a.hands = h as u8;
            }
            if let (Menu::Keys(s, tab, from, _), true) = (a.menu.clone(), v.get("done").is_some_and(|x| x == true)) {
                a.menu = Menu::Keys(s, tab, from, false);
                a.sfx("stamp");
            }
            done
        }
        "pace" => {
            let run = v.get("run").is_some_and(|x| x == true);
            if a.pacing.is_none_or(|p| p.0 != run) {
                a.pacing = Some((run, 0));
            }
            done
        }
        "bot" => {
            a.bots = v.get("skill").and_then(|s| s.as_f64()).map(|s| vec![haymaker_core::bot::Bot::new(s as f32), if a.camp.pal { haymaker_core::bot::Bot::pal(s as f32) } else { haymaker_core::bot::Bot::new(s as f32) }]).unwrap_or_default();
            done
        }
        x => json!({"err":format!("no command called \"{x}\"")}),
    }
}

/// A body sculpted elsewhere.
pub fn receive(a: &mut App, b: Vec<u8>) -> usize {
    let r = || -> Option<(String, u32, Mesh)> {
        let n = *b.get(1)? as usize;
        let id = String::from_utf8(b.get(2..2 + n)?.to_vec()).ok()?;
        let key = u32::from_le_bytes(b.get(2 + n..6 + n)?.try_into().ok()?);
        Some((id, key, Mesh::unpack(&b[6 + n..])?))
    };
    let Some((id, key, m)) = r() else { return 0 };
    if !a.art.receive(&a.data, &id, key, m) {
        return 0;
    }
    a.crew.redress(&a.world, &mut a.art, &id);
    a.studio.clear();
    1
}
