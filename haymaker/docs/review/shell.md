# The shell around the fights: a review

Read whole: everything in `crates/web/src` that is on my list except `inset`, `leaf`,
`bill` and `studio`, which I only searched for panics and copies; all of `web/*.js`
except `workshop.js`, of which I read the parts that touch saving and commands.
Numbers are from a 4-core machine shared by several agents, without a graphics card
(SwiftShader). Counts are exact; milliseconds are upper bounds and only good for
comparing with each other.

Commits: A `8cedc94` clock and input · B `71c7787` screens · C `7f6abd2` words, looks,
door, failures · D `2306b5e` slow machines · E `51891ef` copies and docs.

## What is good and should stay

- One poll, the ticks, one draw, all in the same `requestAnimationFrame` (`main.js`
  `loop`). There is no queue between a key and the picture to take out.
- The simulation is the only thing that knows about play. The shell reads events. 40 of
  40 fights hash the same after everything below, because nothing could reach them.
- The picture stands between the last two ticks instead of guessing ahead.
- Views into the engine's memory are made again whenever its buffer has changed
  (`glue.js`), and copied out before they are sent anywhere. I found no stale one.
- Sculpting and rendering songs and effects are on workers already (up to six), and the
  title opens on the first few bodies and not on all of them.
- Both halves of a song start from one time on the audio clock and loop there. They
  cannot drift, and nothing here schedules notes from a timer.
- A run is saved at every page of the story, not when somebody leaves.

## By consequence

**1. Time was counted wrongly on most screens. FIXED (A, D).** `App::frame` treated
anything within 2.4 ms of 16.67 as one tick and put the rest into an accumulator. One
missed refresh, or a rate just outside that window, gave none and then two. Now
`core/src/beat.rs` reads the rate off the frames, counts refreshes where sixty divides
evenly, times them where not, and runs a tick as late as the picture allows. The old and
the new code through the same model, 40 s each; judder is the largest error of a step of
the picture against the time it stands for:

| screen | ticks/s before | after | judder before | after |
|---|---|---|---|---|
| 60 Hz, clock ±0.5 ms, 1 in 40 missed | 59.41 | 60.00 | 17.4 ms | 0 |
| 60 Hz, 1 in 7 missed | – | 60.00 | 16.7 ms | 0 |
| 72 Hz ±0.5 ms | 54.58 | 60.00 | 19 ms | 0.97 |
| 75 Hz ±0.5 ms | 59.92 | 60.00 | 17.5 ms | 0.97 |
| 120 Hz ±0.5 ms | 58.55 | 60.00 | 17.3 ms | 0 |
| 144 Hz ±0.5 ms | 59.81 | 60.00 | 18.6 ms | 1.89 |

A frame may catch up six ticks and no more, so there is no spiral: a machine too slow for
that plays slowly. One gap over 250 ms is taken for a pause (a stage being built, a tab
brought back) and counts as one tick. Two in a row are a slow machine; I first got that
wrong, and the headless scripts, at three frames a second, crawled. D has the test.

**2. Presses were lost. FIXED (A).** Three ways, all from sampling only what is held:
down and up between two polls; pressed on a frame that had no tick (any screen above
60 Hz); and in slow motion, where the world moves on one tick in three and only a press
on that very tick reached it, so two in three were dropped, at the moment a player is
most likely to press. `input.js` now latches presses and hands them over in the upper
half of the number, and `App::due` keeps them until the world has really moved. The first
two are checked in the browser (`door.js`); the third follows from the code and I did not
make a test for it.

**3. From key to picture. FIXED where it could be (A).** Mean from key down to the first
frame that has moved by it, before the browser's compositor and the screen add theirs:

| | 60 Hz | 90 | 120 | 144 | 240 |
|---|---|---|---|---|---|
| before | 8.4 ms | 12.3 | 15.3 | 9.7 | 11.8 |
| after | 8.4 | 9.3 | 8.3 | 8.7 | 8.3 |

At 60 Hz that is the floor: half a frame of waiting, then the frame itself. Pads are read
in the same poll. What is left is the simulation's own startup, which is design.

**4. A panic left a sentence and a dead page. FIXED (C).** The engine is built to abort,
so nothing inside can be trusted afterwards and going on is no option. `fail()` now stops
the sound, says what broke, says that the story is kept if it is, and has a button to
start again. The real trap was the Workshop: its changes are applied at every start, so
one that brings the engine down locked the player out for good. There is a second button
that starts without them and keeps a copy (`haymaker.edits.old`). Every command after a
panic answers with an error instead of throwing. No WebGL2 and no WebAssembly are said in
words. What a player still loses is the fight since the last page.

**5. Storage that is full or forbidden failed silently. FIXED for the Workshop (C), OPEN
for the story.** `store.set` now says whether it kept anything, and the Workshop tells
whoever is editing. If the story cannot be kept, the player only finds out next time,
when CONTINUE is not there. It wants one line on the title, which is a change of look, so
I left it.

**6. The Workshop's door said "ok" to nonsense. FIXED (C).** A misspelt hero, an unknown
node (which opened the title), bad JSON, options of the wrong type: all quiet. `door.rs`
is now one table of the 47 commands with their arguments. It checks each call before
`lab.rs` sees it, answers `help`, and is where the list in `docs/EXTEND-shell.md` comes
from. A script that passed an argument that does nothing now gets an error; I looked
through all the calls in `web/` and `t/` and found none.

**7. A screen was in five places. FIXED (B).** `screens.rs` (2270 lines) and `app.rs`
(1599) had each screen spread over the matches of tick, view, draw and enter. It is now
one file with one `Screen { ready, tick, view, draw }`; the largest is `play.rs` with
489 lines. `KINDS` maps a node of the story to its screen, so the order of the game is
the story's data and nothing else. The example screen in the docs was compiled as it
stands there.

**8. This one game was written into the engine. FIXED for the screens (C).** Words, title
rows, songs, scenes and combo names come from `data/shell.jsonc`. OPEN: `index.html` has
the game's name and "Rowing out to the light" on its loading screen, and `main.js`
"Sculpting the cast": they are shown before there is an engine to ask, so whatever builds
the page has to fill them in. The tab's title is corrected once the engine is up. The sentences about the marks on the
results page are made in `core/src/data/story.rs` and are English still.

**9. What a blow looks like can be data. FIXED (C).** `fx` in the same file: strokes,
words, sound, shake, for new names, for existing ones, and for cues. The engine's own
eighteen recipes stay in `fx.rs`: moving them would have made a small table a large one,
since half of them have conditions.

**10. Copies while drawing. FIXED where they counted (E).** Allocations for one picture,
counted by an allocator put in for the purpose:

| | results | tricks | fork | story | fight | title | select |
|---|---|---|---|---|---|---|---|
| before | 2104 | 1534 | 205 | 135 | 277 | 64 | 164 |
| after | 355 | 153 | 127 | 49 | 277 | 64 | 164 |

The results page cloned a whole fighter's kit per hero and frame. OPEN: a fight's picture
asks for 277 pieces and 1.6 MB, sixty times a second or more. I did not trace these one
by one; `view::build` makes its lists afresh each time and is where I would look first
(agent `paint`'s file). Keeping the `View` and clearing it would be the way.

**11. The start. Measured, OPEN.** One start on the busy machine, main thread only:
`compile` 35 ms (off the main thread), `ex.boot` 1370 ms, `ex.open` 2968 ms, 10.6 s until
the title, most of the rest waiting for bodies from the workers. `ex.boot` reads all data
and compiles every fighter's clips; `ex.open` compiles the shaders, which SwiftShader does
far more slowly than a graphics card. What it would take: (a) build the clips of the
first screen's people only, and the rest when somebody asks (`GameData::load` checks the
files in any case); (b) `KHR_parallel_shader_compile`, by asking for all programs first
and looking at the results last (`gl`, agent `paint`); (c) `compileStreaming`, not worth
it at 35 ms. Building a stage took 4.4 s and 2.4 s here, also with new shaders in it; on a
real card it should be measured before anybody works on it.

**12. Sound. Partly FIXED (E).** Effects start in the tick that asks for them. A context
that was *interrupted* (a call on an iPhone) was never woken, only one that was
*suspended*: fixed, not tried on a phone. OPEN, `audio.js:41`: with more than 40 voices
going the newest sound is dropped, and the newest is the one that belongs to the blow on
the page. Better to stop the quietest; I have not measured how often it gets there. OPEN,
`audio.js:32`: a song's samples are copied into their buffers on the main thread as it
starts, which I did not time.

**13. Panics that can and cannot happen. FIXED one (C).** `hud.rs` compared the health of
bosses with `partial_cmp().unwrap()`, which a NaN brings down; now `total_cmp`. One in
`snd.rs` is gone. The other thirteen in the crate stand right after the line that makes
them true, and the three `expect`s in `App::new` are for data that `check` has passed: they
should be loud. With a pack loaded from outside they would have to become messages.
`static mut APP` (`lib.rs:36`) is sound as long as no call re-enters another, and the page
makes none that does. The rest of the unsafe code is calls out to the page.

## What I could not explain

24 of 27 stills are the same to the pixel in the same order of pages, and `workshop` and
`comic`, taken apart, make 26. In `stagecard` three lanterns are out where they were lit
(3172 pixels), after the fork and the tricks page have been shown before it; twenty ticks
later the pictures are the same again, and the world's hash is the same throughout. Taken
alone, or after either page, it is the same. The old build shows the same difference in
the same lanterns between two orders of pages, so it depends on something that is carried
over from page to page. I did not find what.
