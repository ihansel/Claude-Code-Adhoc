//! Every song and effect renders, is loud enough, does not clip, and is in tune.

use haymaker_synth::{sfx, song};
use serde_json::Value;

fn read(p: &str) -> Value {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let t = std::fs::read_to_string(top.join("games/tidebreakers").join(p)).or_else(|_| std::fs::read_to_string(top.join("kit").join(p))).unwrap();
    // The data allows // comments. None of these files has one inside a string.
    serde_json::from_str(&t.lines().map(|l| l.split("//").next().unwrap()).collect::<Vec<_>>().join("\n")).unwrap_or_else(|e| panic!("{p}: {e}"))
}
fn rms(b: &[f32]) -> f32 {
    (b.iter().map(|v| v * v).sum::<f32>() / b.len().max(1) as f32).sqrt()
}

#[test]
fn songs() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/tidebreakers/songs");
    let names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into()).collect();
    assert!(names.len() >= 12);
    std::thread::scope(|s| {
        for n in &names {
            s.spawn(move || {
                let band: song::Band = serde_json::from_value(read("band.jsonc")).unwrap();
                let g: song::Song = serde_json::from_value(read(&format!("songs/{n}"))).unwrap();
                // Only the boss song leans on the flat second on purpose.
                let sour = g.sour();
                assert!(sour.len() <= if n == "boss.jsonc" { 24 } else { 1 }, "{n}: {sour:#?}");
                let t = song::perform(&g, &band).unwrap();
                assert_eq!(t.base[0].len(), t.battle[0].len(), "{n}: the two halves must stay in step");
                let l = rms(&t.base[0]);
                assert!((0.10..0.36).contains(&l), "{n}: level {l}");
                let peak = t.base[0].iter().zip(&t.battle[0]).fold(0.0f32, |m, (a, b)| m.max(a.abs()).max(b.abs()));
                assert!(peak <= 1.0, "{n}: peak {peak}");
                // No hole longer than two seconds.
                let hole = !t.once && t.base[0].chunks(32000).map(rms).collect::<Vec<_>>().windows(2).any(|w| w[0] < 0.004 && w[1] < 0.004);
                assert!(!hole, "{n} falls silent");
            });
        }
    });
}

#[test]
fn effects() {
    let all = read("sounds.jsonc");
    for (k, v) in all.as_object().unwrap() {
        let p: sfx::Patch = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{k}: {e}"));
        // A cry is tried in every kind of throat, every take of it.
        for take in 0..p.say.len() {
            for (voice, mask) in [(0.6, 0.0), (0.72, 850.0), (1.0, 0.0), (1.4, 0.0)] {
                let x = sfx::render_cry(&p, haymaker_synth::vox::Throat::of(voice, mask), take, 3 + take as u32);
                assert!(x.iter().all(|v| v.is_finite()), "{k}/{take} breaks at {voice}");
                let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs())) * p.gain;
                assert!((0.05..1.0).contains(&peak), "{k}/{take} at {voice}: peak {peak}");
                assert!(x.len() < 16000 * 2, "{k}/{take} is too long");
            }
        }
        if !p.say.is_empty() {
            continue;
        }
        let (l, r) = sfx::render(&p, 3);
        assert_eq!(l.len(), r.len());
        assert!(l.iter().chain(&r).all(|v| v.is_finite()), "{k} breaks");
        let peak = l.iter().chain(&r).fold(0.0f32, |m, v| m.max(v.abs())) * p.gain;
        assert!((0.02..2.2).contains(&peak), "{k}: peak {peak}");
        assert!(l.len() < 32000 * 9, "{k} is too long");
    }
}
