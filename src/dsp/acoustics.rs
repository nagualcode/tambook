//! From a drum you could carry (diameter, depth, heads, how tight) to the
//! list of ways it rings.
//!
//! Each head is a membrane loaded by the air it has to push. The two heads
//! (or the one head and the open bottom of a timbau) are coupled through
//! the air inside, expanded in the acoustic modes of the shell. For every
//! number of nodal diameters `m` this is a small symmetric eigenproblem:
//!
//! ```text
//! T = ½ Σ Mᵢ ẇᵢ² + ½ Σ (γⱼ/ωⱼ²) Żⱼ²      U = ½ Σ Kᵢ wᵢ² + ½ Σ γⱼ (Σᵢ Cᵢⱼ wᵢ − Zⱼ)²
//! ```
//!
//! with `w` the heads' modal amplitudes, `Z` the air's, `γ = ρc²/Λ`. Its
//! solutions are the drum's real modes: frequency, where the energy sits,
//! how much air volume each face moves (radiation, hence decay and level)
//! and how much of ω² is owed to head tension (hence tuning and pitch
//! glide). docs/ACOUSTICS.md has the sources and the checks.

use super::bessel::{dzeros, j, j_all, zeros};
use super::eigen::jacobi;
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, Mutex, PoisonError};

/// Air at 28 °C: Salvador, late afternoon.
pub const RHO: f64 = 1.17;
pub const C: f64 = 348.0;
/// Points of the radial tables (0 … rim).
pub const RADII: usize = 33;

/// Internal damping of a head, `α = b1 + b2 f + b3 f²` (1/s, f in Hz).
#[derive(Clone, Copy, Debug)]
pub struct Loss {
    pub b1: f64,
    pub b2: f64,
    pub b3: f64,
}

impl Loss {
    pub fn at(&self, f: f64) -> f64 {
        self.b1 + self.b2 * f + self.b3 * f * f
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// Mass per area, kg/m².
    pub sigma: f64,
    /// Stretching stiffness `E h / (1 − ν²)`, N/m: how much a hard blow
    /// tightens the head while it lasts.
    pub stretch: f64,
    pub loss: Loss,
}

#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// Two heads on a closed cylinder. `ratio` is the lower head's tension
    /// against the upper one's.
    TwoHeads { depth: f64, lower: Head, ratio: f64 },
    /// One head on a cone open at the bottom (timbau, tantã).
    OpenCone { length: f64, mouth: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct DrumSpec {
    /// Playing radius, m.
    pub radius: f64,
    pub upper: Head,
    pub body: Body,
    /// Pitch as built, Hz: the tension follows.
    pub pitch: f64,
    /// Whether `pitch` is that of the upper head alone in free air. True for
    /// open and small drums, whose air speaks below their heads; on the
    /// others it is the drum's lowest mode.
    pub head_alone: bool,
    /// Damping of the air inside (leaks, walls), 1/s.
    pub air_loss: f64,
}

/// One way of ringing, normalised to unit modal mass.
#[derive(Clone, Debug)]
pub struct Mode {
    pub f: f64,
    /// Decay rate (amplitude), 1/s, and the part of it that is sound
    /// leaving, the part that is the air inside.
    pub alpha: f64,
    pub alpha_out: f64,
    pub alpha_air: f64,
    /// Nodal diameters.
    pub m: usize,
    /// Wavenumber on the struck head, 1/m.
    pub k: f64,
    /// Share of ω² owed to head tension.
    pub tension: f64,
    /// Share of the motion that belongs to the struck head.
    pub struck: f64,
    /// Shape along the radius: struck head, other head (1/√kg).
    pub upper: [f32; RADII],
    pub lower: [f32; RADII],
    /// Sound pressure per modal acceleration: microphone over the head;
    /// listener in front of the drum, at one metre.
    pub near: f64,
    pub far: f64,
}

/// Hankel transforms need `J_m` on a grid; every mode shares it.
const GRID: usize = 900;
const DX: f64 = 0.08;
const MMAX: usize = 25;

type Grid = Vec<[f64; MMAX + 1]>;
static KEPT: Mutex<Option<Arc<Grid>>> = Mutex::new(None);

fn grid() -> Arc<Grid> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.get_or_insert_with(|| Arc::new((0..GRID).map(|i| j_all(MMAX, (i as f64 + 0.5) * DX).try_into().expect("one of each")).collect())).clone()
}

/// The sums are done: let go of the tables they needed.
pub fn forget() {
    *KEPT.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// `∫ J_m(z r) J_m(x r) r dr` over the unit disc, `z` a zero of `J_m`.
fn hankel(z: f64, jm1: f64, x: f64, jmx: f64) -> f64 {
    let d = z * z - x * x;
    if d.abs() < 1e-3 { 0.5 * jm1 * jm1 } else { z * jm1 * jmx / d }
}

/// The air on one side of a head vibrating in mode `(m, z)`: added mass per
/// area over `ρa`, and radiation resistance per area over `ρc`, at `ka`.
pub fn air_load(m: usize, z: f64, ka: f64) -> (f64, f64) {
    let g = grid();
    let jm1 = j(m + 1, z);
    let den = 0.5 * jm1 * jm1;
    let (mut mass, mut res) = (0.0, 0.0);
    for (i, row) in g.iter().enumerate() {
        let x = (i as f64 + 0.5) * DX;
        let h = hankel(z, jm1, x, row[m]);
        let (lo, hi) = (x - 0.5 * DX, x + 0.5 * DX);
        let above = (hi * hi - ka * ka).max(0.0).sqrt() - (lo * lo - ka * ka).max(0.0).sqrt();
        let below = (ka * ka - lo * lo).max(0.0).sqrt() - (ka * ka - hi * hi).max(0.0).sqrt();
        mass += h * h * above;
        res += h * h * ka * below;
    }
    (mass / den, res / den)
}

struct HeadModes {
    /// Zeros, modal norms ∫Φ² dA, masses, stiffnesses.
    z: Vec<f64>,
    norm: Vec<f64>,
    mass: Vec<f64>,
    stiff: Vec<f64>,
}

fn head_modes(m: usize, n: usize, a: f64, h: Head, tension: f64, both_sides: bool) -> HeadModes {
    let z = zeros(m, n);
    let ang = if m == 0 { TAU } else { PI };
    let mut o = HeadModes { z: z.clone(), norm: vec![], mass: vec![], stiff: vec![] };
    for &zz in &z {
        let jm1 = j(m + 1, zz);
        let norm = ang * a * a * 0.5 * jm1 * jm1;
        let mut w = zz / a * (tension / h.sigma).sqrt();
        let mut mu = 0.0;
        for _ in 0..4 {
            let ka = (w * a / C).min(0.97 * zz);
            mu = air_load(m, zz, ka).0 * RHO * a * if both_sides { 2.0 } else { 1.0 };
            w = zz / a * (tension / (h.sigma + mu)).sqrt();
        }
        o.norm.push(norm);
        o.mass.push((h.sigma + mu) * norm);
        o.stiff.push(tension * (zz / a).powi(2) * norm);
    }
    o
}

/// An acoustic mode of the air inside: ω², γ, coupling to the upper and
/// lower heads' modes, volume velocity out of an open bottom.
struct AirMode {
    w2: f64,
    gamma: f64,
    up: Vec<f64>,
    low: Vec<f64>,
    mouth: f64,
}

fn air_modes(m: usize, spec: &DrumSpec, up: &HeadModes, low: Option<&HeadModes>) -> Vec<AirMode> {
    let a = spec.radius;
    let ang = if m == 0 { TAU } else { PI };
    let couple = |h: &HeadModes, b: f64| -> Vec<f64> {
        let jb = j(m, b);
        h.z.iter().map(|&z| ang * a * a * z * j(m + 1, z) * jb / (z * z - b * b)).collect()
    };
    let mut out = Vec::new();
    let mut betas = if m == 0 { vec![0.0] } else { vec![] };
    betas.extend(dzeros(m, if m == 0 { 3 } else { 4 }));
    let (depth, cone) = match spec.body {
        Body::TwoHeads { depth, .. } => (depth, None),
        Body::OpenCone { length, mouth } => (length, Some(mouth)),
    };
    for &b in &betas {
        let jb = j(m, b);
        let radial = if b == 0.0 { 0.5 * a * a } else { 0.5 * a * a * (1.0 - (m as f64 / b).powi(2)) * jb * jb };
        if let (Some(mouth), true) = (cone, b == 0.0) {
            // Plane waves in a cone, closed by the head, open at the narrow
            // end: tan(kL') = k x₂ (x₂: distance of the head from the apex).
            let len = depth + 0.6 * mouth;
            let x2 = if (a - mouth).abs() < 1e-4 { 1e6 } else { a * depth / (a - mouth) };
            let x1 = x2 - len;
            for q in 0..6 {
                let (mut lo, mut hi) = (q as f64 * PI + 1e-6, q as f64 * PI + 0.5 * PI - 1e-9);
                let f = |y: f64| y.tan() - y * x2 / len;
                if q == 0 && f(lo) > 0.0 {
                    continue;
                }
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if f(mid) < 0.0 { lo = mid } else { hi = mid }
                }
                let k = 0.5 * (lo + hi) / len;
                // p = sin(k(x − x₁))/x, scaled to 1 at the head.
                let at_head = (k * len).sin() / x2;
                let slope = PI * (a / x2).powi(2);
                let lam = slope * (0.5 * len - (2.0 * k * len).sin() / (4.0 * k)) / (at_head * at_head);
                let grad = k / x1 / at_head; // dp/dx at the mouth
                let w2 = (C * k).powi(2);
                out.push(AirMode { w2, gamma: RHO * C * C / lam, up: couple(up, 0.0), low: vec![], mouth: grad * slope * x1 * x1 });
            }
            continue;
        }
        for k in 0..4 {
            let kz = k as f64 * PI / depth;
            let w2 = C * C * ((b / a).powi(2) + kz * kz);
            let lam = ang * radial * depth * if k == 0 { 1.0 } else { 0.5 };
            let sign = if k % 2 == 0 { -1.0 } else { 1.0 };
            out.push(AirMode { w2, gamma: RHO * C * C / lam, up: couple(up, b), low: low.map_or(vec![], |l| couple(l, b).iter().map(|c| sign * c).collect()), mouth: 0.0 });
        }
    }
    out
}

/// How an unbaffled face radiates against a baffled one.
fn baffle(ka: f64) -> f64 {
    0.5 + 0.5 * ka * ka / (1.0 + ka * ka)
}

/// Listener's angle from the drum's axis, height and radius of the close
/// microphone, how much of the lower face reaches the listener.
const SIN_LISTENER: f64 = 0.87;
const MIC_Z: f64 = 0.16;
const MIC_R: f64 = 0.62;
const LOWER_FACE: f64 = 0.55;

/// Radiation damping against the baffled-plate estimate, axisymmetric modes
/// and the others: set by the decays measured on a real 12" repique, whose
/// rim is not a baffle.
const RIM_LEAK: [f64; 2] = [0.7, 0.42];

struct Radiation {
    alpha: f64,
    near: f64,
    far: f64,
}

/// Radiation of a mode with `m` nodal diameters, from its amplitudes on
/// both faces.
fn radiate(m: usize, w: f64, a: f64, depth: f64, zu: &[f64], uu: &[f64], zl: &[f64], ul: &[f64]) -> Radiation {
    let ka = w * a / C;
    let k = w / C;
    let vol = |z: &[f64], u: &[f64]| -> f64 { z.iter().zip(u).map(|(&z, &u)| u * TAU * a * a * j(1, z) / z).sum() };
    let alpha = RIM_LEAK[m.min(1)]
        * if m == 0 {
            // Outward volume velocities; monopole plus mutual radiation.
            let (ub, ur) = (-vol(zu, uu), vol(zl, ul));
            let s = if k * depth < 1e-6 { 1.0 } else { (k * depth).sin() / (k * depth) };
            0.5 * RHO * C * k * k / (4.0 * PI) / (1.0 + 0.25 * ka * ka) * (ub * ub + ur * ur + 2.0 * s * ub * ur).max(0.0)
        } else {
            let face = |z: &[f64], u: &[f64]| -> f64 { z.iter().zip(u).map(|(&z, &u)| u * u * PI * a * a * 0.5 * j(m + 1, z).powi(2) * air_load(m, z, ka.min(0.97 * z)).1).sum() };
            0.5 * RHO * C * baffle(ka) * (face(zu, uu) + face(zl, ul))
        };
    let x = ka * SIN_LISTENER;
    let jx = j(m, x);
    let face_far = |z: &[f64], u: &[f64]| -> f64 { z.iter().zip(u).map(|(&z, &u)| u * hankel(z, j(m + 1, z), x, jx)).sum() };
    let far = baffle(ka) * RHO * a * a * (-face_far(zu, uu) + LOWER_FACE * face_far(zl, ul));
    let near = zu
        .iter()
        .zip(uu)
        .map(|(&z, &u)| {
            let d = (z / a).powi(2) - k * k;
            let g = d.abs().max((1.2 / a).powi(2)).sqrt();
            -u * RHO * j(m, z * MIC_R) * if d > 0.0 { (-g * MIC_Z).exp() } else { 1.0 } / g
        })
        .sum::<f64>()
        + 0.25 * far;
    Radiation { alpha, near, far }
}

fn profile(m: usize, z: &[f64], u: &[f64]) -> [f32; RADII] {
    let mut p = [0.0f32; RADII];
    for (i, v) in p.iter_mut().enumerate() {
        let r = i as f64 / (RADII - 1) as f64;
        *v = z.iter().zip(u).map(|(&z, &u)| u * j(m, z * r)).sum::<f64>() as f32;
    }
    p
}

/// Every mode of the drum with up to `jmax` on the ideal-membrane scale,
/// for a given tension.
fn modes_at(spec: &DrumSpec, tension: f64, jmax: f64, mmax: usize) -> Vec<Mode> {
    let a = spec.radius;
    let mut out = Vec::new();
    let (lower, t_low, depth) = match spec.body {
        Body::TwoHeads { depth, lower, ratio } => (Some(lower), tension * ratio, depth),
        Body::OpenCone { length, .. } => (None, 0.0, length),
    };
    for m in 0..=mmax.min(MMAX - 2) {
        let count = zeros(m, 12).iter().filter(|z| **z < jmax).count();
        if count == 0 {
            break;
        }
        if m <= 4 {
            // Coupled through the air.
            let n = count.clamp(5, 8);
            let up = head_modes(m, n, a, spec.upper, tension, false);
            let low = lower.map(|l| head_modes(m, n, a, l, t_low, false));
            let air = air_modes(m, spec, &up, low.as_ref());
            let nh = n * if low.is_some() { 2 } else { 1 };
            let nz = air.iter().filter(|c| c.w2 > 0.0).count();
            let nn = nh + nz;
            let mut mass = Vec::with_capacity(nn);
            mass.extend_from_slice(&up.mass);
            if let Some(l) = &low {
                mass.extend_from_slice(&l.mass);
            }
            let mut s = vec![0.0; nn * nn];
            for i in 0..n {
                s[i * nn + i] = up.stiff[i];
                if let Some(l) = &low {
                    s[(n + i) * nn + n + i] = l.stiff[i];
                }
            }
            let mut zi = nh;
            let mut mouths = vec![0.0; nn];
            for c in &air {
                let mut v = vec![0.0; nn];
                v[..n].copy_from_slice(&c.up);
                if low.is_some() {
                    v[n..2 * n].copy_from_slice(&c.low);
                }
                if c.w2 > 0.0 {
                    v[zi] = -1.0;
                    mass.push(c.gamma / c.w2);
                    // Mouth volume velocity per unit Ż: from Euler, ρ v̇ = −∇p.
                    mouths[zi] = c.mouth * c.gamma / (RHO * c.w2);
                    zi += 1;
                }
                for i in 0..nn {
                    for k in 0..nn {
                        s[i * nn + k] += c.gamma * v[i] * v[k];
                    }
                }
            }
            let d: Vec<f64> = mass.iter().map(|m| 1.0 / m.sqrt()).collect();
            for i in 0..nn {
                for k in 0..nn {
                    s[i * nn + k] *= d[i] * d[k];
                }
            }
            let (w2, u) = jacobi(s, nn);
            for (q, &w2) in w2.iter().enumerate() {
                if w2 <= 0.0 {
                    continue;
                }
                let w = w2.sqrt();
                let col: Vec<f64> = (0..nn).map(|i| u[i * nn + q] * d[i]).collect();
                let uu = &col[..n];
                let ul: &[f64] = if low.is_some() { &col[n..2 * n] } else { &[] };
                let ku: f64 = uu.iter().zip(&up.stiff).map(|(u, k)| u * u * k).sum::<f64>() / w2;
                let mu: f64 = uu.iter().zip(&up.mass).map(|(u, k)| u * u * k).sum::<f64>();
                let (kl, ml) = low.as_ref().map_or((0.0, 0.0), |l| (ul.iter().zip(&l.stiff).map(|(u, k)| u * u * k).sum::<f64>() / w2, ul.iter().zip(&l.mass).map(|(u, k)| u * u * k).sum::<f64>()));
                let (eu, el) = (0.5 * (ku + mu), 0.5 * (kl + ml));
                let f = w / TAU;
                let ea = (1.0 - eu - el).max(0.0);
                // Modes living in the shell's air above the first few are not
                // worth a voice.
                if eu + el < 0.12 && f > 900.0 {
                    continue;
                }
                let zl: &[f64] = low.as_ref().map_or(&[], |l| &l.z);
                let rad = radiate(m, w, a, depth, &up.z, uu, zl, ul);
                let lu = spec.upper.loss;
                let ll = lower.map_or(lu, |l| l.loss);
                let alpha_air = ea * spec.air_loss;
                let mut alpha_out = rad.alpha;
                // Sound out of the open bottom: a monopole of its own.
                let um: f64 = (nh..nn).map(|i| col[i] * mouths[i]).sum();
                let (mut far, mut near) = (rad.far, rad.near);
                if low.is_none() && m == 0 {
                    let k = w / C;
                    alpha_out += 0.5 * RHO * C * k * k / (4.0 * PI) * um * um / (1.0 + (k * 0.12).powi(2));
                    // The mouth is a hand's breadth from the ground, which
                    // gives it back twice.
                    far += RHO / (4.0 * PI) * um * 2.2;
                    near += RHO / (4.0 * PI) * um * 1.4;
                }
                let kk = uu.iter().zip(&up.z).map(|(u, z)| u * u * z / a).sum::<f64>() / uu.iter().map(|u| u * u).sum::<f64>().max(1e-30);
                out.push(Mode {
                    f,
                    alpha: eu * lu.at(f) + el * ll.at(f) + alpha_air + alpha_out,
                    alpha_out,
                    alpha_air,
                    m,
                    k: kk,
                    tension: ku + kl,
                    struck: eu / (eu + el).max(1e-9),
                    upper: profile(m, &up.z, uu),
                    lower: if low.is_some() { profile(m, zl, ul) } else { [0.0; RADII] },
                    near,
                    far,
                });
            }
        } else {
            // Beyond four nodal diameters the air inside only slides about.
            let up = head_modes(m, count, a, spec.upper, tension, true);
            for i in 0..count {
                let w = (up.stiff[i] / up.mass[i]).sqrt();
                let f = w / TAU;
                let u = [1.0 / up.mass[i].sqrt()];
                let z = [up.z[i]];
                let rad = radiate(m, w, a, depth, &z, &u, &[], &[]);
                let l = spec.upper.loss;
                out.push(Mode { f, alpha: l.at(f) + rad.alpha, alpha_out: rad.alpha, alpha_air: 0.0, m, k: z[0] / a, tension: 1.0, struck: 1.0, upper: profile(m, &z, &u), lower: [0.0; RADII], near: rad.near, far: rad.far });
            }
        }
    }
    out.sort_by(|a, b| a.f.total_cmp(&b.f));
    out
}

/// Tighten the heads until the drum speaks at `spec.pitch`; returns the
/// tension (N/m) and the modes.
pub fn build(spec: &DrumSpec, jmax: f64) -> (f64, Vec<Mode>) {
    let a = spec.radius;
    let c0 = TAU * spec.pitch * a / 2.405;
    let mut t = spec.upper.sigma * c0 * c0 * 1.4;
    for _ in 0..8 {
        let p = if spec.head_alone {
            let h = head_modes(0, 1, a, spec.upper, t, true);
            (h.stiff[0] / h.mass[0]).sqrt() / TAU
        } else {
            modes_at(spec, t, 6.0, 0).iter().map(|m| m.f).fold(f64::MAX, f64::min)
        };
        let r = spec.pitch / p;
        if (r - 1.0).abs() < 1e-5 {
            break;
        }
        t *= r.powf(1.9).clamp(0.3, 3.0);
    }
    (t, modes_at(spec, t, jmax, MMAX))
}

/// The modes for a given tension (used by the checks).
pub fn build_at(spec: &DrumSpec, tension: f64, jmax: f64) -> Vec<Mode> {
    modes_at(spec, tension, jmax, MMAX)
}

/// Speed of a wave on the struck head.
pub fn wave_speed(spec: &DrumSpec, tension: f64) -> f64 {
    (tension / spec.upper.sigma).sqrt()
}
