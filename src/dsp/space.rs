//! Where they are playing: a studio, a narrow street between two rows of
//! old houses, a square, a covered court. A few reflections that can be
//! told apart, then sixteen delay lines that cannot.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Place {
    Studio = 0,
    Street = 1,
    Square = 2,
    Court = 3,
}

pub const PLACES: [Place; 4] = [Place::Studio, Place::Street, Place::Square, Place::Court];

struct Shape {
    /// First reflections: ms, gain, 0 same side / 1 across.
    early: [(f32, f32, f32); 10],
    early_hz: f32,
    /// Delay lines scale, T60 low and high, level, delay before it, ms.
    size: f32,
    t60: f32,
    t60_high: f32,
    late: f32,
    before: f32,
}

fn shape(p: Place) -> Shape {
    match p {
        Place::Studio => Shape {
            early: [(3.1, 0.42, 0.0), (4.7, 0.36, 1.0), (7.3, 0.30, 0.0), (9.8, 0.27, 1.0), (12.1, 0.24, 0.3), (15.7, 0.20, 0.8), (19.0, 0.17, 0.1), (23.3, 0.14, 0.9), (27.1, 0.11, 0.4), (31.9, 0.09, 0.6)],
            early_hz: 9000.0,
            size: 0.42,
            t60: 0.38,
            t60_high: 0.26,
            late: 0.30,
            before: 6.0,
        },
        // Façades six metres either side: the clap goes back and forth.
        Place::Street => Shape {
            early: [(7.6, 0.50, 1.0), (14.9, 0.44, 0.0), (22.8, 0.40, 1.0), (31.2, 0.35, 0.0), (38.5, 0.30, 0.9), (46.7, 0.27, 0.1), (57.3, 0.22, 0.8), (66.1, 0.19, 0.2), (79.4, 0.15, 0.7), (93.8, 0.12, 0.3)],
            early_hz: 5200.0,
            size: 1.0,
            t60: 1.15,
            t60_high: 0.62,
            late: 0.34,
            before: 18.0,
        },
        Place::Square => Shape {
            early: [(5.9, 0.38, 0.4), (41.0, 0.18, 0.0), (52.7, 0.17, 1.0), (83.1, 0.24, 0.2), (97.6, 0.22, 0.8), (118.3, 0.18, 0.0), (134.9, 0.15, 1.0), (158.0, 0.12, 0.3), (177.7, 0.10, 0.7), (201.0, 0.08, 0.5)],
            early_hz: 4200.0,
            size: 1.55,
            t60: 1.9,
            t60_high: 0.85,
            late: 0.24,
            before: 45.0,
        },
        Place::Court => Shape {
            early: [(6.3, 0.44, 0.5), (13.8, 0.38, 0.0), (18.9, 0.37, 1.0), (26.4, 0.33, 0.2), (33.7, 0.31, 0.8), (41.9, 0.28, 0.0), (49.6, 0.26, 1.0), (61.2, 0.22, 0.4), (72.8, 0.19, 0.6), (88.1, 0.16, 0.5)],
            early_hz: 7000.0,
            size: 1.25,
            t60: 2.1,
            t60_high: 1.15,
            late: 0.42,
            before: 14.0,
        },
    }
}

const LINES: usize = 16;
/// Lengths in ms at size 1, mutually prime once in samples or close to it.
const LENGTH: [f32; LINES] = [19.3, 23.9, 27.1, 31.7, 34.3, 38.9, 41.3, 44.9, 48.1, 52.7, 55.9, 60.1, 64.7, 69.1, 74.3, 79.9];
const LINE: usize = 1 << 15;
const DIFF: [f32; 4] = [4.77, 3.59, 12.73, 9.31];
const EARLY: usize = 1 << 16;

/// The delay lines, laid out so that all sixteen are computed at once.
struct Lines {
    /// One after another, [`LINE`] samples each.
    buf: Vec<f32>,
    len: [usize; LINES],
    low: [f32; LINES],
    gain: [f32; LINES],
    gain_high: [f32; LINES],
    /// Which way the input enters and the output leaves: left (even) and
    /// right (odd), with alternating signs.
    left: [f32; LINES],
    right: [f32; LINES],
}

fn sign(i: usize) -> f32 {
    if i % 4 < 2 { 1.0 } else { -1.0 }
}

struct AllPass {
    buf: Vec<f32>,
    len: usize,
    at: usize,
}

impl AllPass {
    #[inline]
    fn run(&mut self, x: f32, g: f32) -> f32 {
        let d = self.buf[self.at];
        let v = x - g * d;
        self.buf[self.at] = v;
        self.at += 1;
        if self.at >= self.len {
            self.at = 0;
        }
        d + g * v
    }
}

pub struct Space {
    fs: f32,
    place: Place,
    lines: Lines,
    at: usize,
    diff: [Vec<AllPass>; 2],
    early: [Vec<f32>; 2],
    taps: [(usize, f32, f32); 10],
    early_low: [f32; 2],
    early_k: f32,
    before: usize,
    late: f32,
    cut: [f32; 2],
    cut_k: f32,
    quiet: u32,
    pub asleep: bool,
}

impl Space {
    pub fn new(fs: f64) -> Self {
        let fs = fs as f32;
        let diff = || DIFF.iter().map(|ms| AllPass { buf: vec![0.0; (0.02 * fs) as usize + 8], len: (ms * 0.001 * fs) as usize, at: 0 }).collect::<Vec<_>>();
        let mut s = Self {
            fs,
            place: Place::Street,
            lines: Lines {
                buf: vec![0.0; LINE * LINES],
                len: [1; LINES],
                low: [0.0; LINES],
                gain: [0.0; LINES],
                gain_high: [0.0; LINES],
                left: std::array::from_fn(|i| if i % 2 == 0 { sign(i) } else { 0.0 }),
                right: std::array::from_fn(|i| if i % 2 == 1 { sign(i) } else { 0.0 }),
            },
            at: 0,
            diff: [diff(), diff()],
            early: [vec![0.0; EARLY], vec![0.0; EARLY]],
            taps: [(1, 0.0, 0.0); 10],
            early_low: [0.0; 2],
            early_k: 0.0,
            before: 0,
            late: 0.0,
            cut: [0.0; 2],
            cut_k: 1.0 - (-std::f32::consts::TAU * 95.0 / fs).exp(),
            quiet: 0,
            asleep: true,
        };
        // The right-hand diffusers are a little longer.
        for (a, ms) in s.diff[1].iter_mut().zip(DIFF) {
            a.len = (ms * 1.083 * 0.001 * fs) as usize;
        }
        s.go(Place::Street);
        s
    }

    pub fn go(&mut self, p: Place) {
        self.place = p;
        let s = shape(p);
        let fs = self.fs;
        for (i, ms) in LENGTH.into_iter().enumerate() {
            let len = ((ms * s.size * 0.001 * fs) as usize | 1).clamp(16, LINE - 1);
            let secs = len as f32 / fs;
            self.lines.len[i] = len;
            self.lines.gain[i] = 10f32.powf(-3.0 * secs / s.t60);
            self.lines.gain_high[i] = 10f32.powf(-3.0 * secs / s.t60_high);
        }
        for (t, (ms, g, x)) in self.taps.iter_mut().zip(s.early) {
            *t = ((ms * 0.001 * fs) as usize, g, x);
        }
        self.early_k = 1.0 - (-std::f32::consts::TAU * s.early_hz / fs).exp();
        self.before = (s.before * 0.001 * fs) as usize;
        self.late = s.late;
    }

    pub fn place(&self) -> Place {
        self.place
    }

    pub fn clear(&mut self) {
        self.lines.buf.fill(0.0);
        self.lines.low = [0.0; LINES];
        for d in &mut self.diff {
            for a in d {
                a.buf.fill(0.0);
            }
        }
        for e in &mut self.early {
            e.fill(0.0);
        }
        self.early_low = [0.0; 2];
        self.cut = [0.0; 2];
        self.asleep = true;
    }

    /// Add the place to `l`, `r`.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], amount: f32) {
        let heard = l.iter().chain(r.iter()).any(|x| x.abs() > 1e-7);
        if self.asleep {
            if !heard || amount <= 0.0 {
                return;
            }
            self.asleep = false;
            self.quiet = 0;
        }
        let mask = LINE - 1;
        let em = EARLY - 1;
        // Crossover of the line dampers, about 2.5 kHz.
        let kh = 1.0 - (-std::f32::consts::TAU * 2500.0 / self.fs).exp();
        let mut peak = 0.0f32;
        for (xl, xr) in l.iter_mut().zip(r.iter_mut()) {
            let at = self.at;
            self.early[0][at & em] = *xl;
            self.early[1][at & em] = *xr;
            let (mut el, mut er) = (0.0, 0.0);
            for &(d, g, cross) in &self.taps {
                let (a, b) = (self.early[0][(at.wrapping_sub(d)) & em], self.early[1][(at.wrapping_sub(d)) & em]);
                el += g * (a * (1.0 - cross) + b * cross);
                er += g * (b * (1.0 - cross) + a * cross);
            }
            self.early_low[0] += self.early_k * (el - self.early_low[0]);
            self.early_low[1] += self.early_k * (er - self.early_low[1]);
            let b = at.wrapping_sub(self.before) & em;
            let mut dl = self.early[0][b] + 0.5 * self.early_low[0];
            let mut dr = self.early[1][b] + 0.5 * self.early_low[1];
            // Bass does not build up out of doors.
            self.cut[0] += self.cut_k * (dl - self.cut[0]);
            self.cut[1] += self.cut_k * (dr - self.cut[1]);
            dl -= 0.7 * self.cut[0];
            dr -= 0.7 * self.cut[1];
            for a in &mut self.diff[0] {
                dl = a.run(dl, 0.62);
            }
            for a in &mut self.diff[1] {
                dr = a.run(dr, 0.62);
            }
            let ln = &mut self.lines;
            let mut x = [0.0f32; LINES];
            for (i, (x, len)) in x.iter_mut().zip(&ln.len).enumerate() {
                *x = ln.buf[i * LINE + (at.wrapping_sub(*len) & mask)];
            }
            let mut out = [0.0f32; LINES];
            let (mut sum, mut wl, mut wr) = ([0.0f32; 4], [0.0f32; 4], [0.0f32; 4]);
            for i in 0..LINES {
                ln.low[i] += kh * (x[i] - ln.low[i]);
                out[i] = ln.gain[i] * ln.low[i] + ln.gain_high[i] * (x[i] - ln.low[i]);
                sum[i % 4] += out[i];
                wl[i % 4] += ln.left[i] * out[i];
                wr[i % 4] += ln.right[i] * out[i];
            }
            let all = |v: [f32; 4]| (v[0] + v[1]) + (v[2] + v[3]);
            let (wl, wr) = (all(wl), all(wr));
            // Householder: every line hears every other.
            let back = all(sum) * (2.0 / LINES as f32);
            for i in 0..LINES {
                x[i] = out[i] - back + 0.35 * (ln.left[i] * dl + ln.right[i] * dr);
            }
            for (i, x) in x.iter().enumerate() {
                ln.buf[i * LINE + (at & mask)] = *x;
            }
            self.at = at.wrapping_add(1);
            let (a, b) = (self.early_low[0] * 0.55 + self.late * wl, self.early_low[1] * 0.55 + self.late * wr);
            peak = peak.max(a.abs()).max(b.abs());
            *xl += amount * a;
            *xr += amount * b;
        }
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
