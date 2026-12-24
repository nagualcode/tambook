//! Which key is which. The low octaves follow General MIDI closely enough
//! that an ordinary drum pattern, sent here unchanged, comes out as a
//! bloco: kick → fundo, snare → caixa, hats → repique, toms → dobra and
//! virado, bongos → bacurinha, congas → timbau, claves and wood block →
//! bloco, triangle → triangle.

use super::bloco::Who;
use super::design::Kind;
use super::strike::Stroke;

#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub note: u8,
    pub hits: &'static [(Kind, Stroke, Who)],
    pub name: &'static str,
}

use Kind::*;
use Stroke::{Accent, Bass, Buzz, Muted, Open, Rim, Slap};
use Who::{All, Lead, Rack};

const fn k(note: u8, name: &'static str, hits: &'static [(Kind, Stroke, Who)]) -> Key {
    Key { note, hits, name }
}

pub const KEYS: &[Key] = &[
    k(35, "All surdos", &[(FundoII, Open, All), (FundoI, Open, All), (Dobra, Open, All)]),
    k(36, "Fundo II", &[(FundoII, Open, All)]),
    k(37, "Caixa rim", &[(Caixa, Rim, All)]),
    k(38, "Caixa", &[(Caixa, Open, All)]),
    k(39, "Caixa rebote", &[(Caixa, Buzz, All)]),
    k(40, "Caixa accent", &[(Caixa, Accent, All)]),
    k(41, "Fundo I", &[(FundoI, Open, All)]),
    k(42, "Repique", &[(Repique, Open, All)]),
    k(43, "Dobra", &[(Dobra, Open, All)]),
    k(44, "Repique muted", &[(Repique, Muted, All)]),
    k(45, "Dobra accent", &[(Dobra, Accent, All)]),
    k(46, "Repique accent", &[(Repique, Accent, All)]),
    k(47, "Dobra muted", &[(Dobra, Muted, All)]),
    k(48, "Virado low", &[(Virado, Open, Rack(0))]),
    k(49, "Repique rim", &[(Repique, Rim, All)]),
    k(50, "Virado mid", &[(Virado, Open, Rack(1))]),
    k(51, "Repique rufo", &[(Repique, Buzz, All)]),
    k(52, "Virado high", &[(Virado, Open, Rack(2))]),
    k(53, "Fundo II muted", &[(FundoII, Muted, All)]),
    k(54, "Bacurinha rim", &[(Bacurinha, Rim, All)]),
    k(55, "Fundo I muted", &[(FundoI, Muted, All)]),
    k(56, "Dobra rim", &[(Dobra, Rim, All)]),
    k(57, "Fundo rims", &[(FundoII, Rim, All), (FundoI, Rim, All)]),
    k(58, "Virado muted", &[(Virado, Muted, All)]),
    k(59, "Everybody", &[(FundoII, Accent, All), (FundoI, Accent, All), (Dobra, Accent, All), (Virado, Accent, All), (Repique, Accent, All), (Bacurinha, Accent, All), (Caixa, Accent, All), (Timbau, Slap, All), (Agogo, Open, Rack(1)), (Bloco, Accent, All)]),
    k(60, "Bacurinha", &[(Bacurinha, Open, All)]),
    k(61, "Bacurinha accent", &[(Bacurinha, Accent, All)]),
    k(62, "Timbau slap", &[(Timbau, Slap, All)]),
    k(63, "Timbau open", &[(Timbau, Open, All)]),
    k(64, "Timbau bass", &[(Timbau, Bass, All)]),
    k(65, "Lead repique", &[(Repique, Open, Lead)]),
    k(66, "Lead repique accent", &[(Repique, Accent, Lead)]),
    k(67, "Timbau accent", &[(Timbau, Accent, All)]),
    k(68, "Timbau fingers", &[(Timbau, Muted, All)]),
    k(69, "Lead timbau open", &[(Timbau, Open, Lead)]),
    k(70, "Lead timbau slap", &[(Timbau, Slap, Lead)]),
    k(71, "Lead timbau bass", &[(Timbau, Bass, Lead)]),
    k(72, "Agogô low", &[(Agogo, Open, Rack(0))]),
    k(73, "Agogô low muted", &[(Agogo, Muted, Rack(0))]),
    k(74, "Agogô high", &[(Agogo, Open, Rack(1))]),
    k(75, "Bloco", &[(Bloco, Open, All)]),
    k(76, "Bloco accent", &[(Bloco, Accent, All)]),
    k(77, "Agogô high muted", &[(Agogo, Muted, Rack(1))]),
    k(80, "Triangle held", &[(Agogo, Muted, Rack(2))]),
    k(81, "Triangle open", &[(Agogo, Open, Rack(2))]),
    // General MIDI 2's own surdos.
    k(86, "Fundo II muted", &[(FundoII, Muted, All)]),
    k(87, "Fundo II", &[(FundoII, Open, All)]),
];

pub fn key(note: u8) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.note == note)
}

/// `36` → `C1`, with middle C as C3, the way Live counts.
pub fn note_name(note: u8) -> String {
    const N: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", N[note as usize % 12], i32::from(note / 12) - 2)
}
