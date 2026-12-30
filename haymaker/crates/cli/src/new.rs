//! `haymaker new <id>`: the smallest game there can be. One hero, one kind of
//! trouble and its boss, one street, one song, and comments on all of it.

macro_rules! files {
    ($($n:literal)*) => { [$(($n, include_str!(concat!("../new/", $n)))),*] };
}
const FILES: [(&str, &str); 8] = files!["story.jsonc" "items.jsonc" "fighters/hero.jsonc" "fighters/thug.jsonc" "fighters/boss.jsonc" "stages/street.jsonc" "scenes/title.jsonc" "songs/street.jsonc"];

/// The files, by their names within the game.
fn texts(id: &str) -> impl Iterator<Item = (&'static str, String)> + '_ {
    FILES.iter().map(|(n, t)| (*n, t.replace("{TITLE}", &id.replace(['_', '-'], " ").to_uppercase())))
}

/// Writes it into `games/<id>/`, unless there is something there.
pub fn new(id: &str) -> Result<String, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-') {
        return Err(format!("\"{id}\" will not do for a name: small letters, digits, - and _ only"));
    }
    let home = std::path::Path::new("games").join(id);
    if !std::path::Path::new("kit").is_dir() {
        return Err("there is no kit/ here; run this in the folder the engine is in".into());
    }
    if home.exists() {
        return Err(format!("there is something in {} already", home.display()));
    }
    for (n, text) in texts(id) {
        let p = home.join(n);
        std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, text)).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(format!("{} is a game now. Try:\n  haymaker --game {id} check\n  haymaker --game {id} play\n  GAME={id} QUICK=1 ./build.sh && python3 -m http.server -d web/dist", home.display()))
}

#[cfg(test)]
mod tests {
    use haymaker_core::{bot::Bot, kit::Kit, stage::{Entry, Phase}, *};
    use std::rc::Rc;

    /// It loads without a mistake, everything in it moves, and a bot no better
    /// than a beginner gets to the end of the story, as one or as two.
    #[test]
    fn a_new_game_can_be_played_and_won() {
        let g = Rc::new(GameData::load(&Files::over_kit(super::texts("first-try").map(|(n, t)| (n.into(), t))).unwrap()).unwrap());
        assert_eq!(g.story.title, "FIRST TRY");
        let kits: Rc<Vec<Kit>> = Rc::new(g.fighters.iter().map(|(k, f)| Kit::build(k, f, &g.anims).unwrap()).collect());
        let mut stages = 0;
        let mut at = g.story.start.as_str();
        while let Some(n) = g.story.nodes.iter().find(|n| n.id == at) {
            for (skill, people) in [(0.3, 1), (0.7, 1), (0.5, 2)].into_iter().filter(|_| n.kind == "stage") {
                let e: Vec<Entry> = (0..people).map(|_| Entry { fighter: "hero".into(), lives: 3, ..Entry::default() }).collect();
                let mut w = World::new(g.clone(), kits.clone(), &n.stage, &e, 5);
                let mut bots: Vec<Bot> = (0..people).map(|_| Bot::new(skill)).collect();
                while w.run.phase != Phase::Done && !w.run.over && w.tick < 60 * 60 * 5 {
                    let i: Vec<Input> = bots.iter_mut().enumerate().map(|(p, b)| b.play(&w, p)).collect();
                    w.step(&i);
                    w.paused = false;
                    w.events.clear();
                }
                assert!(w.run.phase == Phase::Done, "{people} at {skill} did not clear {} in {} s", n.stage, w.tick / 60);
                stages += 1;
            }
            at = &n.next;
        }
        assert_eq!(stages, 3);
    }
}
