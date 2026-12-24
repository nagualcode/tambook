//! The resonators of one drum: `q` how far, `v` how fast (per sample).
//!
//! ```text
//! a = −(ℓ·v + κ·q) + b·F        v ← v + a        q ← q + v
//! ```
//!
//! With `ℓ = 1 − e^{−2α/fs}` and `κ = 2 − ℓ − 2e^{−α/fs} cos ω/fs` this
//! rings at exactly the frequency and decay asked for, keeps its precision
//! at 50 Hz in single precision, hands over the acceleration (which is what
//! air pressure is proportional to) for free, and lets the head tension
//! move while it sounds: κ is split into the part owed to tension and the
//! part owed to air.

use super::design::N;
use super::simd::mad;
use crate::dispatch;

pub const LANES: usize = 8;
pub const GROUPS: usize = N / LANES;

#[repr(C, align(32))]
#[derive(Clone)]
pub struct Bank {
    pub q: [f32; N],
    pub v: [f32; N],
    /// Velocity lost per sample.
    pub l: [f32; N],
    /// Stiffness not owed to tension, and the part that is.
    pub ka: [f32; N],
    pub kt: [f32; N],
    /// Stiffness in force this block.
    pub k: [f32; N],
    /// Output weights, on acceleration and on velocity: sound from different
    /// parts of the head sets out together and arrives apart, so every mode
    /// is heard with a phase of its own.
    pub c: [f32; N],
    pub d: [f32; N],
    /// Share of each mode that a hand on the struck head can reach.
    pub hand: [f32; N],
    /// Groups this drum has, and those of them still worth computing.
    pub used: usize,
    pub awake: usize,
}

/// Longest run of samples computed at a stretch: also the control rate of
/// head tension and damping.
pub const RUN: usize = 32;

impl Bank {
    pub fn new() -> Self {
        Self { q: [0.0; N], v: [0.0; N], l: [0.0; N], ka: [0.0; N], kt: [0.0; N], k: [0.0; N], c: [0.0; N], d: [0.0; N], hand: [0.0; N], used: GROUPS, awake: 0 }
    }

    /// Tune voice `i`: frequency, decay, share of ω² owed to tension.
    /// Returns false (and mutes the voice) when it lies too close to the top.
    pub fn tune(&mut self, i: usize, f: f64, alpha: f64, tension: f64, fs: f64) -> bool {
        if f > 0.43 * fs {
            // Whatever moves it stops at once.
            self.l[i] = 1.0;
            self.ka[i] = 0.0;
            self.kt[i] = 0.0;
            self.c[i] = 0.0;
            self.d[i] = 0.0;
            self.hand[i] = 0.0;
            return false;
        }
        let r = (-alpha / fs).exp();
        let w = std::f64::consts::TAU * f / fs;
        let loss = -(-2.0 * alpha / fs).exp_m1();
        // 1 + r² − 2 r cos w, without the cancellation.
        let k = (1.0 - r).powi(2) + 4.0 * r * (0.5 * w).sin().powi(2);
        self.l[i] = loss as f32;
        self.kt[i] = (k * tension) as f32;
        self.ka[i] = (k * (1.0 - tension)) as f32;
        true
    }

    pub fn clear(&mut self) {
        self.q = [0.0; N];
        self.v = [0.0; N];
        self.awake = 0;
    }

    pub fn wake(&mut self) {
        self.awake = self.used;
    }
}

impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}

#[inline(always)]
fn set_tension_impl<const FMA: bool>(b: &mut Bank, tight: f32) {
    for i in 0..b.used.min(GROUPS) * LANES {
        // Past 4 − 2ℓ the recursion runs away: the top voices of a very taut
        // head stop rising just short of it, with room for a hand.
        b.k[i] = mad::<FMA>(b.kt[i], tight, b.ka[i]).min(3.88 - 2.1 * b.l[i]);
    }
}
dispatch! {
    /// Stiffness for a head pulled to `tight` times its tension at rest.
    pub fn set_tension(b: &mut Bank, tight: f32) = set_tension_impl
}

#[inline(always)]
fn stretch_impl<const FMA: bool>(b: &Bank) -> f32 {
    let mut acc = [0.0f32; LANES];
    for (((q, v), kt), k) in b.q.chunks_exact(LANES).zip(b.v.chunks_exact(LANES)).zip(b.kt.chunks_exact(LANES)).zip(b.k.chunks_exact(LANES)).take(b.awake) {
        for l in 0..LANES {
            let share = kt[l] / (k[l] + 1e-12);
            acc[l] += 0.25 * (kt[l] * q[l] * q[l] + share * v[l] * v[l]);
        }
    }
    acc.iter().sum()
}
dispatch! {
    /// Mean energy stored by stretching the heads, over fs².
    pub fn stretch(b: &Bank) -> f32 = stretch_impl
}

/// Voices computed side by side in [`ring`]. One voice has to wait for its
/// own last sample, some fourteen cycles away; enough of them abreast keep
/// the processor busy meanwhile. Twice as fast as eight on x86, 2.4 times on
/// Apple Silicon; sixty-four run out of registers.
const ABREAST: usize = 4 * LANES;
/// The same where every sample has to be finished before the next one.
const PAIR: usize = 2 * LANES;

#[inline(always)]
fn ring_impl<const FMA: bool>(b: &mut Bank, damp: f32, out: &mut [f32]) {
    let n = out.len().min(RUN);
    let mut acc = [[0.0f32; LANES]; RUN];
    // Groups asleep in the last block are zeros and stay so.
    for block in 0..(b.awake * LANES).div_ceil(ABREAST) {
        let at = block * ABREAST;
        let mut q: [f32; ABREAST] = b.q[at..at + ABREAST].try_into().unwrap();
        let mut v: [f32; ABREAST] = b.v[at..at + ABREAST].try_into().unwrap();
        let mut ls = [0.0f32; ABREAST];
        let mut k = [0.0f32; ABREAST];
        let mut c = [0.0f32; ABREAST];
        let mut d = [0.0f32; ABREAST];
        for l in 0..ABREAST {
            ls[l] = -(b.l[at + l] + damp * b.hand[at + l]);
            k[l] = -b.k[at + l];
            c[l] = b.c[at + l];
            d[l] = b.d[at + l];
        }
        for o in acc.iter_mut().take(n) {
            let mut s = [0.0f32; ABREAST];
            for l in 0..ABREAST {
                let a = mad::<FMA>(ls[l], v[l], k[l] * q[l]);
                v[l] += a;
                q[l] += v[l];
                s[l] = mad::<FMA>(c[l], a, d[l] * v[l]);
            }
            for l in 0..LANES {
                o[l] += (s[l] + s[l + LANES]) + (s[l + 2 * LANES] + s[l + 3 * LANES]);
            }
        }
        b.q[at..at + ABREAST].copy_from_slice(&q);
        b.v[at..at + ABREAST].copy_from_slice(&v);
    }
    for (o, a) in out.iter_mut().zip(&acc) {
        *o += a.iter().sum::<f32>();
    }
}
dispatch! {
    /// Let the drum ring for `out.len()` (≤ [`RUN`]) samples, nothing
    /// touching it, adding Σ c·a + d·v to `out`. `damp` is a hand resting on the
    /// head.
    pub fn ring(b: &mut Bank, damp: f32, out: &mut [f32]) = ring_impl
}

#[inline(always)]
fn free_step_impl<const FMA: bool>(b: &mut Bank, damp: f32, phi: &[[f32; N]; 2]) -> [f32; 3] {
    let mut u0 = [0.0f32; PAIR];
    let mut u1 = [0.0f32; PAIR];
    let mut s = [0.0f32; PAIR];
    for pair in 0..(b.used * LANES).div_ceil(PAIR).min(N / PAIR) {
        let at = pair * PAIR;
        for l in 0..PAIR {
            let i = at + l;
            let a = mad::<FMA>(-(b.l[i] + damp * b.hand[i]), b.v[i], -b.k[i] * b.q[i]);
            b.v[i] += a;
            b.q[i] += b.v[i];
            u0[l] = mad::<FMA>(phi[0][i], b.q[i], u0[l]);
            u1[l] = mad::<FMA>(phi[1][i], b.q[i], u1[l]);
            s[l] = mad::<FMA>(b.c[i], a, mad::<FMA>(b.d[i], b.v[i], s[l]));
        }
    }
    [u0.iter().sum(), u1.iter().sum(), s.iter().sum()]
}
dispatch! {
    /// One sample with nothing pushing. Returns where the head would then
    /// be under each of the two hands, and Σ c·a + d·v.
    pub fn free_step(b: &mut Bank, damp: f32, phi: &[[f32; N]; 2]) -> [f32; 3] = free_step_impl
}

/// What was pushing at the last sample: one shape for each hand, the hoop,
/// the grain.
pub struct Pushes<'a> {
    pub shape: [&'a [f32; N]; 4],
    pub force: [f32; 4],
}

/// `BOTH` hands or only the first; with a knock on the `HOOP` or without.
/// What is not there is not even fetched: this pass spends its time waiting
/// for memory, not for sums.
#[inline(always)]
fn pushed_step_impl<const FMA: bool, const BOTH: bool, const HOOP: bool>(b: &mut Bank, loss: &[f32; N], phi: [&[f32; N]; 2], p: &Pushes) -> [f32; 3] {
    let mut u0 = [0.0f32; PAIR];
    let mut u1 = [0.0f32; PAIR];
    let mut s = [0.0f32; PAIR];
    let [s0, s1, s2, s3] = p.shape;
    let [f0, f1, f2, f3] = p.force;
    for pair in 0..(b.used * LANES).div_ceil(PAIR).min(N / PAIR) {
        let at = pair * PAIR;
        for l in 0..PAIR {
            let i = at + l;
            let mut d = s3[i] * f3;
            if HOOP {
                d = mad::<FMA>(s2[i], f2, d);
            }
            if BOTH {
                d = mad::<FMA>(s1[i], f1, d);
            }
            d = mad::<FMA>(s0[i], f0, d);
            let v = b.v[i] + d;
            let q = b.q[i] + d;
            let a = mad::<FMA>(loss[i], v, -b.k[i] * q);
            b.v[i] = v + a;
            b.q[i] = q + b.v[i];
            u0[l] = mad::<FMA>(phi[0][i], b.q[i], u0[l]);
            if BOTH {
                u1[l] = mad::<FMA>(phi[1][i], b.q[i], u1[l]);
            }
            s[l] = mad::<FMA>(b.c[i], a, mad::<FMA>(b.d[i], b.v[i], s[l]));
        }
    }
    [u0.iter().sum(), u1.iter().sum(), s.iter().sum()]
}
#[inline(always)]
fn pushed_by_impl<const FMA: bool>(b: &mut Bank, loss: &[f32; N], phi: [&[f32; N]; 2], p: &Pushes, both: bool, hoop: bool) -> [f32; 3] {
    match (both, hoop) {
        (false, false) => pushed_step_impl::<FMA, false, false>(b, loss, phi, p),
        (false, true) => pushed_step_impl::<FMA, false, true>(b, loss, phi, p),
        (true, false) => pushed_step_impl::<FMA, true, false>(b, loss, phi, p),
        (true, true) => pushed_step_impl::<FMA, true, true>(b, loss, phi, p),
    }
}
dispatch! {
    /// [`push`] for everything that pushed at the last sample, then
    /// [`free_step`], in one pass over the voices. `loss` comes from
    /// [`losses`]; the second hand and the hoop only count when asked for.
    pub fn pushed_step(b: &mut Bank, loss: &[f32; N], phi: [&[f32; N]; 2], p: &Pushes, both: bool, hoop: bool) -> [f32; 3] = pushed_by_impl
}

/// What each voice loses per sample with a hand resting on the head, as a
/// (negative) factor on its velocity.
pub fn losses(b: &Bank, damp: f32) -> [f32; N] {
    std::array::from_fn(|i| -(b.l[i] + damp * b.hand[i]))
}

#[inline(always)]
fn step_impl<const FMA: bool>(b: &mut Bank, damp: f32) -> f32 {
    let mut s = [0.0f32; PAIR];
    for pair in 0..(b.used * LANES).div_ceil(PAIR).min(N / PAIR) {
        let at = pair * PAIR;
        for l in 0..PAIR {
            let i = at + l;
            let a = mad::<FMA>(-(b.l[i] + damp * b.hand[i]), b.v[i], -b.k[i] * b.q[i]);
            b.v[i] += a;
            b.q[i] += b.v[i];
            s[l] = mad::<FMA>(b.c[i], a, mad::<FMA>(b.d[i], b.v[i], s[l]));
        }
    }
    s.iter().sum()
}
dispatch! {
    /// [`free_step`] with no hand near: just the sound.
    pub fn step(b: &mut Bank, damp: f32) -> f32 = step_impl
}

#[inline(always)]
fn push_impl<const FMA: bool>(b: &mut Bank, shape: &[f32; N], force: f32) {
    for i in 0..b.used.min(GROUPS) * LANES {
        let d = shape[i] * force;
        b.v[i] += d;
        b.q[i] += d;
    }
}
dispatch! {
    /// Correct the sample just computed for a force along `shape`.
    pub fn push(b: &mut Bank, shape: &[f32; N], force: f32) = push_impl
}

/// Σ (c + d)·b: what a unit force along `shape` adds to the sound at once.
pub fn direct(b: &Bank, shape: &[f32; N]) -> f32 {
    b.c.iter().zip(&b.d).zip(shape).map(|((c, d), s)| (c + d) * s).sum()
}

/// Put the groups that can no longer be heard to sleep. Voices are sorted
/// by decay, so the tail goes quiet first.
pub fn doze(b: &mut Bank, floor: f32) {
    while b.awake > 0 {
        let at = (b.awake - 1) * LANES;
        let mut m = 0.0f32;
        for l in at..at + LANES {
            // Amplitudes: acceleration κq and √κ·v, velocity v and √κ·q.
            let w = b.k[l].sqrt();
            let far = (w * b.q[l]).abs().max(b.v[l].abs());
            m = m.max((b.c[l].abs() * w + b.d[l].abs()) * far);
        }
        if m > floor {
            break;
        }
        for l in at..at + LANES {
            b.q[l] = 0.0;
            b.v[l] = 0.0;
        }
        b.awake -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::super::simd::Simd;
    use super::*;

    #[test]
    fn a_voice_rings_at_the_pitch_and_for_the_time_asked() {
        let fs = 48_000.0;
        for (f, t60) in [(52.0, 2.0), (333.0, 0.5), (6000.0, 0.1)] {
            let mut b = Bank::new();
            b.tune(0, f, 6.91 / t60, 1.0, fs);
            b.c[0] = 1.0;
            b.wake();
            set_tension(Simd::detect(), &mut b, 1.0);
            b.v[0] = 1.0;
            let mut out = vec![0.0f32; (fs * t60) as usize];
            for c in out.chunks_mut(RUN) {
                ring(Simd::detect(), &mut b, 0.0, c);
            }
            let ups: Vec<f64> = out.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f64 + f64::from(-w[0] / (w[1] - w[0]))).collect();
            let got = (ups.len() - 1) as f64 * fs / (ups[ups.len() - 1] - ups[0]);
            assert!((got / f - 1.0).abs() < 1e-3, "{f} Hz came out as {got}");
            let n = out.len();
            let peak = |s: &[f32]| s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let w = (fs / f * 1.5) as usize;
            let fall = 20.0 * f64::from(peak(&out[n - w..]) / peak(&out[..w])).log10();
            assert!((fall + 60.0).abs() < 3.0, "{f} Hz fell {fall} dB in its T60");
        }
    }

    #[test]
    fn the_tightest_and_the_deadest_heads_are_stable() {
        for fs in [44_100.0, 48_000.0] {
            for alpha in [1.0, 300.0, 2500.0] {
                let mut b = Bank::new();
                for i in 0..N {
                    b.tune(i, 0.43 * fs * (i + 1) as f64 / (N + 1) as f64, alpha, 1.0, fs);
                    b.hand[i] = 1.0;
                    b.c[i] = 1.0;
                    b.v[i] = 1.0;
                }
                b.wake();
                set_tension(Simd::detect(), &mut b, 1.6);
                let mut x = [0.0f32; RUN];
                for _ in 0..2000 {
                    x = [0.0; RUN];
                    ring(Simd::detect(), &mut b, 0.004, &mut x);
                }
                assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1e3), "alpha {alpha} at {fs}: {:?}", x[0]);
            }
        }
    }

    #[test]
    fn both_compilations_agree() {
        let mut a = Bank::new();
        for i in 0..N {
            a.tune(i, 50.0 + 37.0 * i as f64, 3.0 + i as f64, 0.8, 48_000.0);
            a.c[i] = 0.3 / a.kt[i].sqrt();
            a.v[i] = (i as f32 * 0.7).sin();
        }
        a.wake();
        let mut b = a.clone();
        set_tension(Simd::Baseline, &mut a, 1.05);
        set_tension(Simd::detect(), &mut b, 1.05);
        let (mut x, mut y) = ([0.0f32; RUN], [0.0f32; RUN]);
        for _ in 0..200 {
            x = [0.0; RUN];
            y = [0.0; RUN];
            ring(Simd::Baseline, &mut a, 0.0, &mut x);
            ring(Simd::detect(), &mut b, 0.0, &mut y);
        }
        for (p, q) in x.iter().zip(&y) {
            assert!((p - q).abs() < 2e-3, "{p} {q}");
        }
    }
}
