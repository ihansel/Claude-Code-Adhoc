# A second game, start to finish

`games/knell/` is a whole game that is not Tidebreakers: a gatekeeper with a door for a shield and an
old man with a scythe go up to a keep whose lord has hung a bell that makes the days shorter. It has two
heroes, three foes and a boss, two stages, nine songs, a story in panels, and no line of Rust, shader or
JavaScript of its own. This is how it was made, in the order it was made, as a pattern for the next one.

    ./target/quick/haymaker --game knell check       # is everything in it sound?
    ./target/quick/haymaker --game knell play 10 0.6 # can a middling player finish it?
    GAME=knell ./build.sh                            # the page to play it on

What a file may say is in `DATA.md`; how to write a pose is in `ANIMATION.md`. This page is about what to
write first and where the time goes.

## What it is made of

| File | Size | What is in it |
|---|---|---|
| `story.jsonc` | 6 KB | Title, the road from panel to stage to panel, and what is said |
| `shell.jsonc` | 0.3 KB | The game's own words for the engine's |
| `tuning.jsonc` | 1 KB | A few dozen numbers that make it slower and heavier than the kit |
| `items.jsonc` | 9 KB | Twenty things: six weapons, the bells, food, what can be broken |
| `sounds.jsonc` | 2 KB | Four sounds. The other hundred are the kit's |
| `perks.jsonc`, `night.jsonc` | 3 KB | Seven tricks, and the endless mode |
| `fighters/orsa`, `fenn` | 21, 24 KB | A hero each: look, stats, some twenty moves, the poses and clips behind them |
| `fighters/toller`, `sexton`, `verger` | 5 to 7 KB | A foe each: a look, two or three moves, a brain, one or two kin |
| `fighters/dolor` | 11 KB | The boss: nine moves in two halves |
| `stages/causeway`, `belfry` | 16, 22 KB | Nearly all of it is scenery, written out part by part |
| `scenes/*` | 45 KB | The nine pictures in the story. Half of that is one barley field |
| `songs/*` | 16 KB | Nine songs |

Under 200 KB in all, and a third of it is numbers a small script wrote (see Scenery).

## 1. Say what is different, in one line each

Before any file: what does the first picture look like, how does each hero win, and what is the one thing
people will tell somebody else about? Here: a black wall with a sun as big as a church behind it; one hero
answers blows and the other never lets anybody near; and when the boss's hammer comes down, the page itself
turns red and white for as long as the bell rings.

## 2. Heaviness is a handful of numbers

`tuning.jsonc` is laid over `kit/tuning.jsonc`, so it holds only what is to be otherwise: a slower pace, a
longer freeze on a hit, a wider moment for turning a blow aside. Write it first. Every move is
judged at this speed, and changing it later means looking at them all again.

## 3. People: the outline first

Make each one nameable as a black shape. Then the way they fight, and only then the face.

| Who | Outline | Fights by |
|---|---|---|
| Orsa | A shield as long as her arm, great pauldrons, a braid | Standing in the way. 46 of guard, which grows back; her best blows come out of a block |
| Fenn | Tall, straw hat, cloak, scythe over his head | Reach. Wide arcs that pull people in rather than knock them off |
| Tollman | Wide helmet, long skirts, falchion | Coming in from both sides |
| Sexton | Square: a gravestone with legs | Hiding behind the stone until something breaks it |
| Verger | A feather and a crossbow, thin as a rake | Keeping his distance |
| Lord Dolor | A bell where his head should be | Weight, and then, with the bell off, speed |

A foe costs little because the kit has the walk, the flinch, the fall and the getting up. `"like"` takes one
of its clips and `"set"`, `"add"` or `"as"` bends it; only the two or three blows that are really theirs
are drawn from nothing. A hero needs about thirty clips, and it is there that half the time went.

**Helmets and armour can be written out.** A `hat` that starts with `:` is a list of parts instead of a
name, and so is a `gear` that starts with `:chest` or `:hips`:

    "hat": ":hat ball -0.01 0.055 0 0.118 0.110 0.108; metal ring 0.005 0.066 0 0.203 0.010 -7 0"

A part is a colour slot, a shape and numbers in metres, from the middle of the head, the chest or the hips
of somebody of ordinary height; x is forwards, y up, z towards the reader:

| Shape | Numbers |
|---|---|
| `rod` | from x y z, to x y z, radius at each end |
| `ball`, `box` | middle x y z, half sizes x y z, turn, tilt |
| `disc` | middle x y z, half height, radius, 0, turn, tilt |
| `ring` | middle x y z, radius, thickness, 0, turn, tilt |

Turn is round the axis that points at the reader and tilt round the one that points forwards, in degrees. A
bell is two rods, three discs and four rings. The same words make an item's `model` and a wall.

## 4. Weapons

A thing in `items.jsonc` with a `model` in the words above, its tip along +x, held at the origin. `wields` gives it to a
fighter for good. A two-handed one wants `rod` in the poses: where along the shaft the left hand is.

## 5. Scenery

The kits in `sets.rs` are a harbour, and since the merge also a castle. Everything special is a piece of kit
`made`, whose `parts` are in the same words with the wall's colour slots; `tall` puts dressed stone behind
them. A set stands on y = 0 and its face looks towards +z.

- Only the lowest 2.3 metres of a wall are in the picture under the bars. The first towers and
  banners here were four metres high and nobody ever saw their tops.
- Things that stand clear of each other (a cart, a gibbet, a banner) read better than any detail on a wall.
- Let parts meet rather than sink into each other. One whose ends are both inside its neighbours is taken for
  hidden and left out, all of it.
- One bay repeated is a script's work, not a hand's. A page of Python with one function for each thing
  wrote the lists; what it wrote is plain data, and is what is kept.

The sun is the night kit's moon: `"sky":{"kit":"night","stars":0,"moon":408,"moon_y":126,"moon_r":92}` prints a disc
in the colour of the paper. One with a radius of 900 is a white sky, which is the daylight of the belfry; any other sky
of that kit is dark, whatever `mood.sky` says.

## 6. The inks

`mood.page` is five colours: ink, a cool wash, a warm wash, paper, and one spot colour. It decides more than
everything else in the stage. `mood.pages` holds others by name, and any cue can call one:
`"raise":"page:toll"`, and `"raise":"page:"` for the usual one. That is how the causeway gets darker from fight to
fight, and it is the whole of the bell stroke, together with `"hold":5` on the same cue.

## 7. What a stage does to people

Nothing here is a new mechanic, only old ones with new names on: the harbour's hoist drops bells
(`hoists`, with `load`, `heap` and `bits` from `items.jsonc`), and its ships come through the wall as the great
bell (`reef`, with the bell for a `hull` and wall pieces that are there `until` and `when` `breach:0`). Look
for the thing that moves the way yours should before asking for another.

## 8. Songs

One idea a song, then the drums. The march limps in three, three and two; the belfry has bells a little out with
each other; the boss is in a mode whose second step is too close to the first. `base` tracks play while walking and
`battle` ones come in with the gang. The engine looks for `title select story over clear dawn` by name.

## 9. The story

`story.jsonc` last, when it is known who these people are. Every panel needs a picture, and a scene is
quickly made of pieces the stages already have. The scenes `title select ferry dawn` must exist. In
`shell.jsonc`, `words` swaps what the engine says for what this game would say, and `combos` names its long combos.

## 10. Look, play, look

`check` finds what is missing. `play` finds what cannot be finished. Neither sees that a banner looks like a
pair of trousers: that takes a picture, from as near as the reader will ever be, of every person
in it, and then doing the weakest again.
