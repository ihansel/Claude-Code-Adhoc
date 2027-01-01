# Review: the place (stage, hazards, devices, and how they are drawn)

Line numbers are of the tree as I got it (4f16f19). Numbers are mine: `measure.sh`/`same.sh` bench and
a throwaway test, quick profile, on a box other agents were using, so counts are firm and times are ±30 %.

## What is good and should stay

- **Hazards have no state.** `peril()` works out from the tick alone where a wave is and whether it bites. So
  nothing to save, nothing to get out of step, and the bot, the bite and the picture ask the same function.
- **Take the actor out, wound them, put them back.** One idiom for "A does something to B", no borrow tricks,
  id 0 as the hole. It is used the same way everywhere.
- **Every mechanism warns, then acts, then rests**, with the ticks in data. That is why they are fair.
- **Encounters are plain data** and the director is a four-state machine you can read in one sitting.
- The golden trace. I could take all of this apart in an afternoon only because of it.

## What was wrong, worst first

1. **A hazard was a string that everybody interpreted for themselves.** FIXED (dd50071).
   stage.rs compared `h.kind` at 915, 920, 922, 932, 942, 968-991, 1007-1052; belts.rs in a dozen places
   (110-630); bot.rs:69; peril.rs:22-48; view.rs:351, 921; inset.rs:179; data/stage.rs:140-145. The numbers of
   one kind were in four `match`es, and one forgotten arm was a hazard with somebody else's blow and no error.
   Now: data/hazards.jsonc, compiled at load to an index and an enum. A new kind is zero lines of Rust
   (tests/devices.rs has two, one of which the bot jumps without being told about it).
2. **Eight mechanisms, each wired by hand into the tick, the flags, the landing, the loader and the bot.**
   FIXED (dd50071). They are rows in `device.rs::DEVICES`. The order of the table is the order of the tick.
   Function pointers and not trait objects: the table is `Copy`, and state stays in the world, where a copy finds it.
   A device from outside goes in through `GameData::with` and keeps its state on `run.shelf`.
3. **The stage was cloned to be looked at.** FIXED (dd50071). `hazards()` and `belts()` cloned the hazard list
   every tick (stage.rs:963, belts.rs:153), the director the whole encounter (533), every device its data
   (sluice:84, hoist:240, sling:65, house:106, 193, wreck:82, 144). `Run.def` is an `Rc<Stage>` now.
   Whole-game bench: 45.8 -> 21.5 allocations a tick, 1921 -> 976 bytes a tick. Time was 2.03 us before and anything
   from 1.50 to 2.23 after, on a busy box: that shows nothing, do not quote it.
   For rollback it matters more: a copy of a stage is 8.1-12.1 us, and a copy of the world no longer contains one.
4. **During a super, water, brakes, ropes and falling loads shake.** OPEN, with a patch. A held tick (`hush`)
   does not step the place, but the picture still mixes from last tick to this one, so it replays the same step
   each tick. Measured in the undercroft with the wave on its way: in each of 5 held ticks `front(0)` = -58 and
   `front(1)` = -46, that is twelve units back and forth. A super holds for up to 27 ticks (body.rs:71).
   `t/place-held.patch` mends it (`Run::part`, 49 lines with a test; golden trace unchanged with it in). I left it
   out because pictures were to stay the same. I recommend taking it.
5. **stage.rs was 1139 lines about six things.** FIXED (dd50071): stage/{mod,director,door,camera,hazard,big,hash}.rs,
   the longest 295. Nothing was rewritten on the way.
6. **What the line and the ships shout stood in the code.** FIXED (e94ebcb): fields of `tie` and `reef`, same defaults.
   RETURN TO SENDER in belts.rs is still a literal: OPEN, one field on the kind `press`.
7. **`World::jump` forgets most devices.** OPEN. It resets belts and ships, not the gate, the train, the ropes, the
   winches or the line, so jumping to a fight in the Workshop keeps a half-open sluice. Only tools and tests jump.
   Read from the code, not reproduced. One call to `fit()` once every `setup` clears its own state; that may move
   hashes of tests that jump, which is why I did not.
8. **The Workshop has its own list of kinds**, web/workshop.js:537. OPEN: a new kind works in the game but is not in
   that menu. Needs `names` in lab.rs to send `data.hazards` names, and one line of JS.
9. **`mind.side`, an f32 of the AI, doubles as "which way they came in".** OPEN, belongs to sim: a field of its own on Actor.
10. **ai.rs reads the line and the belts directly**, and the bot knows ships, spots and trawls by name. OPEN. `leap` and
    `creeps` cover "jump now"; "stay out of there" has no common question yet. I would add `shun(w, x, z) -> bool` when a
    second user turns up, not before.
11. **`run.told` is one counter for all shouted warnings**, so two kinds that call in one stage share it. OPEN; no shipped
    stage was checked for it, and changing it could change what is shown.

12. **The tower's lamp is drawn as a live patch of floor.** OPEN, one word. The old `match` in peril.rs:44-50 ended in
    `_ => shock(..)`, so `glare`, which has no arm, gets sparks at x = 320 for 46 ticks in 300, where nothing hurts
    anybody. I had taken them out without noticing; the pictures showed it, and 37fc2e7 put them back. If nobody wants
    them: `"sight":"unseen"` for `glare` in hazards.jsonc.

13. **Which neon tubes stutter depends on the order of a HashMap.** OPEN, not my file. A bulb's group is `1 + row % 4`
    (forge scenery.rs:249-251), `row` is its palette row, and `Art::reset` (web art.rs:134) gives rows back in the order
    `HashMap::retain` walks them. So after the first change of stage the same sign can buzz in one build and be steady in
    the next. Only the picture, never the fight. Read from the code; it fits what I saw, but I did not build the mend:
    sort `pal_free` at the end of `reset`, or take the group from the piece and not from the row.

## Pictures, before and after

88 pictures at the same ticks from both builds: 47 of a bot playing twelve scenes (`place_pics.sh`), 41 of gate, ship,
brake, ropes, belts, loads, wire, wave and live floor raised by hand (`place.js`). `cmp.py` compares them.
80 were identical at once. Of the other 8:
- 4 were the tower: a real change of mine, see 12. Retaken after the fix, all 4 are identical.
- 2 (cannery, lighthouse) differ only in the small portraits by the health bars. The untouched build gives both
  versions when run again.
- 1 is a single pixel, one level off; it varies between runs of one build.
- 1 is a neon bulb on the tram, 193 pixels, lit in my build and dark in the old one, every time; run by itself
  the scene is the same in both. See 13. No code of mine draws it.

## New costs

- A `World` carries the words of a line inline: 1088 -> 1256 bytes (it was 2448 before). `Rc<Tie>` would undo it.
- web/dist wasm, quick profile: 5,862,884 -> 5,942,979 bytes (+1.4 %).
