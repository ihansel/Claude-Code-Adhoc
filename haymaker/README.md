# Haymaker

A side-scrolling beat-'em-up engine written from scratch in Rust and compiled to
WebAssembly, with **Tidebreakers**, a complete short game, to play on it.

It looks like an animated comic: hard black shadows, flat colour, five inks a page.
Four heroes, a story in eight stages with three roads through the middle, and a night
that does not end.

There are no image files and no audio files in this folder. Every character and
street is sculpted by the engine from a page of numbers when the game starts, then
moved, lit and inked live; every sound and song is synthesised. That is what makes
the characters editable while the game runs: change a haircut and the body is
sculpted again, mid-fight, in a second or two.

## Play it

    ./build.sh
    python3 -m http.server -d web/dist

You need Rust with the `wasm32-unknown-unknown` target, and a browser with WebGL 2.
`QUICK=1 ./build.sh` compiles faster and runs slightly slower.

| | Player 1 | Both on one keyboard |
|---|---|---|
| Move | arrows or WASD | WASD, and arrows |
| Attack | J or Z | J, and , or numpad 1 |
| Jump | K or X or Space | K, and . or numpad 2 |
| Special | L or C | L, and / or numpad 3 |
| Dodge | I or V or Shift | I, and ; or numpad 5 |
| Super | U or B, or attack + special | U, and ' or numpad 6 |
| Pause | Enter or Esc | |

Gamepads and touch work too. Every key and button can be changed under
Options, Controls, and pads knock in your hands as blows land (Options, Rumble).
Double-tap to run. Walk into somebody to grab
them. Tap dodge just before a blow lands to deflect it. A special costs health
that you win back by hitting people straight after. The move list is in the pause
menu.

Alone? Pick **With a partner** and somebody goes along who fights for themselves. Strike the same
man at the same moment, the two of you, and see what happens. A second player can take over from
them at any time with their own start button.

Every run becomes a comic. A cover with your hero and the number of the issue, the story
pages, the bosses at the door, every last blow and the best moments of each fight are kept
as they go by. **Read your comic** on the title page (or **Read issue**, top right) opens it;
save a page as a picture, or all of it as a PDF.

## Change it

Press **Workshop**, top right, at any moment. The game keeps running next to it.

- **Play**: any stage, hero, spot or story scene. Slow motion, one frame at a time,
  hit areas, bots. Play as any enemy or boss. A speed gauge, and a test of your machine.
- **Moves**: every move as a timeline. Drag when it hits, how far it steps, when it
  is safe, and watch it land on a dummy.
- **Fighters**: colours, clothes, build, numbers, temper. Make somebody new from anyone.
- **Stages**: drag scenery, lamps, crates and fights along the street. Build waves.
  Set the rain, the light, the sky and the five inks.
- **Story**: comic pages laid out panel by panel, forks in the road, conversations, and
  what the narrator says about your fight. The Long Night: who comes, how fast it gets
  worse, and the twists.
- **Sound**: every effect layer by layer, every song's two halves.
- **Feel**: hit freeze, gravity, juggling, difficulty, and four presets that turn it
  into a different game.
- **Files**: the text behind all of it.

Edits stay in your browser. To put them in the project, press **Copy my changes**
in the Files tab, save the text, and run:

    ./target/quick/haymaker apply changes.json && ./build.sh

## Where things are

| | |
|---|---|
| `games/tidebreakers/` | The game: everything Tidebreakers is made of, as commented JSON |
| `games/knell/` | A second one, swords and bells, to show it can be done: `GAME=knell ./build.sh` |
| `kit/` | What any game starts from: shared animations, instruments, sounds and the feel of it. A game's files lie over these |
| `crates/core` | The fight itself. No graphics, no clock, no browser. Same inputs, same result, to the bit |
| `crates/forge` | The art department: sculpts, rigs and animates people, builds scenery |
| `crates/synth` | The band and the sound effects |
| `crates/web` | The WebGL renderer and its inks, screens, HUD, effects, and the Workshop's engine side |
| `crates/cli` | The bench: checks, bot playtests, music, packing |
| `web/` | The page: input, mixing, the Workshop panel |

[docs/DATA.md](docs/DATA.md) covers every file you can edit.
[docs/EXTEND-games.md](docs/EXTEND-games.md) covers making another game.
[docs/SECOND.md](docs/SECOND.md) is how the second game, `games/knell/`, was made.
[docs/ANIMATION.md](docs/ANIMATION.md) covers posing.
For code: [the simulation](docs/EXTEND-sim.md), [enemies' heads](docs/EXTEND-ai.md),
[streets and machinery](docs/EXTEND-place.md), [art and sound](docs/EXTEND-forge.md),
[the renderer and its look](docs/EXTEND-look.md), [screens, words and the Workshop's commands](docs/EXTEND-shell.md).
[docs/REVIEW.md](docs/REVIEW.md) is a hard look at all of it: what was wrong, what is mended, what is not.
[docs/DESIGN.md](docs/DESIGN.md) covers what was borrowed from which classic, and why.

## The bench

    H=./target/quick/haymaker
    $H check                     # is the data sound? sculpts everybody and counts triangles
    $H play 12 0.7               # bots play every stage with every hero, 12 times each
    $H play 12 0.7 light         # only stages whose name contains "light"
    $H night 12 0.85             # how late does each hero last in the long night?
    $H crowd 40 0.6              # how readable is a fight with five in it? and how fair?
    $H brawl 10 0.6              # can a big fight be read? how often are three bodies one heap?
    $H reach                     # which presses land, from how far away?
    $H deaf                      # which settings does nobody listen to?
    $H schema folder             # the shape of every data file, for your editor
    $H bench                     # what a tick costs, a save, and going back eight frames
    $H record fight.json lighthouse rook+juno   # write a fight down
    $H replay fight.json         # play it again: is it the same to the bit?
    node web/same.mjs           # does the built page fight the same fight as the bench?
    $H songs read                # look for notes that clash with their chord
    $H songs folder              # render the music to WAV
    cargo test --profile quick   # every move, every stage, every road through the story

## A different game on the same engine

    $H new mygame && $H --game mygame play && GAME=mygame ./build.sh

makes the smallest game there can be, has a bot win it, and builds it. From there it is
files, not code: [docs/EXTEND-games.md](docs/EXTEND-games.md).
