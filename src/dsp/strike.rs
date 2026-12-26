//! What touches the head: a cloth mallet, a wooden stick, a whippy plastic
//! rod, four fingers, a palm. Each is a mass that arrives with a speed and
//! pushes through a spring that hardens as it is squeezed,
//!
//! `F = K δ^β (1 + λ δ̇)`   (Hunt and Crossley, 1975)
//!
//! while the head gives way underneath. Nothing here says how long a blow
//! lasts or how bright it is: that comes out of the two of them meeting,
//! which is why a hard blow is brighter and a slack head is rounder.

use super::design::{Design, Kind};
use super::quick;
use super::simd::Lanes;
use super::solid::Solid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Stroke {
    /// The plain blow: mallet, stick, rods or the open hand (aberto).
    Open = 0,
    /// Hard, catching the rim as well (forte, aro cheio).
    Accent = 1,
    /// On a head the other hand is resting on (abafado).
    Muted = 2,
    /// Shell or hoop only (aro, casco).
    Rim = 3,
    /// Stick pressed into the head until it buzzes (rebote).
    Buzz = 4,
    /// Fingertips near the rim (agudo, tapa).
    Slap = 5,
    /// Palm in the middle (baixo).
    Bass = 6,
}

/// A way of hitting.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// Effective mass, kg; K in N/m^β; β; λ in s/m.
    pub mass: f64,
    pub k: f64,
    pub beta: f64,
    pub lambda: f64,
    /// Contact patch radius and length along the radius, m.
    pub patch: f64,
    pub line: f64,
    /// Where on the head (0 centre, 1 rim) and how far it wanders.
    pub at: f64,
    pub wander: f64,
    /// Speed at full velocity, m/s.
    pub speed: f64,
    /// Force kept up after landing, N, and for how long, s.
    pub press: f64,
    pub dwell: f64,
    /// Damping by a hand on the head, 1/s, and how long it stays, s
    /// (0: until the next blow).
    pub hand: f64,
    pub stay: f64,
    /// The grain of what lands: weave, skin, four fingers that are not one.
    /// Many small contacts as the patch grows, felt only by the high modes:
    /// their share of the momentum, how long they go on, s, and where the
    /// hiss of them rolls off, Hz.
    pub grain: f64,
    pub grain_time: f64,
    pub grain_top: f64,
    /// Push on the shell: through the head's edge, and by hitting the hoop.
    pub shell: f64,
    pub hoop: f64,
}

const MALLET: Touch =
    Touch { mass: 0.075, k: 2.1e6, beta: 1.8, lambda: 0.35, patch: 0.020, line: 0.0, at: 0.20, wander: 0.08, speed: 6.5, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.0034, grain_time: 0.0040, grain_top: 2400.0, shell: 0.010, hoop: 0.0 };
const STICK: Touch =
    Touch { mass: 0.020, k: 6.0e8, beta: 1.8, lambda: 0.15, patch: 0.0045, line: 0.012, at: 0.30, wander: 0.10, speed: 9.0, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.004, grain_time: 0.0012, grain_top: 9000.0, shell: 0.02, hoop: 0.0 };
const ROD: Touch =
    Touch { mass: 0.0042, k: 2.0e9, beta: 1.8, lambda: 0.10, patch: 0.0025, line: 0.016, at: 0.38, wander: 0.12, speed: 17.0, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.010, grain_time: 0.0014, grain_top: 8000.0, shell: 0.05, hoop: 0.10 };
/// Four fingers laid flat over the edge, ten centimetres of them.
const FINGERS: Touch =
    Touch { mass: 0.0215, k: 2.7e6, beta: 1.6, lambda: 0.55, patch: 0.0155, line: 0.100, at: 0.89, wander: 0.04, speed: 5.8, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.0050, grain_time: 0.0030, grain_top: 3500.0, shell: 0.01, hoop: 0.0 };

/// A wooden stick on iron, a steel rod on steel, wood on wood.
const ON_IRON: Touch = Touch { mass: 0.016, k: 1.1e8, beta: 1.5, lambda: 0.12, patch: 0.0, line: 0.0, at: 0.86, wander: 0.05, speed: 5.0, press: 0.0, dwell: 0.0, hand: 0.0, stay: 0.0, grain: 0.0, grain_time: 0.001, grain_top: 9000.0, shell: 0.0, hoop: 0.0 };

/// How `stroke` is played on this.
pub fn touch(d: &Design, stroke: Stroke) -> Touch {
    let base = match d.solid {
        None => return on_head(d.kind, stroke),
        Some(Solid::LowBell) => ON_IRON,
        Some(Solid::HighBell) => Touch { k: 1.3e8, ..ON_IRON },
        Some(Solid::Triangle) => Touch { mass: 0.010, k: 1.4e9, lambda: 0.05, at: 0.5, wander: 0.35, speed: 3.2, ..ON_IRON },
        Some(Solid::Block) => Touch { mass: 0.013, k: 5.5e7, lambda: 0.20, at: 0.45, wander: 0.12, speed: 6.0, ..ON_IRON },
    };
    match stroke {
        Stroke::Accent => Touch { speed: base.speed * 1.25, k: base.k * 1.4, ..base },
        // Fingers closed round it.
        Stroke::Muted => Touch { hand: 60.0, ..base },
        _ => base,
    }
}

/// How instrument `kind` plays `stroke`.
fn on_head(kind: Kind, stroke: Stroke) -> Touch {
    use Kind::*;
    use Stroke::*;
    let base = match kind {
        FundoII => Touch { mass: 0.105, patch: 0.026, speed: 6.0, ..MALLET },
        FundoI => Touch { mass: 0.095, patch: 0.025, speed: 6.2, ..MALLET },
        Dobra => Touch { mass: 0.062, k: 3.7e6, patch: 0.018, at: 0.25, speed: 6.8, grain: 0.0060, grain_top: 3000.0, ..MALLET },
        Virado => Touch { mass: 0.055, k: 4.6e6, patch: 0.016, at: 0.27, speed: 7.0, grain: 0.0062, grain_top: 3200.0, ..MALLET },
        Repique => ROD,
        Bacurinha => Touch { mass: 0.0040, line: 0.014, at: 0.34, ..ROD },
        Caixa => STICK,
        Timbau => FINGERS,
        Agogo | Bloco => unreachable!("no head"),
    };
    match (kind, stroke) {
        (Timbau, Slap) => Touch { mass: 0.017, k: 4.0e7, beta: 1.6, lambda: 0.25, patch: 0.014, line: 0.009, at: 0.88, wander: 0.04, speed: 10.5, hand: 42.0, stay: 0.05, shell: 0.03, hoop: 0.05, grain: 0.0115, grain_top: 7000.0, ..base },
        (Timbau, Bass) => Touch { mass: 0.26, k: 4.2e5, beta: 1.6, lambda: 0.6, patch: 0.045, line: 0.05, at: 0.16, wander: 0.05, speed: 3.2, grain: 0.0013, grain_time: 0.0035, grain_top: 4000.0, ..base },
        (Timbau, Accent) => Touch { speed: 7.2, k: 4.4e6, line: 0.080, hoop: 0.05, ..base },
        (Timbau, Muted) => Touch { mass: 0.016, speed: 4.1, hand: 70.0, stay: 0.12, ..base },
        (_, Open) => base,
        (Repique | Bacurinha, Accent) => Touch { at: 0.53, line: 0.034, wander: 0.08, speed: base.speed * 1.10, hoop: 0.8, shell: 0.12, ..base },
        (Caixa, Accent) => Touch { at: 0.42, line: 0.035, speed: 10.5, hoop: 0.8, shell: 0.06, ..base },
        (_, Accent) => Touch { k: base.k * 1.8, speed: base.speed * 1.12, at: base.at + 0.08, shell: 0.03, hoop: 0.10, ..base },
        (FundoII | FundoI, Muted) => Touch { hand: 34.0, ..base },
        (Dobra | Virado, Muted) => Touch { hand: 48.0, ..base },
        (_, Muted) => Touch { hand: 75.0, ..base },
        (_, Rim) => Touch {
            hoop: if kind == Caixa {
                1.0
            } else if matches!(kind, Repique | Bacurinha) {
                0.85
            } else {
                0.70
            },
            speed: base.speed.min(8.0),
            mass: 0.02,
            at: 1.0,
            grain: 0.012,
            grain_time: 0.0016,
            grain_top: 9000.0,
            ..base
        },
        (Caixa, Buzz) => Touch { mass: 0.022, speed: 5.5, press: 6.5, dwell: 0.115, at: 0.34, ..base },
        (Repique | Bacurinha, Buzz) => Touch { speed: 9.0, press: 1.4, dwell: 0.09, ..base },
        (_, Buzz) => Touch { speed: base.speed * 0.6, press: 9.0, dwell: 0.14, ..base },
        (_, Slap | Bass) => base,
    }
}

/// Time constants, s, over which the head beyond the voices gives way. A
/// membrane pushed at a point sinks as the logarithm of time while the wave
/// spreads from the edge of the mallet to the rim: three steps on that
/// staircase.
const SPREADING: [f64; 3] = [3.0e-5, 1.4e-4, 6.5e-4];

/// One hand and what it holds, while it is near the head.
#[derive(Clone)]
pub struct Hand {
    pub busy: bool,
    /// What the head yields at once, per newton.
    pub give: f32,
    /// The staircase: state, share kept per sample, share gained per newton.
    sink: [f32; 3],
    keep: [f32; 3],
    gain: [f32; 3],
    k: f32,
    beta: f32,
    lambda: f32,
    /// Position and speed towards the head, per sample.
    y: f32,
    vy: f32,
    /// dt²/m.
    ease: f32,
    /// How far it is squeezed, and by how much more than the sample before.
    squeeze: f32,
    rise: f32,
    pull: f32,
    lift: f32,
    press_for: i32,
    apart: u32,
    age: u32,
    touched: bool,
}

impl Hand {
    pub const fn away() -> Self {
        Self { busy: false, give: 0.0, sink: [0.0; 3], keep: [0.0; 3], gain: [0.0; 3], k: 0.0, beta: 2.0, lambda: 0.0, y: 0.0, vy: 0.0, ease: 0.0, squeeze: 0.0, rise: 0.0, pull: 0.0, lift: 0.0, press_for: 0, apart: 0, age: 0, touched: false }
    }

    /// Bring it down: `speed` in m/s, `hard` scales the stiffness, `give` is
    /// Σφ²·dt², `sag` the static give the voices leave out, `here` where
    /// the head is now.
    pub fn arrive(&mut self, t: &Touch, speed: f64, hard: f64, give: f64, sag: f64, here: f32, fs: f64) {
        let dt = 1.0 / fs;
        self.busy = true;
        self.ease = (dt * dt / t.mass) as f32;
        let mut now = give + dt * dt / t.mass;
        self.sink = [0.0; 3];
        for (i, tau) in SPREADING.iter().enumerate() {
            let x = dt / tau;
            self.keep[i] = (1.0 / (1.0 + x)) as f32;
            let g = sag / 3.0 * x / (1.0 + x);
            self.gain[i] = g as f32;
            now += g;
        }
        self.give = now as f32;
        self.k = (t.k * hard) as f32;
        self.beta = t.beta as f32;
        self.lambda = (t.lambda * fs) as f32;
        self.y = here;
        self.vy = (speed * dt) as f32;
        self.squeeze = 0.0;
        self.rise = 0.0;
        self.pull = (t.press * dt * dt / t.mass) as f32;
        // A soft stroke is a slow one all the way: the arm that brings the
        // mallet down gently does not snatch it back.
        self.lift = (480.0 * (speed / t.speed).clamp(0.02, 1.2) * dt * dt) as f32;
        self.press_for = (t.dwell * fs) as i32;
        self.apart = 0;
        self.age = 0;
        self.touched = false;
    }

    /// What it still carries, in newtons held for a sample (analysis).
    #[cfg(test)]
    pub fn momentum(&self) -> f32 {
        self.vy / self.ease
    }

    /// The force on the head this sample, given where the head would be
    /// without it.
    #[inline(always)]
    pub fn meet<L: Lanes>(&mut self, head: f32, patience: u32) -> f32 {
        self.age += 1;
        if self.press_for > 0 {
            self.press_for -= 1;
            self.vy += self.pull;
        } else if self.touched {
            // Done: the player takes it away.
            self.vy -= self.lift;
        }
        self.y += self.vy;
        let mut head = head;
        for (x, k) in self.sink.iter_mut().zip(&self.keep) {
            *x *= k;
            head += *x;
        }
        let gap = self.y - head;
        let mut force = 0.0;
        if gap > 0.0 {
            // δ + B·K δ^β (1 + λ (δ − δ₀)) = gap, by Newton from where it was
            // going. The number of right digits doubles with every turn, so
            // the last one need not be checked.
            let was = self.squeeze;
            let mut d = if was > 0.0 { (was + self.rise).clamp(0.1 * was, gap.max(0.1 * was)) } else { gap };
            for _ in 0..12 {
                let p = if d > 0.0 { quick::power::<L>(d, self.beta - 1.0) } else { 0.0 };
                let visc = 1.0 + self.lambda * (d - was);
                let (f, df) = if visc > 0.0 { (self.k * p * d * visc, self.k * p * (self.beta * visc + self.lambda * d)) } else { (0.0, 0.0) };
                let step = (d + self.give * f - gap) / (1.0 + self.give * df);
                d = (d - step).max(0.0);
                if step.abs() < 1e-9 + 2e-3 * d {
                    break;
                }
            }
            force = ((gap - d) / self.give).max(0.0);
            self.rise = d - was;
            self.squeeze = d;
            self.touched = true;
            self.apart = 0;
            self.vy -= self.ease * force;
            self.y -= self.ease * force;
            for (x, g) in self.sink.iter_mut().zip(&self.gain) {
                *x += g * force;
            }
        } else {
            self.squeeze = 0.0;
            self.rise = 0.0;
            self.apart += 1;
            if self.touched && self.press_for <= 0 && self.apart > patience {
                self.busy = false;
            }
        }
        if self.age > patience * 400 {
            self.busy = false;
        }
        force
    }
}

/// A short knock on the hoop.
#[derive(Clone, Copy)]
pub struct Knock {
    pub left: u32,
    pub len: u32,
    pub force: f32,
}

impl Knock {
    pub const fn none() -> Self {
        Self { left: 0, len: 1, force: 0.0 }
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        self.left -= 1;
        let x = (self.len - self.left) as f32 / (self.len + 1) as f32;
        self.force * (std::f32::consts::PI * x).sin()
    }
}

/// The small contacts under a mallet or a hand: a short hiss of force.
#[derive(Clone, Copy)]
pub struct Grain {
    pub left: u32,
    len: f32,
    amp: f32,
    low: f32,
    keep: f32,
    seed: u32,
}

impl Grain {
    pub const fn none() -> Self {
        Self { left: 0, len: 1.0, amp: 0.0, low: 0.0, keep: 0.0, seed: 1 }
    }

    /// `impulse` in N·s, spread over `secs`; `top` is where it rolls off, Hz.
    pub fn new(impulse: f64, secs: f64, top: f64, fs: f64, seed: u32) -> Self {
        let n = (secs * fs).max(8.0);
        // White force with the spectrum level a single blow of that impulse
        // would have; the envelope (1 − t)² lasts n/5 samples in energy.
        Self { left: n as u32, len: n as f32, amp: (impulse * fs * (15.0 / n).sqrt()) as f32, low: 0.0, keep: (-std::f64::consts::TAU * top / fs).exp() as f32, seed: seed | 1 }
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        let t = self.left as f32 / self.len;
        self.left -= 1;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let x = self.seed as f32 / 2_147_483_648.0 - 1.0;
        self.low = x + self.keep * (self.low - x);
        self.amp * t * t * self.low
    }
}
