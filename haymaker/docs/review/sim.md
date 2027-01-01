# The simulation core, reviewed

Lines are those of 4f16f19, before I touched it. Numbers are from `haymaker trace` (40 fights, bots),
`haymaker bench` (31044 ticks, 8 stages) and throwaway programs, on this shared machine, profile `quick`.
Times move by 20 % and more from run to run; allocation counts and hashes do not. "Now" is edc240e, which has
wt-join merged in, so its bench numbers are partly the work of `place`.

## Wrong, by consequence

1. **The browser did not play the same fight as the bench.** FIXED in 829b04f.
   The simulation called `f32::sin/cos/tan` (ai.rs:365, ai.rs:368, hoist.rs:44, stage.rs:1087, forge clip.rs:309). Natively that
   is glibc, in wasm it is Rust's own libm. Of 100 000 arguments the last bit differed for 1252 sines, 1242 cosines and 14576
   tangents (sqrt: 0). 7 of 16 whole fights ended
   differently in wasm. Every balance figure from the bench was about a slightly different game, and a replay from a
   player would have been worthless. `forge::exact` computes them itself: 0 of 17 fights differ, and it equals glibc in all of 6 million
   arguments, so the golden trace did not move.
   OPEN: building a kit still uses platform `sin_cos`, `exp`, `atan2` (forge rig, clip, anim, math). All kits came out equal, because
   joints are rounded to i16; a fighter edited tomorrow may sit on a rounding edge. Same cure, about 20 calls. And nothing in the
   repository checks wasm against native: play a recorded file in the web build and compare the marks.

2. **A blow without an author has one: the ghost.** OPEN, needs a decision.
   `find(id)` (sim/mod.rs:449) looks for `a.id == id`. While somebody is being stepped or wounded, `mem::take` leaves a default
   actor in their place, with id 0, x 0, kit 0. Fires, blasts and hazards have `by == 0`. So in `wound` (hit.rs:837, 841) a hero hit by a fire
   is given room for the arm of a "striker" who stands at the left end of the street: thrown to the left, they get up
   to 12 units at once and about 6 a tick more than the push says; to the right, nothing. The weight of the first
   fighter in the alphabet counts too. The same `find` with `mind.target == 0` homes on z = 0.
   The cure is one condition in `find`. It is ready in `t/sim-ghost.patch`; all tests pass with it, but 10 of the 40 golden
   fights change (lighthouse, mermaid, tram, undercroft), which my brief forbids. Take it and record the golden again.

3. **There was no save.** FIXED in da65966, febe5c2, a77872f.
   `World` was not `Clone`; the whole `Stage` lived in it by value (stage.rs:20), names were `String`s in actors, things and events.
   A copy now takes 0.5 us and 10 allocations. Going back 8 frames, playing them again and saving each takes
   14 to 21 us on average. The worst single one was 49 to 153 us, and once 4 ms, which I put down to other builds on the machine but did not check. tests/engine.rs saves every 53 ticks in every stage, alone and with two,
   plays 90 ticks on, goes back and plays them again: the same digest at more than 600 places.

4. **The hash could not see most of the state.** FIXED in febe5c2.
   `hash()` (stage.rs:784) covers eight floats, a clip and an id of an actor; no state, no cooldown, no dice. Two
   worlds can be equal by it and still part later. It stays, because it is quick and every golden is written in it. `World::digest`
   goes through every field, 21 to 35 us; the list is an exhaustive pattern, so a new field in `World` or `Run` does not compile until
   somebody says whether it counts. (It did its job in the merge: `Run::shelf`.)

5. **45.8 allocations and 1.9 KB a tick**, for a game that needs none. FIXED but for 3.1 and 79 bytes.
   A sampled profile: about a third was one line, things.rs:198, which copied the `ItemDef` (palette, strings, vectors) of every thing lying
   about, every tick. Most of the rest was in stage.rs: 533 copied all waves of a fight every tick of it, 963 all hazards.
   My share brought it to 27.4; `place` took out the stage's. What it buys is not the average, 2.05 us a tick then, 1.2 to
   1.6 now, neither of which matters in 16 ms; it is that a rollback is eight ticks at once.
   OPEN: ai.rs:53 copies the whole `Tuning` for every thinking enemy (`let data = self.data.clone(); let t = &data.tuning;`), and
   the small `Vec`s in ai.rs, house.rs and `strew`.

6. **Four functions did everything.** FIXED in bd2ce20, f7b4639, edb503e.
   `step_actor` 302 lines, `wound` 297, `attacking` 284, `step_things` 186. They are 141, 59, 62 and
   gone, with one function per state, per consequence of a blow, per phase of a move. `step_actor` is still 141 because it is
   the table of states: short arms stay in it. `land` (121), `reel` (115) and `hero_ground` (108) I left: each is one
   thing told in order.

7. **`mem::take` and put back by hand.** PARTLY FIXED.
   Forget to put back, or return early between the two, and somebody has vanished. `World::lend(i, |w, a| ..)` cannot
   forget, and says in debug builds if the list was reordered meanwhile. sim/ uses it, but for `land`. OPEN: about 20 sites in ai, belts, hoist, house,
   practice, sling, sluice, tether, wreck and stage/. Mechanical, no change in behaviour. The empty place itself remains, so every
   loop still needs its `id != 0`; indices into `actors` instead of `&mut Actor` would end that, and mean rewriting
   every signature in sim/. Not worth it: `nobody_is_lost_between_ticks` guards what can go wrong.

8. **Loose fields and bare numbers.** FIXED for the ones only sim/ reads.
   `haul: (u32, u32, u64)`, `rung`, `duets`, `last_end`, `since` (sim/mod.rs:397-412) are `Ringed`, `Lately` and `Sweep`.
   How far a blow lunges, how a body flies and what fills the meter were literals in the middle of formulas; they are `lunge`,
   `flight`, `meter` and `juggle_scale` in tuning.jsonc, same values, in DATA.md. OPEN: `hush`, `super_by`, `swung`, `awe`,
   `slow`, `calm`, `still`, `tough` stay loose on `World`, because renderer, ai and belts read them: some 85 lines in others' files.
   The bank of scores (`+ 500`, `+ 8.0` in `over_the_edge`) is still bare.

9. **`charge` is a counter and a flag in one** (sim/mod.rs:479): over 900 it means "let go". Hold the button for 1000 ticks, 17 seconds,
   and the blow fires by itself. Named and written down, not changed. OPEN: a separate field; no bot holds that long, so the golden would stand.

10. **A clip that does not exist is clip 0** (kit.rs, `Kit::clip`), without a word, at run time. OPEN: `check` could gather the names the code
    uses in one table.

## Good, and to stay

- One `World`, one `step`, events out and nothing in but buttons. That is why saves and replays needed no
  rewrite, only names that copy cheaply and a stage that is shared.
- Its own `Rng`, `BTreeMap` in the data, ordered `Vec`s for the living. No order of a hash map reaches the simulation: the only `HashMap`s,
  in `Kit`, are looked up by name and never walked by it.
- A blow meets a body through tracks baked in the kit, not through the picture: rules do not depend on drawing.
- `wound` as the one door for all damage. I split what is behind it, not the door.
- The golden trace with two hashes. Every commit here went through it.
