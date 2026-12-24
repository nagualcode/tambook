//! What is struck in a bloco and is not a drum: two forged bells on one
//! stem (agogô), a bent bar of steel (triângulo), a hollow block of wood.
//!
//! They ring the way the drums do, through the same resonators and under
//! the same hands; only the list of modes comes from elsewhere. A bell is a
//! ring that bends, `f ∝ n(n²−1)/√(n²+1)`, held stiff at the stem and never
//! quite round, so that every mode is two; a triangle is a free bar,
//! `f ∝ (2n+1)²`, that somebody folded in three places; a block is a plank
//! over a box of air.

use super::design::{Design, FLAT, Kind, Part, Voice};
use super::rng::Rng;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Solid {
    LowBell,
    HighBell,
    Triangle,
    Block,
}

pub const SOLIDS: [Solid; 4] = [Solid::LowBell, Solid::HighBell, Solid::Triangle, Solid::Block];

/// One mode: Hz, T60 in s, 1/√(modal mass), nodal diameters or half waves,
/// place of the pattern, and pressure for a unit of its acceleration.
struct Ring {
    f: f64,
    t60: f64,
    amp: f64,
    m: usize,
    axis: f64,
    level: f64,
}

fn bell(f0: f64, rng: &mut Rng) -> Vec<Ring> {
    // Modes with one more nodal circle lie between those without; the stem
    // hardly lets the lowest of all move.
    const AROUND: [(usize, f64, f64); 11] = [(2, 1.0, 1.0), (2, 1.93, 0.30), (3, 2.41, 0.85), (3, 3.36, 0.35), (4, 4.17, 0.62), (4, 5.21, 0.24), (5, 6.33, 0.45), (5, 7.58, 0.20), (6, 8.86, 0.32), (7, 11.7, 0.22), (8, 14.9, 0.14)];
    let mut v = Vec::new();
    for (n, ratio, level) in AROUND {
        let f = f0 * ratio * (1.0 + 0.008 * f64::from(rng.gauss()));
        if f > 17_000.0 {
            continue;
        }
        // Hammered, not turned: the two of each pair are a little apart and
        // do not share the blow.
        let split = 0.004 + 0.010 * rng.uniform();
        let axis = rng.uniform() * PI / n as f64;
        for side in 0..2 {
            let s = side as f64;
            v.push(Ring { f: f * (1.0 + split * (s - 0.5)), t60: 1.15 / (1.0 + (f / 2600.0).powf(1.25)), amp: 4.1, m: n, axis: axis + s * PI / (2.0 * n as f64), level });
        }
    }
    v
}

fn triangle(rng: &mut Rng) -> Vec<Ring> {
    // Sixty centimetres of half-inch bar. Below a kilohertz a rod this thin
    // slips through the air without a sound.
    let f1 = 22.0;
    let mut v = Vec::new();
    for n in 5..29 {
        let f = f1 * ((2 * n + 1) as f64).powi(2);
        for side in 0..2 {
            // In the plane of the bends and across it.
            let f = f * (1.0 + 0.020 * f64::from(rng.gauss()) + 0.012 * side as f64);
            if f > 17_500.0 {
                continue;
            }
            let loud = (f / 6000.0).powf(1.1) / (1.0 + (f / 7500.0).powi(3));
            v.push(Ring { f, t60: 1.9 / (1.0 + (f / 5200.0).powf(1.1)), amp: 2.1, m: n, axis: rng.uniform() * 0.6, level: loud * if side == 0 { 1.0 } else { 0.7 } });
        }
    }
    v
}

fn block(rng: &mut Rng) -> Vec<Ring> {
    // The air in the slot, then the plank.
    [(905.0, 0.095, 1.0), (1490.0, 0.070, 0.62), (2110.0, 0.055, 0.30), (2870.0, 0.048, 0.34), (3920.0, 0.038, 0.22), (5240.0, 0.030, 0.17), (6900.0, 0.024, 0.12), (8800.0, 0.018, 0.08)]
        .into_iter()
        .enumerate()
        .map(|(n, (f, t60, level))| Ring { f: f * (1.0 + 0.006 * f64::from(rng.gauss())), t60, amp: 3.2, m: n + 1, axis: 0.35 * rng.uniform(), level })
        .collect()
}

pub fn design(s: Solid) -> Design {
    let mut rng = Rng::new(0x50_11D + s as u64 * 7919);
    let (kind, modes) = match s {
        // A fourth apart.
        Solid::LowBell => (Kind::Agogo, bell(587.3, &mut rng)),
        Solid::HighBell => (Kind::Agogo, bell(784.0, &mut rng)),
        Solid::Triangle => (Kind::Agogo, triangle(&mut rng)),
        Solid::Block => (Kind::Bloco, block(&mut rng)),
    };
    // One player of each is heard over thirty drums, and not much over.
    let heard = match s {
        Solid::LowBell => 0.024,
        Solid::HighBell => 0.0155,
        Solid::Triangle => 0.027,
        Solid::Block => 0.085,
    };
    let mut voices: Vec<Voice> = modes
        .into_iter()
        .map(|r| {
            let sign = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            let far = heard * r.level * sign;
            Voice {
                part: Part::Solid,
                f: r.f,
                alpha: 6.91 / r.t60,
                alpha_out: 0.0,
                alpha_air: 0.0,
                m: r.m,
                k: 0.0,
                tension: 1.0,
                struck: 1.0,
                upper: &FLAT,
                lower: &FLAT,
                amp: r.amp,
                axis: r.axis,
                phase: 0.0,
                near: far,
                far,
                late: TAU * rng.uniform(),
                grain: 0.0,
            }
        })
        .collect();
    voices.sort_by(|x, y| x.alpha.total_cmp(&y.alpha));
    Design::of_solid(kind, s, voices)
}

/// Shape of mode `v` where the stick lands: `r` along the body, `th` round it.
pub fn shape(s: Solid, v: &Voice, r: f64, th: f64) -> f64 {
    v.amp
        * match s {
            // The mouth moves most; the stem not at all.
            Solid::LowBell | Solid::HighBell => (v.m as f64 * (th - v.axis)).cos() * (0.5 * PI * r).sin(),
            Solid::Triangle => ((v.m as f64 + 0.5) * PI * (0.5 + 0.22 * r) + v.axis).cos(),
            Solid::Block => (v.m as f64 * 0.9 * r + v.axis).cos(),
        }
}
