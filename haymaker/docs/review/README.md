# The reviewers' own notes

[REVIEW.md](../REVIEW.md) is the summary, and it is current. These are the eight notes it was made from, as their
reviewers wrote them: more detail, file names and line numbers. The lines are those of the tree each of them read
(commit 4f16f19 unless they say otherwise), and names like `wt-sim` are working branches that have been merged since.

| Note | Part |
|---|---|
| [sim.md](sim.md) | The simulation: determinism, saves, the tick |
| [fight.md](fight.md) | Enemies' heads, the director, bosses, crowds |
| [place.md](place.md) | Stages, hazards and machinery |
| [packs.md](packs.md) | The data files and how a game is put together |
| [forge.md](forge.md) | Sculpting, animation, sound synthesis |
| [paint.md](paint.md) | The renderer |
| [shell.md](shell.md) | Time, input, screens, the Workshop's door |
| [second.md](second.md) | What the engine made hard for a second game |

Some things these notes call OPEN were mended after they were written:

| Note | Item | Now |
|---|---|---|
| sim 1 | Nothing checks the page against the bench | `node web/same.mjs` |
| sim 2 | A blow without an author has one | One condition in `World::find` |
| place 4 | Water and ropes shake during a super | Held ticks hold the place too |
| place 8 | The Workshop has its own list of hazard kinds | It asks the game |
| place 13, shell (last section) | Which neon is lit differs from build to build | Palette rows are given back in order |
| fight 5 | A setting nobody reads | `haymaker deaf` |
| fight 11 | Two bosses on a line are deleted in one combo | `tie.floors`, `tie.first` |
| second 7 | No prefabs | `shapes.jsonc` |
| second 9, 9b | Only rain, only night | `mood.fall`, `sky.kit: "day"` |
| second 9c | A part with buried corners disappears | The middle of a triangle is asked too |
| packs 3, second 13 | The game's words in the engine | `shell.jsonc` |
