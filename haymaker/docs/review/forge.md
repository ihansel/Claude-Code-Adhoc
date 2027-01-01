# The art department and the synth, as they were at 4f16f19

Line numbers are of that commit unless marked "now". Times are CPU time of one core, quick profile, native, on the shared machine; rows of one table were measured the same way, and single figures move by about a tenth from run to run. "Fingerprint" is a hash of every vertex or sample (`examples/meshes`, `examples/sounds`).

## Good, leave it alone

- **The clip compiler** (anim.rs:75). Keys are late and arrive hard, every channel has its own spring and lead. It is why a punch reads as one. No keyframe curves editor would give this more cheaply.
- **Joining clips** (`Puppet::step`). Carries over the difference and the speed and lets both die, instead of cross-fading two clips. One pose evaluated, no feet averaged through the floor. This is what I would have asked for.
- **Feet** (`Sole`, anim.rs:278). They stay where they were put, and take a step when pose and ground have drifted apart.
- **Two hands on one shaft** (rig.rs:394): the far hand slides along the `rod`. Greatswords and spears needed nothing new.
- **Nets that keep an edge** (mesh.rs:175) and thinning that knows about ink and bones (`alike`, thin.rs:59).
- **Determinism**: chance comes from the piece itself, so a wall can be moved without changing.

## Ranked by consequence

**1. Nothing said whether a change changed anything. FIXED (d23009e).** 19 bodies, 71 things, 67 pieces, 258 sounds and no way to see one bit move except by eye. Two examples now hash all of it in 12 to 14 s each and print what differs. Everything below leans on that.

**2. Sculpting asked every primitive about every point. FIXED (b60ab52), a third off, not more.** `dist_of` (sdf.rs:460) took a list made per block and asked all of it. Now the list carries how far each one was, and one that cannot matter within the distance moved is not asked.

| | before | after |
|---|---|---|
| 19 bodies | 9 s | 6 s |
| slowest body (bosun) | 735 ms | 500 ms |
| 67 pieces of scenery | 6 s | 4 s |
| rook: net | 152 ms | 139 ms |
| rook: meshing in all | 557 ms | 325 ms |
| rook: levels of detail | 142 ms | 61 ms |
| rook: cloth | 30 ms | 24 ms |

The net itself hardly moved: about 6.5 primitives are still asked per question, because wide smooth unions really do overlap there. The gain is in shading and in thinning, which used to look at every fold again each round.
What it cost: 3 of 173 meshes (bosun, lorelei, ma) differ by 1 to 5 vertices in some 30 000. Separately, equal folds in thinning used to be ordered by an unstable sort (thin.rs:176); the tie is now decided, which moves vertex counts by under half a percent against the old build. A fight photographed afterwards looks as it did.

**3. A riff was synthesised again every time it came round. FIXED (c0a7350), three times faster.** `voice` (song.rs:297) added straight into the mix, so the same note in bar 1 and bar 40 was computed twice. It now returns the note, which is kept and added up. 15 songs: 36 s to 12 s; the longest (mermaid) 4 s to about 1 s. 247 of 258 sounds are identical to the bit; the 11 others are songs, because note lengths used to jitter by one sample from rounding far into a song. Worst of them: `climb`, difference at -77 dB.

**4. `body.rs` was 2645 lines, 977 of them one function (`head`, 1498). FIXED (a8da598).** Now 428 lines of measuring and order, and a file each for trunk, hands, clothes, gear, head, hair, hats. Same meshes to the bit.
**OPEN:** a garment is still an arm of a `match` on a string, not a row in a table. An unknown name is silently nothing or a default (now hair.rs:344, clothes.rs:106), and a hat that covers the scalp must also be entered in a list in `hair()`. A table of `(name, covers, fn)` would settle both; it means lifting some 40 hats and hairstyles out of closures they share. A day, mechanical, the fingerprints guard it.

**5. A kit's name was written twice (sets.rs:340 and 384). FIXED (a8da598)** by one table, `KITS`. **OPEN for props:** `parts()` (props.rs:30) is a match and `MODELS` a list beside it. A test fails if a listed model is missing, but not if a new one is never listed.

**6. The town's own names were baked in. FIXED (f6ed80b).** `CALDER LIGHT` (sets.rs:1113), `UNDERTOW` (412), `MARIGOLD` (1181, 1233), `CALDER CANNING CO.` (cannery.rs:150). Lettering is now the argument `words`. Old kit, hair and mark names are still accepted. `rook` (a chess piece), `hatch` (a hatch) and `lighthouse` stay: they are what they say.

**7. It could only dress one century. FIXED (835c843).** 11 new kits, two far strips, 16 new things (weapons, shields and the like), mail, tabard, breastplate, helms, greaves, cape. All looked at.

**8. No tests of the parts that fail quietly. FIXED (ee4a91e).** Nets closed before and after thinning, weights sum to 255 on bones that exist, no pose stretches a limb, keys land on their tick, loops join, a song is as long as its bars, everything finite.

**9. Songs still cost 12 s of one core. OPEN.** Per sample and voice: a `tan` and an `exp` for the filter's envelope (song.rs:381, dsp.rs:43) and a `tanh` for drive (388). Updating the cutoff every 16 samples would remove most of the first two; it changes every song slightly, so somebody has to listen. I did not do it because I cannot.

**10. Joints have no limits. OPEN.** `ik` (rig.rs:264) clamps the reach to 0.998 of the limb and bends towards a pole; nothing stops an elbow bending the wrong way if the pole is wrong. The clips we have are drawn by hand and are fine. It starts to matter with physics-driven bodies or generated motion.

**11. Everybody has two arms and two legs. OPEN.** `Skel` names them. A horse, a wolf or a rider needs a second skeleton and solver, not an option. Leave it until a game asks.

**12. Smaller, OPEN, cost not measured.** `Model::family` compares parts by printing them (`format!("{p:?}")`, model.rs:295): correct, but an equality on `Part` is what is meant. `net` allocates its index grid for the whole box (mesh.rs:195) although it only fills the skin of it. `sfx::render` builds its sine table afresh for each effect (sfx.rs:78).
