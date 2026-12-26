//! Where they are playing: a studio, a narrow street between two rows of
//! old houses, a square, a covered court.
//!
//! What reaches the microphones comes in three stretches. First a few
//! reflections, each from its own side, blurred by the plaster it came off
//! and never twice from quite the same spot: with a drum that strikes the
//! same note all night, one that stands still is a colour. Then a swell: the tail does not start with a
//! blow, it arrives after it, through several reads of the same line. Then
//! the tail itself, sixteen lines feeding one another.
//!
//! Nothing in the tail stands still either. The lines are mixed by a matrix that
//! keeps turning, a little and at random, and that loses nothing however it
//! turns; some of what is heard is read from places on the lines that fade
//! out, move and fade back. No mode lasts long enough to be heard as a
//! pitch, and nothing wavers in tune, because nothing is stretched.
//!
//! Every stage reads what was written at least [`RUN`] samples ago, so the
//! whole place is worked out a stretch at a time.

use super::bank::RUN;
use super::rng::Rng;
use super::simd::{LANES, Lanes, Simd};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Place {
    Studio = 0,
    Street = 1,
    Square = 2,
    Court = 3,
}

pub const PLACES: [Place; 4] = [Place::Studio, Place::Street, Place::Square, Place::Court];

const EARLY: usize = 10;
const SWELL: usize = 5;

struct Shape {
    /// First reflections: ms, gain, bearing (−1 left … 1 right).
    early: [(f32, f32, f32); EARLY],
    /// Treble the nearer and the farther five of them keep, Hz.
    early_hz: [f32; 2],
    early_gain: f32,
    /// Scale of the delay lines.
    size: f32,
    /// T60 of the bass, the middle and the treble, s.
    t60: [f32; 3],
    late: f32,
    /// The swell: ms before it, how long it goes on arriving, and its gain at
    /// five points along the way.
    before: f32,
    spread: f32,
    swell: [f32; SWELL],
    /// How much of the bass gets into the tail.
    bass: f32,
    /// Treble of the tail as heard, Hz.
    tail_hz: f32,
}

fn shape(p: Place) -> Shape {
    match p {
        // Boards, a rug, somebody listening.
        Place::Studio => Shape {
            early: [(3.1, 0.42, -0.5), (4.7, 0.36, 0.7), (7.3, 0.30, -0.8), (9.8, 0.27, 0.4), (12.1, 0.24, -0.2), (15.7, 0.20, 0.9), (19.0, 0.17, -0.9), (23.3, 0.14, 0.3), (27.1, 0.11, -0.4), (31.9, 0.09, 0.6)],
            early_hz: [9500.0, 6500.0],
            early_gain: 0.55,
            size: 0.42,
            t60: [0.42, 0.38, 0.26],
            late: 0.27,
            before: 4.0,
            spread: 14.0,
            swell: [0.80, 1.0, 0.75, 0.45, 0.25],
            bass: 0.32,
            tail_hz: 9000.0,
        },
        // Façades six metres either side: the clap goes back and forth, a
        // little less of it every time.
        Place::Street => Shape {
            early: [(7.6, 0.50, 0.9), (14.9, 0.44, -0.9), (22.8, 0.39, 0.95), (31.2, 0.32, -0.95), (38.5, 0.26, 0.8), (46.7, 0.20, -0.8), (54.1, 0.15, 0.6), (62.6, 0.11, -0.6), (71.3, 0.08, 0.4), (81.0, 0.06, -0.4)],
            early_hz: [6500.0, 4200.0],
            early_gain: 0.55,
            size: 0.90,
            t60: [0.85, 0.90, 0.52],
            late: 0.28,
            before: 9.0,
            spread: 32.0,
            swell: [0.65, 1.0, 0.90, 0.60, 0.35],
            bass: 0.25,
            tail_hz: 7000.0,
        },
        // Wide enough for nothing to come back in one piece: a wall forty
        // metres off is an echo, and nobody asked for one.
        Place::Square => Shape {
            early: [(5.9, 0.38, 0.0), (15.3, 0.25, -0.9), (22.1, 0.23, 0.9), (30.7, 0.21, -0.5), (38.9, 0.18, 0.6), (47.3, 0.15, -0.9), (56.8, 0.12, 0.9), (66.1, 0.09, -0.3), (77.0, 0.07, 0.4), (89.5, 0.05, 0.0)],
            early_hz: [5200.0, 3400.0],
            early_gain: 0.55,
            size: 1.15,
            t60: [1.05, 1.20, 0.62],
            late: 0.25,
            before: 12.0,
            spread: 55.0,
            swell: [0.60, 1.0, 0.95, 0.70, 0.40],
            bass: 0.30,
            tail_hz: 5500.0,
        },
        Place::Court => Shape {
            early: [(6.3, 0.44, 0.2), (13.8, 0.38, -0.8), (18.9, 0.37, 0.85), (26.4, 0.33, -0.5), (33.7, 0.31, 0.55), (41.9, 0.28, -0.95), (49.6, 0.26, 0.95), (61.2, 0.22, -0.2), (72.8, 0.19, 0.3), (88.1, 0.16, 0.0)],
            early_hz: [8000.0, 5500.0],
            early_gain: 0.55,
            size: 1.0,
            t60: [1.55, 1.50, 0.90],
            late: 0.32,
            before: 9.0,
            spread: 40.0,
            swell: [0.60, 1.0, 0.95, 0.65, 0.35],
            bass: 0.32,
            tail_hz: 8000.0,
        },
    }
}

const LINES: usize = 16;
/// Lengths in ms at size 1, and of the all-pass at the end of each.
const LENGTH: [f32; LINES] = [18.13, 21.79, 24.37, 27.91, 30.73, 33.17, 36.89, 39.43, 43.61, 47.03, 50.47, 54.59, 58.21, 62.87, 67.43, 73.09];
const TURN: [f32; LINES] = [7.31, 5.17, 6.43, 4.27, 7.93, 5.81, 3.89, 6.97, 4.73, 8.29, 5.47, 7.57, 4.51, 6.11, 8.71, 3.61];
const TURN_G: f32 = 0.55;
/// The largest place, and the longest anything has to be remembered there,
/// ms: what comes in, for its reflections; the swell.
const LARGEST: f32 = 1.15;
const INPUT: f32 = 97.0;
const SWELLS: f32 = 70.0;
/// Diffusers before the swell, ms; the right ones are a little longer.
const DIFF: [f32; 4] = [4.77, 3.59, 12.73, 9.31];
const DIFF_G: f32 = 0.62;
/// The plaster.
const ROUGH: [f32; 2] = [1.13, 2.39];
const ROUGH_G: f32 = 0.42;
/// How far a reflection wanders from its place: ms, and a share of how long
/// ago it is.
const WANDER: [f32; 2] = [0.4, 0.06];
/// Places on the lines that are listened to and move.
const EARS: usize = 8;

/// A stretch of the past. The first [`RUN`] samples are kept twice, so that
/// a read never has to go round the corner.
struct Track {
    buf: Box<[f32]>,
    mask: usize,
}

impl Track {
    /// Room to look back `ago` samples, and no more than that takes.
    fn new(ago: usize) -> Self {
        let len = (ago + RUN + 1).next_power_of_two();
        Self { buf: vec![0.0; len + RUN].into_boxed_slice(), mask: len - 1 }
    }

    /// The longest look back.
    fn far(&self) -> usize {
        self.mask - RUN
    }

    #[inline(always)]
    fn read(&self, at: usize, ago: usize) -> &[f32; RUN] {
        let i = at.wrapping_sub(ago) & self.mask;
        self.buf[i..i + RUN].try_into().expect("a run")
    }

    #[inline(always)]
    fn write(&mut self, at: usize, x: &[f32]) {
        let len = self.mask + 1;
        let i = at & self.mask;
        self.buf[i..i + x.len()].copy_from_slice(x);
        if i < RUN {
            let n = x.len().min(RUN - i);
            self.buf[len + i..len + i + n].copy_from_slice(&x[..n]);
        }
        if i + x.len() > len {
            let over = i + x.len() - len;
            self.buf[..over].copy_from_slice(&x[x.len() - over..]);
        }
    }
}

struct AllPass {
    past: Track,
    len: usize,
}

impl AllPass {
    /// `len` samples, with room for `most`.
    fn new(len: usize, most: usize) -> Self {
        let past = Track::new(most.max(RUN));
        Self { len: len.clamp(RUN, past.far()), past }
    }

    #[inline(always)]
    fn run<L: Lanes>(&mut self, at: usize, x: &mut Run, n: usize, g: f32) {
        let d = self.past.read(at, self.len);
        let mut to = [0.0f32; RUN];
        let (minus, plus) = (L::all(-g), L::all(g));
        for e in 0..EIGHTS {
            let d = L::at(d, e);
            let v = minus.mad(d, L::at(x, e));
            v.put_at(&mut to, e);
            plus.mad(v, d).put_at(x, e);
        }
        self.past.write(at, &to[..n]);
    }
}

/// Two reads of one line. Both sound; one of them at a time fades out,
/// moves and fades back in.
#[derive(Clone, Copy)]
struct Ear {
    line: usize,
    pos: [usize; 2],
    home: [usize; 2],
    reach: usize,
    /// The one that is moving, how far through (0 … 2), and how fast.
    moving: usize,
    way: f32,
    pace: f32,
    /// At the last stroke of the clock, and what a sample adds to it.
    gain: [f32; 2],
    step: [f32; 2],
}

/// One reflection, read in two spots that take turns: while one is silent it
/// moves, their power together stays what it is, and nothing is stretched.
#[derive(Clone, Copy)]
struct Early {
    /// Left and right: how long ago, and how much of each side's input.
    ago: [usize; 2],
    gain: [[f32; 2]; 2],
    /// The spots, and how far round they are: strokes of the clock, and how
    /// many of them it takes from one to the other.
    pos: [[usize; 2]; 2],
    way: u32,
    half: u32,
    /// How much of each at the last stroke of the clock, and what a sample
    /// adds to it.
    fade: [f32; 2],
    step: [f32; 2],
}

impl Early {
    /// To begin with spot 0 is all there is, half way round spot 1.
    fn share(&self) -> [f32; 2] {
        match self.way {
            0 => [1.0, 0.0],
            w if w == self.half => [0.0, 1.0],
            w => {
                let (s, c) = (w as f32 / self.half as f32 * FRAC_PI_2).sin_cos();
                [c.abs(), s.abs()]
            }
        }
    }

    /// Everybody in his own place, each at another point of his round.
    fn settle(&mut self, i: usize) {
        self.pos = [self.ago; 2];
        self.way = (0.74 * i as f32 * self.half as f32) as u32 % (2 * self.half);
        self.fade = self.share();
        self.step = [0.0; 2];
    }
}

/// The sixteen lines, with what they lose on the way.
struct Lines {
    past: [Track; LINES],
    turn: [AllPass; LINES],
    len: [usize; LINES],
    low: [f32; LINES],
    high: [f32; LINES],
    /// Gain of the middle, and what the bass and the treble differ by.
    mid: [f32; LINES],
    low_more: [f32; LINES],
    high_more: [f32; LINES],
    /// Angles between pairs of lines, and where they are heading.
    angle: [f32; LINES / 2],
    aim: [f32; LINES / 2],
    ramp: [[f32; 2]; LINES / 2],
    ramp_step: [[f32; 2]; LINES / 2],
}

pub struct Space {
    fs: f32,
    simd: Simd,
    place: Place,
    at: usize,
    input: [Track; 2],
    early: [Early; EARLY],
    early_low: [[f32; 2]; 2],
    early_k: [f32; 2],
    early_gain: f32,
    rough: [[AllPass; 2]; 2],
    cut: [f32; 2],
    cut_k: f32,
    thin: f32,
    diff: [[AllPass; 4]; 2],
    swell: [Track; 2],
    /// Every line listens to the swell at a time of its own.
    swell_ago: [usize; LINES],
    swell_gain: [f32; LINES],
    lines: Lines,
    ears: [Ear; EARS],
    rng: Rng,
    /// Samples since the last [`Self::stir`].
    since: usize,
    low_k: f32,
    high_k: f32,
    tail_low: [f32; 2],
    tail_k: f32,
    late: f32,
    quiet: u32,
    pub asleep: bool,
}

fn pole(hz: f32, fs: f32) -> f32 {
    1.0 - (-TAU * hz / fs).exp()
}

/// Which side a line belongs to and with what sign: L R L R …, the signs
/// turning at half that pace.
fn sign(i: usize) -> f32 {
    if i % 4 < 2 { 1.0 } else { -1.0 }
}

impl Space {
    pub fn new(fs: f64) -> Self {
        let fs = fs as f32;
        let ms = |t: f32| (t * 0.001 * fs) as usize;
        let pass = |t: f32| AllPass::new(ms(t), ms(t));
        let side = |k: f32| DIFF.map(|t| pass(t * k));
        let rough = |k: f32| ROUGH.map(|t| pass(t * k));
        let mut s = Self {
            fs,
            simd: Simd::detect(),
            place: Place::Street,
            at: 0,
            input: [0, 1].map(|_| Track::new(ms(INPUT))),
            early: [Early { ago: [RUN; 2], gain: [[0.0; 2]; 2], pos: [[RUN; 2]; 2], way: 0, half: 1, fade: [1.0, 0.0], step: [0.0; 2] }; EARLY],
            early_low: [[0.0; 2]; 2],
            early_k: [1.0; 2],
            early_gain: 0.0,
            rough: [rough(1.0), rough(1.097)],
            cut: [0.0; 2],
            cut_k: pole(95.0, fs),
            thin: 0.0,
            diff: [side(1.0), side(1.083)],
            swell: [0, 1].map(|_| Track::new(ms(SWELLS))),
            swell_ago: [RUN; LINES],
            swell_gain: [0.0; LINES],
            lines: Lines {
                past: LENGTH.map(|t| Track::new(ms(t * LARGEST) + 1)),
                turn: TURN.map(|t| AllPass::new(RUN, ms(t * LARGEST) + 1)),
                len: [RUN; LINES],
                low: [0.0; LINES],
                high: [0.0; LINES],
                mid: [0.0; LINES],
                low_more: [0.0; LINES],
                high_more: [0.0; LINES],
                angle: [0.0; LINES / 2],
                aim: [0.0; LINES / 2],
                ramp: [[1.0, 0.0]; LINES / 2],
                ramp_step: [[0.0; 2]; LINES / 2],
            },
            ears: [Ear { line: 0, pos: [RUN; 2], home: [RUN; 2], reach: 0, moving: 0, way: 0.0, pace: 0.0, gain: [1.0; 2], step: [0.0; 2] }; EARS],
            rng: Rng::new(1),
            since: 0,
            low_k: pole(260.0, fs),
            high_k: pole(3200.0, fs),
            tail_low: [0.0; 2],
            tail_k: 1.0,
            late: 0.0,
            quiet: 0,
            asleep: true,
        };
        s.go(Place::Street);
        s
    }

    pub fn go(&mut self, p: Place) {
        self.place = p;
        let s = shape(p);
        let fs = self.fs;
        let ms = |t: f32| (t * 0.001 * fs) as usize;
        for (i, (e, (t, g, bearing))) in self.early.iter_mut().zip(s.early).enumerate() {
            // Two cardioids turned outwards, a hand's width apart: the side
            // it comes from hears it a little sooner and a little more. By
            // then it has mostly met the drums of that side.
            let from = 0.5 + 0.35 * bearing;
            for m in 0..2 {
                let side = m as f32 * 2.0 - 1.0;
                let hear = g * (0.62 + 0.38 * side * bearing);
                e.ago[m] = ms(t + 0.32 * (1.0 - side * bearing)).clamp(RUN, self.input[0].far());
                e.gain[m] = [hear * (1.0 - from) * 2.0, hear * from * 2.0].map(|x| x * 0.71);
            }
            // Eight changes a second, no two reflections in step.
            e.half = (0.12 * (1.0 + 0.09 * i as f32) * fs / RUN as f32) as u32;
            e.settle(i);
        }
        self.early_k = s.early_hz.map(|hz| pole(hz, fs));
        self.early_gain = s.early_gain;
        self.thin = 1.0 - s.bass;
        // Eight reads a side, in an order the lines do not know.
        let along = |i: usize| (((i / 2 * 5 + 3 * (i & 1)) % 8) as f32 + 0.35 + 0.3 * (i & 1) as f32) / 8.0;
        let curve = |x: f32| {
            let k = (x * (SWELL - 1) as f32).min(SWELL as f32 - 1.001);
            let t = k.fract();
            s.swell[k as usize] * (1.0 - t) + s.swell[k as usize + 1] * t
        };
        let norm = (0..LINES).map(|i| curve(along(i)).powi(2)).sum::<f32>().sqrt().recip() * (LINES as f32).sqrt();
        for i in 0..LINES {
            self.swell_gain[i] = 0.35 * norm * curve(along(i)) * sign(i);
            self.swell_ago[i] = ms(s.before + s.spread * along(i)).clamp(RUN, self.swell[0].far());
        }
        let ln = &mut self.lines;
        for i in 0..LINES {
            ln.len[i] = (ms(LENGTH[i] * s.size) | 1).clamp(2 * RUN, ln.past[i].far());
            ln.turn[i].len = (ms(TURN[i] * s.size.max(0.5)) | 1).clamp(RUN, ln.turn[i].past.far());
            let secs = (ln.len[i] + ln.turn[i].len) as f32 / fs;
            let [low, mid, high] = s.t60.map(|t| 10f32.powf(-3.0 * secs / t));
            ln.mid[i] = mid;
            ln.low_more[i] = low - mid;
            ln.high_more[i] = high - mid;
        }
        for (e, ear) in self.ears.iter_mut().enumerate() {
            // Alternate sides, the long lines first.
            let line = LINES - 1 - e;
            let len = ln.len[line];
            let place = |x: f32| ((x * len as f32) as usize).clamp(RUN, len);
            ear.line = line;
            ear.home = [place(0.24 + 0.031 * e as f32), place(0.61 + 0.043 * e as f32)];
            ear.reach = ms(4.0).min(len / 7);
            ear.pos = ear.home;
            ear.pace = RUN as f32 / fs / (0.11 + 0.021 * e as f32);
        }
        self.tail_k = pole(s.tail_hz, fs);
        self.late = s.late;
    }

    pub fn place(&self) -> Place {
        self.place
    }

    pub fn clear(&mut self) {
        let Self { input, rough, diff, swell, lines, .. } = self;
        let all = input.iter_mut().chain(swell).chain(&mut lines.past);
        let passes = rough.iter_mut().flatten().chain(diff.iter_mut().flatten()).chain(&mut lines.turn).map(|a| &mut a.past);
        for t in all.chain(passes) {
            t.buf.fill(0.0);
        }
        lines.low = [0.0; LINES];
        lines.high = [0.0; LINES];
        self.early_low = [[0.0; 2]; 2];
        self.cut = [0.0; 2];
        self.tail_low = [0.0; 2];
        // The same place every time the music starts again.
        self.at = 0;
        self.rng = Rng::new(0x7A3B);
        self.early.iter_mut().enumerate().for_each(|(i, e)| e.settle(i));
        for (e, ear) in self.ears.iter_mut().enumerate() {
            ear.pos = ear.home;
            ear.moving = e & 1;
            ear.way = 0.23 * e as f32;
            ear.gain = [1.0; 2];
            ear.step = [0.0; 2];
        }
        let ln = &mut self.lines;
        ln.angle = [0.0; LINES / 2];
        ln.aim = [0.0; LINES / 2];
        ln.ramp = [[1.0, 0.0]; LINES / 2];
        ln.ramp_step = [[0.0; 2]; LINES / 2];
        self.quiet = 0;
        self.since = 0;
        self.asleep = true;
    }

    /// Where everything that moves will be at the end of the next [`RUN`],
    /// after getting it to the end of the last.
    fn stir(&mut self) {
        let gone = std::mem::take(&mut self.since) as f32;
        let far = self.input[0].far() as f32;
        for e in &mut self.early {
            // Whichever spot is silent now, moves: the farther it comes from,
            // the wider the wall.
            if e.way.is_multiple_of(e.half) {
                let hop = (WANDER[0] * 0.001 * self.fs + WANDER[1] * e.ago[0] as f32) * self.rng.bipolar();
                e.pos[usize::from(e.way == 0)] = e.ago.map(|a| (a as f32 + hop).clamp(RUN as f32, far) as usize);
            }
            e.way = (e.way + 1) % (2 * e.half);
            let to = e.share();
            for m in 0..2 {
                e.fade[m] += e.step[m] * gone;
                e.step[m] = (to[m] - e.fade[m]) / RUN as f32;
            }
        }
        for ear in &mut self.ears {
            for (gain, step) in ear.gain.iter_mut().zip(ear.step) {
                *gain = (*gain + step * gone).clamp(0.0, 1.0);
            }
        }
        for (ramp, step) in self.lines.ramp.iter_mut().zip(&self.lines.ramp_step) {
            *ramp = [ramp[0] + step[0] * gone, ramp[1] + step[1] * gone];
        }
        let ln = &mut self.lines;
        // A few times a second, as far as a quarter of a turn either way.
        let slow = RUN as f32 / (0.07 * self.fs);
        for p in 0..LINES / 2 {
            if (ln.aim[p] - ln.angle[p]).abs() < 0.05 {
                ln.aim[p] = FRAC_PI_2 * self.rng.bipolar();
            }
            ln.angle[p] += (slow * (0.8 + 0.05 * p as f32)).min(0.5) * (ln.aim[p] - ln.angle[p]);
            let (s, c) = ln.angle[p].sin_cos();
            ln.ramp_step[p] = [(c - ln.ramp[p][0]) / RUN as f32, (s - ln.ramp[p][1]) / RUN as f32];
        }
        for ear in &mut self.ears {
            ear.way += ear.pace;
            let m = ear.moving;
            let was = ear.gain[m];
            let next = if ear.way < 1.0 {
                (ear.way * FRAC_PI_2).cos()
            } else if was > 0.0 && ear.step[m] < 0.0 {
                // Silence first, then the move.
                0.0
            } else {
                if was == 0.0 {
                    let hop = 1.0 + ear.reach as f32 * self.rng.bipolar();
                    ear.pos[m] = (ear.home[m] as f32 + hop).max(RUN as f32) as usize;
                }
                ((ear.way - 1.0) * FRAC_PI_2).sin().max(1e-3)
            };
            ear.step = [0.0; 2];
            ear.step[m] = (next - was) / RUN as f32;
            if ear.way >= 2.0 {
                ear.step[m] = (1.0 - was) / RUN as f32;
                ear.way = 0.0;
                ear.moving = 1 - m;
            }
        }
    }

    /// Add the place to `l`, `r`: at most [`RUN`] samples, `since` as many
    /// since the clock last struck, which it does every [`RUN`].
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], amount: f32, since: usize) {
        let heard = l.iter().chain(r.iter()).any(|x| x.abs() > 1e-7);
        if self.asleep {
            if !heard || amount <= 0.0 {
                return;
            }
            self.asleep = false;
            self.quiet = 0;
            // As if it had been up since then.
            self.stir();
            self.since = since;
        } else if since == 0 {
            self.stir();
        }
        let peak = stretch(self.simd, self, l, r, amount);
        if heard || peak > 3e-6 {
            self.quiet = 0;
        } else {
            self.quiet += l.len() as u32;
            if self.quiet as f32 > 0.5 * self.fs {
                self.clear();
            }
        }
    }
}

type Run = [f32; RUN];
/// Registers of eight to a run.
const EIGHTS: usize = RUN / LANES;
/// One, two, three …: how far on each sample is.
const STEPS: Run = {
    let mut t = [0.0; RUN];
    let mut k = 0;
    while k < RUN {
        t[k] = (k + 1) as f32;
        k += 1;
    }
    t
};

#[inline(always)]
fn add<L: Lanes>(to: &mut Run, x: &Run, g: f32) {
    let g = L::all(g);
    for e in 0..EIGHTS {
        g.mad(L::at(x, e), L::at(to, e)).put_at(to, e);
    }
}

/// Everybody hears everybody, equally: sums and differences of pairs, two
/// strides at a time so that everything is fetched twice and not four times.
#[inline(always)]
fn mingle<L: Lanes>(x: &mut [Run; LINES]) {
    for one in [1, 4] {
        for i in 0..LINES {
            if i & (3 * one) != 0 {
                continue;
            }
            let [i, j, k, l] = [i, i + one, i + 2 * one, i + 3 * one];
            for e in 0..EIGHTS {
                let (a, b, c, d) = (L::at(&x[i], e), L::at(&x[j], e), L::at(&x[k], e), L::at(&x[l], e));
                let (a, b, c, d) = (a.plus(b), a.minus(b), c.plus(d), c.minus(d));
                a.plus(c).put_at(&mut x[i], e);
                b.plus(d).put_at(&mut x[j], e);
                a.minus(c).put_at(&mut x[k], e);
                b.minus(d).put_at(&mut x[l], e);
            }
        }
    }
}

#[inline(always)]
fn stretch_impl<L: Lanes>(s: &mut Space, l: &mut [f32], r: &mut [f32], amount: f32) -> f32 {
    let n = l.len().min(r.len()).min(RUN);
    let at = s.at;
    let mut t = [L::none(); EIGHTS];
    for (e, t) in t.iter_mut().enumerate() {
        *t = L::at(&STEPS, e).plus(L::all(s.since as f32));
    }
    s.since += n;
    s.input[0].write(at, &l[..n]);
    s.input[1].write(at, &r[..n]);
    // Reads end at the present: whatever lies past `n` is not used.
    // -- The first reflections, near ones and far ones.
    let mut some = [[[0.0f32; RUN]; 2]; 2];
    for (i, e) in s.early.iter().enumerate() {
        for spot in 0..2 {
            let (fade, step) = (L::all(e.fade[spot]), L::all(e.step[spot]));
            for m in 0..2 {
                let to = &mut some[i / (EARLY / 2)][m];
                let (a, b) = (s.input[0].read(at, e.pos[spot][m]), s.input[1].read(at, e.pos[spot][m]));
                let (ga, gb) = (L::all(e.gain[m][0]), L::all(e.gain[m][1]));
                for g in 0..EIGHTS {
                    let both = ga.mad(L::at(a, g), gb.times(L::at(b, g)));
                    fade.plus(step.times(t[g])).mad(both, L::at(to, g)).put_at(to, g);
                }
            }
        }
    }
    let mut early = [[0.0f32; RUN]; 2];
    for (far, (group, k)) in some.iter().zip(s.early_k).enumerate() {
        for m in 0..2 {
            let mut y = s.early_low[far][m];
            for (x, to) in group[m].iter().zip(&mut early[m]).take(n) {
                y += k * (x - y);
                *to += y;
            }
            s.early_low[far][m] = y;
        }
    }
    let mut tail_in = [[0.0f32; RUN]; 2];
    for m in 0..2 {
        for a in &mut s.rough[m] {
            a.run::<L>(at, &mut early[m], n, ROUGH_G);
        }
        // -- What the tail is made of: the drums themselves, with less of
        // the bass. The reflections are left out: heard twice, they comb.
        let dry = if m == 0 { &*l } else { &*r };
        let mut low = s.cut[m];
        for k in 0..n {
            low += s.cut_k * (dry[k] - low);
            tail_in[m][k] = dry[k] - s.thin * low;
        }
        s.cut[m] = low;
        for a in &mut s.diff[m] {
            a.run::<L>(at, &mut tail_in[m], n, DIFF_G);
        }
        s.swell[m].write(at, &tail_in[m][..n]);
    }
    // -- The ends of the lines, and the ears along them.
    let ln = &mut s.lines;
    let mut x = [[0.0f32; RUN]; LINES];
    for i in 0..LINES {
        x[i] = *ln.past[i].read(at, ln.len[i]);
    }
    let mut tail = [[0.0f32; RUN]; 2];
    for ear in &mut s.ears {
        let to = &mut tail[ear.line & 1];
        for m in 0..2 {
            let from = ln.past[ear.line].read(at, ear.pos[m]);
            let sign = 0.8 * sign(ear.line + 2 * m);
            let (g, step) = (L::all(sign * ear.gain[m]), L::all(sign * ear.step[m]));
            for e in 0..EIGHTS {
                L::at(from, e).mad(g.plus(step.times(t[e])), L::at(to, e)).put_at(to, e);
            }
        }
    }
    for i in 0..LINES {
        ln.turn[i].run::<L>(at, &mut x[i], n, TURN_G);
    }
    // -- What is lost on the way: a sample at a time, eight lines abreast.
    let (kl, kh) = (L::all(s.low_k), L::all(s.high_k));
    for o in 0..LINES / LANES {
        let (mut low, mut high) = (L::at(&ln.low, o), L::at(&ln.high, o));
        let (mid, low_more, high_more) = (L::at(&ln.mid, o), L::at(&ln.low_more, o), L::at(&ln.high_more, o));
        for e in 0..n.div_ceil(LANES) {
            let mut a = [L::none(); LANES];
            for i in 0..LANES {
                a[i] = L::at(&x[LANES * o + i], e);
            }
            let mut a = L::turned(a);
            for a in a.iter_mut().take(n - LANES * e) {
                low = kl.mad(a.minus(low), low);
                high = kh.mad(a.minus(high), high);
                *a = high_more.mad(a.minus(high), low_more.mad(low, mid.times(*a)));
            }
            let a = L::turned(a);
            for i in 0..LANES {
                a[i].put_at(&mut x[LANES * o + i], e);
            }
        }
        low.put_at(&mut ln.low, o);
        high.put_at(&mut ln.high, o);
    }
    for i in 0..LINES {
        add::<L>(&mut tail[i & 1], &x[i], sign(i));
    }
    mingle::<L>(&mut x);
    // -- The matrix turns: pairs of lines swap a little of what they carry.
    let quarter = L::all(0.25);
    for p in 0..LINES / 2 {
        let (i, j) = (p, LINES - 1 - p);
        let [c, d] = ln.ramp[p];
        let [dc, dd] = ln.ramp_step[p];
        let (c, d, dc, dd) = (L::all(c), L::all(d), L::all(dc), L::all(dd));
        for e in 0..EIGHTS {
            let (c, d) = (quarter.times(c.plus(dc.times(t[e]))), quarter.times(d.plus(dd.times(t[e]))));
            let (a, b) = (L::at(&x[i], e), L::at(&x[j], e));
            c.times(a).minus(d.times(b)).put_at(&mut x[i], e);
            d.times(a).plus(c.times(b)).put_at(&mut x[j], e);
        }
    }
    for i in 0..LINES {
        add::<L>(&mut x[i], s.swell[i & 1].read(at, s.swell_ago[i]), s.swell_gain[i]);
        ln.past[i].write(at, &x[i][..n]);
    }
    s.at = at.wrapping_add(n);
    // -- And out.
    let mut peak = 0.0f32;
    for (m, out) in [l, r].into_iter().enumerate() {
        let mut y = s.tail_low[m];
        for k in 0..n {
            y += s.tail_k * (tail[m][k] - y);
            let wet = s.early_gain * early[m][k] + s.late * y;
            peak = peak.max(wet.abs());
            out[k] += amount * wet;
        }
        s.tail_low[m] = y;
    }
    peak
}

crate::dispatch! {
    /// One stretch of the place; returns its loudest sample.
    fn stretch(s: &mut Space, l: &mut [f32], r: &mut [f32], amount: f32) -> f32 = stretch_impl in eights
}
