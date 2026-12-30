# How a foe fights, and how to make one of your own

All of it is data in the `brain` of `data/fighters/<name>.jsonc` and in
`data/tuning.jsonc`; the code that reads it is `crates/core/src/ai.rs`,
`guard.rs` (shields, bosses) and `berth.rs` (room in depth). No name of a
fighter appears in any of them.

## What happens every tick

`World::think` runs for everybody on team 1 who is free to move. In this order,
and the first that applies is the last that is looked at:

1. **Must.** Slide back behind a shield that was hit, make a move from `once`, run
   away (`flees`), haul a line, give a boss's `opener` or `answer`.
2. **May.** Is it their turn? See below.
3. **Would like.** A place to stand (`spot`) or a blow (`pick`).

Thinking costs little because step 3 is looked at again only every 9 to 18 ticks,
every 4 for whoever has a turn; between those they walk to where they last meant to go.

## Turns: who may attack

There is no director object. The rule is one number per hero and a flag on each foe:

- `tuning.attackers` (2) of a gang may have a turn at one hero at a time. Whoever is
  still in a blow counts. This is a ceiling: nothing adds one more.
- Whoever stands nearest on his side of the hero goes first. A second one on the same
  side waits behind; the turn to have is the one on the other side.
- A turn ends with the blow, or after 200 ticks.
- `beat` is the least time between two blows of the gang. `press` is how long a crowd
  may do nothing before whoever can go goes at a run.
- `brain.nerve` is how readily somebody takes a turn that is free. A `boss` always has one.
- Nobody hits a hero who is down or getting up.
- The last one standing always has a turn, waits no longer than `mob.sole` ticks
  between blows and does not pose while the hero is on their feet.

The next group of an encounter comes with `overlap` + `crowding` still standing. With
`overlap` 0 it waits for the fight to end, or for a lone survivor under `mob.early` of
their health. Whoever arrives when two or fewer are left arrives at a run.

## A temper

```jsonc
"brain": {
  "nerve": 0.8,     // 0 hangs back, 1 takes every turn
  "ring": 104,      // how near they wait; mob.rear is added behind somebody about to strike
  "evade": 0.3,     // chance to step out of a blow they can see
  "far": 0,         // over 0: fights from about that far off
  "tactics": [
    {"move":"jab","max":48,"weight":3,"cool":60},
    {"move":"dive","min":90,"max":200,"weight":1.5,"cool":140,"trick":true},
    {"move":"rage","max":70,"weight":4,"cool":160,"below":0.4}
  ],
  "barks": [[0.5,"THAT TICKLES!|AGAIN!"]],
  "last": ["LADS? ...LADS?"]
}
```

One tactic is drawn by `weight` from those whose `min`..`max` holds the distance and
whose `above`..`below` holds the share of health. `cool` is the wait afterwards. A
`trick` never comes twice running; `loose` needs a weapon at their feet; `dark` wants the
lights out (or on); `mouth` is for belts that end in a press. The distance they walk to
is the average of their tactics, so one long-range move with a lot of weight pulls
somebody out of reach of the short ones: give them `far`, or less weight.

A shield is `stats.guard` and the clip `guard`. Draw a clip `blocked` and it is played
whenever a blow lands on the shield; without it they slide back in the clip they had.
How hard, and what breaking it does, is `tuning.block`.

## A boss

`"boss": true` takes them out of the queue. Then:

| Field | What for |
|---|---|
| `opener` | A move made as soon as the talking is over, from where they stand. Pick one with a `windup`, so it is announced |
| `floors` | `[0.7,0.4,0.2]`: no string of blows gets past the next of these. The blow that gets there is cut short at it, and nothing touches them for 34 ticks |
| `answer` | The move they make then, and when their guard was broken. It needs `armor` |
| `juggles` | So many blows in the air and they come down, whatever is thrown |
| `once`, `calls`, `barks`, `cues` | A move, a gang, a line, a cue of the stage at a share of health |

A move in `once` counts as the answer to every floor above it, so the two do not follow
each other. Three floors about a quarter apart are a fight in four parts.

## Measure it

    haymaker bosses 6          how long, first blow, most lost in one go, helpless
    haymaker tail 5            what the last one or two do; bodies on one spot; blows at once
    haymaker lull 10 0.6       pauses
    haymaker play 20 0.6       lives, damage and seconds for every stage and hero

`bosses` is the one to look at after any change to a boss. In this game 40 to 60
seconds with a bot of skill .6 is a boss, and more than a third of the health gone in
one go is not.

## What is still in the code

- 200 ticks for a turn, 34 of safety on a floor, the ranges at which people hurry
  (`gait` in `think`): feel, and never needed to differ between two foes so far.
- Something a foe does that is not a move, a place to stand or a cue needs a line in
  `think`. Put it among the "must" ones, as a function that returns true if it did
  something, in a file of its own: `has_a_say` in `guard.rs` is the pattern.
