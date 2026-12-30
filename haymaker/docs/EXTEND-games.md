# Another game on this engine

A game is a folder of text files, `games/<id>/`, laid over the engine's own, `kit/`. No Rust.

    H=./target/quick/haymaker
    cargo build --profile quick -p haymaker-cli   # once
    $H new mygame                                 # 1. a game that runs: hero, thug, boss, street, song
    $H --game mygame check                        # 2. is it sound? every mistake at once, with its place
    $H --game mygame play 10 0.6                  # 3. can a bot win it? how long, how much does it hurt?
    GAME=mygame ./build.sh                        # 4. the game, in web/dist
    python3 -m http.server -d web/dist            # 5. play it

`<id>` is small letters, digits, `-` and `_`. `QUICK=1` makes step 4 faster and the game a little slower.
After an edit do 2 to 4 again, or edit in the Workshop (top right in the game), press **Copy my
changes** under Files, save that and `$H --game mygame apply changes.json`.

## What is in the folder

| File | Must it be there? |
|---|---|
| `story.jsonc` | Yes. Title, running order, conversations |
| `fighters/<id>.jsonc` | One `"hero": true` at least, and somebody to fight |
| `stages/<id>.jsonc` | Whatever the story names |
| `items.jsonc` | Yes, with whatever `spite.drop` in `tuning.jsonc` names (`purse`) |
| `scenes/title.jsonc` | Wanted: it stands behind the title. `select`, `ferry` (game over) and `dawn` (credits) are shown there if they exist, and `title` if not |
| `songs/<id>.jsonc` | No. Stages name theirs; `title select story over clear dawn` are asked for by the engine. A missing one of those is silence |
| `shapes.jsonc` | No. Things built of parts, to be used again |
| `shell.jsonc` | No. Other words for the engine's (`"GAME OVER"`, `"OVERBOARD!"`), names for combos, the title's list, own effects: [EXTEND-shell.md](EXTEND-shell.md) |
| `perks.jsonc` | Only for `perk` nodes |
| `night.jsonc` | Only for the Long Night. Without places in it the title does not offer it |
| `tuning.jsonc` `anims.jsonc` `sounds.jsonc` `band.jsonc` | No. They are in the kit; write only what is different |

## Laying over the kit

A file the kit has too is merged key by key: `{"gravity": 0.3}` is a whole `tuning.jsonc`. Lists are
replaced, not joined. `null` takes a key away, and a file that says only `null` takes the kit's file away.
The clips in `kit/anims.jsonc` are for everybody, and the engine needs them all: replace, don't remove.

## Where to go from there, in this order

1. `story.jsonc`: `title`, `subtitle`.
2. `fighters/hero.jsonc`: `look`, `binds`, `moves`. The file name is the id everything else uses.
3. More people. Copy one with `"base"` and write only what differs.
4. `stages/street.jsonc`: `wall`, `encounters`. A second stage is a file and a node in the story.
5. Own animations: `anims` in a fighter, see [ANIMATION.md](ANIMATION.md). All fields: [DATA.md](DATA.md).

## When something is wrong

`check`, the build's own `check` and the Workshop say it the same way: file, place in it, what, and what was meant:

    data error: fighters/hero.jsonc: moves.jab.hits[0].reactt: unknown field; did you mean "react"?

`$H schema schemas` writes a JSON Schema of every kind of file, for an editor to complete and check
with as you type. In VS Code, `.vscode/settings.json`:

    {"files.associations": {"*.jsonc": "jsonc"},
     "json.schemas": [{"fileMatch": ["fighters/*.jsonc"], "url": "./schemas/fighter.json"},
                      {"fileMatch": ["stages/*.jsonc", "scenes/*.jsonc"], "url": "./schemas/stage.json"}]}

## What is not data yet

Simple scenery, hats, armour and item models can be written out in parts (`shapes.jsonc`, in [DATA.md](DATA.md)).
Cloth, hair and anything melted together are Rust: [EXTEND-forge.md](EXTEND-forge.md). New kinds of stage machinery are
a row and a function: [EXTEND-place.md](EXTEND-place.md).

## Several games

Each keeps its own options, scores and Workshop edits in the browser (`haymaker.<id>.`), so they can
stand on one site. `HAYMAKER_GAME=<id>` does for a whole shell what `--game <id>` does for one
command. The tests of `cargo test` are Tidebreakers'.
