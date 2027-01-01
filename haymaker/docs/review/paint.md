# The renderer, read by somebody who pays for every vertex

Line numbers in "was" are of 4f16f19, before I touched it. Numbers are per frame at 1280×720, counted by wrapping the
WebGL2 context itself, same fixed ticks before and after, both sides with the other branches merged (2eee2cf and its
parent on wt-join). Commits: f28bbe4, 4e2cef7, 77426b8.

There is no graphics card on this machine, only SwiftShader. **I have no GPU milliseconds and claim none.** What is
said about GPU cost comes from counts, pass sizes and reading the shaders. Fragments per pass and overdraw are not
measured either: WebGL2 has no counter for them.

## What is good and should stay

- **People first, then the floor, then sets near to far, sky last** (render.rs `scene`). That is the right order for a card
  that rejects by depth, and it is why a 1000-line body.frag is affordable: it runs once per covered pixel.
- **One ink, one wash, and the page decides** (grade.frag). Scenery is written as a value, not a colour, so recolouring a
  stage is five inks in `mood.page`. It is the best idea in the renderer.
- **The binding is integers in, nothing out** (gl.rs / glue.js). No JS objects per call, one view of memory. Keep it.
- **Buffers are orphaned, MSAA is invalidated after resolve, programs link in the background** and are only asked for when
  first used. All correct before I came.
- Building a frame costs 0.3 to 0.4 ms of CPU in the browser here (median of 40). CPU was never the trouble.

## What was wrong, by consequence

1. **A lost graphics card ended the game** (main.js:190: "Reload to carry on"). Phones take the context from a page put in the
   background, so this is an ordinary event and it cost the run. FIXED 4e2cef7: the loop waits, everything on the card is
   made again, people are resculpted by the workers, the fight goes on. Tested with WEBGL_lose_context, twice in a row and
   under the live loop: no GL error, back in 3.7 and 4.0 s on this machine. Lost for good: the album's pictures (they
   were nowhere else), and walk cycles start over.
2. **Whose neon is lit was decided by a hash map** (art.rs `reset`). Scenery's lamp group is `palette row % 4`
   (forge scenery.rs:270), and rows came back in HashMap order, which differs from build to build. The bar's sign in the
   mermaid was lit in one build and dark in the next, at the same tick. FIXED f28bbe4: rows are given back sorted. The
   deeper fault is OPEN: a flicker group should be written on the piece (`"lamp": "buzz"`), not fall out of a row number.
3. **Every crate sent two whole skeletons** (render.rs:194-208, 880). 128 bones now and 128 a tick ago, 12 kB, for one matrix.
   Worse, past 96 bodies `push` quietly handed back row 95, somebody else's skeleton. FIXED 4e2cef7: bones lie end to
   end, whoever is still is told once. Room is now 16384 bones, not 96 bodies.
   | | fish 300 | tram 260 | dark 260 | super 60 |
   |---|---|---|---|---|
   | texture bytes, before | 380,928 | 589,824 | 491,520 | 1,191,936 |
   | after | 36,144 | 27,792 | 40,896 | 66,336 |
4. **A thousand uniform calls** (render.rs:835 `place`, and 15 more per body, per pass). FIXED 4e2cef7: a body is one row of 11
   vectors, a piece of scenery 3, lamps one row, and the filter for what the card already holds sits on the Rust side so a
   repeat never crosses into JS. Honest footnote: *bytes* of uniforms go up (10 to 17 kB, 13 to 42 on the tram), because
   one changed number resends the row. Calls are what cost; 30 kB is nothing.
   | | fish 300 | tram 260 | dark 260 | super 60 |
   |---|---|---|---|---|
   | uniform calls | 730 → 262 | 1179 → 518 | 973 → 373 | 1934 → 743 |
   | all GL calls | 1271 → 743 | 1864 → 1134 | 1640 → 961 | 2936 → 1661 |
   | texture binds | 46 → 17 | 53 → 18 | 57 → 18 | 55 → 17 |
5. **Everybody was posed twice** (body.vert:76), 12 more fetches a vertex, to smear limbs that had not moved. The smear
   only shows past 4.5 cm a tick. FIXED 4e2cef7: a bound on how far any bone can have carried the body's box is taken on
   the CPU, and the second pose is skipped below it. Rows sent without it: 34 of 62 in fish 300, 137 of 179 in light 240,
   149 of 157 in dark 260, 17 of 29 in tram 420. Same pixels.
6. **Scenery beside the page was drawn in full** (culled only by reach along the street). FIXED 4e2cef7: eight corners of
   its box against the page, in the main, ink and mirror passes. Uneven: dark 260 1,133 k → 975 k triangles (-14%),
   fish 300 -2.5%, lighthouse and tower nothing, because there one piece fills the page.
7. **Targets were fetched to be overwritten, the whole film strip resolved for a few heads, mirror depth carried out.** On a
   tiled card each is a full-target trip to memory. FIXED 4e2cef7 with invalidation and a partial resolve. By reasoning only;
   nothing here can measure it.
8. **The look was in the shaders.** FIXED 4e2cef7: `kit/style.jsonc`, 15 settings, built in as constants, so they cost nothing.
   `"comic": false` gives an honest plain renderer. Going there and back in a running game is the same to the pixel.
9. **Nobody could see any of this.** FIXED 4e2cef7: stats.rs; `HM.cmd({do:'frame'})` and the speed gauge.
10. **Two uniforms called uTone** (render.rs `light`; body.frag a number, floor.frag an array). Silent until the plain look kept
    the array alive. FIXED 77426b8.

11. **The sky was always night, and weather was always rain** (sky.frag:52, fx.rs `rain`; items 9 and 9b of REVIEW-second).
    FIXED in the two last commits of wt-paint: `sky.kit: "day"` and `mood.fall`. All 29 pictures of Tidebreakers the same to the
    pixel. `rain` also lit every drop by every lamp and then threw the colour away; gone.

## Open, by what I would do first

1. **Memory of the scene target.** 4 samples × (8 + 4) bytes, plus the settled colour and depth: about 60 bytes a pixel, so 55 MB
   at 720p and 220 MB at 2560×1440, computed from the formats. R11F_G11F_B10F would save a third, but alpha carries who is
   a hero and which values are quiet. First: 2 samples above 1440 lines (`samples` is data now), and look at it.
2. **The shadow pass draws static walls every frame**: 111 k triangles into 2048² in fish 300. Keep the walls' depth in a second
   target, copy it, draw only people. A day, and the camera's drift (the light's frame follows it) has to be snapped to texels.
3. **Three ink shells round everybody are the biggest thing on the page.** Main pass of fish 300: shells 292 k triangles, people
   141 k, scenery 160 k, its ink 46 k. In light 240 the shells are 602 k of 961 k. The middle one (the light behind a figure)
   could be drawn by the outer one from the distance to the edge: a third fewer, and a change to the line. Same for scenery,
   which is always at level 0 in this pass though levels exist. Both change pixels, so they belong to whoever owns the look.
4. **People in wet ground run the whole of body.frag** at half size with 3 lamps, to come out as ink. I built a silhouette
   shader and took it out again: the floor also reads the reflection's *colour* at the edges of its brush strokes
   (floor.frag, `warm`), so several hundred pixels a picture changed, some of them from black to paper. Worth it if the look may move.
5. **190 to 235 allocations a frame, 160 to 175 kB** (stats.rs). Among them are `format!` keys in art.rs
   (`thing`, `word`, `fighter_pal`, `item_pal`, `own_pal`) for lookups that nearly always hit; I have not split the count. Costs little at 0.4 ms a frame.
6. **A moustache that laughs leaves its outline and its shade behind.** The depth and ink passes never knew the bit that moves
   it. I keep that on purpose (`FACES` in body.vert) because mending it changes the picture. One word to mend.
7. **256 palette rows, and the 257th caller gets the last one** (art.rs `pal`). under 40 in use after three stages, so it is far off. It
   should at least say so.
8. **The renderer still knows its neighbours**: `Tone::of(&Mood)`, `studio::share`, `studio::Studio` in `film`, `leaf::{Pane, CELL..}`,
   `text::INK`. It knows no stage and nobody by name. `Tone::of` belongs with view.rs; `film` should take a list of takes.
9. **render.rs (1534) and view.rs (1771) are not split.** Seams: `scene.rs` (the plain list: Body, Placed, Prim, Floor, View),
   `render.rs` (passes), `page.rs` (paper, album, film); view.rs into crew, camera, ropes, extraction. Mechanical, two
   hours, and it was last on the list while other branches were editing the same files.

## Looked at and left alone

- **Variants of body.frag by material.** Faces, cloth and metal are in one mesh and one draw. Splitting would multiply draws
  and compile time to save branches that are coherent over large areas. No.
- **Instancing.** Repeated scenery is baked into one mesh a piece; bodies differ in skeleton. 160 draws is not the problem.
- **KHR_parallel_shader_compile.** Links are already deferred to first use and waited for behind the curtain.
- **mediump.** The hash noise needs highp; everything else is a texture read away from it.

## The net

29 fixed instants of Tidebreakers and 12 of KNELL, before against after: no pixel off by more than 2 levels (KNELL belfry 460,
520 pixels), most identical. One instant of the old build (tram 260) did not always equal itself.
