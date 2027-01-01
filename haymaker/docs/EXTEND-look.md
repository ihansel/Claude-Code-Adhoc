# The look: what draws what, and how to change it

Most of a game's look is data and needs no Rust:

| You want | Write it in |
|---|---|
| Another drawing hand for the whole game: line weight, ink, blacks, paper, or no ink at all | `style.jsonc`, below |
| The colours, light, weather and sky of one street | the stage's `mood` ([DATA.md](DATA.md)) |
| Colours of people, things and scenery | `palette` of the fighter, item or piece |

## `style.jsonc`

`kit/style.jsonc` has every setting with its usual value and a word on each. A game's own `style.jsonc` says only
what it wants otherwise. In the Workshop a change shows at once.

    { "comic": false }                                        // its own colours in soft light: no blacks, no outlines
    { "line": 2.2, "ink": [0.02, 0.004, 0.03], "frame": [0, 0] } // a fat violet brush and no border
    { "values": [0, 0.2, 0.5, 0.9], "flats": [2.4, 3.4] }     // harder walls, paler people

They are written into the shaders as constants (`defines` in `render.rs`), so they cost nothing while it runs. A change
builds every program again, which takes a moment: these are not for cutscenes. What moves during play belongs in `mood`.

**To add one:** a field with a `///` comment and its usual value in `crates/core/src/data/style.rs`; the same value in
`kit/style.jsonc`; a line in `defines`; the name in the shader. Choose the usual value so that the picture stays as it is.

## One frame, in order

`view.rs` reads the world and fills a `View`: plain lists of bodies, scenery, flat shapes and lamps. `render.rs` draws a
`View` and knows nothing of the fight. Sizes and triangles are of one busy moment in the fish market at 1280×720.

| Pass (`render.rs`) | Target | Triangles | Shaders |
|---|---|---|---|
| `film`: heads for the bars and panels | shadow sheet, then a strip, 4 samples | 99 k | `body`, `ink` |
| `scene`, shadows | 2048² depth | 111 k | `body.vert`, `set.vert`, `depth.frag` |
| `scene`, mirror: only if the ground is wet | half size | 121 k | `set`, `body` |
| `bodies`: people and things | full size, 4 samples | 141 k | `body.vert`, `body.frag` |
| `bodies`, outlines: three shells each | same | 292 k | `body.vert`, `ink.frag` |
| `ground` | same | 2 | `floor` |
| `sets`: scenery near to far, then its outlines | same | 206 k | `set`, `setink` |
| `sky`: far layers, then the air | same | few | `set`, `sky.frag` |
| effects: ribbons, sparks, rain | same picture, reading depth | 106 quads | `ribbon`, `prim` |
| `finish`, glow: down four times and up three | 1/4 to 1/32 | 7 quads | `down`, `up` |
| `finish`, print | the canvas, full size | 1 quad | `grade` |
| `page`: letters, bars, panels | the canvas | 50 to 120 quads | `ui`, `leaf` |

What to know before changing any of it:

- **Near things go first** so that what they hide is never painted. Put a new solid thing where it belongs in that order.
- **Scenery is a value, not a colour.** `set.frag`, `floor.frag` and `sky.frag` write how light something is, 0 ink to 1 paper, as
  `value(t, warm)`; `grade.frag` prints that in the five inks of `mood.page`. People keep their colours.
- **Alpha says who it is**, for `grade.frag`: .97 people, 1 heroes and spot colour, .04 walls that keep quiet behind people, 0 the rest.
- The pass that costs most on a phone is whichever covers most of the page with the longest shader: `floor`, `sky` and `grade`
  touch nearly every pixel, `body` only the people.

`HM.cmd({do:'frame'})` in the browser's console counts the last frame: orders, triangles, settings and bytes sent,
allocations, and `passes` as `[width, height, orders, triangles]`. The gauge (key above Tab) shows the same.

## Adding a flat effect (a spark, a puff)

1. `Sh` in `render.rs`: a name and the next number.
2. `prim.frag`: a branch `else if (k == <number>)`. `u` is -1 to 1 across the shape; set `a` (how much) and `c` (colour); `p` is its age
   or whatever you pass, `seed` its own number.
3. Push a `Prim` into `v.fx` from `view.rs`, or from `fx.rs` if it lives for a while.

One batch draws them all, so a hundred more cost their pixels and nothing else.

Weather is such shapes: `mood.rain` says how much, `mood.fall` what. Snow, ash and embers are one function (`Fx::fall`) and three
lines of numbers (`Fall::of` in `fx.rs`): how many, how fast, how far they swing and drift, size, colours. Another kind is
another line there and its name in `data::FALLS` (`stage.rs`). Only rain wets anybody.

## Adding a sky

`sky.kit` is one of `SKIES` in `check.rs`, turned into a number in `view.rs` (`sky_kind`) and read as `uKind` in `sky.frag`. That shader
makes two pictures: `c` in full colour, which the plain look shows, and `t`, how light it is, which the ink look prints.
`night` lays `t` on in fixed dark bands; `day` takes it from `mood.sky`. A new kind should set both.

## Adding a material or a pattern

A vertex carries a material (which eight shades of its palette row) and a pattern (`pattern.glsl`).

- **Material:** for scenery a constant and a name in `sm` in `crates/forge/src/sets.rs`, with its usual colour in `sm::default`; for people and
  things `mat` in `look.rs`. Colour, shine and glow come from data (`"#8899aa 0.4 0"`). Only if light falls on it in
  another way does `set.frag` or `body.frag` need its number. A row of the palette holds 32:
  scenery has used all of them, people have seven to spare. More than that means a larger `mat::COUNT` and a wider texture (`pals` in `render.rs`).
- **Pattern** (planks, scales, cloth): a branch in `pattern.glsl` under the next number. It answers with height, shade and a second colour.
  Fade it out with `px`, metres to a pixel, or it will glitter far off.

## Something new to say about a body or a piece of scenery

Everything about one body goes over in one row, `uB` in `who.glsl`, filled by `Gfx::who`; about a piece, `uP` in `set.vert`, filled by
`Gfx::piece`. There is a spare place in both. Put it there and not in a uniform of its own: that is one call for
all of it. The two lists must match; nothing checks that but your eyes.

## Adding a pass

1. A `Target` in `Gfx`, made in `fit`, which is called when the size changes. `None` for depth if it has none.
2. A program in `Programs`: a field, a line in `new`, and its name in `all`, or it is neither warmed up before the curtain nor
   built again with another style.
3. Where it belongs in `scene` or `finish`: `target.fresh()` if it paints all of it, `begin` if not; `p.on()`, its uniforms,
   `self.quad()`. Call `resolve` before anybody reads a target with samples.
4. `mark(Part::…)` before it, so that the gauge can tell what it costs.

A lost graphics card is answered by making `Gfx` and `Art` again (`App::restored`). Anything kept on the card that is not made
in `Gfx::new`, `fit` or `Art` has to be made there too.

## Is it still the same picture?

There is no test for that in the repository. What was used for this code: a fixed stage, bot and tick in a
browser with a software renderer, the canvas saved before and after, and every pixel compared. Two things to know: wait until
`HM.cmd({do:'stale'})` is empty, or some of the cast are still being sculpted; and compare with the same stages
played before, since a stage's flickering signs depend on what was loaded earlier.
