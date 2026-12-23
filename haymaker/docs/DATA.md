# The data files

Everything is JSON with `//` comments. A field you leave out takes its default. A field the
engine does not know is refused, with the file and line, so a typo cannot hide. In the
Workshop the game keeps running on the last version that made sense.

Lengths are pixels at 640 x 360. Times are ticks, 60 a second. Speeds are pixels a tick.

## `fighters/<id>.jsonc`

| Field | |
|---|---|
| `name` `title` `bio` | Shown on screens and health bars |
| `hero` | Players can pick them. Anybody can be played in the Workshop |
| `order` | Place on the select screen and in the cast roll |
| `base` | Copy another fighter first. Then write only what differs |
| `look` | `build` (proportions, 1 is average), what they wear, `palette` |
| `tints` | Named sets of palette changes: the classic recoloured tougher version |
| `stats` | `hp walk run depth jump power weight poise grab score`. `poise` is how much they shrug off before flinching |
| `binds` | Which move answers which input |
| `moves` | See below |
| `brain` | How they fight when nobody is holding the pad |
| `wields` | An item that never leaves their hand |
| `color` | Their colour in the HUD and in their trails |
| `anims` | Own poses and clips, same format as `anims.jsonc` |

Palette colours are `"#c2452f"`, or `"#c2452f .3"` for a shine from 0 to 1, or
`"#ffd84a .9 .6"` to glow as well. Colour changes are instant. Changes to `build` or
clothes redraw the fighter.

### Moves

    "hook": {"clip":"hook","name":"LIVER SHOT","trail":"hand_l",
      "glide":[{"at":2,"to":7,"vx":2}],
      "cues":[{"at":2,"sfx":"whoosh"}],
      "hits":[{"at":4,"to":9,"joint":"hand_l","r":15,"dmg":9,"stun":22,"push":2.6,"stop":8,"react":"low"}],
      "cancel":10}

| Field | |
|---|---|
| `clip` `speed` | The animation, and how fast it plays |
| `windup` | Ticks spent on the first pose before it starts. The warning an enemy gives |
| `hits` | Each has a window (`at` to `to`), a `joint` it follows, a radius `r`, and what it does |
| `react` | `high` snaps back, `low` folds over, `launch` flies, `slam` spikes down, `stun` dizzies |
| `stop` | Ticks both people freeze on contact. Most of the weight of a blow is in here |
| `push` `lift` | Speed given to whoever is hit |
| `glide` | Steps and leaps: velocity over a window |
| `cancel` | From this tick on, a landed hit can flow into the next move |
| `armor` `invuln` | Windows in which blows do not stop it, or do not touch it |
| `cost_hp` `cost_meter` | Specials and supers |
| `throw` | For throws: the path the body takes (`[tick, x, y, angle]`), when it is let go, how fast |
| `shot` | Something thrown or fired: an item, and how |
| `then` | A move that follows by itself if this one lands |

Joints: `hand_r hand_l foot_r foot_l knee_r elbow_r head chest around item`.

### Brains

`nerve` is how readily they step in. `ring` is how far off they wait for a turn. `far` makes
them fight from a distance. `evade` is the chance to sidestep. `tactics` lists moves with the
distances they suit, a `weight`, and a `cool` rest after. `boss` ignores the queue. `barks`
are lines shouted at health marks. `calls` brings friends.

## `stages/<id>.jsonc`

| Field | |
|---|---|
| `name` `place` `clock` | The card at the start |
| `length` `depth` | Size of the walkable street |
| `mood` | Light, haze, sky, rain, wind, wet floor, storm, `drift` for stages that move |
| `floor` `sky` | `asphalt deck flags water void`, and `night stormsky` |
| `far` `mid` | Scrolling backdrops: `skyline harbor sea rooftops` |
| `wall` `front` | Scenery behind the fight, and in front of it |
| `lamps` | Real lights: they light the fighters. `mode`: `steady buzz flame ember pulse` |
| `props` | Things to break. `holds` is what falls out |
| `hazards` | `shock steam wave`, on for `on` ticks out of `every` |
| `encounters` | The fights |

Scenery kits: `shop alley warehouse icehouse tramcab boxcar rail tunnel parapet hut lighthouse
post nets bollards arch ferry reef beacon`. Each takes `x`, `w` and a `color`. Many take a
`sign`, a `neon` colour, and more: look at how the shipped stages use them.

A fight starts when the camera reaches `x`. `waves` is a list of lists of arrivals:
`{"who":"grit","tint":"brack","from":"drop","x":300,"delay":20,"item":"pipe","hp":1.2}`.
`from` is `left right drop door sea wait`. The next wave comes when `overlap` are left
standing. `before` and `after` name conversations. `start` and `end` raise cues: `thunder`,
`lamp`, `music:<song>`, or `music:boss` for the stage's own `boss_music`.

## `story.jsonc`

`nodes` is the road: `panels` (pictures with text), `stage`, `choice` (each option names
the node it leads to), `perk` (pick one of three tricks) and `credits`. `next` is where it
goes after. `scenes` holds the conversations. A line whose `who` is `lead` is said by
player one, and if its text starts with `@` it is looked up in `lead_lines` so each hero
says it their own way.

## `scenes/<id>.jsonc`

The painted pictures: a stage file with a `cast` of posed figures, a slow `pan`, and a
lighthouse `beam`.

## `tuning.jsonc`

How the whole game feels. Every value has a slider in the Workshop.

## `items.jsonc` and `perks.jsonc`

Weapons, food, money, things to break, things that are thrown. Tricks multiply stats
(`power hp speed meter throw weapon regain`) or switch on a rule (`shock_finish burn_air
blast_throw slow_dodge echo_parry thorns`).

## `sounds.jsonc`

A sound is a stack of layers. Each has a `wave` (`sine tri saw square noise metal`), a pitch
that falls from one value to another (`f`) in `fk` seconds, and a decay `d`. A good hit is
three layers: a click, a slap of noise, and a thump that drops in pitch.

## `songs/<id>.jsonc` and `band.jsonc`

`band.jsonc` holds the instruments, built like a Mega Drive's: four operators and an algorithm
number. A song names its `tracks`, writes `parts` bar by bar, and plays them in `order`.
Tracks with `"stem":"battle"` join when a fight starts.

- Drums: one character per sixteenth. `X` hard, `x` normal, `o` soft, `,` softest, `.` rest.
- Chord tracks: the same letters, playing whatever is in `chords`.
- Bass: numbers are semitones above the bass note, and follow the chord's own third, fifth
  and seventh. `-` holds, `!` leans in, `?` is a ghost note, `~` slides.
- Tunes: note names, `E5 . . D5`.

The engine asks for these songs by name: `title select story over clear dawn`. Everything
else is named by your stages.

## `anims.jsonc`

See [ANIMATION.md](ANIMATION.md).
