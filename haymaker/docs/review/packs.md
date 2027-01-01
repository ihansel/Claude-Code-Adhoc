# The data layer, reviewed

Times: native `quick` build, on a machine shared with nine other agents (load 15 to 24), best and worst of several runs.
Line numbers are of branch `wt-packs`.

## 1. Mistakes in the data went by in silence. FIXED (1c2179e)
Before: the first type error stopped the load, with a serde message and no place in the file; names were
checked only here and there. A clip that does not exist fell back to clip 0. Two such were in the shipped game:
`"clip":"guard"` five times in story.jsonc (drawn as `idle`), and a cue of Lorelei's, `"fx":"sing"`, that did nothing.
After: `data/typed.rs` reads through a path-keeping Deserializer, `data/check.rs` looks up every name once.
All mistakes at once, with "did you mean". Table test of 19 deliberate slips. Load time: 36.6-44.3 ms before, 27.3-30.5 ms after.
Sounds, band and songs belong to haymaker-synth, which core does not know: `haymaker check` reads them the same way
(main.rs, "check"); the browser finds them only when they are played. OPEN: that half in the browser; `lab.rs:32` is the place.

## 2. The Workshop threw all saved edits away if one no longer fitted. FIXED (48bb3cd)
web/workshop.js, `HM.ready`: one refused file and `HM.setEdits({})` emptied localStorage. Any renamed field in an
update did that to every player who had edited. Now the files are taken one by one; what does not fit goes to
`edits.lost`. Seen in the browser: a good tuning.jsonc stays, a bad items.jsonc is kept aside.
OPEN: nothing in the panel offers `edits.lost` (a line by `shell`); a second loss overwrites the first.
OPEN: saved edits have no version. They are whole files, so an edit of one number in rook.jsonc freezes the other
500 lines at the day it was made and hides every later fix to them. Cure: store `difference(shipped, edited)`
(data/files.rs has it, `apply` uses it) and lay it over at load. About 30 lines; costs the player's comments.

## 3. The engine was one game. FIXED (948b906, 48bb3cd, d7c1649)
- Data was one folder compiled in. Now kit/ + games/<id>/, same bytes for Tidebreakers (compared file by file).
- Missing scenes were a blank page, missing songs a worker error per visit; now `title`, and silence.
- Without `night.jsonc` THE LONG NIGHT stood on the title with no fight in it, and `haymaker night` panicked.
- `haymaker reach` had "fishmarket" and "grit" in it; the sound tab had "rook".
Checked by building `haymaker new` for the browser and looking at title, select, fight, game over and credits.

OPEN, in others' files:
| Where | What | Cure |
|---|---|---|
| web/screens.rs, hud.rs | WHO GOES TO THE POINT?, THE LIGHT STAYS OUT, The Marigold is still out there, THE LIGHT IS ON, "TIDEBREAKERS runs on HAYMAKER" (use `story.title`), SALTY/TIDAL/TIDEBREAKER | `shell` is moving them to data |
| core belts.rs:31, sim/body.rs:395 and ~30 more `Ev::Text` | OVERBOARD!, DEFLECT!, tin labels | same file as above, translated once at app.rs `Ev::Text` |
| web/fx.rs:63 | how long a word stays is asked by `text == "OVERBOARD!"`: breaks when the word is translated | a kind of its own in `Ev::Text` |
| web/fx.rs:500, view.rs:1150 | `"hatch"` by name for shards and for the slab | a flag on ItemDef |
| forge sets.rs:412 | UNDERTOW is painted on every `shop` | an argument of the piece, as `sign` is |
| forge sets.rs:1181,1233, sets/club.rs:140 | MARIGOLD and VANE are the signs if none is given | default "" |
| web/app.rs `Go::Over` | asks for a scene called `ferry` | call it `over`; two files and one line |

## 4. Every background job loads the whole game. OPEN (web/lab.rs:32,46,54)
One song, one batch of sounds or one fighter costs a full load, ~30 ms native, before it starts: 19 fighters at boot
are 19 loads, by that ~0.5 s of work (reckoned, not measured) spread over the helpers. Cure: keep the last GameData in the worker, keyed by the edits
text. ~8 lines in lab.rs, `shell`'s.

## 5. Kit::build is the boot, not JSON. OPEN
330-580 ms for all 19 fighters against 27-30 ms for loading 541 KB of text (17-19 ms of it parsing).
`relay`/`reload` builds only the stale ones already. Whoever wants a faster start looks in core/src/kit.rs.

## 6. Names are looked up as strings while the game runs. OPEN, and may stay
Items, fighters and moves are BTreeMap lookups by String; the data is checked now, so none can miss. The whole
simulation measured 2.07 us a tick on a quiet run, against 16.7 ms: nothing to be won there by interning.
A GameData clone is 4.5-8 ms, but it stands behind an Rc and is not cloned in play; what is cloned is one Stage at its start.

## 7. No machine-readable description of the files. FIXED (d7c1649, `haymaker schema`)
Asked of the serde types themselves with a Deserializer that notes what it is asked for; no new dependency. 61 types,
742 fields, defaults from the types, 389 explained by the comment in the source. All of Tidebreakers, the kit and a
new game validate against it (Python jsonschema: no errors). OPEN: 353 fields without a comment; lists of allowed
names (hair, cues, ways) are strings in it, though the loader checks them; poses and scenery pieces are free objects.
