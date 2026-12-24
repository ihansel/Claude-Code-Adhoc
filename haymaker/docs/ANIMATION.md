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
| `face` | Face | mouth open, eyes shut, anger |
| `sq` | Squash and stretch | 1 is normal |

Put a plus in front of a name (`"+hip"`) to add to the pose instead of replacing it. One walk
then fits everybody's own stance.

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

    "walk": {"like":"walk", "stride":1.16,
             "add":{"+ch":[0,6,0]}, "sway":{"+hip":[0,0,0.06],"+ch":[0,0,9]}, "bob":{"+hip":[0,0.02,0]}}

`like` names the shared clip. `add` changes every key of it. `sway` leans one way on one foot and the
other way on the other: a waddle, a swagger, a limp. `bob` comes with every step. Anything else,
such as `stride` or `wind`, replaces the original's.

An `idle` can be as long as you like. Give it a few breaths and then one thing only this person
does: a knife trick, a look over the shoulder, a pat on the belly.

## What the engine adds

You pencil key poses. The engine turns them into motion, sixty poses a second:

- **Lead and follow.** Hips go first, then the chest, then the hands. The head trails. Hands
  still land on the tick you wrote.
- **Springs.** Each part chases its track on a spring of its own, so a stop settles instead of
  freezing.
- **Joins.** Going from one clip to another carries the difference and the momentum over and lets
  them die away. A fist on its way round keeps going round. You never write a transition.
- **Feet stay where they are put.** A foot on the ground is nailed to it, whatever the body above
  does. When the pose wants it more than a hand's width away it lifts and steps there. Any foot
  written lower than 0.035 counts as down. `cargo run -p haymaker-cli -- feet` lists the clips whose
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
