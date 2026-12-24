//! The wires under the caixa. Eight lengths of wire, each held against the
//! lower head by its own tension; the head throws them off and they come
//! back when they please. Up to a point they stay on and the drum sounds
//! like a tom; beyond it they part company with the head and every return
//! is a small blow. The noise of a snare drum is those blows, not noise.

use super::bank::Bank;
use super::design::{Design, Part, Voice};
use super::rng::Rng;
use super::simd::mad;
use crate::dispatch;
use std::f64::consts::TAU;

pub const WIRES: usize = 8;
/// Low voices that move the lower head, and the lower head's own high ones:
/// the first voices of the drum, in that order, so that the wires find them
/// side by side.
const FEEL: usize = 32;
const HISS: usize = 72;

/// Puts the voices the wires deal with first.
pub fn line_up(voices: &mut [Voice]) {
    let moves = |v: &Voice| f64::from(v.lower.iter().fold(0.0f32, |m, x| m.max(x.abs()))) / v.f;
    let low = |v: &Voice| v.part == Part::Low;
    voices.sort_by(|a, b| low(b).cmp(&low(a)).then(if low(a) && low(b) { moves(b).total_cmp(&moves(a)) } else { std::cmp::Ordering::Equal }));
    voices[FEEL..].sort_by_key(|v| v.part != Part::Under);
}

#[repr(C, align(32))]
#[derive(Clone)]
pub struct Snare {
    /// Lower head's shape at each wire, for the first [`FEEL`] voices: where
    /// the head is.
    across: [[f32; WIRES]; FEEL],
    /// What a newton on each wire does to those voices and to the [`HISS`]
    /// after them.
    press: [[f32; FEEL + HISS]; WIRES],
    y: [f32; WIRES],
    v: [f32; WIRES],
    /// ω²dt² and damping of each wire alone, where it would rest without
    /// the head, contact stiffness over (1 + …), dt²/m.
    pull: [f32; WIRES],
    loss: [f32; WIRES],
    rest: [f32; WIRES],
    stiff: [f32; WIRES],
    ease: [f32; WIRES],
    /// Σ c·b of each wire's push, for the direct sound.
    say: [f32; WIRES],
}

impl Snare {
    /// `tight`: 0 rattling loose, 1 choked.
    pub fn new(d: &Design, fs: f64, tight: f64, rng: &mut Rng) -> Self {
        let dt2 = 1.0 / (fs * fs);
        let mut under = [[0.0f32; FEEL]; WIRES];
        let mut s = Self { across: [[0.0; WIRES]; FEEL], press: [[0.0; FEEL + HISS]; WIRES], y: [0.0; WIRES], v: [0.0; WIRES], pull: [0.0; WIRES], loss: [0.0; WIRES], rest: [0.0; WIRES], stiff: [0.0; WIRES], ease: [0.0; WIRES], say: [0.0; WIRES] };
        let (feel, rest) = d.voices.split_at(FEEL);
        // Wires lie side by side across the middle; each is met at one point.
        for w in 0..WIRES {
            let across = 0.16 * (w as f64 / (WIRES - 1) as f64 - 0.5);
            let along = 0.62 * (rng.uniform() - 0.5) * 2.0;
            let r = (across * across + along * along).sqrt();
            let th = across.atan2(along);
            for (e, v) in feel.iter().enumerate().filter(|(_, v)| v.part == Part::Low) {
                let x = r * 32.0;
                let k = (x as usize).min(31);
                let t = (x - k as f64) as f32;
                let turn = if v.m == 0 { 1.0 } else { (v.m as f64 * (th - v.axis)).cos() as f32 };
                under[w][e] = (v.lower[k] * (1.0 - t) + v.lower[k + 1] * t) * turn;
            }
        }
        for (h, v) in rest.iter().take(HISS).enumerate() {
            if v.part == Part::Under && v.f < 0.43 * fs {
                for w in 0..WIRES {
                    // A wire touches along its length: random point, random sign.
                    s.press[w][FEEL + h] = -(v.amp * (TAU * rng.uniform()).cos() * 0.8 * dt2) as f32;
                }
            }
        }
        for w in 0..WIRES {
            let vary = |rng: &mut Rng, x: f64| 1.0 + x * f64::from(rng.gauss());
            let mass = 0.00085 * vary(rng, 0.18).max(0.5);
            let f = (175.0 + 190.0 * tight * tight) * vary(rng, 0.12).max(0.6);
            let w2 = (TAU * f).powi(2);
            s.pull[w] = (w2 * dt2) as f32;
            s.loss[w] = (2.0 * 10.0 / fs) as f32;
            // Pressed against the head by this much stretch.
            s.rest[w] = -(0.000_001 + 0.000_06 * tight.powi(4)) as f32 * vary(rng, 0.25).max(0.4) as f32;
            // The wires answer all at once, each as if it were alone: taking
            // in what the others do to the head under this one keeps eight of
            // them from pushing it further than any of them meant.
            let give: f64 = (0..WIRES).map(|o| under[w].iter().zip(&under[o]).map(|(a, b)| f64::from(a * b)).sum::<f64>().abs()).sum::<f64>() * dt2;
            // Some lie on the bead, some on the bare film: no two meet it
            // equally hard.
            let contact = mass * (TAU * 3200.0 * 3.4f64.powf((w as f64 + rng.uniform()) / WIRES as f64)).powi(2);
            s.stiff[w] = (contact / (1.0 + contact * (dt2 / mass + give))) as f32;
            s.ease[w] = (dt2 / mass) as f32;
        }
        for w in 0..WIRES {
            for e in 0..FEEL {
                s.across[e][w] = under[w][e];
                s.press[w][e] = -under[w][e] * dt2 as f32;
            }
        }
        s
    }

    /// Refresh the direct-sound weights after the output weights change.
    pub fn hear(&mut self, b: &Bank) {
        for (say, press) in self.say.iter_mut().zip(&self.press) {
            *say = press.iter().zip(&b.c).zip(&b.d).map(|((p, c), d)| p * (c + d)).sum();
        }
    }

    pub fn settle(&mut self) {
        self.y = [0.0; WIRES];
        self.v = [0.0; WIRES];
    }

    /// Whether the wires have come to rest on the head.
    pub fn quiet(&self) -> bool {
        self.v.iter().all(|v| v.abs() < 2e-10)
    }
}

#[inline(always)]
fn rattle_impl<const FMA: bool>(s: &mut Snare, b: &mut Bank) -> f32 {
    // The lower head under each wire.
    let mut acc = [[0.0f32; WIRES]; 4];
    for (rows, q) in s.across.chunks_exact(4).zip(b.q[..FEEL].chunks_exact(4)) {
        for ((acc, row), q) in acc.iter_mut().zip(rows).zip(q) {
            for w in 0..WIRES {
                acc[w] = mad::<FMA>(row[w], *q, acc[w]);
            }
        }
    }
    let mut force = [0.0f32; WIRES];
    let mut said = 0.0;
    let mut all = 0.0;
    for w in 0..WIRES {
        let head = (acc[0][w] + acc[1][w]) + (acc[2][w] + acc[3][w]);
        let v = s.v[w] - s.loss[w] * s.v[w] - s.pull[w] * (s.y[w] - s.rest[w]);
        let y = s.y[w] + v;
        let f = s.stiff[w] * (head - y).max(0.0);
        s.v[w] = v + s.ease[w] * f;
        s.y[w] = y + s.ease[w] * f;
        force[w] = f;
        said += s.say[w] * f;
        all += f;
    }
    if all <= 0.0 {
        return 0.0;
    }
    let mut d = [0.0f32; FEEL + HISS];
    for (press, f) in s.press.iter().zip(force) {
        if f > 0.0 {
            for l in 0..FEEL + HISS {
                d[l] = mad::<FMA>(press[l], f, d[l]);
            }
        }
    }
    for ((v, q), d) in b.v.iter_mut().zip(&mut b.q).zip(&d) {
        *v += d;
        *q += d;
    }
    said
}
dispatch! {
    /// One sample of wires against the head, after [`super::bank::free_step`].
    /// Returns their direct sound.
    pub fn rattle(s: &mut Snare, b: &mut Bank) -> f32 = rattle_impl
}
