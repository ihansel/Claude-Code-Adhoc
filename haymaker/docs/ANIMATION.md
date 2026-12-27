# Posing and animation

`data/anims.jsonc` holds named **poses** and **clips**. Every fighter shares them. A
fighter file can add its own, or restyle one, under `"anims"`.

A pose sets channels. Anything you leave out comes from the pose named in `"p"`.

| Channel | What | Values |
|---|---|---|
| `o` | Whole body moved | x, y, z in body lengths |
| `r` | Whole body turned | spin, yaw, roll in degrees |
| `hip` | Pelvis | forward, height, side. Standing is about 0.97 high |
| `pel` `ch` `hd` | Pelvis, chest, head | yaw, pitch, roll. Yaw 0 faces the way they walk, 90 faces you |
| `hr` `hl` | Hands, from the base of the neck | forward, up, side, in arm lengths. `r` is the near side |
| `er` `el` | Where the elbows point | a direction |
| `fr` `fl` | Feet, from the ground under the hips | forward, up, side, in leg lengths |
| `kr` `kl` | Where the knees point | a direction |
| `tr` `tl` | Feet turned | pitch (toe down is positive), yaw |
| `gr` `gl` | Grip | 0 open, 1 fist |
| `wp` | Whatever they hold | angle (0 forward, 90 up), lean |
| `rod` | The same, if it is long and held in both hands | how much the left hand holds on (0 or 1), how far along the shaft it does (arm lengths, less than 0 is behind the right), how far the shaft is let out through the right hand, turned towards you |
| `face` | Face | mouth open, eyes shut, anger |
| `sq` | Squash and stretch | 1 is normal |

Put a plus in front of a name (`"+hip"`) to add to the pose instead of replacing it. One walk
then fits everybody's own stance.

As long as any number of `rod` is not 0 the thing is really held: the fists close round it, the left
arm reaches for its place on it by itself, and it turns with the pose instead of with the hand. For
one hand only leave the first at 0 and give the last a crumb: `[0,0,0,0.01]`. All four at 0 is
empty hands. Say `hl` anyway: it tells the elbow where to go. `wp` may go on past 360 for a whirl.

A clip is a list of keys:

    "jab": {"keys":[
      {"p":"guard","hip":[-0.03,0.87,0],"d":3},
      {"hl":[1.62,0.02,-0.02],"ch":[20,14,0],"d":6},
      {"p":"guard","d":4}]}

- `d` is how long the key lasts, in ticks. There are 60 a second.
- `n` glides to the next key instead of snapping. **Leave it out for a punch.** A key without it
  is left late and arrived at hard, which is why a fist looks thrown.
- `e` eases the glide: `in`, `out`, `io`, `snap`.
- A key starts from the key before it unless it names a pose.
- `"stride"` is how far one loop carries the body, in leg lengths. Feet that know it never slide.
- `"loop":true` goes round. `"wind":[x,y]` pulls hair and cloth, in metres a second.

### Your own way of walking

A fighter can have their own version of a shared clip without copying it:

    "walk": {"like":"strut", "as":"stance", "stride":1.16, "set":{"hl":[-0.36,-0.68,-0.02]},
             "add":{"+ch":[0,6,0]}, "sway":{"+hip":[0,0,0.06]}, "late":{"+ch":[0,0,9]}, "bob":{"+hip":[0,0.02,0]}}

| Word | What it does |
|---|---|
| `like` | The shared clip it starts from |
| `as` | The pose it is done from, instead of `guard` |
| `set` | Holds a channel still all the way through: a hand on a hip, a fish on a shoulder |
| `add` | Changes every key |
| `sway` | One way on one foot, the other way on the other: a waddle, a swagger, a limp |
| `bob` | Once with every step |
| `late` `dip` | The same as `sway` and `bob`, a quarter of a turn behind. Arms and shoulders that trail the legs belong here |
| `spin` | Turns whatever is in the hand by so many degrees a round. Use a multiple of 360 |

Anything else, such as `stride` or `wind`, replaces the original's.

The Workshop has the useful ones as sliders, under Fighters, "Ways of getting about", and sends the
fighter up and down the street while you drag them.

Shared ways of getting about: `walk`, `run`, `strut` (heel first, chest out), `prowl` (low, crossing
over), `stomp` (flat and heavy), `prance` (on the toes) and `scurry` (short and quick). They move the
feet and hips only, so everybody brings their own arms.

### Your own way of standing

Give a fighter a pose called `stance` and use it in `idle`, `walk`, `run`, `relax`, `dare` and `jeer`.
`guard` stays what punches start from and come back to; the engine joins the two. Judge a stance by
its outline: blacked out and thumb-sized, nobody else should fit it. Keep the hands off the face,
because the portraits are taken in `relax` (heroes) and `idle` (everybody else).

An enemy with a clip called `stroll` walks in it, hands down, for as long as it is not their turn: then a crouch means somebody is coming.

### The last one standing

When the last of a gang of three or more has been alone for half a second, with a little room, they
play `alone` once, say one of the lines in their brain's `last`, swallow, and come on. The clip ends in
24 ticks of swallowing: head up, head down, square up.

Two for the factory: `lurch` is what everybody does when the floor stops and they don't, and `sit` what the shift
does when nobody is left to tell them not to. A boss who has been in a tin plays `untin` on the way
out instead of `getup`, and one who `rides` belts plays `ride`.

`dazzled` is for whoever has had a lamp in the face: an arm up, a step back, and the other hand feeling for something that
is not there. Without it they play `stun`.

Something that `hangs` from what a fighter carries is never in a clip. It is a weight on a chain, and goes where the swing
sends it: a slow start and a hard stop is what makes a lamp fly up. To sweep something long along the street lay it nearly level (`wp`
about 10) and turn the whole body under it: the second number of `r`, all the way round to 360.

Anybody whose tool is taller than the page needs a wider picture for the moves that lift it: a cue with
`"shot":[0.9,0,0.5]` as it goes up and `[1,0,0]` when it is down again. Tallow's `call` and `smash` do.

An `idle` can be as long as you like. Give it a few breaths and then one thing only this person
does: a knife trick, a look over the shoulder, a pat on the belly.

## What the engine adds

You pencil key poses. The engine turns them into motion, sixty poses a second:

- **Lead and follow.** Hips go first, then the chest, then the hands. The head trails. Hands
  still land on the tick you wrote.
- **Springs.** Each part chases its track on a spring of its own, so a stop settles instead of
  freezing.
- **Joins.** Going from one clip to another carries the difference and the momentum over and lets
  them die away, hips first, hands last. A fist on its way round keeps going round. You never write
  a transition.
- **Turning round** is played, not flipped: eyes, then shoulders, then hips, in about seven ticks,
  with the coat coming after. The game itself turns at once, so nothing gets slower.
- **Following through.** Standing about, walking, running and in the air, the head, the hands and
  whatever is held trail behind a change of speed and swing past when it stops. Blows are left alone.
- **Stopping.** Let go of a run and the `skid` clip plays while the speed goes. `"slide":true` on a
  clip lets its feet slide. How far is `skid` in `tuning.jsonc`.
- **Feet stay where they are put.** A foot on the ground is nailed to it, whatever the body above
  does. When the pose wants it more than a hand's width away it lifts and steps there. Any foot
  written lower than 0.035 counts as down. A foot that is pulled off its place steps after it. `cargo run -p haymaker-cli -- feet` lists the clips whose
  feet still slide.
- **Hands hold on.** In a clinch and in a throw, hands go to the body they are holding, and whoever
  is held claws at the arms.
- **Wind-ups strain.** While `windup` runs the body keeps going a little past the pose you drew,
  and trembles just before it lets go. The pose held is the last one before the first hit.
- **Held blows breathe.** During the freeze of a hit, both bodies creep on by about one tick.
- **Hair and tails** hang on chains and are simulated.
- **Coats and aprons** are woven sheets with pleats, a lining and a hem, hung on five chains that
  pull on each other. They swing with the body, lie over the thighs and show their lining when
  they fly.
- **Hits** bend whoever takes them, at the place they were struck, on top of any clip.
- **Bodies go limp.** Whoever is sent flying or lies on the ground keeps to the drawn pose only
  loosely. Hands, feet and head have a weight of their own: they stay behind when the body leaves,
  swing round when it spins, and slap the ground after it. You draw one fall and never see the
  same one twice. `limp` in `tuning.jsonc` says how much; at 0 you get exactly what you drew.

## Going down for good

Somebody beaten without being sent flying goes down in one of five ways, never the same twice
running: `crumple timber twirl sitdown splat`. The ticks on which the knees and then the rest
reach the ground are in `ENDS` in `core/src/sim.rs`, for the sound and the dust: change a clip's
timing and change them too. `splat` is the rare one, out of the street and into the page. In the
browser's console, `HM.cmd({do:"ko",way:"timber"})` puts an enemy down that way.

## What makes a hit read

1. **Wind up the other way.** Hips and chest turn away first, for 3 to 9 ticks.
2. **Hold the full stretch.** The contact key is the longest one in the clip.
3. **Move the hips, not only the arm.** `hip` forward, `ch` yaw through 60 degrees or more.
4. **Lift a heel.** `tr` 40 to 55 on the back foot sells the weight.
5. **Come back slower than you went.**

The Workshop's Moves tab plays a move over and over while you change it, at any speed.

## Taking a blow

What somebody does when hit says more about them than how they hit. `anims.jsonc` has eight ways of
it, each in four clips: `hit_high`, `hit_turn` (round the side), `hit_low` and `blown` (off the feet).
A fighter picks one with a word:

```jsonc
"anims": { "takes": "ox", "poses": {}, "clips": {} }
```

`boxer` rolls with it, `ox` stands where he stood and only the head goes, `reed` whips back from the
hips, `staff` has the weapon knocked wide, `imp` leaves the floor, `diva` makes a scene, `lord` is
moved without bending. Leave it out for a brawler. Three more are the same for everybody, unless a fighter
has one of their own: `hit_leg` for a blow below a third of their height, `hit_up` for a knee, an elbow or
a head under the chin, and `hit_out` for the third blow without a pause: nobody at home, and the
legs have not been told. The rest goes by where the blow lands: the middle folds, the head goes back. A new one is four clips called `hit_high_yours`
and so on. To change one thing only, write `"hit_high":{"like":"hit_high","add":{…}}`, which starts
from whatever `takes` says. The first key is the picture: it is held for as long as the blow is, and
goes on a little by itself meanwhile, further from the pose at rest.

Off the feet, a body leaves the fist at 1.8 times its speed and settles to 0.6 of it, so it goes as
far as it ever did and looks three times as hard (`cruise` in `sim.rs`).

## Three ways to run

`run` for most people, `run_heavy` for those who never leave the ground, `run_low` for those who
nearly touch it. `"run":{"like":"run_heavy","stride":1.4,"add":{…}}` makes one of them somebody's own.

## Bearing

One of a gang (`kin`) can carry themselves in their own way without a clip of their own:

```jsonc
{"hat":"bucket", "bearing":{"+hip":[0,0.08,0], "+ch":[0,20,0], "+hr":[0.4,0,0]}}
```

Channels are written with a plus and laid over standing, walking and running. Legs count only while
they stand still, and none of it once a blow is on its way.
