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
    /// Lower head's shape at each wire, for the first [`FEEL`] voices and
    /// for the [`HISS`] after them.
    under: [[f32; FEEL]; WIRES],
    spread: [[f32; HISS]; WIRES],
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
        let mut s = Self { under: [[0.0; FEEL]; WIRES], spread: [[0.0; HISS]; WIRES], y: [0.0; WIRES], v: [0.0; WIRES], pull: [0.0; WIRES], loss: [0.0; WIRES], rest: [0.0; WIRES], stiff: [0.0; WIRES], ease: [0.0; WIRES], say: [0.0; WIRES] };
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
                s.under[w][e] = (v.lower[k] * (1.0 - t) + v.lower[k + 1] * t) * turn;
            }
        }
        for (h, v) in rest.iter().take(HISS).enumerate() {
            if v.part == Part::Under && v.f < 0.43 * fs {
                for w in 0..WIRES {
                    // A wire touches along its length: random point, random sign.
                    s.spread[w][h] = (v.amp * (TAU * rng.uniform()).cos() * 0.8) as f32;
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
            let give: f64 = (0..WIRES).map(|o| s.under[w].iter().zip(&s.under[o]).map(|(a, b)| f64::from(a * b)).sum::<f64>().abs()).sum::<f64>() * dt2;
            // Some lie on the bead, some on the bare film: no two meet it
            // equally hard.
            let contact = mass * (TAU * 3200.0 * 3.4f64.powf((w as f64 + rng.uniform()) / WIRES as f64)).powi(2);
            s.stiff[w] = (contact / (1.0 + contact * (dt2 / mass + give))) as f32;
            s.ease[w] = (dt2 / mass) as f32;
        }
        for w in 0..WIRES {
            for p in &mut s.under[w] {
                *p *= dt2.sqrt() as f32;
            }
            for p in &mut s.spread[w] {
                *p *= dt2 as f32;
            }
        }
        // `under` carries √dt² so that force·under/√… below stays in range.
        s
    }

    /// Refresh the direct-sound weights after the output weights change.
    pub fn hear(&mut self, b: &Bank, dt: f32) {
        for w in 0..WIRES {
            let mut a = 0.0;
            for (i, p) in self.under[w].iter().enumerate() {
                a -= p * dt * (b.c[i] + b.d[i]);
            }
            for (i, p) in self.spread[w].iter().enumerate() {
                a -= p * (b.c[FEEL + i] + b.d[FEEL + i]);
            }
            self.say[w] = a;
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
fn rattle_impl<const FMA: bool>(s: &mut Snare, b: &mut Bank, dt: f32, inv_dt: f32) -> f32 {
    let mut q = [0.0f32; FEEL];
    for (x, y) in q.iter_mut().zip(&b.q[..FEEL]) {
        *x = y * inv_dt;
    }
    let mut force = [0.0f32; WIRES];
    let mut any = false;
    for w in 0..WIRES {
        let mut acc = [0.0f32; 8];
        for (p, x) in s.under[w].chunks_exact(8).zip(q.chunks_exact(8)) {
            for l in 0..8 {
                acc[l] = mad::<FMA>(p[l], x[l], acc[l]);
            }
        }
        // The lower head here (`under` holds φ·dt, `q` holds q/dt).
        let head: f32 = acc.iter().sum();
        let a = -s.loss[w] * s.v[w] - s.pull[w] * (s.y[w] - s.rest[w]);
        s.v[w] += a;
        s.y[w] += s.v[w];
        let gap = head - s.y[w];
        if gap > 0.0 {
            let f = s.stiff[w] * gap;
            s.v[w] += s.ease[w] * f;
            s.y[w] += s.ease[w] * f;
            force[w] = f;
            any = true;
        }
    }
    if !any {
        return 0.0;
    }
    let mut dq = [0.0f32; FEEL];
    let mut dh = [0.0f32; HISS];
    let mut said = 0.0;
    for w in 0..WIRES {
        let f = force[w];
        said += s.say[w] * f;
        let fd = f * dt;
        for l in 0..FEEL {
            dq[l] = mad::<FMA>(-s.under[w][l], fd, dq[l]);
        }
        for l in 0..HISS {
            dh[l] = mad::<FMA>(-s.spread[w][l], f, dh[l]);
        }
    }
    let (v, q) = (&mut b.v[..FEEL + HISS], &mut b.q[..FEEL + HISS]);
    for l in 0..FEEL {
        v[l] += dq[l];
        q[l] += dq[l];
    }
    for l in 0..HISS {
        v[FEEL + l] += dh[l];
        q[FEEL + l] += dh[l];
    }
    said
}
dispatch! {
    /// One sample of wires against the head, after [`super::bank::free_step`].
    /// Returns their direct sound.
    pub fn rattle(s: &mut Snare, b: &mut Bank, dt: f32, inv_dt: f32) -> f32 = rattle_impl
}
