//! The instruments, and the choice of which of their modes get a voice.
//!
//! A surdo has thousands of modes below 6 kHz; most of them move the air
//! sideways and nobody hears them. Every drum here rings with up to [`N`]
//! resonators: first the low modes solved exactly in [`super::acoustics`]
//! (split in two where a real head, never tuned quite evenly, splits them),
//! then a sparse draw from the modes that do radiate above those, each
//! standing for its neighbours, then the shell and hoops.

use super::acoustics::{self, Body, C, DrumSpec, Head, Loss, Mode, RADII, RHO};
use super::bank::{LANES, Row, Under, WIDE};
use super::bessel::j_all;
use super::quick;
use super::rng::Rng;
use super::simd::{Simd, mad};
use super::solid::{self, SOLIDS, Solid};
use crate::dispatch;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// Most resonators a drum can have.
pub const N: usize = 192;
/// Sections in the bloco.
pub const KINDS: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Kind {
    FundoII = 0,
    FundoI = 1,
    Dobra = 2,
    Virado = 3,
    Repique = 4,
    Bacurinha = 5,
    Caixa = 6,
    Timbau = 7,
    /// The irons: two bells and a triangle, one set to a player.
    Agogo = 8,
    /// The wood block.
    Bloco = 9,
}

pub const ALL: [Kind; KINDS] = [Kind::FundoII, Kind::FundoI, Kind::Dobra, Kind::Virado, Kind::Repique, Kind::Bacurinha, Kind::Caixa, Kind::Timbau, Kind::Agogo, Kind::Bloco];

/// Things a player of the irons holds.
pub const IRONS: usize = 3;
/// Drums with a head; the first of [`designs`], in the order of [`ALL`].
const HEADS: usize = 8;

/// Which design a seat of a section plays.
pub fn design_of(kind: Kind, seat: usize) -> &'static Design {
    &designs()[match kind {
        Kind::Agogo => HEADS + seat % IRONS,
        Kind::Bloco => HEADS + IRONS,
        _ => kind as usize,
    }]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// A solved mode of the whole drum.
    Low,
    /// One of the many above them, on the struck head.
    High,
    /// The same on the lower head (snares).
    Under,
    /// Shell, hoops and rods.
    Shell,
    /// A mode of something that is not a drum.
    Solid,
}

/// A shape along the radius, centre to rim. The designs last as long as the
/// process and so do these, one copy for all who ring with it.
pub type Radial = [f32; RADII];
pub static FLAT: Radial = [0.0; RADII];

#[derive(Clone, Debug)]
pub struct Voice {
    pub part: Part,
    pub f: f64,
    pub alpha: f64,
    /// Of which: sound leaving, air inside.
    pub alpha_out: f64,
    pub alpha_air: f64,
    pub m: usize,
    pub k: f64,
    pub tension: f64,
    /// Share of the energy in the struck head (a hand on it damps this).
    pub struck: f64,
    pub upper: &'static Radial,
    pub lower: &'static Radial,
    /// Shape amplitude for the drawn modes.
    pub amp: f64,
    /// Where the nodal lines point, and a phase along the radius.
    pub axis: f64,
    pub phase: f64,
    pub near: f64,
    pub far: f64,
    /// Phase at the microphone, rad.
    pub late: f64,
    /// Shape amplitude under a scatter of small contacts.
    pub grain: f64,
}

pub struct Design {
    pub kind: Kind,
    pub solid: Option<Solid>,
    pub spec: DrumSpec,
    pub tension: f64,
    pub wave: f64,
    /// ΔT/T per joule of tension energy in the struck head.
    pub bend: f64,
    pub voices: Vec<Voice>,
    /// The voices again, as a blow wants them, and the solved ones' shapes:
    /// voice, struck head.
    quick: Box<[Quick]>,
    solved: Box<[Solved]>,
}

/// A voice and its shape on the struck head.
type Solved = (u32, &'static Radial);

/// A block of voices, in single precision.
#[repr(C, align(64))]
#[derive(Clone)]
struct Quick {
    /// Nodal diameters, where they point, wavenumber (1/m).
    m: Row,
    axis: Row,
    k: Row,
    /// Of the drawn ones, for the rest zero: amplitude and where the waves
    /// along the radius begin.
    amp: Row,
    from: Row,
    /// 1/ω².
    soft: Row,
}

/// Where and how something lands.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Radius (0 … 1), angle.
    pub r: f64,
    pub th: f64,
    /// Radius of the patch and length of the line, m.
    pub patch: f64,
    pub line: f64,
}

/// Milky polyester (0.25 mm, the white heads of the street), tight nylon,
/// thin snare-side film, and leather (kept for the checks against
/// recordings of leather-headed surdos).
pub const POLYESTER: Head = Head { sigma: 0.36, stretch: 1.05e6, loss: Loss { b1: 1.4, b2: 0.012, b3: 6.0e-7 } };
pub const NAPA: Head = Head { sigma: 0.52, stretch: 0.45e6, loss: Loss { b1: 1.6, b2: 0.020, b3: 2.0e-6 } };
pub const NYLON: Head = Head { sigma: 0.27, stretch: 0.85e6, loss: Loss { b1: 3.0, b2: 0.0015, b3: 2.5e-7 } };
pub const FILM: Head = Head { sigma: 0.11, stretch: 0.35e6, loss: Loss { b1: 3.0, b2: 0.004, b3: 4.0e-7 } };
pub const LEATHER: Head = Head { sigma: 0.55, stretch: 0.5e6, loss: Loss { b1: 1.0, b2: 0.0, b3: 1.0e-4 } };

const INCH: f64 = 0.0254;

/// The drums as built. Sizes from the Olodum school's own scores (surdos
/// 24", 22", 20") and makers' catalogues; pitches in docs/ACOUSTICS.md.
pub fn spec(kind: Kind) -> DrumSpec {
    let two = |inches: f64, depth: f64, upper: Head, lower: Head, ratio: f64, pitch: f64, air_loss: f64| DrumSpec { radius: 0.5 * inches * INCH, upper, body: Body::TwoHeads { depth, lower, ratio }, pitch, head_alone: false, air_loss };
    match kind {
        Kind::FundoII => two(24.0, 0.50, POLYESTER, POLYESTER, 1.0, 58.0, 9.0),
        Kind::FundoI => two(22.0, 0.50, POLYESTER, POLYESTER, 1.0, 66.0, 9.0),
        Kind::Dobra => two(20.0, 0.45, POLYESTER, POLYESTER, 1.05, 120.0, 10.0),
        Kind::Virado => two(16.0, 0.40, POLYESTER, POLYESTER, 1.05, 122.0, 12.0),
        Kind::Repique => two(12.0, 0.30, NYLON, NYLON, 1.0, 305.0, 20.0),
        Kind::Bacurinha => DrumSpec { head_alone: true, ..two(8.0, 0.30, NYLON, NYLON, 1.0, 560.0, 26.0) },
        Kind::Caixa => two(14.0, 0.12, NYLON, FILM, 0.62, 270.0, 12.0),
        Kind::Agogo | Kind::Bloco => unreachable!("no head"),
        // A cone as long as puts its bass and its partials where a row of
        // them on a stage had theirs: 71, 240, 355 Hz. It sings longer than
        // the others.
        Kind::Timbau => DrumSpec { radius: 7.0 * INCH, upper: Head { loss: Loss { b1: 1.8, ..NYLON.loss }, ..NYLON }, body: Body::OpenCone { length: 0.74, mouth: 0.116 }, pitch: 203.0, head_alone: true, air_loss: 15.0 },
    }
}

/// What the physics leaves out (a microphone, its distance, the players'
/// bodies, a street), dB at [`COLOUR_HZ`]: found by comparing the engine's
/// own strokes with recorded ones, see tools/ddsp_fit.py and
/// docs/ACOUSTICS.md.
const COLOUR_HZ: [f64; 10] = [60.0, 120.0, 250.0, 500.0, 1000.0, 1800.0, 3000.0, 5000.0, 8000.0, 11000.0];

fn colour(kind: Kind) -> [f64; 10] {
    match kind {
        Kind::Repique | Kind::Bacurinha => [-4.7, -12.0, -5.1, -5.0, 7.3, -2.3, 10.7, 5.8, 15.3, 11.0],
        Kind::Caixa => [-24.0, -24.0, -24.0, 13.8, -12.8, 2.8, 8.9, 12.3, 10.0, 6.4],
        Kind::Timbau => [0.5, -1.8, -4.9, -9.4, -2.6, 2.9, 3.8, 4.4, -1.3, 3.2],
        Kind::FundoII | Kind::FundoI => [-3.7, 1.5, 11.9, -5.5, 12.7, -0.9, 2.1, -4.3, -4.7, 5.0],
        Kind::Agogo | Kind::Bloco => [0.0; 10],
        Kind::Dobra | Kind::Virado => [-2.0, -1.9, -0.2, 3.9, 3.1, 6.7, 4.2, 2.2, 3.8, 11.7],
    }
}

/// Straight lines between the points, on log frequency.
fn colour_at(c: &[f64; 10], f: f64) -> f64 {
    let x = f.ln();
    let i = COLOUR_HZ.iter().rposition(|h| h.ln() <= x).unwrap_or(0).min(8);
    let (a, b) = (COLOUR_HZ[i].ln(), COLOUR_HZ[i + 1].ln());
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    10f64.powf((c[i] * (1.0 - t) + c[i + 1] * t) / 20.0)
}

/// How the budget is spent: solved, drawn, snare side, shell. Whole blocks
/// of thirty-two.
fn budget(kind: Kind) -> [usize; 4] {
    match kind {
        Kind::Caixa => [56, 56, 64, 16],
        Kind::Repique | Kind::Bacurinha => [72, 104, 0, 16],
        Kind::Timbau => [64, 116, 0, 12],
        // Slow heads: most of what is heard of a surdo lies in the first
        // few dozen modes.
        _ => [60, 60, 0, 8],
    }
}

/// Lowest shell mode (Hz), its T60 (s) and level.
fn shell(kind: Kind) -> (f64, f64, f64) {
    match kind {
        Kind::FundoII => (310.0, 0.16, 0.5),
        Kind::FundoI => (340.0, 0.16, 0.5),
        Kind::Dobra => (385.0, 0.17, 0.5),
        Kind::Virado => (470.0, 0.18, 0.5),
        Kind::Repique => (640.0, 0.26, 1.0),
        Kind::Bacurinha => (930.0, 0.24, 1.0),
        Kind::Caixa => (760.0, 0.20, 0.9),
        Kind::Timbau => (520.0, 0.14, 0.6),
        Kind::Agogo | Kind::Bloco => (0.0, 1.0, 0.0),
    }
}

/// Level of the drawn modes against the far field of a baffled head. A slow
/// membrane is a poor radiator up there; what is heard comes through the
/// hoop, the near field and the stick. Set on recorded strokes.
fn brilliance(kind: Kind) -> f64 {
    match kind {
        Kind::Repique | Kind::Bacurinha => 22.0,
        Kind::Caixa => 6.0,
        Kind::Timbau => 14.0,
        _ => 16.0,
    }
}

/// Phase of a mode at the microphone. Far away, each nodal diameter turns it
/// a quarter; closer to, and round the player, the paths from the two edges
/// of the head differ by up to its width.
fn late(m: usize, ka: f64, rng: &mut Rng) -> f64 {
    m as f64 * 0.5 * PI + 1.8 * ka * rng.uniform()
}

/// Radiation loss of the drawn modes against the baffled estimate.
const EDGE_LOSS: f64 = 0.10;

const SHELL_RATIO: [f64; 16] = [1.0, 1.52, 1.93, 2.31, 2.74, 3.27, 3.94, 4.41, 4.86, 5.83, 6.71, 7.35, 7.92, 9.1, 10.6, 12.4];

/// A solved mode that got a voice, or two, with its shapes on the struck
/// head and on the other.
struct Picked<'a> {
    mode: &'a Mode,
    pair: bool,
    upper: &'static Radial,
    lower: &'static Radial,
}

impl Design {
    pub fn new(kind: Kind, spec: DrumSpec) -> Self {
        let [n_low, n_high, n_under, n_shell] = budget(kind);
        let (tension, modes) = acoustics::build(&spec, if n_low > 60 { 17.0 } else { 15.0 });
        // The solved modes; the uneven pull of the rods splits the ones with
        // nodal diameters.
        let loud = |m: &Mode| -> f64 {
            let shape = m.upper.iter().fold(0.0f32, |s, v| s.max(v.abs()));
            f64::from(shape) * (m.far.abs() + 0.3 * m.near.abs()) / m.alpha.sqrt()
        };
        // All of them from the bottom up, but for those nobody would hear.
        let loudest = modes.iter().map(loud).fold(0.0, f64::max);
        let mut order: Vec<&Mode> = modes.iter().filter(|m| m.f < 5200.0 && loud(m) > 0.003 * loudest).collect();
        order.sort_by(|x, y| x.f.total_cmp(&y.f));
        let keep = |r: &Radial| -> &'static Radial { if r.iter().all(|x| *x == 0.0) { &FLAT } else { Box::leak(Box::new(*r)) } };
        let mut picked: Vec<Picked> = Vec::new();
        let mut used = 0;
        for m in order {
            let pair = m.m > 0 && m.f < 9.0 * modes[0].f.max(200.0);
            let cost = if pair { 2 } else { 1 };
            if used + cost > n_low {
                continue;
            }
            picked.push(Picked { mode: m, pair, upper: keep(&m.upper), lower: keep(&m.lower) });
            used += cost;
        }
        // Give the voices out.
        let mut rng = Rng::new(0x7A3B + kind as u64 * 7919);
        let a = spec.radius;
        let mut voices: Vec<Voice> = Vec::with_capacity(N);
        for Picked { mode: m, pair, upper, lower } in picked {
            let axis = rng.uniform() * TAU;
            // Nobody tunes a timbau with a gauge: the first pair of the ones
            // that were heard lay a semitone apart (347 and 368 Hz).
            let split = 0.004 + 0.022 * rng.uniform() / m.m.max(1) as f64 + if kind == Kind::Timbau && m.m == 1 { 0.040 } else { 0.0 };
            for side in 0..if pair { 2 } else { 1 } {
                let (df, ax) = if pair { (if side == 0 { 1.0 - 0.5 * split } else { 1.0 + 0.5 * split }, axis + side as f64 * PI / (2.0 * m.m as f64)) } else { (1.0, axis) };
                // The listener stands somewhere; the nodal lines do not care.
                let toward = if m.m == 0 { 1.0 } else { (m.m as f64 * ax).cos() };
                voices.push(Voice {
                    part: Part::Low,
                    f: m.f * df,
                    alpha: m.alpha,
                    alpha_out: m.alpha_out,
                    alpha_air: m.alpha_air,
                    m: m.m,
                    k: m.k,
                    tension: m.tension,
                    struck: m.struck,
                    upper,
                    lower,
                    amp: 0.0,
                    axis: ax,
                    phase: 0.0,
                    near: m.near * toward,
                    far: m.far * toward,
                    late: late(m.m, TAU * m.f * a / C, &mut rng),
                    grain: 0.0,
                });
            }
        }
        // The rest are drawn from where the solved ones end.
        let top = voices.iter().map(|v| v.f).fold(0.0, f64::max);

        let draw = |head: Head, t: f64, count: usize, from: f64, to: f64, part: Part, rng: &mut Rng, voices: &mut Vec<Voice>| {
            let speed = (t / head.sigma).sqrt();
            for i in 0..count {
                let f = from * (to / from).powf((i as f64 + rng.uniform()) / count as f64);
                let w = TAU * f;
                let mut k = w / speed;
                for _ in 0..6 {
                    k = w / speed * (1.0 + 2.0 * RHO / (head.sigma * k)).sqrt();
                }
                let (z, ka) = (k * a, w * a / C);
                let reach = (1.15 * ka) as usize + 1;
                let m = ((rng.uniform() * (reach + 1) as f64) as usize).min(22);
                let ang = if m == 0 { TAU } else { PI };
                let mass = head.sigma + 2.0 * RHO / k;
                let u = 1.0 / (mass * ang * a * a / (PI * z)).sqrt();
                let cell = f * (to / from).ln() / count as f64;
                let group = speed * 1.05;
                let stands_for = (cell / (group / (2.0 * a)) * (reach + 1) as f64).max(1.0);
                let jm1 = (2.0 / (PI * z)).sqrt();
                let x = ka * 0.87;
                let jx = j_all(m, x)[m];
                let h = z * jm1 * jx / (z * z - x * x).max(1.0);
                let baffle = 0.5 + 0.5 * ka * ka / (1.0 + ka * ka);
                let sign = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
                let axis = rng.uniform() * TAU;
                let toward = if m == 0 { 1.0 } else { (m as f64 * axis).cos().abs().max(0.25) };
                let far = sign * baffle * RHO * a * a * h * toward * if part == Part::Under { 0.7 } else { brilliance(kind) };
                // Radiation loss of an edge-radiating mode.
                let res = acoustics::air_load(m, z.min(60.0), ka.min(55.0)).1;
                let alpha_out = EDGE_LOSS * RHO * C * baffle * res / mass;
                voices.push(Voice {
                    part,
                    f,
                    alpha: head.loss.at(f) + alpha_out,
                    alpha_out,
                    alpha_air: 0.0,
                    m,
                    k,
                    tension: 1.0,
                    struck: if part == Part::Under { 0.0 } else { 1.0 },
                    upper: &FLAT,
                    lower: &FLAT,
                    amp: u * stands_for.sqrt(),
                    axis,
                    phase: rng.uniform() * TAU,
                    near: 0.3 * far,
                    far,
                    late: late(m, ka, rng),
                    // Contacts a couple of millimetres across.
                    grain: if part == Part::High { 0.5 * u * stands_for.sqrt() / (1.0 + (0.002 * k).powi(2)) * (TAU * rng.uniform()).cos() } else { 0.0 },
                });
            }
        };
        draw(spec.upper, tension, n_high, top, 10_500.0, Part::High, &mut rng, &mut voices);
        if n_under > 0 {
            let (lower, ratio) = match spec.body {
                Body::TwoHeads { lower, ratio, .. } => (lower, ratio),
                Body::OpenCone { .. } => (spec.upper, 1.0),
            };
            draw(lower, tension * ratio, n_under, 700.0, 12_500.0, Part::Under, &mut rng, &mut voices);
        }
        let (f0, t60, level) = shell(kind);
        for &r in SHELL_RATIO.iter().take(n_shell) {
            let f = f0 * r * (1.0 + 0.03 * (rng.uniform() - 0.5));
            let sign = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            voices.push(Voice {
                part: Part::Shell,
                f,
                alpha_out: 0.0,
                alpha_air: 0.0,
                alpha: 6.91 / (t60 * (f0 / f).powf(0.45)),
                m: 0,
                k: 0.0,
                tension: 0.0,
                struck: 0.0,
                upper: &FLAT,
                lower: &FLAT,
                amp: 1.0,
                axis: 0.0,
                phase: 0.0,
                near: 0.02 * level * sign,
                far: 0.012 * level * sign,
                late: TAU * rng.uniform(),
                grain: 0.0,
            });
        }
        // Same loudness from the close microphone and from the street.
        let energy = |g: &dyn Fn(&Voice) -> f64| -> f64 {
            voices
                .iter()
                .filter(|v| v.part != Part::Shell)
                .map(|v| {
                    let shape = if v.part == Part::Low { f64::from(v.upper[14]) } else { 0.4 * v.amp };
                    let w = TAU * v.f.min(1500.0);
                    (shape * g(v) * w).powi(2) / v.alpha
                })
                .sum()
        };
        let trim = (energy(&|v| v.far) / energy(&|v| v.near)).sqrt();
        let tint = colour(kind);
        for v in voices.iter_mut().filter(|v| v.part != Part::Shell) {
            let g = colour_at(&tint, v.f);
            v.near *= trim * g;
            v.far *= g;
        }
        // Slowest decays first: the tail of the list goes to sleep early.
        voices.sort_by(|x, y| x.alpha.total_cmp(&y.alpha));
        voices.truncate(N);
        if n_under > 0 {
            super::snare::line_up(&mut voices);
        }
        let area = PI * a * a;
        let (quick, solved) = quicken(&voices);
        Self { kind, solid: None, spec, tension, wave: acoustics::wave_speed(&spec, tension), bend: spec.upper.stretch / (area * tension * tension), voices, quick, solved }
    }

    /// Something that rings with these modes and has no head.
    pub fn of_solid(kind: Kind, solid: Solid, voices: Vec<Voice>) -> Self {
        let (quick, solved) = quicken(&voices);
        Self { kind, solid: Some(solid), spec: spec(Kind::Bacurinha), tension: 1.0, wave: 0.0, bend: 0.0, voices, quick, solved }
    }

    /// Blocks of voices that the wires under it see to, if there are any.
    pub fn held(&self) -> usize {
        let hiss = self.voices.iter().filter(|v| v.part == Part::Under).count();
        if hiss > 0 { 1 + hiss / WIDE } else { 0 }
    }

    /// [`Self::shape`] of every voice at once, for hand `h`. Returns Σφ² and
    /// Σφ²/ω².
    pub fn shapes(&self, simd: Simd, at: Spot, h: usize, to: &mut [Under]) -> [f64; 2] {
        if self.solid.is_none() {
            return shapes(simd, self, at, h, to);
        }
        let (mut all, mut soft) = (0.0, 0.0);
        for (i, v) in self.voices.iter().enumerate() {
            let p = self.shape(v, at.r, at.th, at.patch, at.line);
            to[i / WIDE].phi[h][i % WIDE] = p as f32;
            all += p * p;
            soft += p * p / (TAU * v.f).powi(2);
        }
        [all, soft]
    }

    /// Shape of voice `v` under a blow at radius `r` (0 … 1), angle `th`,
    /// spread over a patch of radius `patch` and a line of length `line`
    /// (m) pointing at the centre.
    pub fn shape(&self, v: &Voice, r: f64, th: f64, patch: f64, line: f64) -> f64 {
        if let Some(s) = self.solid {
            return solid::shape(s, v, r, th);
        }
        let a = self.spec.radius;
        let spread = {
            let x = v.k * patch;
            if x < 1e-3 { 1.0 } else { 2.0 * bessel1(x) / x }
        };
        let turn = if v.m == 0 { 1.0 } else { (v.m as f64 * (th - v.axis)).cos() };
        let at = |r: f64| -> f64 {
            let r = r.clamp(0.0, 0.985);
            match v.part {
                Part::Low => {
                    let x = r * (RADII - 1) as f64;
                    let i = (x as usize).min(RADII - 2);
                    let t = x - i as f64;
                    f64::from(v.upper[i]) * (1.0 - t) + f64::from(v.upper[i + 1]) * t
                }
                Part::High => {
                    let x = v.k * r * a;
                    let m = v.m as f64;
                    let inside = if x > m { 1.0 } else { ((x + 0.5) / (m + 0.5)).powi(3) };
                    inside * (2.0 / (PI * x.max(m).max(0.6))).sqrt() * (x - m * PI / 2.0 - PI / 4.0 + v.phase).cos()
                }
                _ => 0.0,
            }
        };
        let radial = if line > 0.0 {
            let d = 0.5 * line / a;
            0.2 * (at(r - d) + at(r - 0.5 * d) + at(r) + at(r + 0.5 * d) + at(r + d))
        } else {
            at(r)
        };
        let amp = if v.part == Part::High { v.amp } else { 1.0 };
        amp * radial * turn * spread
    }

    /// Give of the head under the blow that the voices do not account for:
    /// the static sag of a membrane under a patch, m/N.
    pub fn sag(&self, r: f64, patch: f64, line: f64) -> f64 {
        if self.solid.is_some() {
            return 0.0;
        }
        let a = self.spec.radius;
        let b = (patch + 0.3 * line).max(0.004);
        let r = r.min(0.95) * a;
        (((a * a - r * r) / (a * b)).max(1.2).ln() + 0.25) / (TAU * self.tension)
    }
}

/// `J₁` by its rational approximations (Numerical Recipes form), quick
/// enough to call for every mode of every blow.
pub fn bessel1(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let y = x * x;
        let p = x * (72_362_614_232.0 + y * (-7_895_059_235.0 + y * (242_396_853.1 + y * (-2_972_611.439 + y * (15_704.482_60 + y * -30.160_366_06)))));
        let q = 144_725_228_442.0 + y * (2_300_535_178.0 + y * (18_583_304.74 + y * (99_447.433_94 + y * (376.999_139_7 + y))));
        p / q
    } else {
        let z = 8.0 / ax;
        let y = z * z;
        let t = ax - 2.356_194_491;
        let p = 1.0 + y * (0.183_105e-2 + y * (-0.351_639_649_6e-4 + y * (0.245_752_017_4e-5 + y * -0.240_337_019e-6)));
        let q = 0.046_874_999_95 + y * (-0.200_269_087_3e-3 + y * (0.844_919_909_6e-5 + y * (-0.882_289_87e-6 + y * 0.105_787_412e-6)));
        let r = (std::f64::consts::FRAC_2_PI / ax).sqrt() * (t.cos() * p - z * t.sin() * q);
        if x < 0.0 { -r } else { r }
    }
}

fn quicken(voices: &[Voice]) -> (Box<[Quick]>, Box<[Solved]>) {
    let none = [0.0; WIDE];
    let mut quick = vec![Quick { m: none, axis: none, k: none, amp: none, from: none, soft: none }; voices.len().div_ceil(WIDE)];
    for (i, v) in voices.iter().enumerate() {
        let (q, i) = (&mut quick[i / WIDE], i % WIDE);
        q.m[i] = v.m as f32;
        q.axis[i] = v.axis as f32;
        q.k[i] = v.k as f32;
        q.soft[i] = (TAU * v.f).powi(-2) as f32;
        if v.part == Part::High {
            q.amp[i] = v.amp as f32;
            q.from[i] = ((v.phase - v.m as f64 * PI / 2.0 - PI / 4.0) % TAU) as f32;
        }
    }
    let solved = voices.iter().enumerate().filter(|(_, v)| v.part == Part::Low).map(|(i, v)| (i as u32, v.upper)).collect();
    (quick.into_boxed_slice(), solved)
}

#[inline(always)]
fn shapes_impl<const FMA: bool>(d: &Design, at: Spot, h: usize, to: &mut [Under]) -> [f64; 2] {
    let a = d.spec.radius as f32;
    // One point, or five along the line.
    let half = 0.5 * at.line as f32 / a;
    let r: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|x| (at.r as f32 + x * half).clamp(0.0, 0.985));
    let points = if at.line > 0.0 { &r[..] } else { &r[2..3] };
    let each = 1.0 / points.len() as f32;
    let (th, patch) = (at.th as f32, at.patch as f32);
    // The drawn ones: waves along the radius, from where they begin.
    for (q, u) in d.quick.iter().zip(to.iter_mut()) {
        let mut sum = [0.0f32; WIDE];
        for &r in points {
            for i in 0..WIDE {
                let x = q.k[i] * r * a;
                let inside = ((x + 0.5) / (q.m[i] + 0.5)).min(1.0);
                let size = (std::f32::consts::FRAC_2_PI / x.max(q.m[i]).max(0.6)).sqrt();
                sum[i] += inside * inside * inside * size * quick::cos::<FMA>(x + q.from[i]);
            }
        }
        for i in 0..WIDE {
            u.phi[h][i] = q.amp[i] * each * sum[i];
        }
    }
    // The solved ones, from their tables.
    let places: [(usize, f32); 5] = r.map(|r| {
        let x = r * (RADII - 1) as f32;
        let i = (x as usize).min(RADII - 2);
        (i, x - i as f32)
    });
    let places = if at.line > 0.0 { &places[..] } else { &places[2..3] };
    for &(i, table) in &d.solved {
        let mut sum = 0.0f32;
        for &(k, t) in places {
            sum += table[k] + t * (table[k + 1] - table[k]);
        }
        to[i as usize / WIDE].phi[h][i as usize % WIDE] = each * sum;
    }
    // Turned to where the blow is, and blunted by its size.
    let (mut all, mut soft) = (0.0f64, 0.0f64);
    for (q, u) in d.quick.iter().zip(to) {
        let (mut p2, mut s2) = ([0.0f32; LANES], [0.0f32; LANES]);
        for g in 0..WIDE / LANES {
            for l in 0..LANES {
                let i = g * LANES + l;
                let p = u.phi[h][i] * quick::cos::<FMA>(q.m[i] * (th - q.axis[i])) * quick::jinc::<FMA>(q.k[i] * patch);
                u.phi[h][i] = p;
                p2[l] = mad::<FMA>(p, p, p2[l]);
                s2[l] = mad::<FMA>(p * p, q.soft[i], s2[l]);
            }
        }
        all += f64::from(p2.iter().sum::<f32>());
        soft += f64::from(s2.iter().sum::<f32>());
    }
    [all, soft]
}
dispatch! {
    fn shapes(d: &Design, at: Spot, h: usize, to: &mut [Under]) -> [f64; 2] = shapes_impl
}

/// The eight drums and the four other things, solved once per process.
pub fn designs() -> &'static [Design] {
    static D: OnceLock<Vec<Design>> = OnceLock::new();
    D.get_or_init(|| {
        // Each on a thread of its own, if there are any to be had.
        let mut all: Vec<Design> = std::thread::scope(|s| {
            let jobs: Vec<_> = ALL[..HEADS].iter().map(|&k| (k, std::thread::Builder::new().spawn_scoped(s, move || Design::new(k, spec(k))))).collect();
            jobs.into_iter().map(|(k, j)| j.ok().and_then(|j| j.join().ok()).unwrap_or_else(|| Design::new(k, spec(k)))).collect()
        });
        acoustics::forget();
        all.extend(SOLIDS.map(solid::design));
        all
    })
}

#[cfg(test)]
mod tests {
    use super::super::bessel::j;
    use super::*;

    #[test]
    fn quick_bessel_is_close_enough() {
        for i in 0..400 {
            let x = i as f64 * 0.1;
            assert!((bessel1(x) - j(1, x)).abs() < 1e-6, "{x}");
        }
    }

    /// Eight at a time or one by one, a blow finds the same head.
    #[test]
    fn quick_shapes_are_the_shapes() {
        let mut rng = Rng::new(5);
        for d in designs() {
            for k in 0..40 {
                let at = Spot { r: rng.uniform(), th: 6.0 * rng.uniform() - 3.0, patch: 0.002 + 0.03 * rng.uniform(), line: if k % 2 == 0 { 0.0 } else { 0.05 * rng.uniform() } };
                let mut to = vec![Under::NOTHING; d.voices.len().div_ceil(WIDE)];
                let [all, soft] = d.shapes(Simd::detect(), at, 1, &mut to);
                let want: Vec<f64> = d.voices.iter().map(|v| d.shape(v, at.r, at.th, at.patch, at.line)).collect();
                let top = want.iter().fold(0.0f64, |m, x| m.max(x.abs()));
                for (i, w) in want.iter().enumerate() {
                    let got = f64::from(to[i / WIDE].phi[1][i % WIDE]);
                    assert!((got - w).abs() < 1e-4 * top, "{:?} {:?} voice {i}: {got} for {w}", d.kind, d.voices[i].part);
                }
                let (a, b): (f64, f64) = want.iter().zip(&d.voices).map(|(w, v)| (w * w, (w / (TAU * v.f)).powi(2))).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
                assert!((all / a - 1.0).abs() < 1e-4 && (soft / b - 1.0).abs() < 1e-4, "{:?}: {all} {a} {soft} {b}", d.kind);
            }
        }
    }

    #[test]
    fn every_design_fills_its_voices() {
        for d in designs().iter().filter(|d| d.solid.is_none()) {
            assert_eq!(d.voices.len() % WIDE, 0, "{:?}: {}", d.kind, d.voices.len());
            assert!(d.voices.len() <= N);
            assert!(d.voices.iter().all(|v| v.f > 20.0 && v.alpha > 0.5 && v.far.is_finite() && v.near.is_finite()), "{:?}", d.kind);
        }
    }
}
