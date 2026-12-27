# What makes these games fun, and where it lives here

| From | The idea | Where to change it |
|---|---|---|
| Final Fight | A blow freezes both people for a moment. Bigger blows freeze longer | `hits[].stop`, `hitstop` in tuning |
| Ours | The blow that ends a fight gets a page to itself: whoever threw it, whoever took it, and the street between them in black and white | `Ev::Last` in the core, `d_last` in `screens.rs` |
| Ours | Mid-fight the page finds room for one more picture: a slanted inset with a second camera on the same moment. Your eyes when you turn a blow aside, a jaw meeting a fist, a boss's glare before a heavy blow (which is also a warning), a boss who has just lost half of everything. It looks for the emptiest place on the page and stays away if there is none | `inset.rs`, `insets` in `tuning.jsonc` |
| Ours | The engine keeps pictures of the best moments of your fight, and the clear screen lays them out as a comic page with a narrator beside them. What was a slideshow is drawn panel by panel, inked and then coloured, and every change of screen is a page being turned | `leaf.rs`, `asides` in `story.jsonc` |
| Ours | True black and the brightest paper belong to people. Behind the lane, up to the height of a head, a wall has half its contrast, so a fight reads with your eyes half shut | the quiet in `set.frag` and `grade.frag` |
| Frank Miller's Sin City | Three is a crowd: those who wait their turn are ink with an edge of lamp light, a face and a hand, and whoever steps into colour is coming for you | `lurk` (and `frieze`, off) in tuning, `uDusk` and `uFrieze` in `body.frag` |
| Ours | Whoever is hit is drawn where the knuckles are on them, an uppercut takes the chin along, and what sent them decides how they fly: a lift, a shove, a boot in the middle, a hook round the side, or the one that finds them already up there | `Crew::meet` in `view.rs`; `tumble`, `blown`, `folded`, `wound` and `juggled` in `anims.jsonc` |
| Final Fight | Walk into somebody to grab them: a fist in the collar at arm's length, the other one cocked, and their face where you can see it. A thrown body is a weapon | `binds.throw_*`, `bowl` |
| Final Fight | Enemies circle and take turns, so a crowd is a puzzle | `attackers` in tuning, `brain.ring` |
| Final Fight, and everybody who has made one since | A big brawl is a shape: a ring that waits, one from each side who comes in, room round whoever's turn it is. Send one of them flying and the ring opens; catch three at once and they go three ways | `place` in `ai.rs`, `separate` and `count_in` in `sim.rs` |
| The Punisher | A combo that ends the way you point: launch, or knock flat | `binds.finish_lift`, `finish_push` |
| Knights of the Round | Tap dodge just before a blow lands to deflect it. Heavy blows cannot be deflected | `parry_window`, `hits[].heavy` |
| Cadillacs and Dinosaurs | Running attacks, and weapons that run out | `binds.dash`, `uses` in items |
| Streets of Rage 4 | A special costs health that turns green, and hitting people wins it back | `cost_hp`, `regain` |
| Streets of Rage 4 | Walls bounce bodies back into the fight. Each juggled hit makes them heavier | `wall_bounce`, `juggle_weight` |
| Final Fight | Thirty seconds alone with somebody's car, and the owner's friend finding out | `stages/parking.jsonc`, `bonus` |
| Shredder's Revenge | A dodge with real safety, and a super meter that fills by fighting | `dodge_invuln`, `cost_meter` |
| Frank Miller's Sin City | A singer in a red dress has the lights cut. The page goes to ink and paper, and one spot looks for you | `stages/mermaid.jsonc`, the `dark` cue |
| Streets of Rage | A lift with no walls. Throw them past the edge: they stand on nothing, notice, and go | `stages/tower.jsonc`, `brink`, `lift` |
| Frank Miller's comics | The great lamp comes round, and whoever it passes is black ink on bare paper | `stages/tower.jsonc`, the `glare` hazard |
| Will Eisner's The Spirit | The name of the stage stands in the street in letters as tall as you are. Punch them to pieces, or let the gang do it | `bill.rs`, a stage's `name` |
| Every cartoon with a factory in it | Belts that carry the fight along, and a press at the end that makes tins of the gang. The tin has a portrait on it, and you can throw it | `stages/cannery.jsonc`, the `belt` and `press` hazards |
| Chaplin's Modern Times | The boss runs the factory floor and not the fight. She turns the belts round, stops them dead, and rides them with her arms folded; the way to beat her is her own machine | `fighters/ma.jsonc`, the `belts:` cues, `belts.rs` |
| Knights of the Round, two bosses at once | Two divers on one air hose. It trips you, they mow the road with it, and it is how you beat them: whatever sends one of them flying takes the other along | `stages/undercroft.jsonc`, `tie`, `tether.rs` |
| Frank Miller's Sin City | The boss of Gallows Point owns the black and the white. Shut, his lamp leaves you two slits and an edge to go by; open, it makes holes in bare paper of whoever looks at it. Turn your back, or stand behind one of his own. When he breaks it, all the colour he has kept from you comes at once | `fighters/tallow.jsonc`, `beam`, the `dark` cue, `wreck.rs` |
| Every story about wreckers | He waves a boat in, and it comes. You are shown the lane, and so is he; the way to beat him is to have him stand in it | a stage's `reef`, `ship:call`, `hull.rs` |
| Every crane in every dockside level that never dropped anything | The catch. It swings over the street, its shadow under it, and the rope goes to a winch at the wall. Hit that, or throw somebody into it, and the gang has half a ton of mackerel on it, and then slips on it | `stages/fishmarket.jsonc`, `hoists`, `hoist.rs` |
| Fight'N Rage's overkill | A beaten man who has not come down yet can be kept up. Each blow pays more than the one before, the fourth sends him through his friends and shakes the purse out of him. Nobody has to; that is the point | `spite.rs`, `spite` in `tuning.jsonc` |
| Two people at one cabinet | Somebody who came alone can take a partner along. They keep to the far side of the street, find somebody of their own to hit, leave the last one and the boss to be shared, come when you are held, and leave you the dumplings if you need them more. Two blows on one jaw are worth more than two blows | `bot.rs` (`pal`), `duet.rs`, `duet` in `tuning.jsonc` |
| Every lift fight there has ever been | This one hangs on ropes. It goes down where people stand, so the hero steers it by standing somewhere; whoever is on their back slides. When the last of them come aboard one of the ropes goes, and half the gang leaves by the side without a hand laid on them | `stages/tower.jsonc`, `sling`, `sling.rs` |
| The Undercroft, all of it | The sluice. A wall of water, then a street that is a river: whoever is down floats off, and kegs come through the crowd. Hit one and it is yours | `stages/undercroft.jsonc`, `sluice`, `sluice.rs` |
| Every fight on a train | The brakes. Whoever stands goes flying, whoever jumped lands among them; and the Conductor has his hand on the cord | `stages/tram.jsonc`, `brake`, `house.rs` |
| Every comedian who ever died on a stage | Lorelei has the lights cut, and the spot is after you. So are the bottles, for whoever is in it: she is no safer there than you are | `stages/mermaid.jsonc`, `house`, `house.rs` |
| Every fishing story | A hero with a harpoon on a line. She hauls the light ones in and is pulled feet first into the heavy ones | `fighters/marlowe.jsonc`, `wields`, `reels` |
| Absolum | Pick one trick of three between stages, and choose your road | `perks.jsonc`, `choice` nodes |
| Absolum | The Long Night: twenty-four fights nobody wrote, no second go, and a trick every half an hour | `night.jsonc`, `night.rs` |

## Rules the engine keeps

- **Enemies always warn.** Every enemy attack starts with a wind-up that flashes, and none lands
  in under a quarter of a second. If a hit feels unfair, lengthen `windup` before you lower `dmg`.
- **One from each side.** Enemies who are not attacking keep to posts around you, a body apart,
  and pass behind your back, not through you. Two of them never start within half a second
  of each other, and none starts on a hero who is in the air or dizzy. Bosses do as they like, unless they are `fair`. Those who wait jeer, dare, loosen their shoulders, shadow-box or wave you on (never the same as a neighbour), and flinch when a friend is hit.
- **You are in front.** The hero is inked last, over anybody who has got between them and the
  viewer, and those who only wait step out of the front of the picture.
- **Faces are seen.** Nobody's own guard hides their eyes: a hand held up between a face and the
  viewer is drawn a little lower, or a little higher.
- **Your press counts.** A button pressed up to `buffer` ticks early still works.
- **You can always leave.** Dodge cancels out of your own combo.
- **Depth is forgiving.** You need to be within `depth_range` of the same line, not on it.
- **The street is a weapon.** Knock somebody into steam, a wave or a live wire and it counts
  for more than walking into it.
- **The last enemy matters.** The final blow of a fight slows time.
- **The music knows.** Each song has a walking half and a fighting half, and the second
  joins when a fight starts.

## Speed

Press the key above Tab at any time for the gauge: what the rules, the drawing orders and
each part of the picture cost, on your own machine. **Workshop → Play → Speed → Measure
this machine** fills the pier with thirteen fighters and writes down the result.

- The scene is drawn from the front to the back, so nothing is painted that somebody then
  stands in front of.
- The page is told only what changed since the last order it was given, and reads numbers
  where they lie in the engine's memory. Hardly anything is left to sweep up.
- People come in three finenesses, picked by how many pixels a millimetre of them gets.
- When frames run long the picture is drawn smaller, as a trial. If that did not make them
  shorter the picture goes back to full size: a 50 Hz screen, a phone saving its battery or
  a busy processor is not helped by a blur. `crates/core/src/pace.rs` has the reasoning and
  the imaginary machines it is tested on.

## Room to be seen

Three rules keep a crowded page legible, all in `separate` (`crates/core/src/sim.rs`) and all in the
rules of the game rather than the picture, so that what is seen is what can be hit:

- Whoever is in the middle of a blow, or of falling over, is not moved; everybody else makes room.
  A body knocked into the next one takes his place.
- Two who walk opposite ways pass one behind the other. They used to hold each other up like people
  in a doorway, and that alone was most of the pile-ups.
- A blow puts its victim at arm's length (`arm`), more for broad people, and some of the way at once.

### A big brawl

Five and more are not a bigger fight but another one, and it has rules of its own.

- **Whoever has a good place keeps it.** Heaps are made by people who walk, not by people who wait: when everybody has a place
  by formula, every step of the hero sends the whole crowd through itself. So each of them looks for the cheapest place there
  is (`World::spot`): near where they are, clear of everybody else, on both sides and over the whole depth of the floor, no
  further off than a crowd of that size needs. Mostly that is where they are standing.
- **Nobody goes in through a friend** who is being beaten: from the other side, or not yet. With six and more, somebody with a
  long reach may join the two whose turn it is.
- **They have eyes.** Whoever walks goes round people, behind them where there is room, and slows down for whoever walks
  ahead. Whoever comes in through a door does not come in on top of whoever is standing in it. When the hero walks past
  somebody, that is his side now.
- **The ring breathes.** For a moment after somebody was sent flying everybody else stands further off (`GASP`).
- **One blow, several people.** The next in line is hit a body further on, and thrown a little further, a little lower and into
  another lane. In the air, and rolling to a stop, they part. But only as far as the next blow still reaches: room to be seen
  must never be room to get away, and `three_at_once_go_three_ways` holds the game to it, supers above all.
- **Everybody comes down where there is floor.** A body in the air knows where it is going to lie (`World::landing`), and
  drifts to a lane where nobody lies yet (`World::strew`). If it still has the force to knock somebody down, it drifts at
  him instead: nobody sees it, and everybody feels like a good shot. What comes back off the edge of the page bowls too.
- **The eye steps back** for more than four, and the wings of the crowd may stand that much further out (`World::wing`).
- **Whoever matters is cut out.** With somebody close behind them the hero gets a line of bare paper all round, whoever is
  fighting them a thinner one, and those who wait go down another value (`halo` and `dusk` in `view.rs`).
- **Three at once is worth something**: a word, points and meter, and time to see all of them go (`Ev::Swept`).
- Nobody is worn by anybody: a hero and a foe keep `28` units between them if the foe can be caught hold of, and more than their two
  half widths if not. Whoever swings keeps their feet and the other gives way. The fallen slide clear of whoever felled them, and a
  hero with the edge of the page behind them steps over the body. Bosses walk through barrels.
- A boss's card slams in as they come through the edge of the page, before a blow is struck: the eyes, then all of them, then a laugh.
  68 ticks, and no shock hazard goes off while somebody is making an entrance.
- A name card waits for a street with four people or fewer in it and a corner with nobody in it, and goes when somebody walks
  under it. A count of hits changes sides, or shrinks and moves up. Scenery that only hangs there never hides a hero.

`haymaker brawl` measures all this from the limbs as they are drawn: how often three or more bodies are one heap, who is hidden,
who is trodden on, and how often three went flying at once.

A fight's place has some give (`give` in `tuning.jsonc`): the page follows its heroes that far past
either side, and never lets one stand within a metre and a half of its edge while there is street to
spare on the other.

White flashes are rationed to two bodies a second and one panel (`Fx::pale`, `Fx::panel`), and a
flurry in black and white gets one star in three.

Where the page can go no further, the eye does: `Run::past` says how much street is left beyond it, and the walls that
bodies bounce off move out as far, so nobody is ever pinned to the edge of a picture. Nobody wears anybody: two who are
awake keep a body's width, a boss always. Before a boss says a word, the heroes take two steps back. Lettering looks for
the heads as they are drawn, not where a head would be on somebody standing up straight, and slides off one that comes
up under it.

A figure in the street is drawn with half the lines of a portrait (`few` in `body.frag`): one flat, one black, and the
folds that say how the body is bent. And every floor has something large lying across it that is never seen itself.

**The slab.** Miller's figures are cut out against something. Behind every fight there is one hard slab of light, thrown
from above the page: in it the wall is paper and line, outside it the ink closes in. Scenery reaches `grade.frag` as bare
values, so this costs a few sums a pixel and never touches a person. `Crew::shine` keeps it: slow to follow, wide enough
for whoever is there, opened like a shutter when the first of them has come in. Its brightness never changes during a fight:
it was once held back while the page moved, and that read as a lamp with a loose wire. Nobody is struck outside it. Each
stage has its own shape (`mood.light`, drawn by `slab` in `grade.frag`): blinds, an open door, the mouth of a vault,
headlamps, a slanting beam, a follow spot. On the ground it is always a pool. It is also why the lit half of a body is lighter than it was and the other
half blacker: they are now seen against paper.

**One black for a whole figure.** A body in the street is not shaded muscle by muscle. `body.frag` asks how far each point
lies ahead of or behind the middle of the body (`ahead`): what reaches for somebody is one flat of colour, what is behind
is one black, and folds, seams and thrown shadows are nearly dropped (`few`). White things and signature colours keep
their light. A portrait is still drawn with all its lines. When the lamps go out (`dark`), whoever stands in the one light
left has all their colours, and everybody else a dim flat of theirs.

**Heads.** Kept small on purpose. A fifth larger was tried, so that faces would read from across the street; they did,
and the fighters looked like toys. Shoulders make these people, not heads.

**One in front, one behind.** Of two fighters who overlap, the one behind goes down a value, as do those waiting their
turn, so a heap of people stays a heap of *people*. Whoever is struck flares in their own colours for two ticks and keeps
their blacks; only the great impact pages make paper of anyone.

