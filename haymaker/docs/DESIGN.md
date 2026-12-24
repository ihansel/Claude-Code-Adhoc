# What makes these games fun, and where it lives here

| From | The idea | Where to change it |
|---|---|---|
| Final Fight | A blow freezes both people for a moment. Bigger blows freeze longer | `hits[].stop`, `hitstop` in tuning |
| Ours | The blow that ends a fight gets a page to itself: whoever threw it, whoever took it, and the street between them in black and white | `Ev::Last` in the core, `d_last` in `screens.rs` |
| Final Fight | Walk into somebody to grab them. A thrown body is a weapon | `binds.throw_*`, `bowl` |
| Final Fight | Enemies circle and take turns, so a crowd is a puzzle | `attackers` in tuning, `brain.ring` |
| The Punisher | A combo that ends the way you point: launch, or knock flat | `binds.finish_lift`, `finish_push` |
| Knights of the Round | Tap dodge just before a blow lands to deflect it. Heavy blows cannot be deflected | `parry_window`, `hits[].heavy` |
| Cadillacs and Dinosaurs | Running attacks, and weapons that run out | `binds.dash`, `uses` in items |
| Streets of Rage 4 | A special costs health that turns green, and hitting people wins it back | `cost_hp`, `regain` |
| Streets of Rage 4 | Walls bounce bodies back into the fight. Each juggled hit makes them heavier | `wall_bounce`, `juggle_weight` |
| Shredder's Revenge | A dodge with real safety, and a super meter that fills by fighting | `dodge_invuln`, `cost_meter` |
| Absolum | Pick one trick of three between stages, and choose your road | `perks.jsonc`, `choice` nodes |

## Rules the engine keeps

- **Enemies always warn.** Every enemy attack starts with a wind-up that flashes. If a hit
  feels unfair, lengthen `windup` before you lower `dmg`.
- **Your press counts.** A button pressed up to `buffer` ticks early still works.
- **You can always leave.** Dodge cancels out of your own combo.
- **Depth is forgiving.** You need to be within `depth_range` of the same line, not on it.
- **The last enemy matters.** The final blow of a fight slows time.
- **The music knows.** Each song has a walking half and a fighting half, and the second
  joins when a fight starts.
