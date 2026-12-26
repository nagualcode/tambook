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
//!
//! Voices live in blocks of thirty-two, everything one block needs side by
//! side in memory; a drum has as many blocks as it has use for.

pub use super::simd::LANES;
use super::simd::{Lanes, mad};
use crate::dispatch;

/// Voices computed side by side. One voice has to wait for its own last
/// sample, some fourteen cycles away; enough of them abreast keep the
/// processor busy meanwhile. Twice as fast as eight on x86, 2.4 times on
/// Apple Silicon; sixty-four run out of registers.
pub const WIDE: usize = 4 * LANES;
/// Registers of eight to a block.
pub const EIGHTS: usize = WIDE / LANES;

/// Longest run of samples computed at a stretch: also the control rate of
/// head tension and damping.
pub const RUN: usize = 32;

/// One number for every voice of a block.
pub type Row = [f32; WIDE];

/// A row in registers.
#[inline(always)]
pub fn eights<L: Lanes, const G: usize>(x: &Row) -> [L; G] {
    let mut to = [L::none(); G];
    for (g, to) in to.iter_mut().enumerate() {
        *to = L::at(x, g);
    }
    to
}

#[repr(C, align(64))]
#[derive(Clone)]
pub struct Block {
    pub q: Row,
    pub v: Row,
    /// Velocity lost per sample.
    pub l: Row,
    /// Stiffness in force.
    pub k: Row,
    /// Output weights, on acceleration and on velocity: sound from different
    /// parts of the head sets out together and arrives apart, so every mode
    /// is heard with a phase of its own.
    pub c: Row,
    pub d: Row,
    /// Share of each mode that a hand on the struck head can reach.
    pub hand: Row,
    /// [`RUN`] samples in one step, see [`leap`].
    stay: Row,
    carry: Row,
    /// Stiffness not owed to tension, and the part that is.
    pub ka: Row,
    pub kt: Row,
}

impl Block {
    pub const EMPTY: Self = Self { q: [0.0; WIDE], v: [0.0; WIDE], l: [0.0; WIDE], k: [0.0; WIDE], c: [0.0; WIDE], d: [0.0; WIDE], hand: [0.0; WIDE], stay: [0.0; WIDE], carry: [0.0; WIDE], ka: [0.0; WIDE], kt: [0.0; WIDE] };

    /// Room for `voices` of them, all still.
    pub fn row(voices: usize) -> Box<[Self]> {
        vec![Self::EMPTY; voices.div_ceil(WIDE)].into_boxed_slice()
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

    pub fn still(&mut self) {
        self.q = [0.0; WIDE];
        self.v = [0.0; WIDE];
    }

    /// What each voice loses per sample with a hand resting on the head, as
    /// a (negative) factor on its velocity.
    #[inline(always)]
    pub fn loss(&self, damp: f32) -> Row {
        let mut to = [0.0; WIDE];
        for i in 0..WIDE {
            to[i] = -(self.l[i] + damp * self.hand[i]);
        }
        to
    }
}

#[inline(always)]
fn set_tension_impl<const FMA: bool>(blocks: &mut [Block], tight: f32) {
    for b in blocks {
        for i in 0..WIDE {
            // Past 4 − 2ℓ the recursion runs away: the top voices of a very
            // taut head stop rising just short of it, with room for a hand.
            b.k[i] = mad::<FMA>(b.kt[i], tight, b.ka[i]).min(3.88 - 2.1 * b.l[i]);
        }
    }
}
dispatch! {
    /// Stiffness for a head pulled to `tight` times its tension at rest.
    pub fn set_tension(blocks: &mut [Block], tight: f32) = set_tension_impl
}

#[inline(always)]
fn stretch_impl<const FMA: bool>(blocks: &[Block]) -> f32 {
    let mut acc = [0.0f32; WIDE];
    for b in blocks {
        for i in 0..WIDE {
            let share = b.kt[i] / (b.k[i] + 1e-12);
            acc[i] += 0.25 * (b.kt[i] * b.q[i] * b.q[i] + share * b.v[i] * b.v[i]);
        }
    }
    acc.iter().sum()
}
dispatch! {
    /// Mean energy stored by stretching the heads, over fs².
    pub fn stretch(blocks: &[Block]) -> f32 = stretch_impl
}

/// The first `G` eights of a block, for as long as `acc`.
#[inline(always)]
fn ring_some<L: Lanes, const G: usize>(b: &mut Block, damp: f32, acc: &mut [L]) {
    let ls: [L; G] = eights(&b.loss(damp));
    let (k, c, d): ([L; G], [L; G], [L; G]) = (eights(&b.k), eights(&b.c), eights(&b.d));
    let (mut q, mut v): ([L; G], [L; G]) = (eights(&b.q), eights(&b.v));
    for o in acc {
        let mut s = [L::none(); G];
        for g in 0..G {
            let a = k[g].nmad(q[g], ls[g].times(v[g]));
            v[g] = v[g].plus(a);
            q[g] = q[g].plus(v[g]);
            s[g] = c[g].mad(a, d[g].times(v[g]));
        }
        *o = o.plus(if G == EIGHTS { s[0].plus(s[1]).plus(s[G - 2].plus(s[G - 1])) } else { s[0].plus(s[G - 1]) });
    }
    for g in 0..G {
        q[g].put_at(&mut b.q, g);
        v[g].put_at(&mut b.v, g);
    }
}

#[inline(always)]
fn leap_impl<L: Lanes>(blocks: &mut [Block], damp: f32) {
    for b in blocks {
        let loss = b.loss(damp);
        for g in 0..EIGHTS {
            let k = L::at(&b.k, g);
            // One sample is x ← (I + D) x, with D² = (−ℓ − κ) D − κ I. So
            // any number of them is some of D and some of I, and squaring
            // that is a few sums.
            let turn = L::at(&loss, g).minus(k);
            let (mut stay, mut carry) = (L::all(1.0), L::all(1.0));
            for _ in 0..RUN.ilog2() {
                let c2 = carry.times(carry);
                let twice = carry.times(stay);
                carry = c2.mad(turn, twice.plus(twice));
                stay = c2.nmad(k, stay.times(stay));
            }
            stay.put_at(&mut b.stay, g);
            carry.put_at(&mut b.carry, g);
        }
    }
}
dispatch! {
    /// Make ready for [`run`]: to be called again whenever the stiffness or
    /// `damp` has changed.
    pub fn leap(blocks: &mut [Block], damp: f32) = leap_impl in eights
}

/// Eight voices for [`RUN`] samples. What a voice says is a sine like any
/// other, so it can be carried on by itself, without its place and speed and
/// the weights on them; those get to the end in one step, or stay where they
/// are if only the first few samples are asked for.
///
/// And a sine that fades is `s[n+p] = C·s[n] − D·s[n−p]` for any stride `p`.
/// By fours it is four sines that need not wait for one another, two sums a
/// sample instead of four. C is close to 2 and has to be right to the last
/// bit, so it is what it lacks of 2 that is worked out: twice the stride is
/// `e ← 4e − 2ℓ − e²`, `ℓ ← 2ℓ − ℓ²`, beginning with e = κ + ℓ.
#[inline(always)]
fn sing<L: Lanes>(b: &mut Block, g: usize, ls: L, acc: &mut [L; RUN], whole: bool) {
    let k = L::at(&b.k, g);
    let (q0, v0) = (L::at(&b.q, g), L::at(&b.v, g));
    let (c, d) = (L::at(&b.c, g), L::at(&b.d, g));
    let a1 = k.nmad(q0, ls.times(v0));
    let v1 = v0.plus(a1);
    let a2 = k.nmad(q0.plus(v1), ls.times(v1));
    if whole {
        let (stay, carry) = (L::at(&b.stay, g), L::at(&b.carry, g));
        carry.mad(v1, stay.times(q0)).put_at(&mut b.q, g);
        carry.mad(a1, stay.times(v0)).put_at(&mut b.v, g);
    }
    // Four samples one after another: the first, and what each has more.
    let s1 = c.mad(a1, d.times(v1));
    let up = c.mad(k.nmad(v1, ls.times(a1)), d.times(a2));
    let s2 = s1.plus(up);
    let up = up.plus(k.nmad(s2, ls.times(up)));
    let s3 = s2.plus(up);
    let up = up.plus(k.nmad(s3, ls.times(up)));
    let s4 = s3.plus(up);
    // Four by twos.
    let two = L::all(2.0);
    let one = L::all(1.0);
    let e = k.minus(ls);
    let e2 = e.nmad(e, L::all(4.0).mad(e, two.times(ls)));
    let l2 = ls.nmad(ls, two.nmad(ls, L::none()));
    let (far, near) = (two.minus(e2), one.minus(l2));
    let s5 = near.nmad(s1, far.times(s3));
    let s6 = near.nmad(s2, far.times(s4));
    let s7 = near.nmad(s3, far.times(s5));
    let s8 = near.nmad(s4, far.times(s6));
    // The rest by fours.
    let e4 = e2.nmad(e2, two.nmad(l2, L::all(4.0).times(e2)));
    let l4 = l2.nmad(l2, two.times(l2));
    let (far, near) = (two.minus(e4), one.minus(l4));
    let (mut old, mut new) = ([s1, s2, s3, s4], [s5, s6, s7, s8]);
    for (n, s) in [s1, s2, s3, s4, s5, s6, s7, s8].into_iter().enumerate() {
        acc[n] = acc[n].plus(s);
    }
    for four in 2..RUN / 4 {
        for i in 0..4 {
            let s = near.nmad(old[i], far.times(new[i]));
            old[i] = new[i];
            new[i] = s;
            acc[4 * four + i] = acc[4 * four + i].plus(s);
        }
    }
}

#[inline(always)]
fn run_impl<L: Lanes>(blocks: &mut [Block], awake: usize, damp: f32, out: &mut [f32]) {
    let n = out.len().min(RUN);
    let mut acc = [L::none(); RUN];
    for (i, b) in blocks.iter_mut().take(awake.div_ceil(EIGHTS)).enumerate() {
        let loss = b.loss(damp);
        for g in 0..EIGHTS.min(awake - EIGHTS * i) {
            sing::<L>(b, g, L::at(&loss, g), &mut acc, n == RUN);
        }
    }
    mix_down(&acc, &mut out[..n]);
}
dispatch! {
    /// [`ring`] for [`RUN`] samples, after [`leap`]: the same sound for less
    /// than half the work. For fewer, what they sound like; the voices stay
    /// where they were.
    pub fn run(blocks: &mut [Block], awake: usize, damp: f32, out: &mut [f32]) = run_impl in eights
}

/// Eight sums a sample, added up and added to `out`.
#[inline(always)]
pub fn mix_down<L: Lanes>(acc: &[L; RUN], out: &mut [f32]) {
    let mut x = [0.0f32; RUN];
    for g in 0..out.len().div_ceil(LANES) {
        let mut eight = [L::none(); LANES];
        eight.copy_from_slice(&acc[g * LANES..(g + 1) * LANES]);
        L::sums(eight).put_at(&mut x, g);
    }
    for (o, x) in out.iter_mut().zip(&x) {
        *o += x;
    }
}

#[inline(always)]
fn ring_impl<L: Lanes>(blocks: &mut [Block], awake: usize, damp: f32, out: &mut [f32]) {
    let n = out.len().min(RUN);
    let mut acc = [L::none(); RUN];
    // Groups asleep in the last block are zeros and stay so.
    let mut left = awake;
    for b in blocks.iter_mut().take(awake.div_ceil(EIGHTS)) {
        if left > EIGHTS / 2 {
            ring_some::<L, EIGHTS>(b, damp, &mut acc[..n]);
        } else {
            ring_some::<L, { EIGHTS / 2 }>(b, damp, &mut acc[..n]);
        }
        left = left.saturating_sub(EIGHTS);
    }
    mix_down(&acc, &mut out[..n]);
}
dispatch! {
    /// Let the first `awake` groups ring for `out.len()` (≤ [`RUN`])
    /// samples, nothing touching them, adding Σ c·a + d·v to `out`. `damp`
    /// is a hand resting on the head.
    pub fn ring(blocks: &mut [Block], awake: usize, damp: f32, out: &mut [f32]) = ring_impl in eights
}

/// What is under the two hands: φ, and φ·dt² with the shell's share.
#[repr(C, align(64))]
#[derive(Clone)]
pub struct Under {
    pub phi: [Row; 2],
    pub push: [Row; 2],
}

impl Under {
    pub const NOTHING: Self = Self { phi: [[0.0; WIDE]; 2], push: [[0.0; WIDE]; 2] };
}

/// What a knock on the hoop and the grain of a blow do to each voice: the
/// same for every drum of a kind.
#[repr(C, align(64))]
#[derive(Clone)]
pub struct Rough {
    pub hoop: Row,
    pub grain: Row,
}

impl Rough {
    pub const NOTHING: Self = Self { hoop: [0.0; WIDE], grain: [0.0; WIDE] };
}

/// Sums over the voices, two registers each: where the head is under the
/// first hand and under the second, and Σ c·a + d·v.
pub type Sums<L> = [[L; 2]; 3];

/// What eight voices were given by the pushes `f`.
#[inline(always)]
pub fn owed<L: Lanes, const BOTH: bool, const HOOP: bool>(u: &Under, one: usize, r: &Rough, g: usize, f: &[L; 4]) -> L {
    let mut d = L::at(&u.push[one], g).mad(f[0], L::at(&r.grain, g).times(f[3]));
    if HOOP {
        d = L::at(&r.hoop, g).mad(f[2], d);
    }
    if BOTH {
        d = L::at(&u.push[1 - one], g).mad(f[1], d);
    }
    d
}

/// One sample of one block. `f` is what pushed at the last one: one hand,
/// the other, the hoop, the grain; `BOTH` hands or only the first, with a
/// knock on the `HOOP` or without. What is not there is not even fetched:
/// this pass spends its time waiting for memory, not for sums.
#[inline(always)]
pub fn pushed<L: Lanes, const BOTH: bool, const HOOP: bool>(b: &mut Block, loss: &Row, u: &Under, one: usize, r: &Rough, f: &[L; 4], to: &mut Sums<L>) {
    for g in 0..EIGHTS {
        let d = owed::<L, BOTH, HOOP>(u, one, r, g, f);
        let (v, q) = (L::at(&b.v, g).plus(d), L::at(&b.q, g).plus(d));
        let a = L::at(&b.k, g).nmad(q, L::at(loss, g).times(v));
        let v = v.plus(a);
        let q = q.plus(v);
        v.put_at(&mut b.v, g);
        q.put_at(&mut b.q, g);
        listen::<L, BOTH>(b, u, one, g, a, q, v, to);
    }
}

/// Where the head is under the hands, and what is heard of it.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn listen<L: Lanes, const BOTH: bool>(b: &Block, u: &Under, one: usize, g: usize, a: L, q: L, v: L, to: &mut Sums<L>) {
    let h = g % 2;
    to[0][h] = L::at(&u.phi[one], g).mad(q, to[0][h]);
    if BOTH {
        to[1][h] = L::at(&u.phi[1 - one], g).mad(q, to[1][h]);
    }
    to[2][h] = L::at(&b.c, g).mad(a, L::at(&b.d, g).mad(v, to[2][h]));
}

/// One sample of one block with nothing owed to it, its `q` and `v` kept
/// elsewhere.
#[inline(always)]
pub fn free<L: Lanes, const BOTH: bool>(b: &Block, q: &mut [L; EIGHTS], v: &mut [L; EIGHTS], loss: &Row, u: &Under, one: usize, to: &mut Sums<L>) {
    for g in 0..EIGHTS {
        let a = L::at(&b.k, g).nmad(q[g], L::at(loss, g).times(v[g]));
        v[g] = v[g].plus(a);
        q[g] = q[g].plus(v[g]);
        listen::<L, BOTH>(b, u, one, g, a, q[g], v[g], to);
    }
}

/// Σ (c + d)·b: what a unit force along `shape` adds to the sound at once.
pub fn direct<'a>(blocks: &[Block], shape: impl Iterator<Item = &'a Row>) -> f32 {
    blocks.iter().zip(shape).map(|(b, s)| b.c.iter().zip(&b.d).zip(s).map(|((c, d), s)| (c + d) * s).sum::<f32>()).sum()
}

/// Put the groups that can no longer be heard to sleep; returns how many of
/// the first `awake` are left. Voices are sorted by decay, so the tail goes
/// quiet first.
pub fn doze(blocks: &mut [Block], mut awake: usize, floor: f32) -> usize {
    while awake > 0 {
        let b = &mut blocks[(awake - 1) / EIGHTS];
        let at = (awake - 1) % EIGHTS * LANES;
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
        b.q[at..at + LANES].fill(0.0);
        b.v[at..at + LANES].fill(0.0);
        awake -= 1;
    }
    awake
}

#[cfg(test)]
mod tests {
    use super::super::simd::Simd;
    use super::*;

    #[test]
    fn a_voice_rings_at_the_pitch_and_for_the_time_asked() {
        let fs = 48_000.0;
        for (f, t60) in [(52.0, 2.0), (333.0, 0.5), (6000.0, 0.1)] {
            let mut b = Block::row(1);
            b[0].tune(0, f, 6.91 / t60, 1.0, fs);
            b[0].c[0] = 1.0;
            set_tension(Simd::detect(), &mut b, 1.0);
            b[0].v[0] = 1.0;
            let mut out = vec![0.0f32; (fs * t60) as usize];
            for c in out.chunks_mut(RUN) {
                ring(Simd::detect(), &mut b, 4, 0.0, c);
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
                let n = 192;
                let mut b = Block::row(n);
                for i in 0..n {
                    let (b, j) = (&mut b[i / WIDE], i % WIDE);
                    b.tune(j, 0.43 * fs * (i + 1) as f64 / (n + 1) as f64, alpha, 1.0, fs);
                    b.hand[j] = 1.0;
                    b.c[j] = 1.0;
                    b.v[j] = 1.0;
                }
                set_tension(Simd::detect(), &mut b, 1.6);
                let mut x = [0.0f32; RUN];
                for _ in 0..2000 {
                    x = [0.0; RUN];
                    ring(Simd::detect(), &mut b, n / LANES, 0.004, &mut x);
                }
                assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1e3), "alpha {alpha} at {fs}: {:?}", x[0]);
            }
        }
    }

    /// One step of thirty-two samples ends where thirty-two of one do, and
    /// is heard the same on the way.
    #[test]
    fn a_leap_is_as_good_as_a_walk() {
        let mut a = Block::row(96);
        for i in 0..96 {
            let (b, j) = (&mut a[i / WIDE], i % WIDE);
            b.tune(j, 45.0 * 1.063f64.powi(i as i32), 2.0 + 2.0 * i as f64, 0.8, 48_000.0);
            b.hand[j] = 0.5;
            // As loud as one another.
            let w = b.kt[j].sqrt();
            b.c[j] = 0.3 / w * (i as f32).cos();
            b.d[j] = 0.3 * (i as f32).sin();
            b.v[j] = (i as f32 * 0.7).sin();
        }
        set_tension(Simd::detect(), &mut a, 1.02);
        let mut b = a.clone();
        for damp in [0.0, 0.002] {
            leap(Simd::detect(), &mut b, damp);
            let (mut top, mut off) = (0.0f32, 0.0f32);
            for _ in 0..200 {
                let (mut x, mut y) = ([0.0f32; RUN], [0.0f32; RUN]);
                ring(Simd::detect(), &mut a, 10, damp, &mut x);
                run(Simd::detect(), &mut b, 10, damp, &mut y);
                for (x, y) in x.iter().zip(&y) {
                    top = top.max(x.abs());
                    off = off.max((x - y).abs());
                }
            }
            // A tenth of a second later the lowest ones are a few
            // ten-thousandths of a radian off: a millionth of a cent.
            assert!(off < 4e-4 * top, "off by {off} of {top}");
        }
    }

    #[test]
    fn both_compilations_agree() {
        let mut a = Block::row(96);
        for i in 0..96 {
            let (b, j) = (&mut a[i / WIDE], i % WIDE);
            b.tune(j, 50.0 + 77.0 * i as f64, 3.0 + i as f64, 0.8, 48_000.0);
            b.c[j] = 0.3 / b.kt[j].sqrt();
            b.v[j] = (i as f32 * 0.7).sin();
        }
        let mut b = a.clone();
        set_tension(Simd::Baseline, &mut a, 1.05);
        set_tension(Simd::detect(), &mut b, 1.05);
        let (mut x, mut y) = ([0.0f32; RUN], [0.0f32; RUN]);
        for _ in 0..200 {
            x = [0.0; RUN];
            y = [0.0; RUN];
            ring(Simd::Baseline, &mut a, 9, 0.0, &mut x);
            ring(Simd::detect(), &mut b, 9, 0.0, &mut y);
        }
        for (p, q) in x.iter().zip(&y) {
            assert!((p - q).abs() < 2e-3, "{p} {q}");
        }
    }
}
