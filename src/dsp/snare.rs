//! The wires under the caixa. Eight lengths of wire, each held against the
//! lower head by its own tension; the head throws them off and they come
//! back when they please. Up to a point they stay on and the drum sounds
//! like a tom; beyond it they part company with the head and every return
//! is a small blow. The noise of a snare drum is those blows, not noise.
//!
//! Only the low voices move the head enough to be asked about every
//! sample. The high ones of the lower head are told afterwards what the
//! wires did, a stretch at a time.

use super::bank::{Block, EIGHTS, RUN, Row, WIDE, eights, mix_down};
use super::design::{Design, Part, Voice};
use super::rng::Rng;
use super::simd::{LANES, Lanes};
use crate::dispatch;
use std::f64::consts::TAU;

pub const WIRES: usize = LANES;
/// Low voices that move the lower head: the first block of the drum. Then
/// the lower head's own high ones, a block or two of them.
const FEEL: usize = WIDE;
const FAR: usize = 2;

/// What every wire pushed, sample by sample.
pub type Forces = [[f32; WIRES]; RUN];

/// Puts the voices the wires deal with first.
pub fn line_up(voices: &mut [Voice]) {
    let moves = |v: &Voice| f64::from(v.lower.iter().fold(0.0f32, |m, x| m.max(x.abs()))) / v.f;
    let low = |v: &Voice| v.part == Part::Low;
    voices.sort_by(|a, b| low(b).cmp(&low(a)).then(if low(a) && low(b) { moves(b).total_cmp(&moves(a)) } else { std::cmp::Ordering::Equal }));
    voices[FEEL..].sort_by_key(|v| v.part != Part::Under);
    // What is left rings by itself, the slowest first.
    let hiss = voices.iter().filter(|v| v.part == Part::Under).count();
    debug_assert!(hiss % WIDE == 0 && hiss <= FAR * WIDE);
    voices[FEEL + hiss..].sort_by(|a, b| a.alpha.total_cmp(&b.alpha));
}

#[repr(C, align(64))]
#[derive(Clone)]
pub struct Snare {
    /// Lower head's shape at each wire, for the first [`FEEL`] voices: where
    /// the head is.
    across: [Row; WIRES],
    /// What a newton on each wire does to those voices, and to the high ones
    /// after them.
    press: [Row; WIRES],
    far: [[Row; WIRES]; FAR],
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
        let mut s = Self {
            across: [[0.0; WIDE]; WIRES],
            press: [[0.0; WIDE]; WIRES],
            far: [[[0.0; WIDE]; WIRES]; FAR],
            y: [0.0; WIRES],
            v: [0.0; WIRES],
            pull: [0.0; WIRES],
            loss: [0.0; WIRES],
            rest: [0.0; WIRES],
            stiff: [0.0; WIRES],
            ease: [0.0; WIRES],
            say: [0.0; WIRES],
        };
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
        for (h, v) in rest.iter().take_while(|v| v.part == Part::Under).enumerate() {
            if v.f < 0.43 * fs {
                for w in 0..WIRES {
                    // A wire touches along its length: random point, random sign.
                    s.far[h / WIDE][w][h % WIDE] = -(v.amp * (TAU * rng.uniform()).cos() * 0.8 * dt2) as f32;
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
                s.across[w][e] = under[w][e];
                s.press[w][e] = -under[w][e] * dt2 as f32;
            }
        }
        s
    }

    /// Refresh the direct-sound weights after the output weights change.
    pub fn hear(&mut self, b: &[Block]) {
        for w in 0..WIRES {
            self.say[w] = super::bank::direct(b, std::iter::once(&self.press[w]).chain(self.far.iter().map(|f| &f[w])));
        }
    }

    /// The same wires on another screw. They are where they were, or on the
    /// head if it is already there; `b` has the voices that say where it is.
    /// Put back to rest under a head that is not, they would be flung off it.
    pub fn tighten(&mut self, to: Self, b: &Block) {
        *self = Self { y: self.y, v: self.v, ..to };
        for (y, across) in self.y.iter_mut().zip(&self.across) {
            *y = across.iter().zip(&b.q).map(|(a, q)| a * q).sum::<f32>().max(*y);
        }
    }

    pub fn settle(&mut self) {
        self.y = [0.0; WIRES];
        self.v = [0.0; WIRES];
    }
}

/// The voices the wires feel and the wires themselves while they are worked
/// on: all that changes, in registers.
#[derive(Clone, Copy)]
pub struct Alive<L> {
    pub q: [L; EIGHTS],
    pub v: [L; EIGHTS],
    y: L,
    vy: L,
}

impl<L: Lanes> Alive<L> {
    #[inline(always)]
    pub fn nobody() -> Self {
        Self { q: [L::none(); EIGHTS], v: [L::none(); EIGHTS], y: L::none(), vy: L::none() }
    }

    #[inline(always)]
    pub fn of(s: &Snare, b: &Block) -> Self {
        Self { q: eights(&b.q), v: eights(&b.v), y: L::of(&s.y), vy: L::of(&s.v) }
    }

    #[inline(always)]
    pub fn back(self, s: &mut Snare, b: &mut Block) {
        for g in 0..EIGHTS {
            self.q[g].put_at(&mut b.q, g);
            self.v[g].put_at(&mut b.v, g);
        }
        self.y.put(&mut s.y);
        self.vy.put(&mut s.v);
    }

    /// Correct the sample just computed for a force along `shape`.
    #[inline(always)]
    pub fn push(&mut self, shape: &Row, force: f32) {
        let f = L::all(force);
        for g in 0..EIGHTS {
            let d = L::at(shape, g).times(f);
            self.v[g] = self.v[g].plus(d);
            self.q[g] = self.q[g].plus(d);
        }
    }
}

/// One sample of wires against the head, after its own. Notes down what
/// they pushed and returns their direct sound, a wire to a lane.
#[inline(always)]
pub fn rattle<L: Lanes>(s: &Snare, a: &mut Alive<L>, force: &mut [f32; WIRES]) -> L {
    // The lower head under each wire.
    let mut under = [L::none(); WIRES];
    for (under, across) in under.iter_mut().zip(&s.across) {
        let (x, y) = (L::at(across, 0).times(a.q[0]), L::at(across, 1).times(a.q[1]));
        *under = L::at(across, 2).mad(a.q[2], x).plus(L::at(across, 3).mad(a.q[3], y));
    }
    let head = L::sums(under);
    let v = L::of(&s.pull).nmad(a.y.minus(L::of(&s.rest)), L::of(&s.loss).nmad(a.vy, a.vy));
    let y = a.y.plus(v);
    let f = L::of(&s.stiff).times(head.minus(y).above());
    let ease = L::of(&s.ease);
    a.vy = ease.mad(f, v);
    a.y = ease.mad(f, y);
    f.put(force);
    let mut d = [[L::none(); EIGHTS]; 2];
    for (w, press) in s.press.iter().enumerate() {
        let f = L::all(force[w]);
        for g in 0..EIGHTS {
            d[w % 2][g] = L::at(press, g).mad(f, d[w % 2][g]);
        }
    }
    for g in 0..EIGHTS {
        let d = d[0][g].plus(d[1][g]);
        a.v[g] = a.v[g].plus(d);
        a.q[g] = a.q[g].plus(d);
    }
    L::of(&s.say).times(f)
}

/// The wires of one drum, the voices they feel, and where to put what comes
/// of it.
pub struct Alone<'a> {
    pub s: &'a mut Snare,
    pub b: &'a mut Block,
    pub damp: f32,
    pub out: &'a mut [f32; RUN],
    pub forces: &'a mut Forces,
}

/// Drums worked out at the same time.
pub const TOGETHER: usize = 4;

#[inline(always)]
fn together<L: Lanes, const J: usize>(them: [Alone; J], n: usize) {
    let n = n.min(RUN);
    let mut loss = [[L::none(); EIGHTS]; J];
    let mut alive = [Alive::<L>::nobody(); J];
    for ((t, loss), alive) in them.iter().zip(&mut loss).zip(&mut alive) {
        *loss = eights(&t.b.loss(t.damp));
        *alive = Alive::of(t.s, t.b);
    }
    let mut said = [[L::none(); RUN]; J];
    let mut forces = [[[0.0f32; WIRES]; RUN]; J];
    for k in 0..n {
        for j in 0..J {
            let (s, b, a) = (&*them[j].s, &*them[j].b, &mut alive[j]);
            let mut to = [L::none(); EIGHTS];
            for g in 0..EIGHTS {
                let x = L::at(&b.k, g).nmad(a.q[g], loss[j][g].times(a.v[g]));
                a.v[g] = a.v[g].plus(x);
                a.q[g] = a.q[g].plus(a.v[g]);
                to[g] = L::at(&b.c, g).mad(x, L::at(&b.d, g).times(a.v[g]));
            }
            let direct = rattle::<L>(s, a, &mut forces[j][k]);
            said[j][k] = direct.plus(to[0].plus(to[1]).plus(to[2].plus(to[3])));
        }
    }
    for (((t, a), said), forces) in them.into_iter().zip(alive).zip(&said).zip(forces) {
        a.back(t.s, t.b);
        *t.forces = forces;
        mix_down(said, &mut t.out[..n]);
    }
}

#[inline(always)]
fn alone_impl<L: Lanes>(them: &mut [Option<Alone>; TOGETHER], n: usize) {
    let mut next = them.iter_mut().filter_map(Option::take);
    match (next.next(), next.next(), next.next(), next.next()) {
        (Some(a), Some(b), Some(c), Some(d)) => together::<L, 4>([a, b, c, d], n),
        (Some(a), Some(b), Some(c), None) => together::<L, 3>([a, b, c], n),
        (Some(a), Some(b), None, _) => together::<L, 2>([a, b], n),
        (Some(a), None, ..) => together::<L, 1>([a], n),
        _ => {}
    }
}
dispatch! {
    /// `n` samples of the voices that move the lower head and the wires on
    /// it, nobody touching either. Every sample has to wait for the last, so
    /// one drum leaves most of the processor idle: several go side by side.
    pub fn alone(them: &mut [Option<Alone>; TOGETHER], n: usize) = alone_impl in eights
}

#[inline(always)]
fn hiss_impl<L: Lanes>(s: &Snare, blocks: &mut [Block], forces: &Forces, out: &mut [f32]) {
    let n = out.len().min(RUN);
    let mut acc = [L::none(); RUN];
    for (b, far) in blocks.iter_mut().zip(&s.far) {
        let ls: [L; EIGHTS] = eights(&b.loss(0.0));
        let (mut q, mut v): ([L; EIGHTS], [L; EIGHTS]) = (eights(&b.q), eights(&b.v));
        for (o, force) in acc.iter_mut().zip(forces).take(n) {
            let mut p = [L::none(); EIGHTS];
            for (far, f) in far.iter().zip(force) {
                let f = L::all(*f);
                for g in 0..EIGHTS {
                    p[g] = L::at(far, g).mad(f, p[g]);
                }
            }
            for g in 0..EIGHTS {
                let a = L::at(&b.k, g).nmad(q[g], ls[g].times(v[g]));
                v[g] = v[g].plus(a);
                q[g] = q[g].plus(v[g]);
                *o = L::at(&b.c, g).mad(a, L::at(&b.d, g).mad(v[g], *o));
                v[g] = v[g].plus(p[g]);
                q[g] = q[g].plus(p[g]);
            }
        }
        for g in 0..EIGHTS {
            q[g].put_at(&mut b.q, g);
            v[g].put_at(&mut b.v, g);
        }
    }
    mix_down(&acc, &mut out[..n]);
}
dispatch! {
    /// The high voices of the lower head, told what the wires did to it.
    pub fn hiss(s: &Snare, blocks: &mut [Block], forces: &Forces, out: &mut [f32]) = hiss_impl in eights
}
