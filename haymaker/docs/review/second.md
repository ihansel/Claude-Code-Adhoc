# What the engine made hard: a second game (`games/knell`) in data alone

Ranked by what it cost, or would cost the next game. FIXED ones are commits marked "engine:" on wt-second;
after them `../t/same.sh` says the 40 golden fights are unchanged. Line numbers are of wt-second.

## Fixed, because without them there was no other game

1. **Things were sculpted in Rust only.** Wanted a scythe, a bell, a gravestone. An item's `model` was a name in a `match`.
   FIXED 2f40430: a `model` starting with `:` is a parts list (`props.rs`, `written`). ~20 lines.
2. **Scenery was a harbour.** Wanted a battlement, a gibbet, a belfry. FIXED 5cdfbc1: kit `made` with `tall`, `stone`,
   `parts` (`sets.rs`). wt-forge's castle kits help this one setting; the next one is a jungle.
3. **Hats were a list in Rust** (diver, captain, souwester...). Everybody's silhouette is their hat. FIXED aae022e: `hat` and `gear`
   take the same parts lists (`body.rs`), and so do kin and `beaten`. A bell-headed boss cost one line of data.
4. **No shield, and only foes had a guard** (heroes parry or are hit). Wanted a hero who blocks. FIXED 579ca28 (since replaced by
   forge's shield in the merge) and dba894c: `stats.guard` on a hero works and grows back over 480 ticks.
5. **Tidebreakers' words in the engine's mouth**: "WHO GOES TO THE POINT?", "SALTY", "TIDAL", "TIDEBREAKER", "THE LONG NIGHT",
   "CRRRUNCH!", the credits line. FIXED 6deded0: `story.words` maps ours to theirs. It is a patch; see 13.
6. **A ship was always a ship.** `reef` gives anything a way through a wall, but it came with red and green lamps, a bow wave and
   a pool. FIXED 6deded0: a hull written in data comes dry (`wreck.rs`). Same for the ship's wheel on every winch (`peril.rs`).

## Open

7. **No prefabs.** A bay of the belfry is 40 parts and is written out ten times; stages are 16 and 22 KB, two thirds of it repeats,
   and I needed a script. Want `"parts":"@bay"` from a `shapes.jsonc`, with a shift: `"@bell 3.5 1.6 0 .8"`. `props.rs` `written`
   already takes an origin and a scale, so it is a table lookup before it: ~25 lines and a merged file in `data/load.rs`.
8. **A misspelt part vanished silently**: `written` dropped what it could not read. FIXED 7029eb1: `haymaker check` reads every
   parts list in fighters, items, stages and scenes and names the file and the part. ~40 lines, more than a tiny fix; it is all in the bench.
9. **Weather is rain** (`view.rs:1458`). Wanted snow in the belfry and embers over the road; got sleet. The particle is there; a
   `mood.fall: "rain"|"snow"|"ash"` that picks speed, sway, size and colour in `fx.rain` is ~20 lines.
9b. **The sky is always night.** `glsl/sky.frag:52` prints it at .15 to .39 of the paper whatever `mood.sky` says, so an orange evening and
    a white noon both came out as dark stripes. I got my white sky from a moon with a radius of 900. `t` should start from `lum(grad(y))`
    behind a `sky.lit` flag (so Tidebreakers keeps its look): 2 lines of shader and one uniform.
9c. **A part whose two ends are inside its neighbours disappears.** `forge/src/scenery.rs`, `let keep` in `mesh`: a triangle goes when its three
    *corners* are buried, though its middle may be a metre of daylight. The great bell lost its waist twice this way. Ask the centre of
    the triangle as well: 2 lines, and the fingerprints of the harbour's meshes will show whether anything else was missing. Until then parts must meet, not overlap.
10. **One thing, in the right hand.** Sword and shield is really two items; the shield is clothing, so it cannot be dropped, broken,
    thrown or drawn by a pose, and a blow with it needs a hit on `hand_l`. Second slot (`wields_l`, `World::item_l`): a day, not a line.
11. **Hazards are electricity and the sea** (`core/src/data/stage.rs`, `Hazard::KINDS`): shock steam wave wire glare belt press. Boiling pitch
    is `steam` and looks like steam. Want `color` and `sfx` on a hazard: ~8 lines in `peril.rs`.
12. **Songs and scenes by fixed name.** `title select ferry dawn` and `title select story over clear dawn` must exist under those names
    (`app.rs:487-581`, `:637`, `:690`; `screens.rs:392`). A second set of panels always plays `dawn` (`app.rs:487`, `:637`), so my cold
    stair up to the belfry has the happy ending's tune. A `music` on a panels node: 4 lines.
13. **Words are still strings in Rust.** Many more on menus, tally and night. `story.word` at the one place where `Ui` draws
    `Face::Head` would catch them all, instead of a call at each.
14. **`mark`s are six named prints in the shader** (`look.rs:218`): rook, moon, undertow, bones, loadline. A tabard wants its lord's arms.
    A mark as a small list of strokes, or an atlas row from data.
15. **The palette of a hull is fixed** (`wreck.rs:39`), so my bell is made of whatever slots happened to be bronze. `reef.palette`, 3 lines.
16. **Names in tools and fallbacks.** `web/index.html:14` (title and "Rowing out to the light" before the game is up; `dist` replaces the
    first), `snd.rs:180` (a missing voice falls back to "rook@"), `cli/main.rs:578` bench stage "fishmarket", `:1063` foe "grit". Take the first
    stage, hero and foe of the pack.
17. **The HUD does not measure names.** "FENN BARLEY" runs into the lives counter; I renamed him. Shrink to fit in `hud.rs`, or have `check` say
    that about ten letters is the most. A `bio` longer than four lines is cut off in the select screen without a word as well.
18. **What is in the picture is nowhere said.** Under the bars one sees 2.3 m of wall. My first set was built for 4. One line in DATA.md, or a rule in `check`.
19. **perks, night and nine songs are not optional.** A one-stage sketch needs all of them before it starts. The kit could carry plain ones.

## What was easy, and should stay so

The merge by key; `like`/`as`/`set`; `check` naming the clip that is missing; bots that finish an unknown game at the first attempt; five
inks a page, switched by any cue, which gave the best effect in the game for no code at all.
