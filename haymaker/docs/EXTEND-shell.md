# The shell, and how to add to it

The shell is everything around the simulation: time, input, screens, words,
sparks, sound, and the door the Workshop comes in by. It lives in `crates/web`.
Nothing in it can change a fight.

| where | what |
|---|---|
| `core/src/beat.rs` | when a tick is due, for any screen from 24 to 240 Hz |
| `app.rs` | the state of it all, `frame`, `tick`, and the way from one screen to the next |
| `run.rs` | the way through the story and the long night, and what is kept of a run |
| `events.rs` | what is seen, heard and felt of what a fight says has happened |
| `screens/*.rs`, `cover.rs` | a file to a screen |
| `core/src/data/shell.rs`, `house.rs` | what a game says about its screens, and the looking up of it |
| `door.rs`, `lab.rs` | the Workshop's commands: the list, and what they do |

## Without touching the code: `shell.jsonc`

A game's own, `games/<id>/shell.jsonc`, lies over the one of the kit. All of it
may be left out, and what is left out is as the engine has it. `haymaker check`
and the Workshop say what is wrong in it and where. Only a word in `words` that
the engine never says goes unnoticed: nothing happens.

**`words`** – every word on a screen, by what the engine says itself:

```jsonc
"words": {
  "PRESS START": "DRÜCK START",
  "STAGE {}": "KAPITEL {}"      // {} is filled in; there have to be as many
}
```

This also reaches the words that fly off a blow (`"WHAM!"`) and those the fight
comes up with (`"OVERBOARD!"`). The letters on the page can be any the fonts
have; the big ones on the title and the cover are modelled and know capitals.

**`title`** – the rows of the title, in order. Leave one out and it is gone.
There are `CONTINUE`, `READ YOUR COMIC`, `1 PLAYER`, `WITH A PARTNER`,
`2 PLAYERS`, `THE LONG NIGHT`, `TRAINING`, `OPTIONS` and `CREDITS`; what they
are called is a matter of `words`.

**`songs`** and **`scenes`** – which song and which picture of `scenes/` a screen
uses. Songs: `title`, `select`, `story`, `dawn`, `over`, `clear`. Scenes:
`title`, `select`, `ferry` (behind GAME OVER), `dawn` (behind the credits).

**`combos`** – `[[8, "NICE"], ...]`: from how many blows a combo is called what.

**`fx`** – what a blow or a cue looks and sounds like. The name is the `fx` of a
hit (`moves`, `items`), or a cue that a stage or a move raises:

```jsonc
"fx": {
  "honey": {                       // "fx": "honey" in a hit
    "like": "wet",                 // begins as one of the engine's; left out: only this
    "draw": [
      {"what": "burst", "c": "#ffb320", "r": 26, "grow": 14, "t": 9},
      {"what": "streaks", "c": "#ffe08a", "n": 10, "speed": 5}
    ],
    "words": ["SPLOTCH!", "GLOOP!"], "c": "#ffb320", "size": 0.7,
    "sound": "splash", "shake": 3, "kick": 0.3, "flash": 0
  },
  "gong": {"words": ["BONG!"], "size": 1.4, "sound": "lamp", "shake": 8}   // a cue
}
```

`what` is one of `crack` (a star behind them, a small one in front), `burst`,
`rays`, `ring`, `floor` (a ring on the ground), `streaks`, `light`, `page` (the
whole page in one colour; rationed, and off with FLASHES), `embers`, `dust`,
`splash`. `r` is the size in stage units and `grow` what a blow of full power
adds, `t` how many ticks it lasts, `n` how many, `speed` how fast. A name the
engine has already (`bang`, `slash`, `spark` …) is changed by writing it here;
`"like"` its own name adds to it. Shake, flash and rumble still obey the options.

## A new screen

A screen is a file in `screens/` with four functions in a `Screen` and an
`enter`. This is a whole one:

```rust
//! A note from somebody, on an empty page.
use super::*;

pub const SCREEN: Screen = Screen { name: "note", tick, draw, ..BLANK };

pub fn enter(a: &mut App, n: &Node) {
    a.picture(house::scene("dawn"));            // the street behind it
    a.scr = Scr::Note { text: n.title.clone() };
    a.music(house::song("story"));
}
fn tick(a: &mut App, _press: [u16; 2], any: u16) {
    a.live(false);                              // the picture goes on living
    if any & OK != 0 && a.t > 20.0 {            // a.t: ticks on this screen
        let to = a.node(&a.camp.node).map(|n| n.next.clone()).unwrap_or_default();
        a.go(Go::Node(to));                     // turns the page
    }
}
fn draw(a: &mut App, v: &mut View, out: &mut Vec<Page>) {
    let Scr::Note { text } = &a.scr else { return };
    let mut u = Ui::new(&a.ty);
    caption(&mut u, 120.0, 140.0, 400.0, 60.0, 0.0);
    u.text(Face::Head, W / 2.0, 176.0, text, Al::C, ink(INK).bare());
    out.push(Page::Flat(u.q));
    bare(v);                                    // the street is not drawn
}
```

Then `pub mod note;` in `screens/mod.rs` and three lines: what it remembers, in `enum Scr` (`app.rs`); which functions
are its own, in `Scr::screen` (`screens/mod.rs`); and, if the story can lead
there, `("note", note::enter)` in `KINDS`, after which a node of
`story.jsonc` with `"kind": "note"` opens it. A screen that no node leads to
gets a `Go` of its own instead.

The four functions, in the order they are called:

- `tick(app, press, any)` sixty times a second: what each player pressed since
  the last tick, and both together (`btn::*`). Never while a menu is open or the
  page is still being turned.
- `ready(app)` before a picture: prints or loads what has to be there.
- `view(app, view)` sets the lens, the light and the tint of the street.
- `draw(app, view, out)` lays pages on top, from back to front.

Pages are 640 by 360 whatever the screen is. Words go through `say("…")` or
`fill("… {}", &[&x])`, so that a game can change them. To drop a screen, take its
line out of `KINDS`, or its row off the title in `shell.jsonc`. To restyle one,
its file is the only place to look; the shared parts are `caption`, `panel`,
`gutter` and `word` in `screens/mod.rs`.

Do not clone a `Fighter`, a `Kit` or a `Node` in `draw`: they are hundreds of
allocations each. `let g = self.data.clone()` is one counter, and holds the data
while `self` is changed.

## A new effect in code

`Fx::hit` in `fx.rs` has a recipe for each name; `Fx::show` draws the ones from
data. A new kind of stroke is a name in `house::STROKES` and an arm in `show`. A
new event of the simulation is an arm in `App::events` (`events.rs`).

## A command

`HM.cmd({do: "spawn", who: "grit", n: 2})` in the page's console, or from any
script on the page; the answer comes at once. It is one JSON object in and one
out. An answer with `err` in it means nothing was done, and says why: a command
there is not, an argument it does not know, one that is missing, one of the wrong
kind, or a fighter, stage or node that does not exist. An argument that is `null`
or `""` counts as left out. After a panic every command answers
`{"err": "the game has stopped"}`.

To add one: a line in `COMMANDS` (`door.rs`), which is what checks its arguments
and what `help` prints, and an arm in `lab::run` (`lab.rs`).

`!` marks what has to be there. `flag` counts as soon as it is there at all.
`{"do":"help"}` gives this same list as JSON, `{"do":"help","name":"spawn"}` one
of them.

**The game's files**

| command | takes | what it does |
|---|---|---|
| `files` | – | every file of the game: {name: text} |
| `write` | `files:map!` | puts these files in place of the ones there are, or takes them away where the text is null; all of them take or none do. `stale`: whose bodies have to be sculpted again |
| `names` | – | what there is: fighters, stages, pictures, talks, nodes, songs, sounds, items, clips, kits, perks |
| `get` | `what:fighter&#124;stage&#124;picture&#124;tuning&#124;items&#124;perks&#124;night&#124;story&#124;sound&#124;song&#124;hit&#124;move&#124;shell!` `id:text` | one record, with every default filled in |
| `game` | – | what the game is called |
| `frames` | `who:fighter!` | the frame data of a fighter, a row to a move |
| `help` | `name:text` | this list, or one command of it |

**Where to be**

| command | takes | what it does |
|---|---|---|
| `state` | – | everything about this moment: screen, stage, hero, cast, hash |
| `stage` | `stage:stage!` `heroes:fighters` `at:number` `fight:number` `train:flag` `pal:flag` | starts a stage with these heroes, `at` units along it or at its `fight`th gang |
| `goto` | `node:node` `panel:number` `sel:number` `two:flag` `heroes:fighters` `seed:number` `n:number` `perk:perk` | opens a page of the story, or title, select, cover, demo, tally, continue, over, night; nothing is the title |
| `scene` | `name:talk!` | people talk, over the fight |
| `warp` | `x:number!` | goes on from that far along the stage |
| `opts` | `set:map` | the player's options; `set` puts these in place of all of them |

**In the ring**

| command | takes | what it does |
|---|---|---|
| `spawn` | `who:fighter!` `tint:text` `from:text` `n:number` `near:number` | `n` more of them, from left or right, or `near` the hero, that many units off |
| `drop` | `item:item!` `at:number` | a thing on the floor, `at` units in front of the hero |
| `move` | `name:text!` `who:fighter` | the hero, or the first of that name, does that move |
| `rehearse` | `name:text!` `who:fighter` | the hero does it to somebody standing where it lands |
| `inset` | `kind:eyes&#124;fell&#124;glare&#124;brink&#124;turn&#124;debut` `who:fighter` `by:fighter` | one of the small panels, now |
| `ko` | `way:crumple&#124;timber&#124;twirl&#124;sitdown&#124;splat` | one of the gang goes down for good, that way |
| `cue` | `cue:text!` | raises a cue, as a fight would |
| `feed` | – | lays the boss, or the first of the gang, under the nearest press |
| `heal` | – | the heroes are as good as new |
| `wound` | `share:number` `all:flag` | every enemy, and with `all` everybody, is down to this share of their health |
| `tire` | `share:number` | every boss has just this share of their health |
| `wear` | `who:fighter` `kin:number` `share:number` | draws somebody as this one of the gang with this much health left; nobody, to stop |
| `clear` | – | the gang is gone |
| `bot` | `skill:number` | plays by itself, 0 to 1; without a skill it stops |
| `calm` | `on:bool` | the gang does nothing |
| `room` | `calm:bool` `still:bool` `tough:bool` `pal:bool` | what kind of room it is: nobody attacks, nobody moves, nobody dies, the second hero is a partner |
| `mood` | `set:map!` | another light on this street, until it is left |

**The clock and the picture**

| command | takes | what it does |
|---|---|---|
| `rate` | `rate:number!` | how fast the world goes: 1 as it does, 0 not at all |
| `step` | – | stops, and goes on by one tick |
| `pace` | `run:bool` | the hero goes up and down the street until a button is pressed |
| `boxes` | `on:bool` | shows what hits and what is hit |
| `proofs` | `who:fighter` `all:list` | drawings for the last page of a fight, side by side; without `all` they are gone |
| `portraits` | `who:list!` | [[fighter, tint], ...]: faces over the whole canvas, eight to a row |
| `strip` | `who:fighter!` `tint:text` `clip:text!` `from:number` `step:number` `n:number` `cols:number` | a clip, frame by frame, over the canvas |
| `sheet` | `who:fighter!` `tint:text` `acts:list` | a model sheet over the canvas, with [[clip, tick], ...] |
| `wall` | `stage:stage!` | the whole wall of a stage over the canvas; `wide` is how much of it fits |
| `album` | – | the moments kept of this fight |

**Sound**

| command | takes | what it does |
|---|---|---|
| `sound` | `name:sound!` `who:fighter` | plays an effect, a cry out of that throat |
| `song` | `name:song` | plays a song; without a name there is none |
| `heat` | `on:bool` | the battle half of the song is on, or off, or up to the fight again |

**What the page itself needs**

| command | takes | what it does |
|---|---|---|
| `keys` | `names:list` `hands:number` `done:bool` | what is written on the keys, and what they are playing on |
| `unheard` | – | the effects nobody has rendered yet |
| `heard` | `name:text!` `n:number` | makes room for `n` takes of one; `first` is the number of the first |
| `stale` | `first:flag` | whose bodies have to be sculpted: `first` those on the first screen, then the `rest` |

`stage` starts at normal speed only if nobody changed it: `rate` and `step` stay
until `rate` is given again or a page is turned.

**Work for a helper.** A second copy of the engine in a worker (`worker.js`)
takes these through the same door, without a picture. All take `files`, the
edited files: `song` (`name`) renders a song, `sfx` (`names`) a handful of
effects, `model` (`id`) sculpts a body.

## The page

`HM` is all the page offers: `cmd`, `store.get/set` (`set` says whether it was
kept), `edits()/setEdits()`, `sculpt(ids)`, `audio`, `input`, and `ready`, which
is called once when the game is up. `input.poll(players)` gives two numbers for
`ex.input(player, keys)`: what is held in the lower sixteen bits, what was
pressed since the last time in the upper.
