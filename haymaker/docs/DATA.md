# The data files

A game's files are in `games/<id>/` and lie over those in `kit/`: a file both have is merged key by
key, a list is replaced whole, and `null` takes away what is there. How to start a game of your own
is in [EXTEND-games.md](EXTEND-games.md).

Everything is JSON with `//` comments. A field you leave out takes its default. A field the
engine does not know is refused, and so is a name that stands for nothing: a move, clip, sound, item,
fighter, stage, scene, song. All mistakes are listed at once, each with its file and the place in it:
`fighters/rook.jsonc: moves.jab.hits[0].reactt: unknown field; did you mean "react"?` In the
Workshop the game keeps running on the last version that made sense. `haymaker schema <folder>`
writes the shape of every file as JSON Schema, with what each field means and its default.

Lengths are stage units: the screen is 640 x 360 of them, and 80 make a metre. Times are ticks,
60 a second. Speeds are units a tick.

## `fighters/<id>.jsonc`

| Field | |
|---|---|
| `name` `title` `bio` | Shown on screens and health bars |
| `tag` | What the page says beside their face and their name the first time anybody meets one of them, and under a hero's name on the cover. Without it nothing is said |
| `cover` | The clip a hero strikes on the cover of the comic. Left out: how they stand |
| `last` | How a hero is drawn on the last page of a fight, one after the other: `clip` and which tick of it (`t`), how far the lens stands round to their front and above (`yaw`, `pitch`, radians), how near (`dist`, metres: the nearer, the larger a fist), how much of them is on the strip (`tall`), how far the face turns to the reader (`turn`, degrees) and what is in the middle (`at`: metres ahead of the head and above it). Left out: a portrait. `HM.cmd({do:"proofs",who:"rook",all:[…]})` shows up to eight side by side |
| `hero` | Players can pick them. Anybody can be played in the Workshop |
| `order` | Place on the select screen and in the cast roll |
| `base` | Copy another fighter first. Then write only what differs |
| `look` | `build` (proportions, 1 is average), what they wear, `palette` |
| `tints` | Named sets of palette changes: the classic recoloured tougher version |
| `kin` | The rest of the gang, so that four of them are four people. See below |
| `beaten` | Who they turn into at half their health. See below |
| `stats` | `hp walk run depth jump power weight poise guard grab score`. `poise` is how much they shrug off before flinching. `guard` is a shield: it takes that much from the front, then breaks and drops what they `wields`. A hero's grows back over eight seconds, and is spent by blocking |
| `binds` | Which move answers which input |
| `moves` | See below |
| `brain` | How they fight when nobody is holding the pad. `flees` makes them run off after that many frames, and `sack` lists the items that spill out when somebody stops them. `ring` is how near they wait for a turn. For a boss: `opener`, `floors`, `answer`, `juggles`. All of it in [EXTEND-ai.md](EXTEND-ai.md) |
| `tin` `crest` | The big tin they come in, or are shut up in (`bigtin`). How many metres hair or hat stands up over an ordinary head: portraits step back to have it in |
| `tread` | The sound of the near foot coming down, if it is not an ordinary foot |
| `wields` | An item that never leaves their hand. Give the poses a `rod` (see ANIMATION.md) and it is held in both |
| `color` | Their colour in the HUD and in their trails. A hero keeps it when the page goes black and white, so what they wear in it stays lit |
| `anims` | Own poses and clips, same format as `anims.jsonc` |

Palette colours are `"#c2452f"`, or `"#c2452f .3"` for a shine from 0 to 1, or
`"#ffd84a .9 .6"` to glow as well. Colour changes are instant. Changes to `build` or
clothes sculpt the body again.

### Looks

| Field | Takes |
|---|---|
| `hair` | `bald buzz short flattop slicked spiky mohawk undercut ponytail topknot bun braid twintails bob long waves mane curly afro dreads shock quiff whip loaf fallen` |
| `hat` | `none beanie cap bucket bandana durag captain hood souwester helmet diver hankie topper welder lantern bicorne fishhead drowned greathelm nasal kettle sallet crown` |
| `top` | `bare tank singlet crop tee shirt longsleeve hoodie mail` |
| `over` | `none vest jacket coat cloak robe gown lifevest plate bell oilskin breastplate tabard`; `sleeve` sets its length, 0 to 1 |
| `legs` | `jeans cargo baggy bells camo shorts trunks tights overalls` |
| `shoes` | `boots ankle sneakers waders heels bare` |
| `hands` | `bare wraps gloves fingerless gauntlets opera boxing rubbers` |
| `face` | Any of `stubble moustache handlebar walrus goatee chops beard bigbeard seabeard mask kerchief gasmask shades goggles eyepatch scar lipstick warpaint stripesface plaster cigar wisps bulbnose hooknose brokennose broadnose bolt lens ruddy freckles mole fulllips heavylids stare smirk sour pebbles roundcheeks` |
| `blacks` | How the shadows lie on the face: `plain half jaw shards weathered soot under brim night fringe lamplit slash salt` |
| `gear` | Any of `belt disc clasp studs title sash rope chain scarf suspenders bandolier satchel pouches pockets backpack tank apron padr padl epaulets armband bracers kneepads longwraps rings earrings badge tattoo blackwork stripe stripes plaid floral legcamo highcollar turtle tight panel long torn nofringe rows spikes fur knives loot candle anchor legplaid loadline bands toecaps horns headlamp jaws starfish mitt pins hull lifering peg cape shield roundshield greaves scabbard coif plume pale` |
| `mark` | `none rook moon tide bones loadline`: printed in `over2` on the back of a vest, jacket, coat or robe and small on its breast, in black on the bib of an `apron` or of `overalls`, or in `legs2` on a `hull` |

`disc`, `clasp`, `studs` and `title` (a champion's plate) are buckles for the `belt`. `padr` and `padl` are
shoulder plates. `highcollar`, `long` and `torn` shape a coat, `turtle` and
`tight` a top, `longwraps` the bandages, and `nofringe` sweeps tied hair back.
`panel` puts dark flanks (`top2`) into a tight suit. A `hood` takes the `hat` colour,
or the colour of the hoodie it belongs to. A `welder` mask takes the `hat` colour, the lips
of the grin painted on it are `lip`, and what shines behind the glass is `glow`, like the
tip of a `cigar` and the flame of a `candle`. `fur` replaces the collar of a vest or a coat
(`over2`), `knives` have handles in the colour of the soles, `anchor` is a tattoo in `ink` on
the near forearm, and `legplaid` checks the trousers with `legs2`. `epaulets` are `accent`.
`bands` go round a jacket's upper arms, or the cuffs if the sleeves are long, in `over2`.
`loadline` is a ship's load mark tattooed on a bare belly, in `ink`. `toecaps` are `metal`.
`lifering` is a life ring worn like a bandolier, `over` with `over2` bands and a line round it in
`wood`. `bells` are a sailor's trousers: tight to the knee and wide over the boot.
`horns` are two loudspeakers on a mast, worn on the back, in `over` with `over2` mouths.
A big belly under a `bare` top is drawn as one. `hull` pulls rubber waders up over it to the
ribs, in the colour of the `legs`: with a `belly` over 2 and the `mark` `loadline` it is one great
ball that says how deep it may be loaded. An `apron` is as wide as the `waist` of whoever wears it.

`quiff` is a prow of greased hair over shaved sides, and `whip` eight plaits out of one knot,
bound and beaded in `accent`, which hang down the back and stream out behind a run. With `rows`
hair that is tied back is plaited flat to the head, and the scalp shows in the partings. A
`tattoo` is a tentacle round the near arm, `blackwork` the whole of that arm filled in but for
three rings, both in `ink`. Blacks of `slash` are a cut under each cheekbone and one under the
brow; `salt` is `weathered` with a hole in the cheek. A woman's eyes and mouth are made up,
except under `shards`, `slash` and `salt`. Dark hair with a shine over `.6` takes a white
highlight, which is what is left of it on a black page. `seabeard` hangs to the belt and moves
like surf, white over solid ink; a hole opens in it when it speaks, with teeth in it if he is angry. A `mitt` is one boxing glove on the near hand, in
`accent`, whatever the other hand wears; `boxing` is a pair, in `glove` and `top`. A moustache
goes up with a laugh and hangs in pain.

`bell` is a rubber apron over a skirt to the floor, in `over`, `over2` and `leather`: nobody sees the
feet, so keep them within a fifth of a leg of the hips or they come through it. `rubbers` are gauntlets
to the elbow in `glove`, a size too big. `loaf` is a tall roll of hair, and `fallen` what is left of it
after a beating; `pins` are filleting knives stuck through it, in `metal`. `pebbles` are spectacles as
thick as bottle ends, and they do the work of the eyes: the light on them is round when all is well, cut
off by a lid when it isn't, and an arc for a laugh.

`blacks` is what a face is known by across a street, so give no two people the same: `half`
loses the far side, `jaw` turns the muzzle to slate, `shards` cuts the cheeks out with a
hatchet, `weathered` is all creases, `soot` runs down from the eyes, `brim` is dark to the
cheekbones, `night` is dark but for the bones, `fringe` is dark to the eyes and gives them
the `accent` colour, and `under` lights the face from below in `glow`.

### A beating

`look.hurt` says what losing health does to a drawing. It is a list of steps, and each step a
list of marks:
`"hurt":[["scuffs"],["cracked","torn"],["cuts"]]`. The steps share out the health bar, so
three of them come at three quarters, a half and a quarter; what has come stays, until they eat
or the stage ends. The marks are `nosebleed plaster blackeye bandage knuckles torn scuffs sweat
cuts cracked panting`. `torn` goes through trousers, sleeves and coat tails to the skin. `cuts`
are across the brow, the upper arm and a bare chest. `cracked` stars whatever glass they wear or
carry a lamp behind: a `lantern`, a `lens`, the window of a `diver`. `knuckles` puts a plaster on
a boxing glove. Left out, it is a nosebleed and scuffs, then plasters, a black eye, torn cloth
and knuckles, then a bandage, cuts, sweat and an open mouth. `[[]]` is somebody nothing sticks
to. It costs nothing until it shows, and never sculpts a body again.

### Kin

`kin` is a list of people laid over the `look`, each with any of `hair hat face gear blacks
palette`, a `size` (1 is as big as the rest, .85 to 1.12) and a `bulk` (centimetres all round
below the chin, -1 to 3):
`"kin":[{"hat":"none","face":["bigbeard"],"palette":{"beard":"#c2401c"},"size":0.97}]`.
A list replaces the one in the `look`, so repeat what they all keep. Arrivals take turns, the
look itself first, and the same ones in a replay; `"kin":2` in a wave asks for the second. The
gang shares one skeleton, one fight and everything they have in common, which is sculpted once:
a change of hat costs a hat. So whatever swings (`ponytail whip braid twintails waves long
dreads`, a `seabeard`, a `scarf`) has to be in the `look`, and hair that does stays on everybody:
a `mohawk` laid over a `braid` keeps the braid. Kin colours go over those of a tint.

`build` gives one of the gang proportions of his own: `shoulders chest arms legs leg_len`, 1 as
the rest, and a `belly` from 0 to about 1:
`"build":{"shoulders":1.24,"belly":0.3,"arms":1.22,"leg_len":0.82}`. It stretches the shared body
while it moves. So it costs no sculpture, and hands, blows and hit boxes stay where they are for
all of them. Make them differ in outline first: from behind, a hat and a beard are not enough.

`beaten` is one more, for when half their health is gone: `"beaten":{"hat":"none"}` knocks the
hat off, and it flies over his shoulder and lies there for a while. For a boss it is the cheapest second act there is.
`lantern` puts a ship's lamp where the head would be: roof and base in `hat`, a flame in
`glow`, and a pair of eyes on the glass that follow the mood. `bicorne` is laced in `accent`. `fishhead` is the skin of a great
fish, worn as Hercules wore the lion: he looks out of its open jaws and the rest hangs down his
back. Skin `hat`, fins and gums `over2`, teeth `eye`, eyes `glow`. The eye feels what he feels: a
lid comes down in anger, and it is a cross when he is hurt. Blacks of `brim` suit the face in it. The window of a `diver` makes a face
as well: it frowns, laughs, and is a cross in pain. `drowned` is a sou'wester that has been
under for years, and `oilskin` the coat to go with it: narrow, to the shins, tied with rope (`belt`), and both have candle fat
run down them in `eye`. Blacks of `lamplit` are a face lit from below by something held under it: skin along the jaw, the
cheekbone and the brow, two slits of `glow` for eyes, and the rest is hat. With the lights out those slits are all there is. A `coat` and a `cloak` show their lining in `over2`,
and it is always lit: give it the one hot colour of a figure in black.
`cloak` is a jacket with a boat cloak from the shoulders, lined with `over2`; `torn` frays it.
A `gown` is cut like a fish's tail and has the scales too. `waves` is one mass of hair with the
waves drawn on it; `shock` stands on end, and sticks out from under a hat. `headlamp` is a tram's
lamp in a harness, in `glow`. `jaws` are a shark's, worn as a collar: the bone is `leather`, the
teeth `sole`. `peg` is a leg of bone on the near side, in `sole` too, in a socket of `leather`. `starfish` sits over the near ear, in `accent`. `lens` is a lamp for a near eye,
in `glow` with an `accent` ring, and `bolt` a moustache waxed into lightning. `broadnose` and
`fulllips` change the sculpt; `ruddy`, `freckles`, `mole`, `heavylids`, `stare`, `smirk` and
`sour` only the drawing, and cost nothing.

In `build`, `crown`, `chin` and `jowls` give a head its outline: how tall the skull is, how
far the chin juts (below 1 it recedes), and how much fat hangs under the jaw. A villain
should be known by his shadow, so set these before anything else on the face.

The rest of `build` is for the same purpose, and small differences do not survive at the
size people have in play. Give each fighter one thing that is far too big (Haddock's arms,
Ballast's belly, Mudlark's feet) and one that is too small beside it (a head, a waist, a
pair of legs). `heel` is how many degrees a shoe tips the foot, for `heels` or for anyone who
fights on their toes. `arm_len`, `leg_len` and `height` also move the blows that hang on a joint.

`build` also holds the drawn face. `eyes` is how wide they open, `slant` how far the
outer corners lift (below zero they droop), `brows` the weight of the brows and
`mouth` its width. No two fighters should share all four.

### Moves

    "hook": {"clip":"hook","name":"LIVER SHOT","trail":"hand_l",
      "glide":[{"at":2,"to":7,"vx":2}],
      "cues":[{"at":2,"sfx":"whoosh"}],
      "hits":[{"at":4,"to":9,"joint":"hand_l","r":15,"dmg":9,"stun":22,"push":2.6,"stop":8,"react":"low"}],
      "cancel":10}

| Field | |
|---|---|
| `clip` `speed` | The animation, and how fast it plays |
| `windup` | Ticks spent on the first pose before it starts. The warning an enemy gives: with the first hit's `at` it must come to 15 or more, and a test says so |
| `spent` | Ticks they stand there open and out of breath if it hits nobody at all. What a big swing costs |
| `hits` | Each has a window (`at` to `to`), a `joint` it follows, a radius `r`, and what it does |
| `react` | `high` snaps back, `low` folds over, `launch` flies, `slam` spikes down, `stun` dizzies |
| `stop` | Ticks both people freeze on contact. Most of the weight of a blow is in here |
| `push` `lift` | Speed given to whoever is hit |
| `glide` | Steps and leaps: velocity over a window |
| `cancel` | From this tick on, a landed hit can flow into the next move |
| `armor` `invuln` | Windows, in clip ticks, in which blows do not stop it, or nothing touches it at all: no blow, blast, fire or hazard |
| `cost_hp` `cost_meter` | Specials and supers |
| `throw` | For throws: the path the body takes (`[tick, x, y, angle]`), when it is let go, how fast |
| `shot` | Something thrown or fired: an item, and how |
| `with` | An item in the right hand for this move alone, drawn from wherever they keep it. A `shot` in the same move takes it out of the hand |
| `sfx` | What is heard as it begins, before the wind-up: a blade drawn |
| `then` | A move that follows by itself if this one lands |
| `cues` | What happens on the way: sounds, words, camera. See below |
| `ink` | `true` keeps the page black and white until the move is over |
| `beam` | A lamp swung along the street: see False lights |
| `land` | For moves that leap: the clip tick on which the feet touch down. The clip waits just before it for as long as the fall takes |

Joints: `hand_r hand_l foot_r foot_l knee_r elbow_r head chest around item butt`. `item` is the
business end of whatever is in the hand and `butt` the other end of it. A `push` of less than
nothing is for a blow at whoever stands behind. `"spares":true` passes over whoever is in the air already, which is what the
second half of a long swing should do: nobody likes to be hit twice by one stick.

A `shot` is `{"at":tick,"item":...,"vx":,"vy":,"y":}`. Its `item` may also be `held`, for what was
picked up, or `floor`, for the weapon lying at their feet. `"pull"` names a move for a thing that
`reels`: see below.

A throw's `"grip":["back","belt"]` says what the right and the left hand have hold of until
the release: `collar nape neck chest back belt waist thigh ankle_r ankle_l wrist_r wrist_l`. The hands go
there whatever size the two bodies are. Leave one empty and the clip moves it.

More for a throw:

| Field | |
|---|---|
| `rope` | Not held by hand but on the line of whatever they `wields`: it is drawn from the fists to what `grip` names first |
| `sweep` | Whoever they are swung into goes down as well |
| `net` | `[tick, units]`: at that tick everybody who can be grabbed and is that near is taken along, however many there are. With `rope` it is a loop cast over the lot of them |
| `onto_belt` | On the way to the release both of them go deeper into the street, or nearer, to the nearest `belt`, and that is where the body is put down |
| `plant` | `[from, to]`: between these ticks what they wield stands stuck in the floor, and both hands are free |

Bind `hoist` is how far off the floor somebody held is lifted, in units: Bosun's arms can. The clip
`clinch` says where the hand in the collar is, and whoever is in it stands where the hand is, so
a `pummel` that pulls the left hand in pulls them in with it.

Bind `flick` is for somebody whose hands are full. Hitting with a weapon at their feet picks it up; if
there is a `flick`, it hops off the floor instead and goes into that move, which throws it on with
`"shot":{"item":"floor"}`. Marlowe's `jetsam` does it, and Ma's `boot`. The sparks are the item's own `fx`, or splinters.

A cue goes off at clip tick `at`. It can have any of these:

| Field | |
|---|---|
| `sfx` `fx` | A sound. An effect: `dust`, `quake` or `burst` |
| `say` `loud` | A word drawn on the picture, and its size (1 is a shout, 2 fills the page). One or two characters count up in one place, for a referee's count |
| `raise` | A cue for the whole stage, the same ones a fight can raise: `belts:turn`, `page:furnace`, `dark`, `ship:call` |
| `wield` | From here on they fight with this item instead of what they `wields`. Whatever hung from the old one is smashed |
| `burn` | `[units in front, radius, ticks]`: the floor burns there. Their own people know to stay out of it |
| `turn` | `true` turns the fighter round |
| `hold` | Everybody else stands still for this many ticks |
| `shot` | A camera angle, `[closeness, tilt in degrees, height in metres]`, kept until the next one or the end of the move. 1 is the usual street. Whoever is in the fight stays in the picture |

A move that costs 100 `cost_meter` is a super. It opens with 27 ticks in which nobody else moves and
its name goes across the top of the page, so give its clip a wind-up of about 34 ticks. Rook's
`lastround`, Juno's `express` and Bosun's `landfall` use everything above.

With a `ring`, everybody near is in it: `{"reach":210, "first":56, "step":48, "lane":26, "to":90,
"share":0.5, "stun":34}`. Until tick `to` whoever stands within `reach` is moved to a place of their
own, the first `first` from the striker and each next one `step` further, `lane` behind and in front
by turns. Every blow shakes all of them and costs those it did not land on `share` of it. Nobody
goes down before `to`, so put the blow that ends it after that, `around` and wide enough.

### Brains

`nerve` is how readily they step in. `ring` is how far off they wait for a turn. `far` makes
them fight from a distance. `evade` is the chance to sidestep. `tactics` lists moves with the
distances they suit, a `weight`, and a `cool` rest after. `boss` ignores the queue. `barks`
are lines shouted at health marks. `last` holds lines for whoever is left when the rest of the gang is
gone; one is picked, and the `alone` clip plays. `calls` brings friends. `cues`
raises the same cues an encounter can, at a health mark: `[[0.5,"dark"]]`.

For somebody who runs a place, as Ma Haddock does the cannery:

| Field | |
|---|---|
| `once` | Moves made one time, at a health mark: `[[0.5,"overtime"]]` |
| `send` | How whoever `calls` brings arrives, as `from` in a wave. A call at a mark of `0` comes when it is all over, to make up the number |
| `release` | A clip for the rest of the gang when this one is finished: they stop fighting, do that one after the other, and are out of it |
| `fair` | A boss who holds off while somebody is in the air, or reeling from what others did to them |
| `exit` | How a boss goes, instead of lying there. `after` so many ticks on their back the `clip` plays, for `ticks`; at `say` they speak the first of their `last` lines, at `gone` they are no longer to be seen and the item in `leaves` stands where they were. `cues` and `sounds` are lists of `[tick, name]`. The fight is over when all of it is |
| `rides` | Stands on a belt that goes their way (the clip `ride`) instead of walking, looks for one if there is none underfoot, and walks round a press and not under it |

`tactics` have a few more fields. `above` and `below` keep a move for one half of a fight, in shares of health. `"dark":true`
keeps it for when the lights are out and `false` for when they are on. A `trick` is never played twice running, whatever its
weight, and nobody who has just shut a lamp opens it again before they have used the dark. `mouth` makes the move, whatever else is going on, when the belt they stand on has less
than that many units to go to a press; `loose` keeps it for when a weapon lies at their feet, and has them walk over to one that is near.

`cargo run --release --bin haymaker -- crowd 40 0.6` has the bots play every stage and says how
often the hero was hidden, how often enemies stood in one another, and how fair the blows were.
`brawl 10 0.6` looks at the big fights only, and measures heaps from the limbs as they are drawn. Try it after
changing a wave: more than about one tick in six with three bodies in one heap is too many people for the floor there is.

## `stages/<id>.jsonc`

| Field | |
|---|---|
| `name` `place` `clock` | The title. `name` is set in type and dropped into the street, in as many lines as make it biggest; its sides take the spot colour of `mood.page` |
| `length` `depth` | Size of the walkable street |
| `mood` | Light, haze, sky, `rain` (how much falls) and `fall` (what: `rain` if left out, `snow`, `ash` or `embers`), wind, wet floor, storm, `drift` for stages that move, `page`, more sets of inks by name in `pages`, and `slab`, how strong the light is that a fight stands against (1 if left out, 0 for none), and `light`, what that light falls through: `lamp` (if left out), `blinds`, `door`, `arch`, `headlamps`, `beam` or `spot` |
| `stark` | Print it in ink and paper, keeping only the hottest colours |
| `floor` `sky` | `asphalt deck flags tiles water void`, and `night day stormsky void`. A `night` is printed dark whatever `mood.sky` says; a `day` is as light as the four colours there, from the top down |
| `floor.shadow` | What lies between the great lamp and the ground: `window crane rigging pillars`. It is never seen, only its shadow, in black across the floor |
| `far` `mid` | Scrolling backdrops: `skyline harbor sea rooftops hills keep` |
| `wall` `front` | Scenery behind the fight, and in front of it |
| `lamps` | Real lights: they light the fighters. `mode`: `steady buzz flame ember pulse` |
| `props` | Things to break. `holds` is what falls out |
| `lessons` | What to press, painted on the road for whoever is new: `say` with its middle at `x` and its foot at `z`, and in front of it the key they have for `deed` (`hit jump special dodge super`; `grab` and `run` have none), on whatever they are playing on. The letters fly off the road as soon as somebody near them does it |
| `hazards` | Trouble that hits both sides (the kinds are entries in `hazards.jsonc`; `EXTEND-place.md` says how to add one), on for `on` ticks out of `every`, with a warning before. `shock`: a live patch of floor. `steam`: a vent, up to head height. `wave`: over the sea wall and across the street. `wire`: dragged along at ankle height whenever the fight is between `x` and `x + w`; jump it. `glare`: a great lamp at `x` that comes round every `every` ticks and blinds the gang, not the heroes, for `on`; it prints whoever it passes as solid ink on bare paper. `belt`: a moving floor that carries everybody and everything on it at `speed` units a tick, less than 0 to the left. `press`: a mouth that comes down on whoever is under it; heroes and bosses are hurt and thrown clear, one of the gang goes out at the other side (the way `speed` points) as the item in `makes`, with 1000 points for whoever put them there. Stand one at the end of a belt. The gang step off in time, so they have to be sent. `when` keeps any of them asleep until a cue of that name has been raised. An enemy knocked into any of them takes 1.6 times `dmg`, and whoever sent them gets points and meter. A boss takes a third |
| `encounters` | The fights |
| `brink` | Where the floor ends, `[left, right]`. An enemy knocked past it is gone. Heroes and bosses hold on |
| `lift` | `[metres a second, how tall one piece is]` for a shaft that goes by: see below |
| `bonus` | A round against the clock instead of fights |

`mood.page` is what gives a stage its look. Scenery is not coloured piece by piece: it is
printed in five colours, `["ink", "cool wash", "warm wash", "paper", "spot"]`, and lamps push the
washes from cool to warm. The spot colour is for neon, graffiti and lifebuoys. People and effects
keep their own colours, which is why they stand out. Leave `page` out and it is mixed from the light.

Scenery kits: `shop alley warehouse icehouse factory chains tramcab boxcar rail tunnel parapet hut lighthouse
post nets bollards arch ferry lifeboat reef beacon drape bandstand bar booth foyer palm ropes shaft hoist lamproom lens breach made rampart
gatehouse tower hall palisade cottage tree brazier torch banner stakes`. Each takes `x`, `w` and a `color`. Many take a
`sign`, a `neon` colour, and more: look at how the shipped stages use them.

A fight starts when the camera reaches `x`. `waves` is a list of lists of arrivals:
`{"who":"grit","tint":"brack","from":"drop","x":300,"delay":20,"item":"pipe","hp":1.2}`.
`kin` picks one of the gang by number, 0 for the look itself; left out, they take turns.
`lens`, on a fight, is `[closeness, metres]`: the nearest the camera comes in it (1 is the usual street), and how much higher it looks. It is for
somebody who would not fit on the page.
`from` is `left right drop door sea wait tin`; the last is shut in a big tin and dropped on a belt, and
whoever hits it or waits long enough has them out. The next wave comes when `overlap` are left
standing. `before` and `after` name conversations. `start` and `end` raise cues: `thunder`,
`lamp`, `dark` and `light` (the power goes: ink, paper and a follow-spot that hunts for the
heroes), `tunnel` (one lamp after another goes by; `light` ends it), `page:<name>` (the scenery is
printed again in another of the stage's `mood.pages`; `page:` goes back), `music:<song>`, or `music:boss` for the stage's own `boss_music`.

**False lights.** Three things a stage can do with a lamp. Gallows Point uses them all and none needs another.

`dark`, when a move raises it, lasts as long as whoever shut the lamp can keep it shut: knock them over and there is light. Ten
seconds is the most anybody gets.

A move's `beam` is `{"at":9,"to":44,"path":[[9,70],[36,330]],"wide":74,"stun":50}`: between those ticks the light falls so many
units in front of them, going along the path, and is so `wide`. Whoever looks into it stands there blind for `stun` ticks (the
clip `dazzled`, or `stun`), and one of the gang for twice as many. A turned back, a dodge, or somebody or something solid
between you and the lamp, and it has passed. What it falls on is bare paper, and people in it are holes in the paper.

A stage's `reef` is where ships come in:

| Field | |
|---|---|
| `berths` | Where along the street they can. Give two at least: no ship comes where the last one did |
| `w` | How wide a lane one ploughs |
| `tell` `stay` | Ticks between the horn and the wall, and how long she lies there |
| `dmg` `boss` | What it costs a hero; and a boss, as a share of all their health |
| `names` | What is painted on the bows, in turn |
| `word` | What is said when it was a boss they ran down |

`ship:call` brings one to whoever is to be run down, `ship:self` to whoever called her, `ship:2` to that berth. The horn answers, she
grows on the horizon, the lane is drawn on the street, and it goes solid just before she is in it. When she comes through the
wall `breach:<berth>` is raised: give the piece of `parapet` that stands there `"until":"breach:0"` and put a piece of
`breach`, which is what is left of a wall, in the same place with `"when":"breach:0"`. Any piece of scenery can wait for a cue
like that, or go at one; the cue `home` stands while a fight is `whole`, that is, with its open edge closed. The `first` of a parapet says which of the things along it comes first (0 a lamp, 1 a lifebuoy, 2 a
bollard), and `"bare":true` leaves a `lighthouse` without its door and steps.

**Loads over people's heads.** `hoists` is a list:
`{"x":2900,"z":62,"winch":[2790,7],"swing":96,"beat":250,"high":196,"r":62,"dmg":34,"slick":420,"again":780,"call":"CATCH OF THE DAY!","hint":"HIT THE WINCH!"}`.
The `load` (an item of kind `prop`) hangs `high` over the street and swings `swing` to either side of `x`, there and back in `beat`
ticks; its shadow shows where. The rope goes to a `winch`, which stands on the street as the prop `item`. Whoever hits that, or is
thrown into it, lets the load go, and so does the cue `hoist` for every load on the page. It comes down on everybody within `r`, whichever side they are on (a hero
pays 0.4 of `dmg`), and stays as the `heap`. For `slick` ticks people slip on what lies round it: the gang walking, a hero only running. `again`
ticks later there is another one (0: never).

**A deck that hangs.** `"sling": {"most":6.5,"weigh":0.36,"slide":2.6,"snap":[1,2]}` hangs the floor on ropes. It leans, `most` degrees at the most,
to the side with more weight on it: everybody counts for their `weight` and for how far out they stand, `weigh` for one ordinary
person at the very edge. Whoever lies there slides, `slide` units a tick when it is all the way over, and past a `brink` they are
gone, without being touched. A body coming down rocks it. The cue `snap` has a rope go, on the side the heroes are not: `tell`
ticks of warning with `call`, then `gone` in big letters, `dmg` for whoever stood on it, and that side stays down for the rest of the
fight. `snap` as a pair does it by itself, in that fight (from 0) after that many waves. In the shaft (`"ride":"shaft"`) the walls
stay upright while the deck and everybody on it lean.

**The sluice.** A stage with a `sluice` lies lower than the sea:
`{"every":560,"bosses":true,"tell":84,"run":340,"pull":1.15,"deep":0.30,"kegs":5,"keg":"keg","call":"THE SLUICE! JUMP!","bowled":"SKITTLES!"}`.
The cue `sluice` opens the gate, and so does the clock, every `every` ticks of a fight (against a boss only with `bosses`). `tell`
ticks later a front of water comes down the street and takes the feet from under whoever is standing; whoever is in the air when it
passes is not touched. For `run` ticks it stands `deep` metres high. It pulls `pull` units a tick (below 0: to the left), gently at
whoever stands, hard at whoever is down or dizzy, and at food. It brings `kegs` things called `keg` (`items.jsonc`; `uses` is how many
people one goes through). They belong to nobody: they bowl over heroes and gang alike, and whoever hits one sends it the other way, on
their own side. Wires (`shock`) are dead for as long as there is water.

**Brakes.** A stage with a `brake` is a train:
`{"every":640,"tell":66,"halt":54,"dmg":6,"push":5.2,"call":"BRAKES! JUMP!","thrown":"ALL CHANGE!"}`. The cue `brake` pulls the cord,
and so does the timetable, `every` so many ticks of a fight with two or more of the gang in it (0: never; and never in a boss's
fight, who can do it himself: a move's cue with `"raise":"brake"`). `tell` ticks later the wheels lock. Whoever has their feet on
the deck is thrown `push` hard, to the right if it is more than 0, except whoever pulled the cord. Whoever is in the air stays
where they are, and a hero who was is paid for everybody else. The scenery (`mood.drift`) slows down, stands for `halt` ticks and sets off again.

**A house.** A stage with a `house` has an audience:
`{"patience":130,"wide":240,"quick":1.0,"throws":4,"item":"bottle","dmg":7,"daze":50,"call":"BOOO!","thrown":"TOUGH CROWD!"}`. While the
lights are out (`dark`) its follow-spot goes after the heroes. As soon as anybody, on either side, has been in it for `patience`
ticks, `throws` bottles come over the reader's head. The shadow of each finds its place first. They cost a hero `dmg`, and make one
of the gang, or their star, dizzy for `daze` ticks. In a house the light only comes back in its own time: knocking the star over does not help.
While it is dark the audience itself is seen in front of the stage, and grows restless as its patience runs out; it does not throw at a hero who is down or has just got up.

**Belts take orders.** `belts:turn` runs them all the other way, `belts:x1.8` faster by so much, `belts:0.5` at half
the speed they were built for (less than 0 is backwards), `belts:stop` stops them dead, `belts:jolt` does that for a
second, and `belts:go` starts them again. Whoever gives the order, a fight, a brain or a move, it is heard first: a klaxon,
a yellow lamp, and the arrows blink red the way it is going to be. Forty ticks later it happens, and a turn is eased. A
dead stop is not, and whoever stands on a belt goes on without it.

A `press` with a `rail` hangs at the end that is being fed. `rail` is how far it is to the other end, and
when the belts turn it runs there and turns round; it never bites on the way. A `keen` press does not wait for
its time if one of the gang is laid out under it, so putting them there is a plan and not a wager.

A boss under a press is shut in a tin of their own (`tin`), which costs them a fifth of their health or two and a half times
its `dmg`, whichever is more, and comes out of it again. It will not have the same boss again for seven seconds. When a boss
is finished on a stage with a railed press, the press comes for them, wherever they lie.

A fight can also `wait` some ticks after the last one, which is how several happen in one place, and say
that the floor is `whole` there, whatever `brink` says. With a `brink`, arrivals from the `left` and `right` leap the gap.

A `tie` ties the first two to come in to each other, whoever they are, and makes one boss of them:

    "tie": {"name":"THE BENDS","title":"TWO MEN, ONE BREATH","len":170,"dmg":13,"every":520,"first":40,"floors":[0.66,0.33],"call":"HEAVE!"}

| field | |
|---|---|
| `name`, `title` | On the card, and over the two bars |
| `len`, `color` | How far apart they can get, and what the line looks like |
| `every`, `speed`, `call` | How often they take a side of the road each and run the length of it with the line between them (0 for never), how fast, and what one shouts to the other first. Jump it |
| `first` | Ticks until the first run. With it the fight opens on the line: until they have run, blows ring off them and do not move them |
| `floors` | Shares of their health, the two together. No string of blows takes them past the next one: the line comes down the street first, and until it does nothing more is lost |
| `dmg` | What that does. Running into it at any other time, when it is tight, does two fifths of it; being dragged off your feet by the other one, more |
| `jump`, `cleared`, `caught`, `tripped`, `yanked`, `short`, `clash` | What is called out: before the line comes; over whoever jumped it, whoever it caught, and whoever ran into it; over the one who is pulled along, standing or running; and when their heads meet. Each has a default |
| `bleed`, `alone`, `last` | The share of their health whoever is left loses every second, down to a twentieth; what is written over them, and what they say |

Send one of them flying and the line takes the other along. Stop one in the middle of a run and the other finds the end of it.

A **lift** is a stage one screen long whose walls go by. Wall pieces with `"ride":"shaft"` stand on one another
in the order they are written, over and over, from the cue `rise` until the cue `top`; then the pieces with
`"ride":"top"` come down into place and it stops. Pieces without `ride` belong to the platform. Any wall piece
can wait for a cue with `when`, or leave at one with `until`; `glow` hangs a light on it, `[x, y, z]`, in
`glow_color`; `spin` turns it with a `glare`. `tower.jsonc` uses all of it, with the kits `shaft` (its `kind` is
`landing window works`), `hoist`, `lamproom` and `lens`.

A `bonus` round is a stage with no fights and one big thing to break:
`{"seconds":30,"score":10000,"spare":500,"call":"SMASH IT!","win":"scene","lose":"scene"}`. `spare` is paid
for every second left. `call` is shouted at the start. The big thing is a prop whose item has `half`.

## `shapes.jsonc`

Whatever is written in parts can be written out once and stand anywhere:

    {"banner": ["red box 0 1.95 0.12 0.21 0.62 0.012", "paper ball 0 1.52 0.15 0.035 0.035 0.03"]}

`"@banner 2.36"` in a list of parts puts one 2.36 m to the right; after x come y, z and a size, all
optional. It works in the `parts` of a piece of kit `made` and, between semicolons, in a `hat`, a piece of `gear` or a
`model` that begins with `:`. Shapes may be made of shapes. The words a part is written in are in
[SECOND.md](SECOND.md), section 3. `haymaker check` names every part it cannot read.

## `shell.jsonc`, `style.jsonc`, `hazards.jsonc`

Three small files most games leave to the kit.

| File | Holds | Read more |
|---|---|---|
| `shell.jsonc` | Other words for the engine's (`"words": {"DEFLECT!": "TURNED!"}`), the title's rows, names of long combos, which songs and scenes the screens use, looks for blows of your own | [EXTEND-shell.md](EXTEND-shell.md) |
| `style.jsonc` | The hand everything is drawn in: ink, weight of line, how bright the flats are, the paper, the frame of the page; `"comic": false` for a plain look | [EXTEND-look.md](EXTEND-look.md) |
| `hazards.jsonc` | The kinds of trouble a street can have: what each does, how it warns, how it is drawn | [EXTEND-place.md](EXTEND-place.md) |

## `story.jsonc`


`title` and `subtitle` are on the title page. `about` is a few plain sentences on what the game is: the built page carries
them for whoever finds it before playing.

`villain` is whose face is behind the hero on the cover.

`nodes` is the road: `panels` (pictures with text), `stage`, `choice` (each option names
the node it leads to, and `views` says what is seen of each: `cam` is place, height and nearness, `cast` is who
stands there, `lead` and `second` being whoever plays), `perk` (pick one of three tricks) and `credits`. `next` is where it
goes after. `scenes` holds the conversations. The `before` scene of a fight waits until one of those who speak in it has
walked in, so nobody talks out of an empty street. `mood` is the face a line is said with (`calm angry hurt laugh smug
shock sad grim`), and `then` the one it ends on. Mouths move with the words by themselves. A line whose `who` is `lead` is said by
player one, and if its text starts with `@` it is looked up in `lead_lines` so each hero
says it their own way.

A `panels` node is drawn as pages of a comic. Each panel is inked, then coloured, and stays on
the page while the next is drawn beside it. `art` is a scene and `text` its caption. Everything
else may be left out, and then the panels share the page among themselves:

| Field | What it does |
|---|---|
| `turn` | this panel starts a new page |
| `pane` | left, top, width and height on a page of 640 by 360 |
| `skew` | how far the left and right sides lean, how much the top and the foot slope |
| `cam` | what the camera is on: along the scene, up, and how near (`1` is the width of the page) |
| `burst` | how far people may step out over the border |
| `corner` | where the words go: `tl tr bl br` |
| `sfx` | a sound as the pen lands |
| `cast` | who is in it, in place of the scene's own people. `lead` and `second` are whoever plays, and each `other` is the next hero nobody plays |
| `slope` | how far the lens hangs above it, per metre away: `0.335` is the street's, `0.02` is eye level |
| `dark` | ticks before the great lamp of its scene comes on |
| `shade` | a clip: whoever plays stands in the light like that when it first comes round, black and as tall as the page |
| `say` | what whoever plays says in it: a key of `lead_lines` |

`picks` is what each hero does on the page where they are chosen, one blow at the glass: a `clip` and the tick of it
that lands (`at`); the `lens` as it lands (degrees round to their front, metres off, metres of them to be seen);
what that is aimed at from their head (`aim`, metres across and up); `on`, where the glass cracks (0 to 1 across
and down) and how far the cracks run; and `sfx`.

`ranks` are the marks for a fight, the best first. A mark asks for `taken` (whole bars of health lost at most), `falls`
(lives lost at most), `over` (seconds past the stage's own time at most; below zero is quicker) and `combo` (hits in a row
at least, once). What is left out is not asked, and the last one may ask for nothing. The clear screen says what the next one up needed.

`asides` are the narrator's. While a stage is played the engine keeps pictures of its best
moments, and the clear screen lays them out as a page with a line beside each. The kinds are
`big combo super blast splat over boss down last`; `{who}`, `{foe}` and `{n}` are filled in. No line is
used twice until all of its kind have been.

## `night.jsonc`

The Long Night, a game that is made up as it goes. One number makes the whole night, and the
same number makes the same night again. The clock runs from `from` to `to` (minutes past midnight)
in steps of `step`, one fight to a step.

| Field | What it does |
|---|---|
| `purse`, `grow` | what the first gang may cost, and how much more each one after it |
| `crowd` | how many may stand at once in the first fight and in the last |
| `harder` | how much tougher everybody gets with each fight |
| `rest`, `supper` | the share of lost health that comes back after a fight, and after one on the hour |
| `lives`, `spare` | lives to start with, and how many more on the hour |
| `trick` | a trick is offered every so many fights |
| `places` | streets to fight in: a `stage`, the spots along it, and cues for the start and the end |
| `gang` | who may come: `cost`, how often (`weight`), not before fight number `from`, and what they may carry |
| `hours` | who comes on each hour, one of a list. `a+b` brings two together |
| `odds`, `twists` | how often a fight has a twist, and the twists: who alone comes, what they carry, what stands about, `rain`, `stark`, extra `hazards`, cues |

## `scenes/<id>.jsonc`

The story's panels: a stage file with a `cast` of posed figures, a slow `pan`, a lighthouse
`beam`, and a `lens` (`[zoom, right, up]`, in metres) that frames the picture.

The engine asks for four by name: `title`, `select` (where heroes are picked), `ferry` (game over) and
`dawn` (credits). `title` stands in for any of the others that is not there.

`beacon` is a great lamp that cuts its light out of the page: `[along, height, seconds a turn, degrees wide]`. Whatever its
beam is on is printed in colour, and the rest in ink. The wall piece `beacon` is the tower to go with it, `out` when it is
dark. A wall piece with `go` moves along by itself, that many units a tick. In `sky`, beside `moon` (by `day` a sun), `moon_y` and `moon_r` say how high
it hangs and how big it is, and `moon_rise` how far it still has to come up while we look (below zero, from under the horizon).

## `tuning.jsonc`

How the whole game feels. Every value has a slider in the Workshop.

`beat` is the least number of ticks between two blows from a gang.
`rush` is how far one of them may storm in while the warning of a blow still shows; the last steps go
straight, so stepping aside works.
`press` is how many ticks a crowd may go without a blow before one
more of them goes in, at once and at a run (`haymaker crowd` prints how much of a fight is quiet), and `shove` how much further
than its `push` a blow sends an enemy who stays on their feet: the next link of a chain goes after them.
`stature` is how large people are drawn against the street, without changing a single rule: under 1 there is more room between them.
`crowding` is how many more than an encounter's `overlap` may still be standing when its next wave comes (an `overlap` of 0 stays 0: then the next wave waits for the last of this one, or for a lone survivor with less than `mob.early` of their health). `meet` is how far short of its place a fight begins: the first wave comes down the street to meet the heroes instead of waiting at the end of an empty walk. It never reaches further than `give`, and a boss, a fight with a scene `before` it and a `whole` one keep to their place. `jog` is how many ticks a hero walks down an empty street before breaking into a run unasked (0: never). `recoil` is how hard bystanders spring back when somebody next to them is sent flying, which opens the ring round whoever threw the blow.
`floored` is how long a hero lies on the floor, in ticks, and `rise` how much faster than drawn they get up. `haymaker lull` prints how much
of a fight lies in long pauses, and what everybody is doing in them. It also prints how many of them stand at arm's length of a hero on the floor, and how soon after getting up somebody has a go at that hero again. The hero's own `weight` counts for the shove, between .9 and 1.3.

`lid` is how high the feet of a flying body may go, so that it stays under the health bars, and `drop` how much faster it
comes down than it went up. `block` is what a blow on a raised shield does: both stand still for `hold` ticks and the
shield goes back `slide` units in `ticks`, up to `heavy` times that; the blow that breaks it stops everything for `shatter`,
sends the bearer back `fling` and slows the world for `slow`. `mob` is how a gang stands about: `elbow` is the air between two
who wait, `rear` how much further back behind one who is about to strike, `gasp` how far they fall back when somebody is sent
flying, `pinch` the least room between hero and edge for anybody to go there, `wing` how far a crowd may spill off the page.
Two of them nearer than `close` keep `lane` between them in depth (0 turns it off), nobody goes nearer than `reach` to hit
somebody, `sole` is the longest the last one waits between blows.

`prowl` is how far those who wait their turn pace up and down, and `ease` from how far off they do it with
their hands down: whoever has them up is coming. `duet` is what happens when two heroes strike the same body
within `window` ticks of each other: the second blow counts `dmg` times, the body flies (`push`, `lift`), both get `meter`, and
`call` is written over it, or `vice` if they stood on either side. A super does not count, and `window` 0 turns it off.

`spite` is for blows on somebody who is beaten and has not come down yet: `pay` points for the first, twice that for the second,
and the one that makes it `blows` is worth `last`, sends the body the length of the street (`push`) through whoever stands in
it, and shakes `drop` out of it. `blows` 0 turns it off.

`juggle_weight` is how much heavier a body in the air gets with every blow, and `juggle_scale` how much less each of them does than
the one before. `lunge` is how far a blow goes to meet whoever it is meant for, `[units, units a tick at most]`: `hero` and `foe` for the first
of a chain, `chain` for all after it. `flight` is how a launched body goes: `lift` and `again` are the speed
upwards where the hit names none, off the ground and for one more blow in the air; it leaves the fist `burst` times as fast as its push
and settles to `cruise` of it. `meter` is what fills the super meter, which is full at 100: `hit` for a blow that lands and `dmg` for every
point it does, `hurt` for every point taken, `parry` for a blow turned aside, `slip` for one dodged at the last moment, `back`
for something thrown that is sent back.

`insets` is how long the small close-up panels stay on the page in a fight, against the usual;
at 0 there are none. `lurk` is how far those who wait their turn stand in the dark and in the ink of the page, 0 to 1: whoever steps out of the row steps into colour. `frieze`, 0 to 1, goes all the way: ink and the shadow colour of the page, whatever they wear. It is off, because against a dark wall they are lost. `limp` is how loose a flying body is.
`give` is how far a fight may spill over the edge of its own room, in units, before the page stops following it: it never
reaches the ground of the next one. What a fighter's `anims.takes` and a kin's `bearing` do is in `ANIMATION.md`.

## `items.jsonc` and `perks.jsonc`

Weapons, food, money, things to break, things that are thrown. Tricks multiply stats
(`power hp speed meter throw weapon regain`) or switch on a rule (`shock_finish burn_air
blast_throw slow_dodge echo_parry thorns`). `item` puts something in the hero's hand on its card.

`show` is the trick played on its card, over and over: a real fight a few seconds long, with the real trick, and everybody told
what to do. `cargo test every_card` plays all of them with and without their trick and complains if there is no difference;
with `SHOW=1` and `--nocapture` it tells what happens in them, tick by tick.

| `show` | |
|---|---|
| `gang` | Who it is played on: `[fighter, in front, nearer, health]`. Behind the hero is below zero; health is a share, and 3 is somebody who will not go down |
| `play` | What happens: `[tick, who, what]`. `who` is 0 for the hero and 1 for the first of the gang. `what` is one of their moves, for the hero one of the `binds`, or keys: `+hit`, `+dodge+right`, `+right*60` for 60 ticks |
| `long` `still` | Ticks until it starts again, and the tick a card shows while it waits |
| `lens` | Where we look: in front of the hero, metres up, and metres to be seen from top to bottom. `follow` takes it along |
| `hp` `green` `meter` | What the hero starts with: health, health to be won back, super meter |
| `bar` | A bar on the card: `hp` or `meter` |

An item with `"reels": true` flies on a line. It drags whoever it catches back to the thrower,
unless the thrower is hit first. Deflect it and the line works the other way round.

| Field | |
|---|---|
| `butt` | How far it sticks out behind the hand, in units: the length of the joint `butt` |
| `line` | How long the line is |
| `haul` `home` | How fast it drags somebody, and how fast it comes back empty |
| `near` | How far in front of the thrower they are set down |
| `pulls` | The most `weight` it will drag |
| `coil` | Models for the rope on the back of whoever wields it, from a full coil to the last turn. They go through these as it runs out |
| `hang` | Where the coil hangs, in metres: behind the breastbone, and above it |
| `hangs` | Something that swings from it on a chain: `{"item":"wrecklamp","shut":"darklamp","at":[1.49,-1.2],"chain":0.36,"low":0.41}`. `at` is where from, in metres along it and across it from the hand; `low` is how far under its ring its weight is; `shut` is the item it looks like while the lights are out. It has weight and goes where the last swing sent it |
| `alight` | Stretches of it that burn: `[x, y, x, y]`, in the same metres. The flames stand up whichever way it is held |
| `light` | The light it gives whoever has it: `["#ff7a24", 190]` |

A hero throws it further than an enemy does. It goes over whoever is within reach already and
catches the first body behind them, or a crate, a barrel, a weapon, food or money if there is nobody.
Whatever is dragged knocks down everybody it is dragged through. Bosses, those who cannot be
grabbed, those with a shield up and those heavier than `pulls` stay where they are, and then the
shot's `"pull"` move is what happens: the thrower comes down the line at *them*, feet first, and its first hit is
the arrival. Without a `pull` the line lets go. It always comes home: a dodge, a jump or a special lets go of it too,
and it is back in the hand for the next blow.

A shot with a `fuse` runs along the floor for that many ticks instead of breaking on it, and belts carry it. Any blow sends
it back to whoever it came from, and then or at the end of its time it goes off.

A prop with `"half": [width, depth]` is big: nobody walks through it, and its `hp` counts damage and
not blows. `wears` lists the sculpts it goes through on the way down. The last one stays in the road.
Something a fighter with a `guard` holds up goes through its `wears` as the guard goes, an equal share each, and the last
one is what is torn out of their hands.

## `sounds.jsonc`

A sound is a stack of layers. Each has a `wave` (`sine tri saw square noise metal`), a pitch
that falls from one value to another (`f`) in `fk` seconds, and a decay `d`. A good hit is
four layers a hair apart: a crack (noise around 2 to 3 kHz, gone in 10 ms), a slap, a knock
around 300 Hz, and last a thump that drops in pitch. The first three are what a laptop or a phone
can play at all; the thump alone is silent there.

`duck` (0 to 1) is how far the music steps back for a moment to let the sound through. `climb` is
how many semitones it goes up with every blow of a combo, for the first eight.

### Voices

A sound with `say` instead of `layers` is a cry, and comes out of somebody's throat: cords, breath and five resonances
(`crates/synth/src/vox.rs`). `say` holds takes, a take holds syllables, and one take is picked each time.

```jsonc
"cry_pain": {"gain":0.40, "say":[
  [{"say":"vu", "h":0.06, "d":0.15, "f":[1.25,1.32,0.85], "top":0.15, "keep":0.15, "rough":0.45}]]}
```

| Field | What it is |
|---|---|
| `say` | the vowel it starts on and the one it ends on: `a` father, `o` thought, `v` strut, `e` dress, `i` kit, `u` book, `w` oo, `r` nurse |
| `f`, `top` | pitch at the start, the peak and the end, as shares of the speaker's own; where between 0 and 1 the peak is |
| `h`, `d`, `gap` | seconds of breath before it, of voice, and of silence after |
| `a`, `keep`, `amp` | seconds to full voice, what is left of it at the end, and how loud |
| `air`, `rough` | breath and gravel in it |

Every fighter gets their own set, from two fields of theirs: `voice` (1 for anybody, less is deeper and a bigger body) and
`mask`, the highest pitch in Hz that gets out from under whatever they wear over their face. The game asks for `cry_hup`
(putting your back into it), `cry_pain`, `cry_ko`, `cry_roar` (a super), `cry_hey` and `cry_laugh` (waiting their turn). A
fight has room for one or two voices at a time, and the worst thing happening gets it. `voices` in `tuning.jsonc` is how
loud they all are.

## `songs/<id>.jsonc` and `band.jsonc`

`band.jsonc` holds the instruments, built like a Mega Drive's: four operators and an algorithm
number. A song names its `tracks`, writes `parts` bar by bar, and plays them in `order`.
Tracks with `"stem":"battle"` join when a fight starts.

- Drums: one character per sixteenth. `X` hard, `x` normal, `o` soft, `,` softest, `.` rest.
- Chord tracks: the same letters, playing whatever is in `chords`.
- Bass: numbers are semitones above the bass note, and follow the chord's own third, fifth
  and seventh. `-` holds, `!` leans in, `?` is a ghost note, `~` slides.
- Tunes: note names, `E5 . . D5`.

The engine asks for these songs by name: `title select story over clear dawn`; one that is not there
is silence. Everything else is named by your stages.

## `anims.jsonc`

See [ANIMATION.md](ANIMATION.md). Enemies use these if they are there, and a fighter's own `clips`
can replace any of them: `flinch jeer dare limber spar goad` while they wait for a turn, `swipe` when a
runaway takes what lies about, and `crumple timber twirl sitdown splat` to go down for good.
