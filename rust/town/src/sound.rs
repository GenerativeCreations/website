//! All music and sound is made in the browser as it plays: no recordings, no licences.
//! The score is written out as notes, and played by a small orchestra whose every string, reed, bell and drum is worked out here.
use crate::pixels::Rng;
use std::cell::{Cell, RefCell};
use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioContext, AudioContextOptions, AudioNode, AudioParam, BiquadFilterType as Cut, ConvolverNode, GainNode, OscillatorNode, OscillatorType as Wave, PeriodicWave, StereoPannerNode};

type Res<T> = Result<T, JsValue>;
/// Semitones from middle C, as cycles per second.
fn freq(n: f32) -> f32 { 261.6256 * 2f32.powf(n / 12.0) }

/// Notes to be sounded together, when they start and how long they last, in eighths.
type Note = (Vec<f32>, f32, f32);
/// Notes are letters in the key of D, so f and c are sharp: a-g from middle C up, A-G the octave above. `'` and `,` go an octave further, + and - a semitone.
/// A number ends a note or a chord and says how many eighths it lasts. On its own it's a rest, and after ~ it holds on.
fn read(s: &str) -> (Vec<Note>, f32) {
    let (mut all, mut now, mut at, mut hold): (Vec<Note>, Vec<f32>, f32, bool) = (vec![], vec![], 0.0, false);
    for b in s.bytes() {
        let shift = match b { b'\'' => 12.0, b',' => -12.0, b'+' => 1.0, b'-' => -1.0, _ => 0.0 };
        match b {
            b'1'..=b'9' => {
                let len = (b - b'0') as f32;
                if hold && let Some(n) = all.last_mut() { n.2 += len; } else if !now.is_empty() { all.push((std::mem::take(&mut now), at, len)); }
                (at, hold) = (at + len, false);
            }
            b'~' => hold = true,
            _ if shift != 0.0 => if let Some(n) = now.last_mut() { *n += shift; },
            _ => now.push([9.0, 11.0, 1.0, 2.0, 4.0, 6.0, 7.0][(b | 32) as usize - 97] + if b < 97 { 12.0 } else { 0.0 }),
        }
    }
    (all, at)
}

// ---------------------------------------------------------------- the orchestra
/// How someone in the orchestra sounds and where they sit.
struct Player {
    vol: f32, pan: f32, /** How much of them comes back off the walls. */ far: f32,
    /// Held notes: how strong each harmonic is (9 is full, each step down is half), or nothing for a bow.
    reed: &'static str, /** How bright at full strength. */ cut: f32, attack: f64, release: f64, /** How much of a note's length they hold. */ stay: f64, /** In hundredths of a semitone. */ vibrato: f32, breath: f32, /** Two of them, this far out of tune. */ pair: f32, /** One of a whole section. */ many: bool,
    /// Plucked strings: how long they ring.
    ring: f32,
    /// Struck things: tones (how many times the note, how loud, how long), a pitch that falls to the note, and a burst of hiss (how loud, how long, how low and high). `back` plays it backwards.
    tones: &'static [(f32, f32, f32)], drop: f32, hiss: (f32, f32, f32, f32), back: bool,
}
const PLAYER: Player = Player { vol: 1.0, pan: 0.0, far: 0.3, reed: "", cut: 3000.0, attack: 0.05, release: 0.07, stay: 1.0, vibrato: 0.0, breath: 0.0, pair: 0.0, many: false, ring: 0.0, tones: &[], drop: 0.0, hiss: (0.0, 0.0, 0.0, 0.0), back: false };

static FLUTE: Player = Player { vol: 0.27, pan: 0.12, far: 0.5, reed: "976431", cut: 5000.0, attack: 0.035, release: 0.06, vibrato: 14.0, breath: 0.05, ..PLAYER };
static CLARINET: Player = Player { vol: 0.24, pan: 0.2, far: 0.4, reed: "9384736251", cut: 2600.0, attack: 0.03, release: 0.05, vibrato: 4.0, breath: 0.02, ..PLAYER };
static HORN: Player = Player { vol: 0.33, pan: -0.35, far: 0.8, reed: "99887654321", cut: 1500.0, attack: 0.06, release: 0.09, vibrato: 3.0, pair: 5.0, ..PLAYER };
static BRASS: Player = Player { vol: 0.36, pan: 0.28, far: 0.5, cut: 3600.0, attack: 0.022, release: 0.04, vibrato: 4.0, pair: 6.0, ..PLAYER };
static VIOLINS: Player = Player { vol: 0.17, pan: -0.3, far: 0.9, cut: 4200.0, attack: 0.07, release: 0.1, vibrato: 11.0, pair: 8.0, many: true, ..PLAYER };
static VIOLAS: Player = Player { vol: 0.08, pan: 0.08, far: 1.0, cut: 2400.0, attack: 0.16, release: 0.16, many: true, ..PLAYER };
static CELLO: Player = Player { vol: 0.145, pan: 0.35, far: 0.8, cut: 1900.0, attack: 0.07, release: 0.09, vibrato: 11.0, pair: 5.0, many: true, ..PLAYER };
static SPIC: Player = Player { vol: 0.2, pan: 0.25, far: 0.6, cut: 2600.0, attack: 0.008, release: 0.035, stay: 0.5, pair: 6.0, many: true, ..PLAYER };
static BASSES: Player = Player { vol: 0.27, pan: 0.32, far: 0.25, cut: 700.0, attack: 0.05, release: 0.1, pair: 4.0, ..PLAYER };
static DRIVE: Player = Player { vol: 0.34, pan: 0.01, far: 0.15, cut: 900.0, attack: 0.006, release: 0.03, stay: 0.7, pair: 7.0, ..PLAYER };
static CHOIR: Player = Player { vol: 0.09, pan: -0.02, far: 1.6, reed: "89865675321", cut: 5000.0, attack: 0.2, release: 0.25, vibrato: 12.0, many: true, ..PLAYER };
static HARP: Player = Player { vol: 0.5, pan: -0.25, far: 0.45, ring: 2.4, ..PLAYER };
static PIZZ: Player = Player { vol: 0.6, pan: 0.3, far: 0.35, ring: 0.5, ..PLAYER };
static BELL: Player = Player { vol: 0.25, pan: 0.6, far: 1.0, tones: &[(0.5, 0.5, 5.0), (1.0, 1.0, 4.0), (1.19, 0.6, 3.0), (1.5, 0.35, 2.4), (2.0, 0.8, 2.2), (2.51, 0.3, 1.2), (3.01, 0.25, 0.9), (4.17, 0.2, 0.6)], ..PLAYER };
static GLOCK: Player = Player { vol: 0.16, pan: -0.1, far: 0.9, tones: &[(1.0, 1.0, 2.2), (2.76, 0.3, 0.7), (5.4, 0.12, 0.25)], ..PLAYER };
static MARIMBA: Player = Player { vol: 0.3, pan: -0.2, far: 0.35, tones: &[(1.0, 1.0, 0.7), (3.93, 0.25, 0.16), (9.2, 0.08, 0.06)], hiss: (0.06, 0.02, 300.0, 3000.0), ..PLAYER };
static TIMPANI: Player = Player { vol: 0.9, pan: 0.15, far: 0.6, tones: &[(1.0, 1.0, 1.3), (1.5, 0.55, 0.9), (1.98, 0.35, 0.7), (2.44, 0.2, 0.5)], drop: 0.04, hiss: (0.25, 0.05, 60.0, 900.0), ..PLAYER };
static KICK: Player = Player { vol: 1.1, pan: 0.02, far: 0.1, tones: &[(1.0, 1.0, 0.3)], drop: 3.0, hiss: (0.3, 0.01, 300.0, 5000.0), ..PLAYER };
static TAIKO: Player = Player { vol: 0.8, pan: -0.15, far: 0.5, tones: &[(1.0, 1.0, 0.7), (1.59, 0.5, 0.4), (2.14, 0.3, 0.25)], drop: 0.7, hiss: (0.5, 0.05, 100.0, 1800.0), ..PLAYER };
static SNARE: Player = Player { vol: 1.05, pan: 0.05, far: 0.4, tones: &[(1.0, 0.5, 0.14), (1.6, 0.3, 0.1)], drop: 0.3, hiss: (1.0, 0.2, 1100.0, 9000.0), ..PLAYER };
static HAT: Player = Player { vol: 0.8, pan: 0.36, far: 0.15, hiss: (1.0, 0.06, 6000.0, 15000.0), ..PLAYER };
static CRASH: Player = Player { vol: 0.9, pan: -0.32, far: 0.6, hiss: (1.0, 2.4, 2200.0, 14000.0), ..PLAYER };
static SWELL: Player = Player { vol: 0.8, pan: 0.22, back: true, ..CRASH };
// and things that aren't in the orchestra
static WOOD: Player = Player { tones: &[(1.0, 1.0, 0.05), (2.4, 0.35, 0.03)], hiss: (0.12, 0.008, 1500.0, 8000.0), ..PLAYER };
static TALK: Player = Player { tones: &[(1.0, 1.0, 0.07), (2.0, 0.4, 0.05), (3.0, 0.2, 0.035)], ..PLAYER };
static STONE: Player = Player { tones: &[(1.0, 0.8, 0.07)], drop: 0.8, hiss: (0.35, 0.05, 700.0, 3200.0), ..PLAYER };
static PLANK: Player = Player { tones: &[(1.0, 1.0, 0.1), (2.7, 0.35, 0.05)], drop: 0.5, hiss: (0.2, 0.025, 400.0, 2500.0), ..PLAYER };
static SPLASH: Player = Player { tones: &[(1.0, 0.25, 0.14)], drop: -0.5, hiss: (0.6, 0.2, 700.0, 4200.0), ..PLAYER };
static PLOP: Player = Player { tones: &[(1.0, 1.0, 0.12)], drop: -0.5, ..PLAYER };

// ---------------------------------------------------------------- the score
/// Who plays what. `how` is empty to play the notes as written; otherwise each character is an eighth, and says which note of the chord to play, or * for all.
/// A drum has no notes, and `how` says how hard to hit it, in sixteenths. `up` is in semitones, and the loudness goes from one number to the other.
struct Row(&'static Player, &'static str, &'static str, f32, f32, f32);
/// A stretch of music: eighths a minute, eighths in a bar, how many eighths late it gets as it slows to a close, and who plays. `lit` joins in once the lamp is lit.
struct Part { pace: f64, bar: f32, slow: f64, rows: &'static [Row], lit: &'static [Row] }

macro_rules! six { ($end:literal) => { concat!("gbDF6gaCE6faCE6fabD6egbD6egaD2egaC4", $end) } }
macro_rules! six_bass { ($end:literal) => { concat!("g4D2g6f4c2b,4d2e4b2a4e2", $end) } }
macro_rules! six_inner { ($end:literal) => { concat!("g3a1b2a4e2C3D1E2D4f2b3C1D2D2C4", $end) } }
macro_rules! tune { ($end:literal) => { concat!("F4E2C4b1C1A4F2D4C1D1B4A2G4E1G1F3E1D2", $end) } }
const ROCK: &str = "dfaE6dgbF6dfaE6egaD6";
const TUNE_B: &str = "b3C1D2C4f2D3E1F2E4b2G3A1B2A4D2G3F1E2D2C2a1b1";
const CHORDS_B: &str = "fbDF6fa+CE6fabD6eg+bD6dgbD6faDF6gbDE6gaD2gaC4";
const TUNE_C: &str = "F4E2C4b1C1A4F2D4C1D1B4A2G4E1F1D'4C'2B3A1G2A4F2F3E1D2G3F1E2E4C2";

static INTRO: Part = Part { pace: 168.0, bar: 6.0, slow: 0.4, rows: &[
    Row(&HARP, ROCK, "023532", -12.0, 0.5, 0.6), Row(&BELL, "f6~6b6~6", "", 0.0, 0.5, 0.5), Row(&VIOLAS, ROCK, "", -12.0, 0.15, 0.35), Row(&BASSES, "d6~6~6a6", "", -24.0, 0.3, 0.4), Row(&FLUTE, "6664a1b1", "", 0.0, 0.5, 0.6),
], lit: &[
    Row(&GLOCK, ROCK, ".....3", 12.0, 0.3, 0.4),
] };
static A1: Part = Part { pace: 168.0, bar: 6.0, slow: 0.3, rows: &[
    Row(&FLUTE, tune!("D4a1b1"), "", 0.0, 0.65, 0.75), Row(&HARP, six!("dfaD6dfaC-6"), "023532", -12.0, 0.55, 0.65), Row(&BASSES, six_bass!("d4a2D4a2"), "", -24.0, 0.35, 0.45), Row(&VIOLAS, six!("dfaD6dfaC-6"), "", -12.0, 0.2, 0.45),
], lit: &[
    Row(&GLOCK, six!("dfaD6dfaC-6"), "..2..3", 12.0, 0.3, 0.4), Row(&TAIKO, "", "6...2.3.2.3.", -14.0, 0.35, 0.45), Row(&HAT, "", "4.2.3.2.3.2.", 0.0, 0.6, 0.7),
] };
static A2: Part = Part { pace: 168.0, bar: 6.0, slow: 0.3, rows: &[
    Row(&VIOLINS, tune!("C6"), "", 0.0, 0.6, 0.8), Row(&FLUTE, tune!("C6"), "", 12.0, 0.2, 0.3), Row(&HARP, six!("dfaD6ea+CF6"), "023532", -12.0, 0.5, 0.6), Row(&BASSES, six_bass!("d4a2a+6"), "", -24.0, 0.5, 0.6),
    Row(&VIOLAS, six!("dfaD6ea+CF6"), "", -12.0, 0.35, 0.5), Row(&CELLO, six_inner!("D2a2f2C3b1a+2"), "", -12.0, 0.55, 0.75),
], lit: &[
    Row(&GLOCK, six!("dfaD6ea+CF6"), "..2..3", 12.0, 0.4, 0.5), Row(&CHOIR, six!("dfaD6ea+CF6"), "", 0.0, 0.3, 0.5), Row(&TAIKO, "", "6...2.3.2.3.", -14.0, 0.5, 0.6), Row(&HAT, "", "4.2.3.2.3.2.", 0.0, 0.7, 0.8),
] };
static B1: Part = Part { pace: 168.0, bar: 6.0, slow: 1.0, rows: &[
    Row(&VIOLINS, TUNE_B, "", 0.0, 0.6, 0.95), Row(&HORN, "f6~6~6~4e2g6a6b6a6", "", 0.0, 0.25, 0.6), Row(&HARP, CHORDS_B, "023532", -12.0, 0.5, 0.75), Row(&BASSES, "b6a+6a6g+6g6f6e4g2a6", "", -24.0, 0.5, 0.8),
    Row(&VIOLAS, CHORDS_B, "", -12.0, 0.4, 0.8), Row(&CELLO, TUNE_B, "", -12.0, 0.35, 0.7), Row(&SWELL, "888882c6", "", 0.0, 0.9, 0.9),
], lit: &[
    Row(&CHOIR, CHORDS_B, "", 0.0, 0.3, 0.8), Row(&TAIKO, "", "6...2.3.2.3.", -14.0, 0.6, 0.8), Row(&HAT, "", "4.2.3.2.3.2.", 0.0, 0.8, 0.9),
] };
static C1: Part = Part { pace: 168.0, bar: 6.0, slow: 1.2, rows: &[
    Row(&VIOLINS, TUNE_C, "", 0.0, 1.0, 0.7), Row(&VIOLINS, TUNE_C, "", 12.0, 0.45, 0.25), Row(&VIOLINS, "D4b2a4g1a1C4a2b4a1b1G4F2E4C2B4A2G3F1E2C4a2D3C1b2E3D1b2a4g2", "", 0.0, 0.7, 0.5), Row(&FLUTE, TUNE_C, "", 12.0, 0.4, 0.3),
    Row(&HARP, six!(""), "023532", -12.0, 0.7, 0.6), Row(&BASSES, six_bass!(""), "", -24.0, 0.85, 0.6), Row(&VIOLAS, six!(""), "", -12.0, 0.75, 0.5), Row(&HORN, six_inner!(""), "", -12.0, 0.9, 0.5), Row(&CELLO, six_inner!(""), "", -12.0, 0.7, 0.5),
    Row(&TIMPANI, "D5a1~5a1666D1D1D1D1D1D1D65a1666D5a1", "", -24.0, 0.7, 0.5), Row(&CRASH, "c88884c88884", "", 0.0, 0.8, 0.5),
], lit: &[
    Row(&CHOIR, six!(""), "", 0.0, 0.9, 0.6), Row(&GLOCK, TUNE_C, "", 12.0, 0.9, 0.6), Row(&TAIKO, "", "6...2.3.2.3.", -14.0, 0.9, 0.7), Row(&HAT, "", "4.2.3.2.3.2.", 0.0, 1.0, 0.8),
] };
static OUT: Part = Part { pace: 160.0, bar: 6.0, slow: 0.5, rows: &[
    Row(&VIOLINS, "D6~6", "", 0.0, 0.6, 0.1), Row(&HARP, "dfaD6dgb-E6dfaE6dgbF6dfaE6egaD6", "023532", -12.0, 0.6, 0.5), Row(&VIOLAS, "dfaD6dgb-E6dfaE6dgbF6dfaE6egaD6", "", -12.0, 0.5, 0.2), Row(&BASSES, "d6~6~6~6~6a6", "", -24.0, 0.5, 0.3),
    Row(&FLUTE, "64a1b1F4E2b664a1b1", "", 0.0, 0.45, 0.6), Row(&BELL, "66b6~6f6~6", "", 0.0, 0.4, 0.4),
], lit: &[] };

// "One More Thing": the same tune gone dark, driven in threes and twos
const FOES: &str = "bDF8bDF8gbD8aCE8egb8fa+CE8gbD8fa+CE8";
const ROYAL: &str = "gbDF8aCE8faCE8bDF8egbD8aCEG8dfaD8fa+CE8";
const CLIMB: &str = "egbD8egbD8faCE8faCE8gbDF8g+bE8aDE4aCE4a+CF8";
macro_rules! march { ($end:literal) => { concat!("D3C3b2f6g1a1E3D3b2a6b1C1G3F3E2F3C3a+2b3D3G2", $end) } }
static B_IN: Part = Part { pace: 320.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&BRASS, "bDF3bDF3bDF28c-eg3c-eg3c-eg26f1g1", "", -12.0, 0.9, 0.9), Row(&SPIC, "bDF8bDF8c-eg8fa+CE8", "00300203", -12.0, 0.5, 0.9), Row(&TIMPANI, "b3b3b2b8C-3C-3C-2f1f1f1f1f1f1f1f1", "", -24.0, 0.45, 0.5), Row(&DRIVE, "b8b8C-8f8", "00000000", -24.0, 0.5, 0.8),
    Row(&TAIKO, "", "9.....9.....9...9.....5.....5.5.", -24.0, 1.0, 1.0), Row(&CRASH, "c8888", "", 0.0, 0.8, 0.8), Row(&VIOLINS, "888f1g1a+1b1C1D1E1F1", "", 0.0, 0.5, 0.9),
], lit: &[] };
static B_A: Part = Part { pace: 320.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&BRASS, march!("F6f1g1"), "", 0.0, 0.85, 0.95), Row(&HORN, march!("F6f1g1"), "", -12.0, 0.7, 0.8), Row(&SPIC, FOES, "00300203", -12.0, 0.8, 0.9), Row(&DRIVE, "b8b8g8a8e8f8g8f8", "00100101", -24.0, 0.8, 0.9), Row(&VIOLAS, FOES, "", -12.0, 0.4, 0.6),
    Row(&KICK, "", "9.....9...9.....9.....9...9...5.", -28.0, 0.9, 0.9), Row(&SNARE, "", "....9..2....9.2.....9..2....9.35", 7.0, 0.8, 0.9), Row(&HAT, "", "7.4.7.4.7.4.7.4.", 0.0, 0.8, 0.9), Row(&CRASH, "c88888888", "", 0.0, 0.8, 0.8),
], lit: &[] };
static B_A2: Part = Part { pace: 320.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&BRASS, march!("F6b1C1"), "", 0.0, 0.9, 1.0), Row(&VIOLINS, march!("F6b1C1"), "", 12.0, 0.6, 0.8), Row(&HORN, march!("F6b1C1"), "", -12.0, 0.8, 0.9), Row(&SPIC, FOES, "00300203", -12.0, 0.9, 1.0), Row(&DRIVE, "b8b8g8a8e8f8g8f8", "00100101", -24.0, 0.9, 1.0), Row(&VIOLAS, FOES, "", -12.0, 0.5, 0.7),
    Row(&KICK, "", "9.....9...9.....9.....9...9...5.", -28.0, 1.0, 1.0), Row(&SNARE, "", "....9..2....9.2.....9..2....9.35", 7.0, 0.9, 1.0), Row(&HAT, "", "7.4.7.4.7.4.7.4.", 0.0, 0.9, 1.0), Row(&TAIKO, "", "9.....8.....7...", -24.0, 0.7, 0.8),
], lit: &[] };
static B_B: Part = Part { pace: 320.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&VIOLINS, "F6E2C6b1C1A6F2D6C1D1B6A2G4E2G2F4E2D2C8", "", 0.0, 0.9, 1.0), Row(&HORN, "F6E2C6b1C1A6F2D6C1D1B6A2G4E2G2F4E2D2C8", "", -12.0, 0.9, 1.0), Row(&SPIC, ROYAL, "02320232", -12.0, 0.6, 0.8), Row(&DRIVE, "g8a8f8b8e8a8d8f8", "0..0..0.", -24.0, 0.9, 1.0), Row(&CHOIR, ROYAL, "", 0.0, 0.7, 0.9),
    Row(&KICK, "", "9.....9.........", -28.0, 0.9, 0.9), Row(&SNARE, "", "........9.......", 7.0, 0.9, 1.0), Row(&HAT, "", "7...5...7...5...", 0.0, 0.8, 0.9), Row(&CRASH, "c88888888", "", 0.0, 0.8, 0.8),
], lit: &[] };
static B_C: Part = Part { pace: 320.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&HORN, "e3e3f2g8f3f3g+2a8b3b3C2D3D3E2E3E3F2F6f1g1", "", 0.0, 0.4, 0.9), Row(&SPIC, CLIMB, "01020102", -12.0, 0.45, 1.0), Row(&DRIVE, "e8e8f8f8g8g+8a8a+8", "0..0..0.", -24.0, 0.6, 1.0), Row(&PIZZ, "e8e8f8f8g8g+8a8a+8", "0..1..0.", -12.0, 0.9, 0.9), Row(&VIOLAS, CLIMB, "", -12.0, 0.1, 0.9),
    Row(&BRASS, "8888b3b3C2D3D3E2E3E3F2F8", "", -12.0, 0.3, 1.0), Row(&TAIKO, "", "9.....8.....7...", -24.0, 0.4, 1.0), Row(&SNARE, "", "2121212121212121", 7.0, 0.1, 1.8), Row(&SWELL, "8888883c9~4", "", 0.0, 1.0, 1.0), Row(&HAT, "", "7.4.7.4.7.4.7.4.", 0.0, 0.3, 1.0),
], lit: &[] };
static WON: Part = Part { pace: 264.0, bar: 8.0, slow: 2.0, rows: &[
    Row(&BRASS, "a1b1F4E1F1A2B4A1B1C'2D'4E'4F'8~2", "", -12.0, 0.9, 1.0), Row(&VIOLINS, "a1b1F4E1F1A2B4A1B1C'2D'4E'4F'8~2", "", 0.0, 0.8, 0.9), Row(&HORN, "2faD4faD4gbD6aCE2b-DF-4C-EG4DFA8~2", "", -12.0, 0.45, 0.6), Row(&VIOLAS, "2faD8gbD6aCE2b-DF-4C-EG4DFA8~2", "", 0.0, 0.7, 1.0), Row(&DRIVE, "2d8g6a2b-4C-4D8~2", "", -24.0, 0.9, 1.0),
    Row(&TIMPANI, "a1a1d5a1d2g6a2b-4C-4D1D1D1D1D1D1D1D1D2", "", -24.0, 0.4, 0.5), Row(&CRASH, "2c888c8~2", "", 0.0, 1.0, 1.0), Row(&SNARE, "", "55559...5.5.9.5.5.5.9...5.5.9.5.5.5.9.559.559.559.559...9...555555559...", 7.0, 0.8, 0.8),
], lit: &[] };
static REST: Part = Part { pace: 150.0, bar: 6.0, slow: 0.3, rows: &[
    Row(&HARP, ROCK, "023532", -12.0, 0.7, 0.7), Row(&VIOLAS, ROCK, "", -12.0, 0.5, 0.5), Row(&GLOCK, "4a1b1F4E2b6~6", "", 12.0, 0.7, 0.8), Row(&BASSES, "d6~6~6a6", "", -24.0, 0.5, 0.5),
], lit: &[] };
// the lamp is lit: a dark chord, a brighter one, then home
static DAWN: Part = Part { pace: 150.0, bar: 6.0, slow: 0.0, rows: &[
    Row(&SWELL, "c6", "", 0.0, 1.2, 1.2), Row(&VIOLINS, "d1e1g1a1b1C1", "", 0.0, 0.1, 1.0), Row(&VIOLINS, "d1e1g1a1b1C1", "", 12.0, 0.0, 0.8), Row(&VIOLAS, "gb-DE1gb-DE1gb-DE1aDEG1aDEG1aDEG1", "", -12.0, 0.1, 1.2), Row(&HORN, "D3E3", "", -12.0, 0.2, 0.9),
    Row(&BASSES, "a6", "", -24.0, 0.5, 0.5), Row(&HARP, "gb-DE3aDEG3", "024", -12.0, 0.5, 0.9), Row(&TIMPANI, "", "999999999999", -15.0, 0.02, 0.4),
], lit: &[] };
static LIGHT: Part = Part { pace: 150.0, bar: 6.0, slow: 1.0, rows: &[
    Row(&CRASH, "c6", "", 0.0, 1.0, 1.0), Row(&BELL, "f6", "", 0.0, 1.2, 1.2), Row(&VIOLINS, "FAD'2FAD'2FAD'2", "", 0.0, 0.5, 0.1), Row(&CHOIR, "dfaD2dfaD2dfaD2", "", 0.0, 1.2, 0.4), Row(&GLOCK, "D'1A1F1D1A1B1", "", 12.0, 1.2, 0.5), Row(&BASSES, "d6", "", -24.0, 0.8, 0.8),
    Row(&VIOLAS, "dfaD2dfaD2dfaD2", "", -12.0, 1.1, 0.3), Row(&HARP, "dfaD6", "023567", -12.0, 1.0, 0.6), Row(&TIMPANI, "", "955433222223", -22.0, 0.5, 0.5), Row(&HORN, "D4a1b1", "", -12.0, 0.5, 1.0),
], lit: &[] };
// somewhere small: one tune, dressed by whoever keeps the place
const LULL: &str = "F3E1a4g3b1D4F3E1b4C3D1E4D3E1F2B2A3F1C4b3D1G2F2E8";
const NOOK: &str = "dfaE8dgbE8fabD8egaC8gbDF8faCE8egbD8egaD8";
const DEEP: &str = "d8g8b8a8g8f8e8a8";
static WORKSHOP: Part = Part { pace: 196.0, bar: 8.0, slow: 0.3, rows: &[
    Row(&CLARINET, LULL, "", 0.0, 0.8, 0.8), Row(&MARIMBA, NOOK, ".2.3.2.3", -12.0, 0.9, 0.9), Row(&PIZZ, DEEP, "0...1...", -24.0, 1.0, 1.0), Row(&VIOLAS, NOOK, "", -12.0, 0.4, 0.5),
], lit: &[] };
static OAK: Part = Part { pace: 236.0, bar: 8.0, slow: 0.3, rows: &[
    Row(&PIZZ, LULL, "", 0.0, 1.6, 1.6), Row(&MARIMBA, LULL, "", 0.0, 1.6, 1.6), Row(&CLARINET, NOOK, "..*...*.", -12.0, 0.4, 0.4), Row(&PIZZ, DEEP, "0...1...", -24.0, 1.2, 1.2), Row(&TAIKO, "", "5.....3.4...3.2.", -12.0, 0.6, 0.6),
], lit: &[] };
static ENGINE: Part = Part { pace: 184.0, bar: 8.0, slow: 0.0, rows: &[
    Row(&GLOCK, LULL, "", 12.0, 1.8, 1.8), Row(&MARIMBA, NOOK, "02120212", -12.0, 1.0, 1.0), Row(&PIZZ, DEEP, "0..0..1.", -24.0, 1.3, 1.3), Row(&CHOIR, NOOK, "", -12.0, 0.4, 0.5), Row(&HAT, "", "6...3...5...3...", 0.0, 0.9, 0.9),
], lit: &[] };
static DOCK: Part = Part { pace: 172.0, bar: 8.0, slow: 0.5, rows: &[
    Row(&FLUTE, LULL, "", 0.0, 0.8, 0.8), Row(&HARP, NOOK, "02345432", -12.0, 0.6, 0.6), Row(&HORN, NOOK, "", -12.0, 0.15, 0.2), Row(&BASSES, DEEP, "", -24.0, 0.5, 0.5),
], lit: &[] };

#[derive(Clone, Copy, PartialEq)]
pub enum Song { /** Waiting for its lamp. */ Town, /** With it lit. */ Lit, /** The moment it lights. */ Lamp, /** Somewhere small, by lane. */ Place(usize), Battle, Victory }
/// The parts of a song in order, and where it goes back to at the end.
fn song(s: Song) -> (&'static [&'static Part], usize) {
    static TOWN: [&Part; 10] = [&DAWN, &LIGHT, &C1, &OUT, &INTRO, &A1, &A2, &B1, &C1, &OUT];
    static BATTLE: [&Part; 5] = [&B_IN, &B_A, &B_A2, &B_B, &B_C];
    static VICTORY: [&Part; 2] = [&WON, &REST];
    static PLACES: [&Part; 4] = [&WORKSHOP, &OAK, &ENGINE, &DOCK];
    match s { Song::Town | Song::Lit => (&TOWN[4..], 1), Song::Lamp => (&TOWN, 5), Song::Battle => (&BATTLE, 1), Song::Victory => (&VICTORY, 1), Song::Place(i) => (&PLACES[i..i + 1], 0) }
}

/// What's underfoot.
#[derive(Clone, Copy, PartialEq)]
pub enum Floor { Stone, Wood, Water }
#[derive(Clone, Copy, PartialEq)]
pub enum Sfx { Tick, Ok, Back, Hit, Crit, Cast, Heal, Grow, Down, Wipe, Ready }

// ---------------------------------------------------------------- making sounds
/// What we work out ourselves runs at this rate.
const RATE: f32 = 32000.0;
/// How loud everything is together, and the music within it.
const LOUD: f32 = 0.72;
const MUSIC: f32 = 0.3;
/// A sine, near enough, from a turn that goes 0 to 1.
fn wave(turn: f32) -> f32 { let x = turn.fract() - 0.5; let s = x * (8.0 - 16.0 * x.abs()); s * (0.775 + 0.225 * s.abs()) }
/// What something loses with each sample to have all but died away after this long.
fn fade(secs: f32, rate: f32) -> f32 { 0.001f32.powf(1.0 / (secs * rate)) }
impl Player {
    /// One stroke of a plucked or struck thing at this pitch, and how far off pitch it came out.
    fn stroke(&self, f: f32, r: &mut Rng) -> (Vec<f32>, f32) {
        if self.ring > 0.0 {
            // a plucked string is a kink, two sevenths of the way along, that runs round and round and gets duller each time
            let n = (RATE / f - 0.5) as usize;
            let mut s = vec![0.0; (self.ring * RATE) as usize];
            let mut dull = 0.0;
            for i in 0..n * 2 { dull += (if i % n < n * 2 / 7 { 0.7 } else { -0.3 } + r.both() * 0.3 - dull) * 0.5; if i >= n { s[i - n] = dull; } }
            let keep = fade(self.ring * (200.0 / f).powf(0.3).min(1.2), f) * 0.5;
            for i in n + 1..s.len() { s[i] = (s[i - n] + s[i - n - 1]) * keep; }
            let end = s.len() as f32;
            for (i, v) in s.iter_mut().enumerate() { *v *= (i as f32 / 20.0).min(1.0) * (1.0 - i as f32 / end); }
            return (s, f * (n as f32 + 0.5) / RATE);
        }
        let mut s = vec![0.0; (self.tones.iter().map(|t| t.2).fold(self.hiss.1, f32::max) * RATE) as usize];
        for &(times, vol, secs) in self.tones.iter().filter(|t| t.0 * f < RATE * 0.45) {
            let (mut turn, mut vol, keep, step, mut drop) = (0.0, vol, fade(secs, RATE), f * times / RATE, self.drop);
            for v in &mut s { *v += wave(turn) * vol; turn += step * (1.0 + drop); drop *= 0.9985; vol *= keep; }
        }
        let (mut vol, secs, low, high) = self.hiss;
        let (keep, [low, high], mut a, mut b) = (fade(secs.max(0.001), RATE), [low, high].map(|f| 1.0 - (f / RATE * -6.28).exp()), 0.0, 0.0);
        for v in s.iter_mut().take((secs * RATE) as usize) { a += (r.both() - a) * high; b += (a - b) * low; *v += (a - b) * vol; vol *= keep; }
        if self.back { s.reverse(); }
        (s, 1.0)
    }
}

/// A song on its way through its parts: the next part, the next row of it, and when that part starts.
struct Playing { parts: &'static [&'static Part], back: usize, next: usize, row: usize, at: f64, lit: bool, /** Straight out, through the section, and off the walls. */ out: [GainNode; 3] }
struct Desk {
    c: AudioContext, master: GainNode, /** Where effects go. */ near: GainNode, /** What the town sounds like by itself. */ harbour: GainNode, hall: ConvolverNode, many: GainNode, noise: AudioBuffer,
    made: Vec<(usize, AudioBuffer, f32)>, waves: Vec<(&'static str, PeriodicWave)>, rng: Rng, now: Option<Playing>, last: f64, /** Songs fading out, and when they're gone. */ old: Vec<(f64, [GainNode; 3])>,
    outdoors: bool, /** When the next wave, gull and bell are due. */ soon: [f64; 3],
}

#[derive(Default)]
pub struct Sound { desk: RefCell<Option<Desk>>, wanted: Cell<Option<Song>>, pub muted: Cell<bool>, hushed: Cell<bool>, /** When the last of it has faded after going quiet. */ faded: Cell<f64>, asleep: Cell<bool> }

/// Let a setting move in small steps and not with every sample. Nobody can hear the difference, and it costs a third.
fn coarse(p: &AudioParam) { let _ = js_sys::Reflect::set(p, &"automationRate".into(), &"k-rate".into()); }
/// Rock a setting to and fro, this often and this far.
fn rock(c: &AudioContext, often: f32, far: f32, what: &AudioParam) -> Res<()> {
    let (o, g) = (c.create_oscillator()?, c.create_gain()?);
    o.frequency().set_value(often);
    g.gain().set_value(far);
    o.connect_with_audio_node(&g)?.connect_with_audio_param(what)?;
    o.start()
}

fn gain(c: &AudioContext, v: f32, to: &AudioNode) -> Res<GainNode> {
    let g = c.create_gain()?;
    g.gain().set_value(v);
    g.connect_with_audio_node(to)?;
    Ok(g)
}

impl Desk {
    fn new(off: bool) -> Res<Desk> {
        // at two thirds of the usual rate everything here takes two thirds of the work, and there's nothing up there to miss
        let o = AudioContextOptions::new();
        o.set_sample_rate(RATE);
        let c = AudioContext::new_with_context_options(&o).or_else(|_| AudioContext::new())?;
        let (rate, mut rng) = (c.sample_rate(), Rng(7));
        // the last thing before the ears sees to it that nothing clips when a blow lands on a full orchestra
        let squash = c.create_dynamics_compressor()?;
        squash.threshold().set_value(-9.0);
        squash.knee().set_value(8.0);
        squash.ratio().set_value(12.0);
        squash.connect_with_audio_node(&c.destination())?;
        let master = gain(&c, if off { 0.0 } else { LOUD }, &squash)?;
        let (near, harbour, hall) = (gain(&c, 1.0, &master)?, gain(&c, 0.0, &master)?, c.create_convolver()?);
        hall.connect_with_audio_node(&*gain(&c, 0.9, &master)?)?;
        near.connect_with_audio_node(&*gain(&c, 0.14, &hall)?)?;
        let noise = c.create_buffer(1, rate as u32 * 3, rate)?;
        noise.copy_to_channel(&(0..rate as u32 * 3).map(|_| rng.both()).collect::<Vec<_>>(), 0)?;
        // one bow becomes a section: four copies, each drifting in and out of time and so in and out of tune
        let many = c.create_gain()?;
        for i in 0..4 {
            let (d, p) = (c.create_delay()?, c.create_stereo_panner()?);
            d.delay_time().set_value(0.011 + i as f32 * 0.0047);
            p.pan().set_value([-0.9, 0.9, -0.35, 0.35][i]);
            rock(&c, 0.37 + i as f32 * 0.13, 0.0021, &d.delay_time())?;
            many.connect_with_audio_node(&d)?.connect_with_audio_node(&p)?;
            p.connect_with_audio_node(&master)?;
        }
        // the sea on either side and a breeze, each rising and falling in its own time
        for (i, (kind, f, vol, pan)) in [(Cut::Lowpass, 380.0, 0.08, -0.8), (Cut::Lowpass, 460.0, 0.08, 0.8), (Cut::Bandpass, 620.0, 0.03, 0.1)].into_iter().enumerate() {
            let (s, q, g, p) = (c.create_buffer_source()?, c.create_biquad_filter()?, gain(&c, vol, &harbour)?, c.create_stereo_panner()?);
            s.set_buffer(Some(&noise));
            s.set_loop(true);
            s.playback_rate().set_value([0.83, 1.0, 0.91][i]);
            q.set_type(kind);
            q.frequency().set_value(f);
            for p in [q.frequency(), q.q(), q.gain(), q.detune()] { coarse(&p); }
            p.pan().set_value(pan);
            s.connect_with_audio_node(&q)?.connect_with_audio_node(&p)?.connect_with_audio_node(&g)?;
            rock(&c, 0.07 + i as f32 * 0.021, vol * 0.6, &g.gain())?;
            if i == 2 { rock(&c, 0.083, 180.0, &q.frequency())?; }
            s.start()?;
        }
        Ok(Desk { master, near, harbour, hall, many, noise, made: vec![], waves: vec![], rng, now: None, last: 0.0, old: vec![], outdoors: false, soon: [0.5, 7.0, 16.0], c })
    }
    /// A stone hall, from noise that fades, the high notes first.
    fn walls(&mut self) -> Res<()> {
        let rate = self.c.sample_rate();
        let (len, gone, duller) = ((rate * 1.8) as u32, fade(1.9, rate), fade(4.2, rate));
        let ir = self.c.create_buffer(2, len, rate)?;
        for ch in 0..2 {
            let (mut dull, mut loud, mut open) = (0.0, 1.0, 0.8);
            let mut d: Vec<f32> = (0..len).map(|i| { dull += (self.rng.both() - dull) * (open + 0.05); loud *= gone; open *= duller; dull * loud * (1.0 - i as f32 / len as f32) }).collect();
            d[..(rate * 0.018) as usize].fill(0.0); // the walls are six paces off
            ir.copy_to_channel(&d, ch)?;
        }
        self.hall.set_buffer(Some(&ir));
        Ok(())
    }
    /// A place to sit: how far to one side, where to play to, and how much of it goes to the walls.
    fn seat(&self, pan: f32, to: &AudioNode, far: f32, walls: &AudioNode) -> Res<StereoPannerNode> {
        let s = self.c.create_stereo_panner()?;
        s.pan().set_value(pan);
        s.connect_with_audio_node(to)?;
        s.connect_with_audio_node(&*gain(&self.c, far, walls)?)?;
        Ok(s)
    }
    /// Strike or pluck something. Each is worked out once for every three semitones, then played a little faster or slower.
    fn hit(&mut self, p: &'static Player, note: f32, at: f64, vol: f32, to: &AudioNode) -> Res<()> {
        let near = (note / 3.0).round() * 3.0;
        let key = p as *const _ as usize * 256 + (near as i32 + 99) as usize;
        let i = match self.made.iter().position(|m| m.0 == key) { Some(i) => i, None => {
            let (s, off) = p.stroke(freq(near), &mut self.rng);
            let b = self.c.create_buffer(1, s.len() as u32, RATE)?;
            b.copy_to_channel(&s, 0)?;
            self.made.push((key, b, off));
            self.made.len() - 1
        } };
        let s = self.c.create_buffer_source()?;
        s.set_buffer(Some(&self.made[i].1));
        s.playback_rate().set_value(2f32.powf((note - near) / 12.0) * self.made[i].2);
        s.connect_with_audio_node(&*gain(&self.c, vol * p.vol, to)?)?;
        s.start_with_when(at)
    }
    /// One voice holding its notes, one after another. In a chord, a note that comes twice running is `tied`.
    fn hold(&mut self, p: &Player, notes: &[(f32, f32, f32)], tied: bool, when: &dyn Fn(f32) -> f64, loud: &dyn Fn(f32, f32) -> f32, to: &AudioNode) -> Res<()> {
        if !p.reed.is_empty() && !self.waves.iter().any(|w| w.0 == p.reed) {
            let mut all: Vec<f32> = std::iter::once(0.0).chain(p.reed.bytes().map(|b| 2f32.powi(b as i32 - 57))).collect();
            self.waves.push((p.reed, self.c.create_periodic_wave(&mut vec![0.0; all.len()], &mut all)?));
        }
        let c = &self.c;
        let (Some(first), Some(last)) = (notes.first(), notes.last()) else { return Ok(()) };
        let (start, stop) = (when(first.1), when(last.1 + last.2) + 1.2);
        let (amp, cut, sway, deep) = (gain(c, 0.0, to)?, c.create_biquad_filter()?, c.create_oscillator()?, c.create_gain()?);
        cut.set_type(Cut::Lowpass);
        cut.connect_with_audio_node(&amp)?;
        for p in [cut.frequency(), cut.q(), cut.gain(), cut.detune()] { coarse(&p); }
        sway.frequency().set_value(4.9 + self.rng.next() * 0.5);
        deep.gain().set_value(0.0);
        sway.connect_with_audio_node(&deep)?;
        let mut going: Vec<OscillatorNode> = vec![];
        for cents in if p.pair > 0.0 { &[-0.5, 0.5][..] } else { &[0.0] } {
            let o = c.create_oscillator()?;
            o.detune().set_value(cents * p.pair);
            if let Some(w) = self.waves.iter().find(|w| w.0 == p.reed) { o.set_periodic_wave(&w.1); } else { o.set_type(Wave::Sawtooth); }
            o.connect_with_audio_node(&cut)?;
            coarse(&o.frequency());
            coarse(&o.detune());
            if p.vibrato > 0.0 { deep.connect_with_audio_param(&o.detune())?; }
            going.push(o);
        }
        if p.breath > 0.0 {
            let (s, q) = (c.create_buffer_source()?, c.create_biquad_filter()?);
            s.set_buffer(Some(&self.noise));
            s.set_loop(true);
            q.set_type(Cut::Bandpass);
            q.frequency().set_value(2200.0);
            s.connect_with_audio_node(&q)?.connect_with_audio_node(&*gain(c, p.breath, &cut)?)?;
            s.start_with_when_and_grain_offset_and_grain_duration(start, 0.0, stop - start)?;
        }
        let go = |p: &AudioParam, v: f32, at: f64, pace: f64| p.set_target_at_time(v, at, pace).map(|_| ());
        for (i, &(note, at, len)) in notes.iter().enumerate() {
            let (on, v) = (when(at), loud(at, note));
            let long = when(at + len) - on;
            for o in &going { go(&o.frequency(), freq(note), on, if i == 0 { 0.0001 } else { 0.012 })?; }
            go(&amp.gain(), v * p.vol, on, p.attack)?;
            go(&cut.frequency(), p.cut * (0.3 + 0.7 * v) * 2f32.powf((note - 12.0) / 24.0), on, p.attack * 1.3)?;
            if p.vibrato > 0.0 { go(&deep.gain(), 0.0, on, 0.03)?; if long > 0.5 { go(&deep.gain(), p.vibrato, on + 0.22, 0.25)?; } }
            if !(tied && notes.get(i + 1).is_some_and(|n| n.0 == note && n.1 == at + len)) { go(&amp.gain(), 0.0, on + long * p.stay - (p.release * 0.6).min(long * 0.3), p.release)?; }
        }
        for o in going.iter().chain([&sway]) { o.start_with_when(start)?; o.stop_with_when(stop)?; }
        Ok(())
    }
    /// Write one row of the score into the browser's diary.
    fn row(&mut self, part: &Part, row: &'static Row, at: f64, out: &[GainNode; 3]) -> Res<()> {
        let &Row(p, notes, how, up, from, to) = row;
        // nobody comes in at quite the same moment, and soft players least of all
        let (beat, len, at) = (60.0 / part.pace, part.len(), at + self.rng.next() as f64 * p.attack * 0.15);
        let when = move |b: f32| { let slow = ((b - len + part.bar) / part.bar).clamp(0.0, 1.0) as f64; at + beat * (b as f64 + part.slow * slow * slow) };
        // louder on the first beat, and the higher it goes
        let loud = move |b: f32, n: f32| (from + (to - from) * (b / len).min(1.0)) * if b % part.bar == 0.0 { 1.0 } else { 0.86 } * 2f32.powf((n - up - 12.0) / 24.0);
        let seat = self.seat(p.pan, &out[p.many as usize], p.far, &out[2])?;
        if notes.is_empty() {
            for (i, c) in how.bytes().cycle().take(len as usize * 2).enumerate().filter(|c| c.1 != b'.') { let b = i as f32 / 2.0; self.hit(p, up, when(b), loud(b, up + 12.0) * (c - b'0') as f32 / 9.0, &seat)?; }
            return Ok(());
        }
        let (line, long) = read(notes);
        let mut all: Vec<Note> = vec![];
        for turn in 0..(len / long).round() as usize { for (chord, at, lasts) in &line {
            let (chord, at): (Vec<f32>, f32) = (chord.iter().map(|n| n + up).collect(), at + turn as f32 * long);
            if how.is_empty() { all.push((chord, at, *lasts)); continue; }
            for (i, c) in how.bytes().cycle().take(*lasts as usize).enumerate().filter(|c| c.1 != b'.') {
                let k = (c as usize).wrapping_sub(48);
                all.push((if c == b'*' { chord.clone() } else { vec![chord[k % chord.len()] + (k / chord.len()) as f32 * 12.0] }, at + i as f32, 1.0));
            }
        } }
        if p.tones.is_empty() && p.ring == 0.0 && p.hiss.0 == 0.0 {
            let voices = all.iter().map(|n| n.0.len()).max().unwrap_or(0);
            for v in 0..voices {
                let one: Vec<_> = all.iter().filter_map(|n| n.0.get(v).map(|p| (*p, n.1, n.2))).collect();
                self.hold(p, &one, voices > 1, &when, &loud, &seat)?;
            }
            return Ok(());
        }
        for (chord, at, _) in &all { for n in chord {
            let (late, push) = (self.rng.next() as f64 * 0.01, 0.9 + self.rng.next() * 0.2);
            self.hit(p, *n, when(*at) + late, loud(*at, *n) * push, &seat)?;
        } }
        Ok(())
    }
    /// What there is to do each frame.
    fn pump(&mut self) -> Res<()> {
        if self.hall.buffer().is_none() { return self.walls(); }
        let now = self.c.current_time();
        self.old.retain(|(gone, out)| now < *gone || { for o in out { let _ = o.disconnect(); } false });
        if self.outdoors { self.potter(now)?; }
        // a row a frame, so that no frame has much to do, or a few if frames are slow
        for _ in 0..1 + ((now - self.last) * 30.0) as usize { self.ahead(now)?; }
        self.last = now;
        Ok(())
    }
    /// Keep the music a little ahead of the clock.
    fn ahead(&mut self, now: f64) -> Res<()> {
        let Some(mut p) = self.now.take() else { return Ok(()) };
        if p.at < now + 1.2 {
            let part = p.parts[p.next];
            // after a long wait, carry on from here
            if p.row == 0 { p.at = p.at.max(now + 0.05); }
            let all = part.rows.len() + if p.lit { part.lit.len() } else { 0 };
            self.row(part, part.rows.get(p.row).unwrap_or_else(|| &part.lit[p.row - part.rows.len()]), p.at, &p.out)?;
            p.row += 1;
            if p.row == all {
                p.at += 60.0 / part.pace * (part.len() as f64 + part.slow);
                (p.row, p.next) = (0, if p.next + 1 < p.parts.len() { p.next + 1 } else { p.back });
            }
        }
        self.now = Some(p);
        Ok(())
    }
    fn play(&mut self, s: Option<Song>) -> Res<()> {
        let now = self.c.current_time();
        self.outdoors = !matches!(s, Some(Song::Battle | Song::Victory | Song::Place(_)));
        self.harbour.gain().set_target_at_time(self.outdoors as u8 as f32, now, 0.5)?;
        if let Some(p) = self.now.take() {
            for o in &p.out { o.gain().set_target_at_time(0.0, now, 0.15)?; }
            self.old.push((now + 1.5, p.out));
        }
        let Some(s) = s else { return Ok(()) };
        let out = [gain(&self.c, MUSIC, &self.master)?, gain(&self.c, MUSIC, &self.many)?, gain(&self.c, MUSIC, &self.hall)?];
        let (parts, back) = song(s);
        self.now = Some(Playing { parts, back, next: 0, row: 0, at: now + 0.2, lit: matches!(s, Song::Lit | Song::Lamp), out });
        Ok(())
    }

    /// Something that slides: a band of noise, or a `throat`, going through these pitches and loudnesses at an even pace.
    fn slide(&self, throat: bool, at: f64, secs: f64, pitch: &mut [f32], loud: &mut [f32], to: &AudioNode) -> Res<()> {
        let (amp, band) = (gain(&self.c, 0.0, to)?, self.c.create_biquad_filter()?);
        amp.gain().set_value_curve_at_time(loud, at, secs)?;
        band.connect_with_audio_node(&amp)?;
        if throat {
            let o = self.c.create_oscillator()?;
            o.set_type(Wave::Sawtooth);
            o.frequency().set_value_curve_at_time(pitch, at, secs)?;
            o.connect_with_audio_node(&band)?;
            o.start_with_when(at)?;
            o.stop_with_when(at + secs)?;
            for p in pitch.iter_mut() { *p *= 3.5; }
        } else {
            let s = self.c.create_buffer_source()?;
            s.set_buffer(Some(&self.noise));
            s.set_loop(true);
            s.connect_with_audio_node(&band)?;
            s.start_with_when_and_grain_offset_and_grain_duration(at, at % 2.9, secs)?;
            band.set_type(Cut::Bandpass);
        }
        band.frequency().set_value_curve_at_time(pitch, at, secs)?;
        Ok(())
    }
    /// The harbour goes about its evening: a wave laps the quay, a gull has something to say, a ship's bell gives the time.
    fn potter(&mut self, now: f64) -> Res<()> {
        for i in 0..3 {
            if now < self.soon[i] { continue; }
            let mut r = || self.rng.next();
            self.soon[i] = now + [2.4, 15.0, 30.0][i] * (0.6 + r() as f64);
            let (side, a, b, c) = (r() * 1.8 - 0.9, r(), r(), r());
            let seat = self.seat(side, &self.harbour, [0.2, 0.8, 1.0][i], &self.hall)?;
            match i {
                0 => {
                    let (f, v) = (0.8 + a * 0.5, 0.5 + b * 0.5);
                    self.slide(false, now, 1.4 + c as f64, &mut [240.0 * f, 650.0 * f, 1200.0 * f, 500.0 * f, 260.0 * f], &mut [0.0, 0.05 * v, 0.14 * v, 0.04 * v, 0.0], &seat)?;
                    for j in 0..(c * 4.0) as i32 { self.hit(&PLOP, 10.0 + (a * 7.0 + j as f32 * 3.7) % 13.0, now + 0.5 + ((b + j as f32 * 0.37) % 1.0) as f64, 0.03 * v, &seat)?; }
                }
                1 => for j in 0..2 + (a * 4.0) as i32 {
                    let (f, v) = (820.0 + b * 240.0 - j as f32 * 14.0, 0.05 - j as f32 * 0.006);
                    self.slide(true, now + j as f64 * (0.42 + c as f64 * 0.15), 0.3 + c as f64 * 0.12, &mut [f * 0.75, f * 1.3, f * 1.18, f * 0.8], &mut [0.0, v, v * 0.8, v * 0.3, 0.0], &seat)?;
                },
                _ => for t in [0.0, 0.42, 1.9, 2.32].into_iter().take(if a < 0.5 { 2 } else { 4 }) { self.hit(&GLOCK, 21.0, now + t, 0.2, &seat)?; },
            }
        }
        Ok(())
    }
    /// A few notes, one after another.
    fn run(&mut self, p: &'static Player, notes: &str, step: f64, vol: f32) -> Res<()> {
        let (t, near) = (self.c.current_time(), self.near.clone());
        for (chord, at, _) in read(notes).0 { self.hit(p, chord[0], t + at as f64 * step, vol, &near)?; }
        Ok(())
    }
    fn sfx(&mut self, s: Sfx) -> Res<()> {
        let (t, near) = (self.c.current_time(), self.near.clone());
        match s {
            Sfx::Tick => self.run(&WOOD, "D'1", 0.0, 0.07),
            Sfx::Ok => self.run(&MARIMBA, "A1D'1", 0.06, 0.13),
            Sfx::Back => self.run(&MARIMBA, "D1a1", 0.07, 0.15),
            Sfx::Ready => self.run(&GLOCK, "A1D'1", 0.08, 0.3),
            Sfx::Hit => { self.hit(&TAIKO, -12.0, t, 0.3, &near)?; self.hit(&SNARE, 9.0, t, 0.26, &near) }
            Sfx::Crit => { self.hit(&TAIKO, -19.0, t, 0.45, &near)?; self.hit(&SNARE, 4.0, t, 0.38, &near)?; self.hit(&CRASH, 0.0, t, 0.3, &near) }
            Sfx::Cast => { self.run(&HARP, "D1F1A1D'1F'1", 0.05, 0.25)?; self.run(&GLOCK, "4D'1F'1", 0.05, 0.3)?; self.slide(false, t, 0.6, &mut [500.0, 1500.0, 3200.0, 4500.0], &mut [0.0, 0.05, 0.1, 0.0], &near) }
            Sfx::Heal => { self.run(&HARP, "g1b1D1G1", 0.08, 0.2)?; self.run(&GLOCK, "G1B1D'1G'1", 0.08, 0.3) }
            Sfx::Grow => { for k in [1.0, 1.03] { self.slide(true, t, 0.8, &mut [46.0 * k, 70.0 * k, 58.0 * k, 92.0 * k], &mut [0.0, 0.1, 0.07, 0.12, 0.0], &near)?; } self.slide(false, t, 0.8, &mut [120.0, 420.0, 260.0], &mut [0.0, 0.2, 0.0], &near) }
            Sfx::Down => { self.hit(&TAIKO, -17.0, t, 0.3, &near)?; self.slide(true, t, 0.6, &mut [300.0, 190.0, 105.0, 55.0], &mut [0.0, 0.1, 0.07, 0.04, 0.0], &near) }
            Sfx::Wipe => { self.run(&HARP, "b1D1F1B1D'1F'1", 0.035, 0.18)?; self.hit(&TAIKO, -14.0, t, 0.2, &near)?; self.slide(false, t, 0.9, &mut [300.0, 2400.0, 3600.0, 1700.0, 500.0], &mut [0.0, 0.2, 0.13, 0.05, 0.0], &near) }
        }
    }
}
impl Part {
    /// In eighths: as long as its longest line.
    fn len(&self) -> f32 { self.rows.iter().map(|r| read(r.1).1).fold(0.0, f32::max) }
}
impl Sound {
    fn off(&self) -> bool { self.muted.get() || self.hushed.get() }
    /// Browsers only allow sound after a click or key press; call this from one.
    pub fn unlock(&self) {
        let mut d = self.desk.borrow_mut();
        if let Some(d) = &*d { if !self.off() { let _ = d.c.resume(); } return; }
        if let Ok(mut new) = Desk::new(self.off()) {
            let _ = new.play(self.wanted.get());
            *d = Some(new);
        }
    }
    /// Sound or silence, for whichever reason.
    fn level(&self) {
        let (off, d) = (self.off(), self.desk.borrow());
        let Some(d) = &*d else { return };
        let _ = d.master.gain().set_target_at_time(if off { 0.0 } else { LOUD }, d.c.current_time(), 0.05);
        self.faded.set(d.c.current_time() + 1.0);
        self.asleep.set(false);
        if !off { let _ = d.c.resume(); }
    }
    pub fn mute(&self, m: bool) { self.muted.set(m); self.level(); }
    /// Quiet while something else is playing, whatever the visitor chose for the town.
    pub fn hush(&self, on: bool) { self.hushed.set(on); self.level(); }
    /// The visitor has gone to look at something else, or come back.
    pub fn away(&self, gone: bool) { if let Some(d) = &*self.desk.borrow() { let _ = if gone { d.c.suspend() } else if self.off() { return } else { d.c.resume() }; } }
    pub fn play(&self, s: Option<Song>) {
        if self.wanted.replace(s) == s { return; }
        if let Some(d) = &mut *self.desk.borrow_mut() { let _ = d.play(s); }
    }
    pub fn pump(&self) {
        let Some(d) = &mut *self.desk.borrow_mut() else { return };
        // once it has died away, silence costs nothing
        if self.off() && d.c.current_time() > self.faded.get() { if !self.asleep.replace(true) { let _ = d.c.suspend(); } return; }
        let _ = d.pump();
    }
    fn with(&self, f: impl FnOnce(&mut Desk, f64) -> Res<()>) { if !self.off() && let Some(d) = &mut *self.desk.borrow_mut() { let now = d.c.current_time(); let _ = f(d, now); } }
    pub fn sfx(&self, s: Sfx) { self.with(|d, _| d.sfx(s)) }
    /// One syllable of pixel speech.
    pub fn blip(&self, pitch: f32) { self.with(|d, t| { let n = (pitch / 261.6).log2() * 12.0 + d.rng.both() * 1.5; d.hit(&TALK, n, t, 0.035, &d.near.clone()) }) }
    /// A single clear chime, for climbing scales.
    pub fn chime(&self, step: usize) { self.with(|d, t| d.hit(&GLOCK, [14.0, 16.0, 18.0, 21.0, 23.0, 26.0, 28.0, 30.0, 33.0][step.min(8)], t, 0.5, &d.near.clone())) }
    /// A foot on the ground: a scuff on stone, a knock on wood, a plop in water. `hard` is 0 for a stroll and 1 for a landing.
    pub fn step(&self, on: Floor, hard: f32) {
        self.with(|d, t| {
            let (p, n) = match on { Floor::Stone => (&STONE, -15.0), Floor::Wood => (&PLANK, -5.0), Floor::Water => (&SPLASH, 8.0) };
            let n = n + d.rng.both() * 2.5 - hard * 3.0;
            d.hit(p, n, t, 0.05 + hard * 0.15, &d.near.clone())
        })
    }
    /// Cloth and breath, going up.
    pub fn leap(&self) { self.with(|d, t| d.slide(false, t, 0.2, &mut [600.0, 1100.0, 1900.0], &mut [0.0, 0.12, 0.04, 0.0], &d.near)) }
    pub fn close(&self) { if let Some(d) = self.desk.take() { let _ = d.c.close(); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_fills_its_part() {
        assert!((freq(9.0) - 440.0).abs() < 0.01 && (freq(0.0) - 261.63).abs() < 0.01 && (freq(-18.0) - 92.5).abs() < 0.01);
        assert_eq!(read("a1F+2~1gb,2"), (vec![(vec![9.0], 0.0, 1.0), (vec![19.0], 1.0, 3.0), (vec![7.0, -1.0], 4.0, 2.0)], 6.0));
        for s in [Song::Lamp, Song::Battle, Song::Victory, Song::Place(0), Song::Place(1), Song::Place(2), Song::Place(3)] { for p in song(s).0 { for r in p.rows.iter().chain(p.lit) {
            let long = if r.1.is_empty() { r.2.len() as f32 / 2.0 } else { read(r.1).1 };
            assert!(p.len() % long == 0.0, "{} {}", r.1, r.2);
        } } }
    }
}
