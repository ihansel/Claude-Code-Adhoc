# Adding to the art department and the band

Everything is sculpted from [`Part`]s (`crates/forge/src/sdf.rs`): primitives inside one part melt
together, parts meet with an inked edge. Give each part of a thing its own `.group(n)`, or no line
is drawn between them. Colours are slots (`mat::METAL`, `sets::STONE`); whoever uses the thing fills them.
Lengths are metres on a body 1.82 m tall; X is forward, Y up, +Z towards the viewer.

Try things in the Workshop: it reads `data/` live. Code needs a build. Afterwards

    cargo run --profile quick -p haymaker-forge --example meshes saved   # what else did I change?
    cargo test --profile quick -p haymaker-forge                         # is it closed, finite, on its bones?

(`meshes > saved` first, before you start; `synth --example sounds` does the same for sound.)

## A garment, a hat, a hairstyle

| What | Where | Asked for by |
|---|---|---|
| Top, something over it | an arm in `tops()` / `outer()`, `body/clothes.rs` | `"top"`, `"over"` |
| Hair; beard | an arm in `hair()`; an `if` in `beard()`, `body/hair.rs` | `"hair"`, `"face"` |
| Hat; helm | an arm in `hat()`, `body/hats.rs`; in `helm()`, `body/armour.rs` | `"hat"` |
| Anything strapped on | an `if l.has(..)` in `gear()`, `body/gear.rs` | `"gear"` |

`self.cloth(slot, grow)` is the trunk grown outwards by `grow` metres: cut it to shape. `self.ch(x,y,z)`
and `self.pe(x,y,z)` are points off the chest and the pelvis that follow the build, `self.v` a size,
`self.k.arm_r` and so on the limbs. `.zone(..)` says which bones carry it (`zone::CHEST`, `zone::HIPS`,
`zone::HEAD`, `zone::ARM + side`), `.cell(..)` how fine it is meshed: 0.010 for cloth, 0.006 for small metal.
A new hat that hides the scalp also goes in the list `covered` in `hair()`.

A strap from shoulder to hip with a buckle, `"gear":["baldric"]`:

```rust
// body/gear.rs, in gear()
if l.has("baldric") {
    // A slice of the trunk, a thumb thicker than what is under it.
    let across = v3(0.05, 0.62, 0.78).norm();
    self.put(self.cloth(mat::LEATHER, 0.024).slab(self.ch(0.0, 0.0, 0.0), across, -0.026 * s, 0.026 * s).zone(zone::CHEST).group(180).cell(0.0095 * s));
    self.put(Part::new(mat::METAL).add(e(self.ch(0.135 * b.chest, 0.0, 0.0), self.v(0.014, 0.034, 0.034), 0.0)).zone(zone::CHEST).group(181).cell(0.0070 * s));
}
```

Look at it in a clip that lifts the arms (`uppercut`): the guard hides most of a chest.

What hangs and swings needs bones of its own: a `ChainSpec` in `chains()` (`body.rs`), and either a
part per chain in `hang()` or a woven sheet between chains in `cloth.rs`. The `tabard` does the second: read its
lines in both. Then add the name to the doc comment in `look.rs` and the table in `DATA.md`.

## A weapon

It lies along +X with the grip at the origin; its edge is on -Y, which is the enemy's side once it is
held up. One function in `arms.rs`, one line in `parts()` and the name in `MODELS`, both in `props.rs`.

```rust
// arms.rs
pub fn club() -> Vec<Part> {
    vec![
        Part::new(mat::WOOD).add(Prim::bone(v3(-0.10, 0.0, 0.0), v3(0.62, 0.0, 0.0), 0.020, 0.052, 0.0)).group(1),
        Part::new(mat::METAL).add(Prim::new(Shape::Cyl(0.030, 0.056, 0.006), M3::rot_z(-1.5708), v3(0.52, 0.0, 0.0), 0.0)).group(2),
        wound(-0.080, 0.080, 0.024, 3), // cord round the grip
    ]
}
// props.rs, in parts()
"club" => arms::club(),
```

```json
"club": {"name":"CLUB","model":"club","dmg":11,"reach":44,"uses":8,"react":"launch","palette":{"wood":"#7a5232","metal":"#8d97a6 .8","leather":"#4a3024"}}
```

In both hands: put the item in the fighter's `wields` and give their poses a `rod` (ANIMATION.md). A thing that shows
wear: models `club`, `club1`, `club2`, and `"wears":["club","club1","club2"]`; `worn(model)` gives the digit.

## A prop

The same, but it stands on the ground: y = 0 is the floor, the side that matters is +Z. Without `.group`s, or with
`k > 0` between primitives, it becomes one melted lump. Write it straight into `parts()` if it is short.

```rust
"stool" => {
    let mut v = vec![part(mat::WOOD).add(at(Shape::Cyl(0.022, 0.17, 0.008), 0.0, 0.46, 0.0)).group(1)];
    for i in 0..3 {
        let (s, c) = (i as f32 * 2.094 + 0.5).sin_cos();
        v.push(part(mat::WOOD).add(rod(v3(c * 0.09, 0.45, s * 0.09), v3(c * 0.17, 0.0, s * 0.17), 0.020, 0.016)).group(2 + i));
    }
    v
}
```

## A piece of scenery

A function that puts parts on a wall, and one line in `KITS` (`sets.rs`). x runs from 0 to `b.w`, the wall's face
is z = 0, the street is +z, the floor y = 0. `b.bx` is a block between two corners, `b.cy` a drum, `b.rod`, `b.ball`,
`b.tilt`, `b.sign`; each returns the part, so that `.bump` can give it bricks. Chance comes from `b.r` only: the seed is the
piece itself, so it looks the same tomorrow. Arguments are read with `p.num`, `p.str`, `p.flag`. Lettering goes in
`"words"`, which like a colour does not touch the seed.

```rust
// sets/castle.rs
/// A well with a roof over it. `dry` has no bucket.
pub(super) fn well(b: &mut B, p: &Piece) {
    let c = v(b.w * 0.5, 0.0, 0.45);
    b.cy(STONE, c + v(0.0, 0.42, 0.0), 0.42, 0.55).bump = Bump::Brick(0.34, 0.17);
    b.cy(INK, c + v(0.0, 0.845, 0.0), 0.006, 0.42);
    for s in [-1.0f32, 1.0] {
        b.rod(WOOD2, c + v(s * 0.60, 0.0, 0.0), c + v(s * 0.60, 1.75, 0.0), 0.05);
        b.tilt(WOOD, c + v(0.0, 1.92, s * 0.26), v(0.78, 0.03, 0.36), M3::rot_x(s * 0.62)).bump = Bump::Board(0.16);
    }
    b.rod(WOOD2, c + v(-0.66, 1.42, 0.0), c + v(0.66, 1.42, 0.0), 0.045);
    if !p.flag("dry") {
        b.rod(ROPE, c + v(0.0, 1.42, 0.05), c + v(0.0, 1.10, 0.05), 0.014);
        b.push(Part::new(WOOD).add(Prim::bone(c + v(0.0, 0.92, 0.05), c + v(0.0, 1.06, 0.05), 0.09, 0.11, 0.0)));
    }
}
// sets.rs, in KITS
("well", castle::well),
```

```json
{"kit":"well","x":900,"w":120,"color":"#8f8a80"}
```

For the far distance add an arm to `far()` in `scenery.rs` and the name to `distant()`; it is flat, and has to meet itself after `SPAN` metres.

## An instrument, an effect

No code. An instrument is up to four sine operators, each `[pitch ratio, level, attack, decay, sustain, release]`,
wired by `alg` as on a YM2612 (0: one stack of four, 4: two pairs, 7: four side by side). In `data/band.jsonc`:

```json
"lute": {"alg":4,"ops":[[3,0.7,0.001,0.10,0.0,0.05],[1,0.9,0.001,0.45,0.0,0.10],[1,0.3,0.001,0.06,0.0,0.05],[2,0.3,0.001,0.25,0.0,0.08]],"lp":[5200,1400,0.2],"gain":0.4,"room":0.2}
```

Ratios of whole numbers ring, others clang; the odd-numbered operators colour the even ones. `base` copies another instrument, so
`{"base":"lute","fat":7}` is a doubled lute. A song's track names it: `"tracks":{"tune":{"inst":"lute","oct":4}}`. An effect is layers of
tone and noise in `data/sounds.jsonc` (`Layer` in `sfx.rs` lists every field); a voice is `say`: syllables, sung once for every throat.
