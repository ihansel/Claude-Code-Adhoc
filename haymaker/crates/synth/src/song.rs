//! A small FM band. Songs are data: chords, and patterns that follow them.
//!
//! A pattern is sixteenth-note tokens. In a scale-following track a number is
//! semitones above the chord root ("0", "7", "12"), or with a leading c a chord
//! tone counted upward ("c0 c1 c2 c3 c4"). Note names ("F#4") are absolute.
//! "." rests, "-" holds, "!" after a note leans on it, "~" before it slides in.
//! Drum tracks use one character a step: x hit, X loud, o soft, . rest.
//! Chord tracks use x for a stab and - to hold it.

use crate::dsp::*;
use crate::sfx::{self, Patch};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RATE: f32 = 32000.0;

/// One operator: pitch ratio, level, attack, decay, sustain, release.
pub type Op = [f32; 6];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Inst {
    /// Copy another instrument first.
    pub base: String,
    /// YM2612 algorithm numbers: 0 a single stack, 4 two pairs, 7 all carriers.
    pub alg: u8,
    pub fb: f32,
    pub ops: Vec<Op>,
    /// Cents between doubled voices; 0 for one voice.
    pub fat: f32,
    /// Vibrato: rate, depth in semitones, delay.
    pub vib: [f32; 3],
    /// Low-pass: cutoff at the start and settled, and time.
    pub lp: [f32; 3],
    pub q: f32,
    pub hp: f32,
    pub drive: f32,
    pub gain: f32,
    pub pan: f32,
    pub room: f32,
    pub echo: f32,
    /// How much the kick pushes it down.
    pub duck: f32,
    /// Slide time in seconds.
    pub glide: f32,
    /// How much a lean brightens as well as loudens.
    pub touch: f32,
    pub wide: f32,
    /// Fraction of a step a note is held.
    pub gate: f32,
}
impl Default for Inst {
    fn default() -> Self {
        Inst { base: String::new(), alg: 4, fb: 0.0, ops: vec![[1.0, 1.0, 0.002, 0.3, 0.3, 0.05]], fat: 0.0, vib: [0.0; 3], lp: [0.0; 3], q: 0.8, hp: 0.0, drive: 0.0, gain: 0.5, pan: 0.0, room: 0.1, echo: 0.0, duck: 0.0, glide: 0.05, touch: 0.5, wide: 0.0, gate: 0.92 }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Track {
    pub inst: String,
    /// Drum tracks name a drum instead.
    pub drum: String,
    /// "base" always plays; "battle" joins when fists fly.
    pub stem: String,
    pub gain: f32,
    pub pan: f32,
    /// Octave for chord-following notes.
    pub oct: i32,
    /// Plays a whole chord on each hit.
    pub chord: bool,
    pub echo: Option<f32>,
    pub room: Option<f32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub chords: String,
    pub bars: usize,
    #[serde(flatten)]
    pub lines: BTreeMap<String, Line>,
}
/// A pattern, whole or written out bar by bar.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Line {
    One(String),
    Bars(Vec<String>),
}
impl Line {
    fn text(&self) -> String {
        match self {
            Line::One(s) => s.clone(),
            Line::Bars(v) => v.join(" "),
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Song {
    pub title: String,
    pub bpm: f32,
    /// 0 straight, 0.33 triplets.
    pub swing: f32,
    /// Semitones to move the whole tune.
    pub key: i32,
    pub tracks: BTreeMap<String, Track>,
    pub parts: BTreeMap<String, Part>,
    pub order: Vec<String>,
    /// Which entry of `order` it comes back to; past the end plays once.
    #[serde(rename = "loop")]
    pub back: usize,
    /// Echo: sixteenths, feedback.
    pub echo: [f32; 2],
    /// Reverb: size, tail.
    pub room: [f32; 2],
    pub gain: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Band {
    pub inst: BTreeMap<String, Inst>,
    pub drums: BTreeMap<String, Patch>,
}

/// Two stems, stereo, plus where to loop from (in samples).
pub struct Take {
    pub base: [Vec<f32>; 2],
    pub battle: [Vec<f32>; 2],
    pub back: usize,
    pub once: bool,
    /// How loud each track sits while it plays (loudest 50 ms windows' average).
    pub levels: Vec<(String, f32)>,
}

fn note(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    let n = match b.first()? {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let (acc, rest) = match b.get(1) {
        Some(b'#') => (1, &s[2..]),
        Some(b'b') => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    let oct: i32 = if rest.is_empty() { return Some(n + acc) } else { rest.parse().ok()? };
    Some(n + acc + 12 * (oct + 1))
}
/// "F#m7" → root pitch class and intervals.
fn chord(s: &str) -> Result<(i32, Vec<i32>, i32), String> {
    let (body, bass) = s.split_once('/').map(|(a, b)| (a, Some(b))).unwrap_or((s, None));
    let cut = if body.len() > 1 && matches!(body.as_bytes()[1], b'#' | b'b') { 2 } else { 1 };
    let root = note(&body[..cut.min(body.len())]).ok_or(format!("no chord \"{s}\""))?;
    let v: &[i32] = match &body[cut..] {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "5" => &[0, 7, 12],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "m9" => &[0, 3, 7, 10, 14],
        "9" => &[0, 4, 7, 10, 14],
        "maj9" => &[0, 4, 7, 11, 14],
        "sus4" => &[0, 5, 7],
        "sus2" => &[0, 2, 7],
        "7sus4" => &[0, 5, 7, 10],
        "dim" => &[0, 3, 6],
        "m7b5" => &[0, 3, 6, 10],
        "dim7" => &[0, 3, 6, 9],
        "7b9" => &[0, 4, 7, 10, 13],
        "aug" => &[0, 4, 8],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "add9" => &[0, 4, 7, 14],
        "madd9" => &[0, 3, 7, 14],
        x => return Err(format!("no chord ending \"{x}\" in \"{s}\"")),
    };
    let b = bass.map(|b| note(b).ok_or(format!("no bass note \"{b}\""))).transpose()?.unwrap_or(root);
    Ok((root, v.to_vec(), b))
}

/// A note as an instrument is asked for it, wherever in the song it falls.
#[derive(Clone, Copy, PartialEq)]
struct Note {
    /// Samples until it is let go.
    len: usize,
    midi: f32,
    from: f32,
    vel: f32,
}

impl Song {
    /// Bars in a part: as many as it has chords, unless it says.
    fn bars(p: &Part) -> usize {
        if p.bars > 0 { p.bars } else { p.chords.split_whitespace().count().max(1) }
    }
    /// Notes that sit wrong on their chord: "part line bar.step note over chord".
    /// Ghost notes and quick passing ones are let through.
    pub fn sour(&self) -> Vec<String> {
        let mut out = vec![];
        for (name, p) in &self.parts {
            let chords: Vec<&str> = p.chords.split_whitespace().collect();
            for (l, line) in &p.lines {
                let Some(t) = self.tracks.get(l).filter(|t| t.drum.is_empty() && !t.chord) else { continue };
                let text = line.text();
                let toks: Vec<&str> = text.split_whitespace().filter(|t| *t != "|").collect();
                for s in 0..if chords.is_empty() || toks.is_empty() { 0 } else { Song::bars(p) * 16 } {
                    let bar: Vec<&str> = chords[(s / 16) % chords.len()].split(',').collect();
                    let over = bar[(s % 16) * bar.len() / 16];
                    let (Ok(c), tok) = (chord(over), toks[s % toks.len()]) else { continue };
                    let Ok(Some((m, _, vel))) = tone(tok, &c, t.oct) else { continue };
                    let held = 1 + (s + 1..Song::bars(p) * 16).take_while(|q| toks[q % toks.len()] == "-").count();
                    if vel < 0.5 || held < 2 && s % 4 != 0 {
                        continue;
                    }
                    let d = (m as i32 - c.0).rem_euclid(12);
                    let has = |x: i32| c.1.iter().any(|i| i.rem_euclid(12) == x.rem_euclid(12));
                    let bass = (c.2 - c.0).rem_euclid(12);
                    let rub = has(d - 1) || (d == 3 && has(4)) || (d == 10 && has(11)) || (d == 4 && has(3)) || (d == 11 && has(10));
                    if !has(d) && d != bass && rub {
                        out.push(format!("{name} {l} {}.{} {tok} over {over}", s / 16 + 1, s % 16 + 1));
                    }
                }
            }
        }
        out
    }
    pub fn check(&self, band: &Band) -> Result<(), String> {
        for o in &self.order {
            let p = self.parts.get(o).ok_or(format!("order names part \"{o}\""))?;
            for c in p.chords.split_whitespace() {
                for c in c.split(',') {
                    chord(c)?;
                }
            }
            for (l, s) in &p.lines {
                let t = self.tracks.get(l).ok_or(format!("part {o} has a line for track \"{l}\""))?;
                if t.drum.is_empty() && !t.chord {
                    for tok in s.text().split_whitespace().filter(|t| *t != "|") {
                        tone(tok, &(0, vec![0, 4, 7], 0), 3).map_err(|e| format!("part {o}, {l}: {e}"))?;
                    }
                }
            }
        }
        for (k, t) in &self.tracks {
            if t.drum.is_empty() && !band.inst.contains_key(&t.inst) {
                return Err(format!("track {k} wants instrument \"{}\"", t.inst));
            }
            if !t.drum.is_empty() && !band.drums.contains_key(&t.drum) {
                return Err(format!("track {k} wants drum \"{}\"", t.drum));
            }
        }
        Ok(())
    }
}

/// One token: None for rest or hold (told apart by the caller).
fn tone(tok: &str, c: &(i32, Vec<i32>, i32), oct: i32) -> Result<Option<(f32, bool, f32)>, String> {
    if tok == "." || tok == "-" {
        return Ok(None);
    }
    let slide = tok.starts_with('~');
    let mut s = tok.trim_start_matches('~');
    let vel = if s.ends_with('!') { 1.0 } else if s.ends_with('?') { 0.45 } else { 0.76 };
    s = s.trim_end_matches(['!', '?']);
    let m = if let Some(r) = s.strip_prefix('c') {
        let i: usize = r.parse().map_err(|_| format!("bad token \"{tok}\""))?;
        c.0 + c.1[i % c.1.len()] + 12 * (i / c.1.len()) as i32 + 12 * (oct + 1)
    } else if let Ok(n) = s.parse::<i32>() {
        // A plain number follows the chord: its third, fifth and seventh are
        // whichever kind the chord has. Ghost notes are left as written.
        let d = (c.2 + n - c.0).rem_euclid(12);
        let has = |x: i32| c.1.iter().any(|i| i.rem_euclid(12) == x);
        let fit = match d {
            _ if vel < 0.5 || has(d) => 0,
            3 if has(4) => 1,
            4 if has(3) => -1,
            7 if has(6) => -1,
            7 if has(8) => 1,
            10 if has(11) => 1,
            11 if has(10) => -1,
            _ => 0,
        };
        c.2 + n + fit + 12 * (oct + 1)
    } else {
        note(s).ok_or(format!("bad token \"{tok}\""))?
    };
    Ok(Some((m as f32, slide, vel)))
}

/// Everything one instrument has played so far in one track. A riff is a few
/// notes many times over, and each of them need only be played once; the rest
/// is adding up.
#[derive(Default)]
struct Played(Vec<(Note, f32, Vec<f32>)>);
impl Played {
    /// Adds one note to a stereo buffer.
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, inst: &Inst, sine: &Sine, e: Note, detune: f32, phase: f32, pan: f32, gain: f32, at: usize, out: &mut [Vec<f32>; 2]) {
        let k = self.0.iter().position(|(n, d, _)| *n == e && *d == detune).unwrap_or_else(|| {
            self.0.push((e, detune, voice(inst, sine, &e, detune, phase)));
            self.0.len() - 1
        });
        let g = gain * e.vel * inst.gain;
        for (out, side) in out.iter_mut().zip([1.0 - pan, 1.0 + pan]) {
            let side = (side * 0.5).sqrt();
            for (o, s) in out[at..].iter_mut().zip(&self.0[k].2) {
                *o += s * g * side;
            }
        }
    }
}

/// One note, from the attack until it has died away.
fn voice(inst: &Inst, sine: &Sine, e: &Note, detune: f32, phase: f32) -> Vec<f32> {
    let hz = |m: f32| 440.0 * 2f32.powf((m - 69.0 + detune / 100.0) / 12.0);
    let (f, f0) = (hz(e.midi), hz(e.from));
    let n = inst.ops.len();
    let rel = inst.ops.iter().map(|o| o[5]).fold(0.01, f32::max);
    let total = e.len + (rel * 5.0 * RATE) as usize;
    let bright = 1.0 + (e.vel - 0.76) * inst.touch * 1.4;
    let mut ph = [phase; 4];
    let mut fb = [0.0f32; 2];
    let mut env = [0.0f32; 4];
    let mut filt = Svf::default();
    let mut high = Svf::default();
    let cut = Svf::tune(inst.hp, 0.7, RATE);
    let carriers: [bool; 4] = match inst.alg {
        0..=3 => [false, false, false, true],
        4 => [false, true, false, true],
        5 | 6 => [false, true, true, true],
        _ => [true; 4],
    };
    let mut k = [(0.0f32, 0.0f32, 0.0f32); 4];
    for (i, o) in inst.ops.iter().enumerate().take(4) {
        k[i] = (1.0 / (o[2].max(0.0005) * RATE), (-1.0 / (o[3].max(0.001) * RATE)).exp(), (-1.0 / (o[5].max(0.001) * RATE)).exp());
    }
    let mut attack = [true; 4];
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / RATE;
        let on = i < e.len;
        let mut loud = 0.0;
        for j in 0..n.min(4) {
            let o = &inst.ops[j];
            if on {
                if attack[j] {
                    env[j] += k[j].0;
                    if env[j] >= 1.0 {
                        env[j] = 1.0;
                        attack[j] = false;
                    }
                } else {
                    env[j] = o[4] + (env[j] - o[4]) * k[j].1;
                }
            } else {
                env[j] *= k[j].2;
            }
            if carriers[j] {
                loud += env[j];
            }
        }
        if !on && loud < 0.0006 {
            break;
        }
        let mut hz = f;
        if f0 != f {
            hz = f + (f0 - f) * (-t / inst.glide.max(0.001)).exp();
        }
        if inst.vib[1] > 0.0 && t > inst.vib[2] {
            hz *= 1.0 + sine.at(t * inst.vib[0]) * inst.vib[1] * 0.0595 * ((t - inst.vib[2]) * 4.0).min(1.0);
        }
        for j in 0..n.min(4) {
            ph[j] += hz * inst.ops[j][0] / RATE;
            ph[j] -= ph[j].floor();
        }
        let lev = |j: usize| if j < n { env[j] * inst.ops[j][1] * if carriers[j] { 1.0 } else { bright } } else { 0.0 };
        let op = |j: usize, m: f32| if j < n { sine.at(ph[j] + m) * lev(j) } else { 0.0 };
        // Feedback on the first operator, averaged to keep it steady.
        let a = op(0, (fb[0] + fb[1]) * 0.5 * inst.fb);
        fb[1] = fb[0];
        fb[0] = a;
        let mut s = match inst.alg {
            0 => op(3, op(2, op(1, a))),
            1 => op(3, op(2, a + op(1, 0.0))),
            2 => op(3, a + op(2, op(1, 0.0))),
            3 => op(3, op(1, a) + op(2, 0.0)),
            4 => op(1, a) + op(3, op(2, 0.0)),
            5 => op(1, a) + op(2, a) + op(3, a),
            6 => op(1, a) + op(2, 0.0) + op(3, 0.0),
            _ => a + op(1, 0.0) + op(2, 0.0) + op(3, 0.0),
        };
        if inst.lp[0] > 0.0 {
            let c = (inst.lp[1] + (inst.lp[0] * (0.5 + e.vel * 0.65) - inst.lp[1]) * (-t / inst.lp[2].max(0.001)).exp()).max(40.0);
            s = filt.step(s, c, inst.q, RATE).0;
        }
        if inst.hp > 0.0 {
            s = high.at(s, cut).2;
        }
        if inst.drive > 0.0 {
            s = (s * (1.0 + inst.drive * 4.0)).tanh() * 0.8;
        }
        if i < 32 {
            s *= i as f32 / 32.0;
        }
        out.push(s);
    }
    out
}

pub fn perform(song: &Song, band: &Band) -> Result<Take, String> {
    song.check(band)?;
    let sine = Sine::default();
    let step = 60.0 / song.bpm.max(30.0) / 4.0 * RATE;
    let swing = |s: usize| (s as f32 + if s % 2 == 1 { song.swing } else { 0.0 }) * step;
    // Lay the bars end to end.
    let mut starts = vec![];
    let mut bars = 0;
    for o in &song.order {
        starts.push(bars);
        bars += Song::bars(&song.parts[o]);
    }
    let body = (bars as f32 * 16.0 * step) as usize;
    let once = song.back >= song.order.len();
    let back = if once { body } else { (starts[song.back] as f32 * 16.0 * step) as usize };
    let tail = (RATE * 2.6) as usize;
    let len = body + tail;
    let buf = || [vec![0.0f32; len], vec![0.0f32; len]];
    let mut stems = [buf(), buf()];
    let mut sends = [vec![0.0f32; len], vec![0.0f32; len]];
    let mut echoes = [vec![0.0f32; len], vec![0.0f32; len]];
    let mut duck = vec![0.0f32; len];

    // The kick first: others make room for it.
    let mut levels = vec![];
    let mut names: Vec<&String> = song.tracks.keys().collect();
    names.sort_by_key(|n| song.tracks[*n].drum != "kick");
    for name in names {
        let t = &song.tracks[name];
        let stem = (t.stem == "battle") as usize;
        let gain = if t.gain > 0.0 { t.gain } else { 1.0 };
        let mut own = buf();
        let mut any = false;
        let (room, echo, dk);
        if !t.drum.is_empty() {
            let p = &band.drums[&t.drum];
            let hits: Vec<_> = (0..3).map(|k| sfx::render(p, 5 + k * 13)).collect();
            (room, echo, dk) = (p.room[0].min(0.3) * 0.4, 0.0, 0.0);
            let (gl, gr) = (((1.0 - t.pan) * 0.5).sqrt() * 1.414, ((1.0 + t.pan) * 0.5).sqrt() * 1.414);
            for (o, s0) in song.order.iter().zip(&starts) {
                let part = &song.parts[o];
                let Some(line) = part.lines.get(name).map(Line::text) else { continue };
                let pat: Vec<char> = line.chars().filter(|c| !c.is_whitespace() && *c != '|').collect();
                if pat.is_empty() {
                    continue;
                }
                for s in 0..Song::bars(part) * 16 {
                    let v = match pat[s % pat.len()] {
                        'X' => 1.0,
                        'x' => 0.76,
                        'o' => 0.42,
                        ',' => 0.22,
                        _ => continue,
                    };
                    any = true;
                    let at = swing(s0 * 16 + s) as usize;
                    let h = &hits[s % hits.len()];
                    for i in 0..h.0.len().min(len - at) {
                        own[0][at + i] += h.0[i] * v * gl * p.gain;
                        own[1][at + i] += h.1[i] * v * gr * p.gain;
                    }
                    if t.drum == "kick" {
                        for i in 0..(RATE * 0.20) as usize {
                            if at + i < len {
                                let d = v * (1.0 - i as f32 / (RATE * 0.20)).powi(2);
                                duck[at + i] = duck[at + i].max(d);
                            }
                        }
                    }
                }
            }
        } else {
            let mut inst = band.inst[&t.inst].clone();
            if let Some(b) = band.inst.get(&inst.base) {
                inst = Inst { base: String::new(), ..inst.over(b) };
            }
            room = t.room.unwrap_or(inst.room);
            echo = t.echo.unwrap_or(inst.echo);
            dk = inst.duck;
            let oct = if t.oct != 0 { t.oct } else { 4 };
            let mut last = 0.0f32;
            let mut played = Played::default();
            for (o, s0) in song.order.iter().zip(&starts) {
                let part = &song.parts[o];
                let Some(line) = part.lines.get(name).map(Line::text) else { continue };
                let chords: Vec<Vec<(i32, Vec<i32>, i32)>> = part.chords.split_whitespace().map(|b| b.split(',').map(|c| chord(c).unwrap()).collect()).collect();
                let at_chord = |s: usize| {
                    if chords.is_empty() {
                        return (0, vec![0, 4, 7], 0);
                    }
                    let b = &chords[(s / 16) % chords.len()];
                    b[(s % 16) * b.len() / 16].clone()
                };
                let n = Song::bars(part) * 16;
                let toks: Vec<String> = if t.chord { line.chars().filter(|c| !c.is_whitespace() && *c != '|').map(|c| c.to_string()).collect() } else { line.split_whitespace().filter(|t| *t != "|").map(|s| s.to_string()).collect() };
                if toks.is_empty() {
                    continue;
                }
                let mut s = 0;
                while s < n {
                    let tok = &toks[s % toks.len()];
                    let mut hold = 1;
                    while s + hold < n && toks[(s + hold) % toks.len()] == "-" {
                        hold += 1;
                    }
                    let c = at_chord(s);
                    let mut notes: Vec<(f32, f32, bool)> = vec![];
                    if t.chord {
                        let v = match tok.as_str() {
                            "X" => 1.0,
                            "x" => 0.76,
                            "o" => 0.5,
                            _ => 0.0,
                        };
                        if v > 0.0 {
                            // Keep voicings together: fold every tone near one centre.
                            let mid = 12 * (oct + 1) + 4;
                            for i in &c.1 {
                                let mut m = c.0 + i + 12 * (oct + 1);
                                while m > mid + 8 {
                                    m -= 12;
                                }
                                notes.push((m as f32, v / (c.1.len() as f32).sqrt() * 1.3, false));
                            }
                        }
                    } else if let Some((m, slide, v)) = tone(tok, &c, oct)? {
                        notes.push((m, v, slide));
                    }
                    // Its length is worked out from where it is in the bar, not in
                    // the song, so that the same note is the same to the sample.
                    let at = swing(s0 * 16 + s) as usize;
                    let l = (swing(s % 2 + hold) - swing(s % 2) - step * (1.0 - inst.gate)).max(step * 0.2) as usize;
                    for (m, v, slide) in notes {
                        any = true;
                        let key = song.key as f32;
                        let from = if slide && last > 0.0 { last } else { m };
                        let e = Note { len: l, midi: m + key, from: from + key, vel: v };
                        if inst.fat > 0.0 {
                            let w = inst.wide;
                            played.add(&inst, &sine, e, inst.fat, 0.0, (inst.pan + t.pan - w).clamp(-1.0, 1.0), gain * 0.72, at, &mut own);
                            played.add(&inst, &sine, e, -inst.fat, 0.31, (inst.pan + t.pan + w).clamp(-1.0, 1.0), gain * 0.72, at, &mut own);
                        } else {
                            played.add(&inst, &sine, e, 0.0, 0.0, (inst.pan + t.pan).clamp(-1.0, 1.0), gain, at, &mut own);
                        }
                        last = m;
                    }
                    s += hold;
                }
            }
        }
        if !any {
            continue;
        }
        let g = if t.drum.is_empty() { 1.0 } else { gain };
        let mut w: Vec<f32> = own[0].chunks(1600).zip(own[1].chunks(1600)).map(|(a, b)| (a.iter().chain(b).map(|v| v * v).sum::<f32>() / (a.len() * 2) as f32).sqrt() * g).filter(|v| *v > 0.002).collect();
        w.sort_by(f32::total_cmp);
        let top = &w[w.len() * 3 / 4..];
        levels.push((name.clone(), top.iter().sum::<f32>() / top.len().max(1) as f32));
        for c in 0..2 {
            for i in 0..len {
                let x = own[c][i] * g * (1.0 - dk * duck[i]);
                stems[stem][c][i] += x;
            }
        }
        // Sends follow their stem, so a lone base mix stays clean.
        if room > 0.0 || echo > 0.0 {
            for i in 0..len {
                let x = (own[0][i] + own[1][i]) * 0.5 * g * (1.0 - dk * duck[i]);
                sends[stem][i] += x * room;
                echoes[stem][i] += x * echo;
            }
        }
    }

    let esteps = if song.echo[0] > 0.0 { song.echo[0] } else { 3.0 };
    let efb = if song.echo[1] > 0.0 { song.echo[1] } else { 0.42 };
    let d = (esteps * step) as usize;
    let (rs, rf) = if song.room[0] > 0.0 { (song.room[0], song.room[1]) } else { (1.2, 0.80) };
    for k in 0..2 {
        // Ping-pong echo, a little darker each time round.
        let e = &echoes[k];
        let mut dl = [vec![0.0f32; len], vec![0.0f32; len]];
        let mut z = [0.0f32; 2];
        for i in d..len {
            let a = e[i - d] + dl[1][i - d] * efb;
            let b = dl[0][i - d] * efb;
            z[0] += (a - z[0]) * 0.42;
            z[1] += (b - z[1]) * 0.42;
            dl[0][i] = z[0];
            dl[1][i] = z[1];
        }
        for c in 0..2 {
            let mut r = Room::new(RATE, rs, rf, 0.42, c * 5);
            let (mut dc, cut) = (Svf::default(), Svf::tune(180.0, 0.7, RATE));
            for i in 0..len {
                stems[k][c][i] += dl[c][i] * 0.9 + dc.at(r.step(sends[k][i] + dl[c][i] * 0.2), cut).2 * 1.5;
            }
        }
    }
    // Fold the tail over the loop point, so the join cannot be heard.
    if !once {
        for s in &mut stems {
            for c in s.iter_mut() {
                for i in 0..tail.min(body - back) {
                    let x = c[body + i];
                    c[back + i] += x;
                }
                c.truncate(body);
            }
        }
    }
    let gain = if song.gain > 0.0 { song.gain } else { 1.0 };
    for s in &mut stems {
        for c in s.iter_mut() {
            for v in c.iter_mut() {
                *v = (*v * gain).tanh();
            }
        }
    }
    let [base, battle] = stems;
    Ok(Take { base, battle, back: if once { 0 } else { back }, once, levels })
}

impl Inst {
    /// Fields left at their defaults come from `b`.
    fn over(self, b: &Inst) -> Inst {
        let d = serde_json::to_value(Inst::default()).unwrap_or_default();
        let mut o = serde_json::to_value(b).unwrap_or_default();
        let me = serde_json::to_value(&self).unwrap_or_default();
        if let (Some(o), Some(me)) = (o.as_object_mut(), me.as_object()) {
            for (k, v) in me {
                if d.get(k) != Some(v) {
                    o.insert(k.clone(), v.clone());
                }
            }
        }
        serde_json::from_value(o).unwrap_or(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Two bars of a riff, a kick, and a loop back to the second bar.
    fn tune() -> (Song, Band) {
        let song = json!({"bpm":137.0,"swing":0.2,"loop":1,"order":["a","a"],"tracks":{"bass":{"inst":"bass","oct":2},"kick":{"drum":"kick"}},
            "parts":{"a":{"chords":"Am","bass":"0 . 0 - . 7! . . 12? . ~7 - - . 0 .","kick":"x...x...x...x..."}}});
        let band = json!({"inst":{"bass":{"alg":4,"ops":[[1,2,0.002,0.2,0.2,0.05],[1,1,0.002,0.3,0.6,0.05]],"fat":6,"lp":[3000,400,0.1],"hp":40}},
            "drums":{"kick":{"gain":1,"layers":[{"f":[150,45],"d":0.12}]}}});
        (serde_json::from_value(song).unwrap(), serde_json::from_value(band).unwrap())
    }

    #[test]
    fn a_song_is_as_long_as_its_bars_and_never_breaks() {
        let (song, band) = tune();
        let t = perform(&song, &band).unwrap();
        let bar = 60.0 / 137.0 * 4.0 * RATE;
        assert_eq!(t.base[0].len(), (bar * 2.0) as usize);
        assert_eq!(t.back, bar as usize);
        for c in t.base.iter().chain(&t.battle) {
            assert!(c.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
        assert!(t.base[0].iter().map(|v| v * v).sum::<f32>() / bar > 0.001, "nobody is playing");
        assert_eq!(t.levels.len(), 2);
    }

    #[test]
    fn what_was_played_once_is_what_would_be_played_again() {
        let (_, band) = tune();
        let (inst, sine) = (&band.inst["bass"], Sine::default());
        let e = Note { len: 3000, midi: 45.0, from: 45.0, vel: 0.76 };
        let (mut kept, mut out) = (Played::default(), [vec![0.0; 40_000], vec![0.0; 40_000]]);
        for at in [0, 20_000] {
            kept.add(inst, &sine, e, 6.0, 0.0, 0.0, 0.5, at, &mut out);
        }
        kept.add(inst, &sine, Note { len: 3001, ..e }, 6.0, 0.0, 0.0, 0.5, 39_990, &mut out);
        assert_eq!(kept.0.len(), 2, "one for each length");
        assert_eq!(out[0][..15_000], out[0][20_000..35_000]);
        assert!(out[0][..3000].iter().any(|v| v.abs() > 0.01));
    }

    #[test]
    fn a_song_that_asks_for_nobody_is_told_so() {
        let (mut song, band) = tune();
        song.tracks.get_mut("bass").unwrap().inst = "tuba".into();
        assert!(perform(&song, &band).is_err_and(|e| e.contains("tuba")));
        assert!(chord("Hm").is_err() && chord("F#m7/C#") == Ok((6, vec![0, 3, 7, 10], 1)));
    }
}
