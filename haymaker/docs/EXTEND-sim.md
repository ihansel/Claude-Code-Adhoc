# Adding to the simulation

For whoever wants a body to do something no file in `kit/` or `games/` can make it do. The three
examples have been built and played as they stand here; none of them is in the game.

## What holds everywhere

- **One tick is one tick.** `World::step` is the only thing that moves the game, sixty
  times a second. No clocks, no `HashMap` order, dice only from `self.rng`, and
  `haymaker_forge::exact::{sin, cos, tan}` instead of the ones of `f32`: those
  differ in the last bit between a PC and the browser, and a fight is another one after that.
- **Everything that matters is in `World`**, so `w.clone()` is a save. A new field of an
  `Actor` or a `Thing` counts in `World::digest` by itself; for one of `World` or `Run` the
  compiler sends you there to say whether it does.
- **Names are `Name`**: two words, `Copy`, `"like_this".into()`. Do not clone a `String` in a tick.
- **`self.lend(i, |w, a| ...)`** when somebody has to be changed together with the world.
  Until it returns an empty body with `id == 0` stands in the list: skip it.
- **The simulation draws and plays nothing.** It pushes an `Ev`, and `crates/web` makes of it what it will.
- **A number somebody may want to turn** belongs in `data/tuning.rs`, with the present value as its
  default; one that only makes sense beside its neighbours is a `const` with a line of why.

When you are done, `haymaker trace FILE` says whether the fights are still the ones they were
(write FILE with the old build first), and
`cargo test --profile quick -p haymaker-core --test engine` whether saves and replays still hold.
A new state nobody is in yet changes no fight.

## A new state: up the wall

A hero who jumps at the edge of the page runs up it, and leaves it on a jump.

1. `sim/mod.rs`, `enum St`: `WallRun`.
2. `sim/body.rs`, beside the other functions of a state:

   ```rust
   /// Up the edge of the room while the run lasts, and off it on a jump.
   fn up_the_wall(&mut self, a: &mut Actor, kit: &Kit) {
       a.ct += 1.0;
       (a.vx, a.vz) = (0.0, 0.0);
       a.y += RISE * (1.0 - a.t as f32 / CLIMB as f32);
       if a.buf[B_JUMP] > 0 || a.t >= CLIMB {
           a.buf[B_JUMP] = 0;
           self.go(a, St::Air, "jump_up");
           a.face = -a.face;
           (a.vx, a.vy) = (a.face * kit.def.stats.run, 2.0);
       }
   }
   ```

   with `const CLIMB: u32 = 22;` and `const RISE: f32 = 3.2;`. `a.t` counts the ticks in the state,
   `a.ct` is where the clip is, `a.buf[..]` a button pressed a moment ago: set it to 0 when you use it.
3. `step_actor`: `St::WallRun => self.up_the_wall(a, kit),`. At its end stands the list of states that
   may be off the floor. Put `St::WallRun` in it, or they are pulled down 5 units a tick.
4. The way in. In `leaping`, after `hero_air`:

   ```rust
   let (lo, hi) = (self.cam - self.run.past[0] + 15.0, self.cam + VIEW_W + self.run.past[1] - 15.0);
   if a.st == St::Air && a.vy > 0.0 && dx == a.face && (a.x + a.vx - lo) * (hi - a.x - a.vx) <= 0.0 {
       return self.go(a, St::WallRun, "run");
   }
   ```
5. A clip of its own goes in `anims.jsonc` ([ANIMATION.md](ANIMATION.md)). A name that is not there
   is clip 0, without a word.
6. Then ask of the others what they make of it. The compiler does not: they are `matches!` lists. `grep -rn "St::Air" crates`
   finds the nearest relation. The ones that matter are `Actor::free` and `hittable`, `strikes` in `hit.rs`
   (who can be hit, and how high up), `loose` in `crowd.rs`, `resting` in `ai.rs` (whom the gang leaves alone) and the
   shadow in `web/src/view.rs`.

## A new way to take a blow: tripped

First see whether it is not a `hit` already: `react`, `lift`, `push`, `stun`, `stop`,
`shake`, `heavy` and `otg` go a long way ([DATA.md](DATA.md)).

1. `data/moves.rs`, `enum React`: `Trip`. In a file it is `"react": "trip"`.
2. `sim/hit.rs`, `wound`, beside `React::Stun`:

   ```rust
   } else if h.react == React::Trip {
       self.go(v, St::Down, "down");
       v.vx = dir * push;
   }
   ```

`wound` is the way of every blow: `hurt` (health, meter, points, sound), `last_blow`, `stands` (armour
and poise: they may not budge), then one of `launched`, stun or `rocked`. So a reaction is only what happens to
somebody who neither stood it nor is in the air nor beaten: those are launched, whatever the hit says. If yours sends
them off their feet, add it to `launch` in `wound` and give it its part in `launched`.

## A new way to fly: something that turns after you

First see whether `gravity`, `spin`, `burns`, `blast`, `fuse`, `reels` in `items.jsonc` and `lob`,
`count` of the shot do not do it.

1. `data/item.rs`, `ItemDef`: `pub seeks: f32`, and `seeks: 0.0` in its `Default`: how sharply it turns.
2. `sim/things.rs`, `step_thing`, after it has moved and before it `meets` anybody:

   ```rust
   if live && d.seeks > 0.0 {
       let far = |v: &&Actor| (v.x - t.x).abs();
       let prey = self.actors.iter().filter(|v| v.id != 0 && v.team != t.team && v.hittable()).min_by(|p, q| far(p).total_cmp(&far(q)));
       if let Some(v) = prey {
           t.vz += clamp((v.z - t.z) * 0.1 - t.vz, -d.seeks, d.seeks);
       }
   }
   ```
3. Two lines in [DATA.md](DATA.md).

A thing goes through `step_thing`: it moves, `meets` says whom it has reached, `strike` what becomes of the two of them (a
parry sends it back, a hook holds, a barrel goes on to the next), `comes_down` what it does on the floor.
`team` is whose missile it is; `LOOSE` is nobody's, and can be picked up.

## Saving, going back, writing down

```rust
let save = w.clone();                // half a microsecond
w = save;                            // and back
assert_eq!(w.digest(), before);      // every field, 20 microseconds: for tests, not for every tick
```

Going back eight frames and playing them again takes 21 microseconds, which is what an online game
has to do when a button comes late.

`replay::Replay` is a fight on paper: `begin` makes the world, `step` moves it and writes the buttons down, `act` does
what only a menu can (a coin, a second player, another place) and writes that down too, `play` does it all again and says at which tick
it stopped being the same fight. On the bench:

    haymaker record fight.json lighthouse rook     # a bot plays it
    haymaker replay fight.json                      # the same to the bit, or from which tick on not

Anything else that changes the world between two ticks from outside has to become an `Act`, or a replay will not know of it.
