# A hard look at the engine

Eight reviewers, one per part, each asked to rank what they found by what it costs a player or the next
game, to measure before and after, and to mend what they could. What they mended is marked **mended**. What is
left is under [Still open](#still-open), with what it would take.

The reviewers' own notes, with file names and line numbers, are in [review/](review/README.md).

Times come from a shared machine of four cores without a graphics card. Counts and hashes are exact; read
milliseconds as "about", and nothing here is a measurement of a real graphics card.

## The bones are right

- **One `World`, one `step`.** Buttons go in, events come out, and nothing else crosses the line. Everything
  below that sounds hard (saves, replays, going back eight frames) was cheap because of this.
- **A hazard keeps no state.** Where the wave is follows from the tick. The bot, the bite and the picture ask the
  same function, so they cannot disagree.
- **Blows meet bodies through tracks baked with the clip**, not through the picture. The rules do not depend on drawing.
- **The clip compiler and the feet.** Keys come late and land hard, every joint has its own lag, soles stay where they
  were put. Nobody would build this better by swapping it for a curve editor.
- **Poll, tick and draw happen in one callback.** There is no queue between the thumb and the page to remove.

## Wrong, and mended

### It was not the same game everywhere

1. **The browser and the bench played different fights.** `sin`, `cos` and `tan` come from the C library natively and
   from Rust's own in WebAssembly; the last bit differs in one of 70 arguments for a sine, one of 7 for a tangent. 7 of 16
   whole fights ended differently. Every balance figure was about a slightly different game, and a replay sent in by a
   player would have been worthless. `forge::exact` computes them itself: 0 of 17 differ. `node web/same.mjs` proves it for a
   build in seven seconds.
2. **The clock was wrong on most monitors.** Anything near 16.67 ms was one tick and the rest went into an
   accumulator, so a missed refresh gave no tick and then two. At 72 Hz the game ran at 54.6 ticks a second, nine
   per cent slow. `beat.rs` reads the rate from the frames themselves:

   | Screen | Ticks a second | | Worst step of the picture | |
   |---|---|---|---|---|
   | | before | after | before | after |
   | 60 Hz, 1 frame in 40 missed | 59.4 | 60.0 | 17.4 ms | 0 |
   | 72 Hz | 54.6 | 60.0 | 19 ms | 1.0 |
   | 120 Hz | 58.6 | 60.0 | 17.3 ms | 0 |
   | 144 Hz | 59.8 | 60.0 | 18.6 ms | 1.9 |

   From button to moved picture at 120 Hz: 15.3 ms before, 8.3 after.
3. **Presses were lost.** Only what was held was sampled, so a tap between two polls was nothing; and in slow motion the
   world moves one tick in three and only a press on that tick reached it. Two presses in three were dropped at
   the moment a player is most likely to press. They are latched now and kept until the world has moved.

### Its state could not be held

4. **There was no save.** The world contained its whole stage by value and strings everywhere. It is `Clone` now, half a microsecond
   a copy, and going back eight frames, playing them again and saving each takes about 20 µs of the 16 600 in a frame. That is what rollback for
   play over a network needs from an engine. The network itself is not there.
5. **The hash saw eight numbers per actor** and no cooldown, state or dice. `World::digest` goes through every field, as an
   exhaustive pattern: whoever adds a field does not get past the compiler without saying whether it counts.
6. **45.8 allocations a tick**, for a game that needs none; 3.1 now. The average never mattered; it does when a rollback is eight ticks at once.
7. **A blow without an author had one.** While somebody is being stepped, an empty actor with id 0 stands in for them, and fires and hazards strike with
   id 0. So a hero caught by a fire was given room for the arm of a striker at the far left of the street, up to 12 units in one tick. One condition in `find`.

### It was one game and not an engine

8. **The data was one folder, compiled in.** Now `kit/` is what every game starts from and `games/<id>/` lies over it, key by key.
9. **Mistakes in the data went by in silence**: a clip nobody has was clip 0. The shipped game had two. All of them are said at once
   now, with file, place and "did you mean".
10. **Hazards were strings that ten places each interpreted for themselves**, and eight mechanisms were wired by hand into the tick, the flags, the loader and the
    bot. A hazard is an entry in `hazards.jsonc`, a mechanism is a row in `device.rs`. Two hazards made only of data are in the tests, and the bot jumps one without being told.
11. **A screen was in five places**, spread over two files of 2270 and 1599 lines. It is one file and four functions; the order of the game is
    the story's data.
12. **The town was in the walls.** UNDERTOW was painted on every shop, WHO GOES TO THE POINT? was in the menu code. Words, songs, looks and combo names are data.
13. **Only harbours could be built.** Arms, armour and a castle; and hats, armour, weapons and scenery can be written out as parts, with
    `shapes.jsonc` for what stands more than once. Every sky was printed as night and the only weather was rain: a sky can be a `day`
    now, and `mood.fall` is rain, snow, ash or embers.
14. **A setting could be a lie.** `brain.ring` was in the documentation and in the data, and read by nobody. `haymaker deaf` turns each of the
    tuning's 92 numbers to something absurd and names those no fight notices. Twelve are left, all of them about pictures, sound or score. On its first
    run it found one that brought the game down (`mob.reach` over 120).

The proof is `games/knell/`: two heroes with sword, shield and scythe, three gangs, a boss, two stages, nine songs, made by somebody who had not written the engine.
What they had to ask the engine for is in [SECOND.md](SECOND.md).

### It fought unfairly, or dully

15. **The last man stood about.** He lost his turn, posed, and queued for a turn against nobody. His next blow comes after 3 ticks (median; 8 before), 90 % within 17 (30).
16. **A boss could be deleted.** Big Moe lost up to 78 % in one combo; now at most 26 %, after which he answers. He lasts 38 to 51 seconds, 21 to 28 before.
    Two bosses on one line share their floors, and their answer is the line: the divers last 30 to 39 seconds, 16 to 22 before, and are helpless 15 % of that and not 40.
17. **A blocked blow moved nobody.** Both freeze, and the guard slides 15 to 27 units.
18. **Two on one spot**: 4.3 % of the time, 2.2 % now.

### It was slow to start, and hard to hold on to

19. **Sculpting** takes a third less time, **songs** a third of it (a riff is played once and added up).
20. **The Workshop threw every saved edit away** if one of them no longer fitted an update. The one is put aside, the rest stay.
21. **An edit that brings the engine down locked the player out**, because edits are applied at every start. There is a button that starts without them.
22. **Functions of 300 lines and files of 2600.** `step_actor`, `wound` and `attacking` were some 300 lines each, now 141, 59 and 62; `body.rs` 2645, now 428 and seven rooms.

### It drew more than it showed

Counted by wrapping the WebGL context, at the same ticks before and after. There are no milliseconds here, because there was no graphics card to take them on.

23. **A lost graphics card ended the game.** Phones take it from any page put in the background. Everything on the card is made again and the fight goes on.
24. **A thousand uniform calls a frame**, fifteen per body per pass. A body is one row now: 730 calls to 262 in a street fight, 1934 to 743 in a super; all
    GL calls 2936 to 1661.
25. **Every body sent two whole skeletons**, 12 kB for the sake of a smear that only shows on limbs that move fast. Bone data a frame: 381 kB to 36 kB.
    Past 96 bodies the 97th was quietly given somebody else's bones; there is room for 16 384 bones now.
26. **Everybody was posed twice on the card** for the same smear. A bound taken on the CPU skips it for whoever is slow: 149 of 157 bodies in a dark street.
27. **Which neon sign was lit depended on the order of a hash map**, so two builds drew two pictures of the same tick.
28. **The look was in the shaders.** Fifteen settings in `style.jsonc`, compiled in as constants so they cost nothing; `"comic": false` is an honest plain
    renderer. [EXTEND-look.md](EXTEND-look.md) says what draws what.

41 pictures of both games, before against after: no pixel off by more than 2 levels of 255.

## Still open

Ranked by what they would cost the next game.

| What | Why it matters | What it takes |
|---|---|---|
| The scene target is about 60 bytes a pixel | 55 MB at 720p, 220 MB at 1440p: too much for a phone | Two samples above 1440 lines (`samples` is data); then a leaner format |
| The shadow pass draws the walls again every frame | 111 000 triangles that have not moved | Keep their depth, draw only people. A day |
| Three ink shells round everybody are the largest thing on the page | 292 000 triangles against 141 000 of people | One shell fewer, drawn from the distance to the edge. It changes the line, so it is a decision about the look |
| `think` in `ai.rs`, 400 lines of early returns | The order of the returns is the design, and nobody can see it | Cut in three: must, whose turn, where to |
| One thing in one hand | A shield is clothing: it cannot be dropped, thrown or drawn by a pose | A second slot, about a day |
| Everybody has two arms and two legs | No horse, no wolf | A second skeleton and solver. Not before a game asks |
| Saved Workshop edits are whole files | One changed number freezes the rest of that file at that day | Keep the difference; the function exists |
| Kits are compiled with the platform's own mathematics | They came out equal because joints are rounded; a fighter edited tomorrow may sit on an edge | The cure of 1, some 20 calls |
| Bodies lie across each other 6.9 % of the time | The one complaint about fights that is not better | Start at `strew` in `sim/hit.rs` |
| The bot does not know a shield | Its numbers for shield bearers are those of a clumsy player | Go round, or throw |
| `render.rs` and `view.rs` are 1534 and 1771 lines | The last two large files | Split along the seams the review names; two hours, mechanical |
| With 40 sounds going the newest is dropped | The newest belongs to the blow on the page | Drop the quietest |
| Garments and hats are arms of a `match` | An unknown one is caught by `check`, but adding one is Rust | A table; a day, guarded by the fingerprints |
