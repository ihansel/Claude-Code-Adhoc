# Extending a place

What a stage can do to people: hazards, which are data; devices, which are code behind one
table; and the director, who sends in the fights.

## A new hazard

Two entries and no Rust. First the kind, in `data/hazards.jsonc`:

    "lye": {"warn":30,"top":20,"beat":6,"lift":5,"push":3,"fx":"wet","sfx":"splash",
            "word":"PICKLED!","heard":["swell","steam"],"sight":"sparks","color":"#b6ff3a"}

Then one of them on a stage, in `hazards` of `stages/<id>.jsonc` (or of a twist in `night.jsonc`):

    {"kind":"lye","x":300,"z":60,"w":100,"d":50,"every":120,"on":40,"dmg":5}

It bites for the first `on` ticks out of `every`, and says so for the `warn` ticks before that.

| Of a kind | Left out | |
|---|---|---|
| `does` | `hurts` | `hurts` throws whoever it touches. `blinds` is a lamp that comes round. `carries` is a moving floor. `eats` comes down on people and makes an item of them (`makes` on the stage) |
| `way` | `stays` | `stays`; `crosses`, from the wall towards us; `sweeps`, down the page from the right while the fight is between `x` and `x + w` |
| `warn` | 44 | ticks of warning |
| `top` | 12 | how high it reaches: the bot jumps what sweeps and is lower than 40 |
| `beat` | 12 | whoever stands in it feels it every so many ticks. What moves bites as it passes |
| `thick` `quick` `until` | 10, 1, 1 | for what moves: half its depth (or width), its speed (2 is across in half of `on`), and the share of `on` after which it hurts nobody |
| `lift` `push` `stop` `fx` `sfx` | | the blow |
| `boss` `least` | 0.35, 0 | what a boss pays, times `dmg`, and at least this share of their health |
| `sent` `word` `score` | 1.6, none, 500 | what one of the gang pays who was knocked into it, the word for it, and the points |
| `heard` | none | sounds as it begins to warn and to bite |
| `shake` | 0 | as it begins to bite |
| `call` `calls` | none, 2 | shouted at the warning, as long as no more than so many have been shouted in this stage, by any kind |
| `polite` | no | waits while a boss makes an entrance |
| `dry` | no | does nothing while the sluice runs |
| `sight` `color` | `sparks` | `sparks vent breaker line jaws unseen`. `color` is for `sparks` and `line` |
| `labels` | none | for what eats: written on what comes out, `{}` being who it was |

A wrong field, an unknown kind and a sound that does not exist are refused when the game loads.
Names are looked up once, by `Stage::settle`; in a fight a hazard is an index (`Hazard::is`)
and an enum (`Hazard::does`). Ask `World::kind(h)` for its numbers and `World::peril(h)` for
what it is doing this tick.

A hazard that has to be *drawn* like nothing there is needs a word in `Sight`
(`core/src/data/hazard.rs`) and an arm in `peril::draw` (`web/src/peril.rs`). One that has to
*behave* like nothing there is needs a word in `Does` or `Way` and an arm in
`core/src/stage/hazard.rs`; if it remembers anything from tick to tick, make it a device.

## A new device

A device is a `Device` (`core/src/device.rs`): a name and a row of functions, each of which may
be left out. `core/tests/devices.rs` has a whole one, a ball on a chain, in sixty lines.

| | When it is called |
|---|---|
| `on(stage)` | always first; if it says no, nothing else is asked |
| `check(stage, data)` | when the game loads. An error stops it, with the name of the stage in front |
| `setup(w)` | before the first tick, and again if the Workshop changes the stage |
| `latch(w)` | first thing in every tick, even one held still by a super |
| `step(w)` | once a tick, after everybody has moved, been hit and been sent in, before the hazards. Not in a tick held still |
| `cue(w, name, by)` | whenever a flag is raised: by an encounter, by a move, by you with `w.raise("name")` |
| `thud(w, x, hard)` | somebody has come down on the floor |
| `leap(w, actor)` | "should somebody who stands here jump now?" The bot asks |
| `busy(w)` | "is it at it just now?" The line and the sluice do not begin while another device is |

1. **What the stage says.** A struct with `#[serde(default, deny_unknown_fields)]`, read from
   `"devices": {"ball": {...}}` with `stage.device::<Ball>("ball")`. In `check`, return its
   error; in `on`, `stage.devices.contains_key("ball")`.
2. **What it keeps.** Anything `Clone + Debug`. Put it on the shelf in `setup`:
   `w.run.shelf.put(...)`; after that `w.run.shelf.get::<Ball>()` and `get_mut`. It is copied
   with the run, so no `Rc<RefCell>`, no clock, no `HashMap` that is walked over.
3. **What it does.** To hurt somebody, take them out, `wound` them and put them back:

       let mut v = std::mem::take(&mut w.actors[i]);
       w.wound(&mut v, &hit, dmg, dir, by, 9, at);
       w.actors[i] = v;

   An actor who is out has `id` 0: skip those. Random numbers only from `w.rng`.
4. **The row.** One line in `DEVICES`. The order of the table is the order of the tick. From
   outside the engine, hand it in: `GameData::with(&files, &[BALL])`; those come last.
5. **The picture**, if it has one: a function and a line in `DEVICES` in `web/src/peril.rs`.
   Pictures fall between ticks: keep the last place as well as this one, and mix.

The engine's own devices (belts, line, ships and lights, brakes, house, sluice, hoists, ropes)
keep their state in named fields of `Run` and their data in named fields of `Stage`, because
the bot, the pictures and the tests read them by name. That is the only difference.

## How a stage runs

`World::with` lays the stage down; a world then shares it (`run.def` is an `Rc`), so a copy of a
world costs no scenery. To change a stage in play, `World::restage`, or `Rc::make_mut` for a
detail.

The director (`core/src/stage/director.rs`) goes round:

- **Roam.** The page follows the heroes, never back, as far as the next encounter's `x`. The
  fight begins there: a little sooner (`meet` in tuning) for ordinary ones, and not before
  `wait` ticks after the last. Its `start` flags go up.
- **Fight.** The page stays between `x` and `x + width`, with some `give`. The first of `waves`
  comes at once and each next when no more than `overlap` (and `crowding`) are left on their
  feet. A `before` scene waits until whoever speaks can be seen. `tie` ties the first two.
- When the last is down, `end` flags go up, then `after`, and it is Roam again, or **Clear**,
  a bow, and **Done**.

A `Spawn` comes `from` `right left drop door sea wait tin`: `core/src/stage/door.rs`, where
another way in is an arm in `spawn` and one in `entering`.

A tick, in order: everybody moves and strikes; things and fires; then the director; the devices,
down the table; lamps that are carried; the hazards; whatever is too big to walk through; the
clock of a bonus round.

| File in `core/src/stage/` | |
|---|---|
| `mod.rs` | `Run` (what a stage keeps track of), making a world, flags |
| `director.rs` | encounters and waves |
| `camera.rs` | where the page looks |
| `door.rs` | arrivals, second lives |
| `hazard.rs` | what the numbers in `hazards.jsonc` mean |
| `big.rs` | cars, and the bonus round |
| `hash.rs` | the fingerprint of a fight |
