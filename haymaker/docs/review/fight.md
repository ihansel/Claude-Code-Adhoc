# Fight design, AI and director

Numbers: bot of skill .6, all stages and heroes, old = 4f16f19, new = this branch. Commit ae5c8ab unless said otherwise.

## What is good and should stay

- Fighters are data. No fighter's name occurs in ai.rs, guard.rs, berth.rs, crowd.rs or hit.rs; a new foe is a JSON
  file with weights, ranges and thresholds. That is the part another game takes as it is.
- No director object. Turns are a flag on each actor and one ceiling in the tuning. It costs nothing, it cannot get
  out of step with the actors, and it replays to the bit.
- Decisions are staggered (every 9 to 18 ticks), movement is not. That is why a tick costs 2 us with a full street.
- Warnings are part of the move (`windup`), not of the AI, so nothing can attack without one.

## Wrong, by consequence

1. **A fight died with its last two men.** FIXED. A ceremony in the way: the last one lost his turn, posed, then queued
   for a turn against nobody. The last one's next blow: median 8 to 3 ticks, 90% 30 to 15. Pauses over a second with one or two
   left: .37 to .11 s a fight. Nothing at all going on: 27% to 23% of that time. NOT better: `lull`, which counts any
   45 ticks without an enemy's blow, went from 45.4% to 47.0% of a fight; two attackers at most instead of three (four when
   they were impatient) is my explanation, not measured apart; and it cannot tell a pause from a hero in the middle of a combo.
2. **A boss could be deleted.** FIXED for six. Moe lost 43-78% in one go, now 21-26%; he lasted 21-28 s, now 38-51 s.
   `floors`, `answer`, `opener`, `juggles` in the brain, guard.rs:44. His first blow came after 6 ticks
   before and after; what is new is that it is always the announced one.
3. **Blocked blows moved nobody.** FIXED. Next to nothing before, 15 to 27 units now, both frozen 4 ticks, guard.rs:11. The hero is
   stopped by what stopped the blow, instead of by a number of his own.
4. **Bodies on one spot.** PARTLY. Two of a gang within 34 x 14 units: 4.3% to 2.2% of the time. The shoving in
   crowd.rs:90 works sideways, and the lumps are those who may not move sideways: reeling together, in the air together, one in a
   blow. berth.rs moves them in depth. OPEN: bodies *lying* across each other, 6.1% before, 6.9% now, not improved. The fallen are
   pinned after 22 ticks on the floor (crowd.rs, `slides`); I would start at `strew` (hit.rs), which gives them their landing places. Not tried.
   OPEN: held and thrown bodies are not touched at all. And several who come at the hero at once still make one
   clump on the page while they pass each other: out/crowd_tram.png, three in 90 units, 14 to 23 apart in depth. The number is halved, the
   complaint is not gone.
5. **`brain.ring` was a lie.** FIXED. Parsed, in the documentation, set in data files, read by nobody: everyone waited at a
   constant 112. Five more such constants (elbow, rear, gasp, pinch, wing) are in `tuning.mob` now. `deny_unknown_fields` catches a typo, not a field nobody
   reads; that wants a test (set each field to something absurd, expect another hash). OPEN, half a day.
6. **`think` is one function of 400 lines** (ai.rs:56), and the order of its early returns is the design. OPEN. I would
   cut it in three, must / whose turn / where to, and not into states or a behaviour tree: the early returns are honest, there are only too many
   in one place. `gait` (ai.rs:434) is six nested conditions with six speeds in them; make that a small table first.
7. **Two things are called boss.** `brain.boss` (ignores the queue) and `actor.boss` (health bar, not grabbed, not shoved);
   `tie` sets the second and not the first. 55 places in sim and ai ask one or the other. OPEN. In another game a mini-boss will
   want one without the other; name them for what they do.
8. **The tuning was copied for everybody every tick**, strings and all, ai.rs. FIXED by holding the Rc: allocations a tick
   45.8 to 41.2. hit.rs has three more `tuning.clone()`. OPEN, one line each.
9. **There are 21 scans over all actors in ai.rs**, most of them in `think`. Quadratic, and it does not matter: 2.2 us a tick measured on a busy machine,
   1.9 before on a quiet one. Leave it until there are fifty of them.
10. **The bot does not know a shield.** bot.rs walks up and hits it; it neither goes round nor throws. All balance numbers
   for hatch are those of a clumsy player. OPEN, and worth it before anybody tunes shields by numbers.
11. **The brothers of undercroft** (bulkhead) still lose 47-66% in one go and strike first after 84-232 ticks. They are tied, and floors on one
   would starve the other of turns. OPEN: needs a floor on their common health.

## Also changed

- Launched bodies: feet above 66 units 1.5% to .1% of the time (`lid`), down 1.25 times as fast as up (`drop`), and they
  come back from the edge of the page from 1.6 a tick instead of 2.4.
- Charcoal only for bodies at rest, ink only round the last blow of a super (0753608).
- Balance: lives .30 to .34, damage 109 to 111, 73 to 76 s a stage, none stuck. Paid for with enemy_damage .57 to
  .485 and enemy_hp .92 to .84. Mermaid costs the most, as before.
