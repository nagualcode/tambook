//! One drum and the person playing it.

use super::bank::{self, Bank, RUN};
use super::design::{Design, N, Part};
use super::rng::Rng;
use super::simd::Simd;
use super::snare::{self, Snare};
use super::strike::{Grain, Hand, Knock, Shapes, Stroke, Touch, touch};

/// Blows that can be on their way to one drum.
const QUEUE: usize = 24;

#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub stroke: Stroke,
    /// 0 … 1.
    pub velocity: f32,
    /// Samples from now.
    pub wait: u32,
}

/// How a drum is set up; changes retune it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Setup {
    /// Semitones from the pitch as built.
    pub tune: f32,
    /// Decay against the drum as built (1).
    pub ring: f32,
    /// Mallet, stick or hand hardness (1: as built).
    pub hard: f32,
    /// Microphone from over the head (0) to out in the street (1).
    pub air: f32,
    /// Snare tension, 0 … 1.
    pub wires: f32,
}

impl Default for Setup {
    fn default() -> Self {
        Self { tune: 0.0, ring: 1.0, hard: 1.0, air: 0.5, wires: 0.45 }
    }
}

/// What makes this one different from the next.
#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub cents: f32,
    pub ring: f32,
    pub hard: f32,
    pub reach: f32,
    pub strength: f32,
}

/// How far one resonator of this drum is from the design: no two heads are
/// pulled down alike, no two shells come off the bench the same.
#[derive(Clone, Copy)]
struct Own {
    f: f32,
    gain: f32,
    late: f32,
}

impl Own {
    fn draw(part: Part, m: usize, rng: &mut Rng) -> Self {
        let (df, dg, dp) = match part {
            Part::Low if m == 0 => (0.003, 0.0, 0.12),
            Part::Low => (0.007, 0.45, 0.6),
            // Drawn, not solved: every drum draws again.
            Part::High | Part::Under => (0.050, 0.50, 3.0),
            Part::Shell => (0.030, 0.35, 3.0),
        };
        Self { f: 1.0 + df * rng.gauss().clamp(-2.5, 2.5), gain: (1.0 + dg * rng.gauss()).clamp(0.2, 1.9), late: dp * rng.gauss() }
    }
}

pub struct Drum {
    pub d: &'static Design,
    own: [Own; N],
    fs: f64,
    simd: Simd,
    bank: Bank,
    hands: [Hand; 2],
    /// φ under each hand, and φ·dt² with the shell's share.
    phi: Shapes,
    push: Shapes,
    /// Σ c·b of each push.
    direct: [f32; 2],
    hoop: [f32; N],
    hoop_direct: f32,
    knock: Knock,
    gritty: [f32; N],
    gritty_direct: f32,
    grain: Grain,
    queue: [Blow; QUEUE],
    queued: usize,
    next_hand: usize,
    /// A hand on the head: damping per sample, and for how long.
    damp: f32,
    damp_left: u32,
    /// Extra damping from outside (the leader's fist).
    pub choke: f32,
    snare: Option<Box<Snare>>,
    rng: Rng,
    who: Person,
    setup: Setup,
    out_scale: f32,
    pub level: f32,
    /// Below this a voice cannot be heard and goes to sleep.
    pub floor: f32,
    quiet_for: u32,
    /// Energy in the head at its loudest since last asked, for the picture.
    pub swing: f32,
}

/// Full scale: pascals at one metre.
const PASCAL: f64 = 1.0 / 14.0;

impl Drum {
    pub fn new(d: &'static Design, fs: f64, who: Person, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let has_snare = d.voices.iter().any(|v| v.part == Part::Under);
        let mut own = [Own { f: 1.0, gain: 1.0, late: 0.0 }; N];
        for (o, v) in own.iter_mut().zip(&d.voices) {
            *o = Own::draw(v.part, v.m, &mut rng);
        }
        let mut s = Self {
            d,
            own,
            fs,
            simd: Simd::detect(),
            bank: Bank::new(),
            hands: [Hand::away(), Hand::away()],
            phi: [[0.0; N]; 2],
            push: [[0.0; N]; 2],
            direct: [0.0; 2],
            hoop: [0.0; N],
            hoop_direct: 0.0,
            knock: Knock::none(),
            gritty: [0.0; N],
            gritty_direct: 0.0,
            grain: Grain::none(),
            queue: [Blow { stroke: Stroke::Open, velocity: 0.0, wait: 0 }; QUEUE],
            queued: 0,
            next_hand: 0,
            damp: 0.0,
            damp_left: 0,
            choke: 0.0,
            snare: has_snare.then(|| Box::new(Snare::new(d, fs, 0.45, &mut rng))),
            rng,
            who,
            setup: Setup::default(),
            out_scale: (PASCAL * fs * fs) as f32,
            level: 0.0,
            floor: 3.0e-7,
            quiet_for: 0,
            swing: 0.0,
        };
        s.bank.used = d.voices.len().div_ceil(bank::LANES);
        for (i, v) in d.voices.iter().enumerate() {
            s.gritty[i] = (v.grain / (fs * fs)) as f32;
            if v.part == Part::Shell {
                // The hoop feeds every shell mode, the high ones less.
                s.hoop[i] = (0.55 / (fs * fs) * (v.f / 1500.0).powf(-0.15)) as f32;
            }
        }
        s.retune(Setup::default());
        s
    }

    pub fn setup(&self) -> Setup {
        self.setup
    }

    /// Tighten, slacken, move the microphone. Cheap enough for the audio
    /// thread, not for every sample.
    pub fn retune(&mut self, set: Setup) {
        let new_wires = set.wires != self.setup.wires;
        self.setup = set;
        let semis = f64::from(set.tune) + f64::from(self.who.cents) * 0.01;
        let pull = 2f64.powf(semis / 6.0);
        let ring = f64::from(set.ring * self.who.ring).max(0.05);
        let air = f64::from(set.air);
        for (i, (v, own)) in self.d.voices.iter().zip(&self.own).enumerate() {
            // ω² = tension part · pull + air part; the shell stays put.
            let held = 1.0 - v.tension;
            let r = (v.tension * pull + held).max(0.05);
            let f = v.f * f64::from(own.f) * r.sqrt();
            // Losses in the material shorten and lengthen with Ring; the
            // sound that leaves is not negotiable, but a taut strap is.
            let alpha = v.alpha / ring;
            if self.bank.tune(i, f, alpha, v.tension * pull / r, self.fs) {
                let g = v.near * (1.0 - air) + v.far * air;
                let g = g * f64::from(self.out_scale * own.gain);
                let (sin, cos) = (v.late + f64::from(own.late)).sin_cos();
                self.bank.c[i] = (g * cos) as f32;
                self.bank.d[i] = (g * sin * std::f64::consts::TAU * f / self.fs) as f32;
                self.bank.hand[i] = v.struck as f32;
            }
        }
        self.hoop_direct = bank::direct(&self.bank, &self.hoop);
        self.gritty_direct = bank::direct(&self.bank, &self.gritty);
        if new_wires && self.snare.is_some() {
            let mut r = Rng::new(0x5EED ^ (self.who.cents * 1000.0) as i64 as u64);
            if let Some(s) = self.snare.as_deref_mut() {
                *s = Snare::new(self.d, self.fs, f64::from(set.wires), &mut r);
            }
        }
        if let Some(s) = self.snare.as_deref_mut() {
            s.hear(&self.bank);
        }
        for h in 0..2 {
            self.direct[h] = bank::direct(&self.bank, &self.push[h]);
        }
        bank::set_tension(self.simd, &mut self.bank, 1.0);
    }

    pub fn hit(&mut self, b: Blow) {
        if self.queued < QUEUE {
            self.queue[self.queued] = b;
            self.queued += 1;
        }
    }

    pub fn is_idle(&self) -> bool {
        self.bank.awake == 0 && self.queued == 0 && !self.hands[0].busy && !self.hands[1].busy && self.knock.left == 0 && self.grain.left == 0
    }

    /// What keeps it from being idle (analysis).
    pub fn why(&self) -> String {
        format!("awake {} queued {} hands {} {} knock {} grain {}", self.bank.awake, self.queued, self.hands[0].busy, self.hands[1].busy, self.knock.left, self.grain.left)
    }

    pub fn silence(&mut self) {
        self.bank.clear();
        self.queued = 0;
        self.hands = [Hand::away(), Hand::away()];
        self.knock = Knock::none();
        self.grain = Grain::none();
        self.damp = 0.0;
        self.level = 0.0;
        self.swing = 0.0;
        if let Some(s) = self.snare.as_deref_mut() {
            s.settle();
        }
    }

    fn land(&mut self, b: Blow) {
        let t: Touch = touch(self.d.kind, b.stroke);
        let v = f64::from(b.velocity.clamp(0.0, 1.0));
        // From a brush of the stick to the full swing of the arm.
        let speed = t.speed * (0.045 + 0.955 * v.powf(1.65)) * f64::from(self.who.strength) * (1.0 + 0.05 * f64::from(self.rng.gauss()));
        let hard = f64::from(self.setup.hard * self.who.hard);
        let h = if self.hands[self.next_hand].busy { 1 - self.next_hand } else { self.next_hand };
        self.next_hand = 1 - h;
        let side = if h == 0 { 1.0 } else { -1.0 };
        let r = (t.at + t.wander * f64::from(self.rng.gauss()) * f64::from(self.who.reach)).abs().clamp(0.0, 0.97);
        // Right and left land a hand apart.
        let th = side * 0.45 + 0.30 * f64::from(self.rng.gauss());
        self.bank.wake();
        let dt2 = 1.0 / (self.fs * self.fs);

        self.damp = (2.0 * t.hand / self.fs) as f32;
        self.damp_left = if t.stay > 0.0 { (t.stay * self.fs) as u32 } else { u32::MAX };

        if t.hoop > 0.0 {
            let len = (self.fs * (0.00016 + 0.00012 / hard.max(0.2))) as u32;
            self.knock = Knock { left: len, len, force: (t.hoop * speed * t.mass.max(0.006) / 0.0002 * hard.sqrt()) as f32 };
        }
        if t.grain > 0.0 {
            // Harder blows crack more, and sooner.
            let share = t.grain * (0.06 + 0.94 * v.powf(1.2)) * hard.sqrt();
            let seed = (self.rng.uniform() * f64::from(u32::MAX)) as u32;
            self.grain = Grain::new(share * t.mass * speed, t.grain_time * hard.powf(-0.35) * (1.35 - 0.35 * v), t.grain_top * hard.powf(0.3), self.fs, seed);
        }
        if b.stroke == Stroke::Rim {
            return;
        }
        // Hard mallets are also smaller where they touch.
        let patch = t.patch * hard.powf(-0.25);
        let (mut give, mut known) = (0.0, 0.0);
        for (i, v) in self.d.voices.iter().enumerate() {
            let p = if self.bank.kt[i] + self.bank.ka[i] == 0.0 { 0.0 } else { self.d.shape(v, r, th, patch, t.line) };
            self.phi[h][i] = p as f32;
            let shell = if v.part == Part::Shell { t.shell * f64::from(self.hoop[i]) } else { 0.0 };
            self.push[h][i] = (p * dt2 + shell) as f32;
            give += p * p * dt2;
            known += p * p / (std::f64::consts::TAU * v.f).powi(2);
        }
        let sag = (self.d.sag(r, patch, t.line) - known).max(0.0);
        self.direct[h] = bank::direct(&self.bank, &self.push[h]);
        let here: f32 = self.phi[h].iter().zip(&self.bank.q).map(|(p, q)| p * q).sum();
        self.hands[h].arrive(&t, speed, hard, give, sag, here, self.fs);
    }

    /// Add `out.len()` (≤ [`RUN`]) samples of this drum to `out`. `pull`: time
    /// to look at how tight the head is; asking on a fixed grid keeps the
    /// sound the same whatever pieces it is computed in.
    pub fn play(&mut self, out: &mut [f32], pull: bool) {
        let n = out.len();
        debug_assert!(n <= RUN);
        if self.is_idle() {
            self.level = 0.0;
            return;
        }
        // Head tension this block: the energy in the skin pulls it tighter.
        if pull && self.bank.awake > 0 {
            let e = f64::from(bank::stretch(self.simd, &self.bank)) * self.fs * self.fs;
            let pull = 2.0 * f64::from(self.setup.tune) / 12.0;
            let bend = self.d.bend * 0.5 / 4f64.powf(pull);
            let tight = 1.0 + (bend * e).min(0.6);
            bank::set_tension(self.simd, &mut self.bank, tight as f32);
            self.swing = self.swing.max(e as f32);
        }
        let mut buf = [0.0f32; RUN];
        let mut done = 0;
        while done < n {
            // Anything landing now?
            let mut next = n - done;
            let mut i = 0;
            while i < self.queued {
                let w = self.queue[i].wait as usize;
                if w == 0 {
                    let b = self.queue[i];
                    self.queued -= 1;
                    self.queue[i] = self.queue[self.queued];
                    self.land(b);
                    // `queue[i]` now holds another blow: look again.
                    continue;
                }
                next = next.min(w);
                i += 1;
            }
            for b in &mut self.queue[..self.queued] {
                b.wait -= next as u32;
            }
            let damp = (if self.damp_left > 0 { self.damp } else { 0.0 }) + self.choke;
            if self.damp_left != u32::MAX {
                self.damp_left = self.damp_left.saturating_sub(next as u32);
            }
            let part = &mut buf[done..done + next];
            let touching = self.hands[0].busy || self.hands[1].busy || self.knock.left > 0 || self.grain.left > 0;
            if self.snare.is_some() && (touching || self.bank.awake > 0) {
                self.by_sample(damp, part);
            } else if touching {
                self.touched(damp, part);
            } else if self.bank.awake > 0 {
                bank::ring(self.simd, &mut self.bank, damp, part);
            }
            done += next;
        }
        let mut peak = 0.0f32;
        for (o, x) in out.iter_mut().zip(&buf) {
            *o += x;
            peak = peak.max(x.abs());
        }
        self.level = self.level.max(peak);
        if !self.hands[0].busy && !self.hands[1].busy && self.knock.left == 0 && self.grain.left == 0 {
            if self.snare.is_some() {
                // The wires keep the head from ever being quite still: go by
                // what can be heard.
                if peak < self.floor * 30.0 {
                    self.quiet_for += n as u32;
                    if f64::from(self.quiet_for) > 0.08 * self.fs {
                        self.bank.clear();
                        if let Some(s) = self.snare.as_deref_mut() {
                            s.settle();
                        }
                    }
                } else {
                    self.quiet_for = 0;
                }
            } else {
                bank::doze(&mut self.bank, self.floor);
            }
        }
    }

    /// Something is on the head. Forces are applied to the voices at the
    /// start of the next sample, together with it; the sound of them is
    /// added at once. Nothing new lands in here: one hand stays one hand.
    fn touched(&mut self, damp: f32, out: &mut [f32]) {
        let patience = (0.0012 * self.fs) as u32;
        let Self { bank, hands, phi, push, hoop, gritty, knock, grain, direct, hoop_direct, gritty_direct, simd, .. } = self;
        let loss = bank::losses(bank, damp);
        let both = hands[0].busy && hands[1].busy;
        let knocked = knock.left > 0;
        // Whoever is alone goes first.
        let order = if hands[0].busy { [0, 1] } else { [1, 0] };
        let phi = order.map(|h| &phi[h]);
        let mut p = bank::Pushes { shape: [&push[order[0]], &push[order[1]], hoop, gritty], force: [0.0; 4] };
        for o in out {
            let [u0, u1, mut s] = bank::pushed_step(*simd, bank, &loss, phi, &p, both, knocked);
            for ((h, u), f) in order.into_iter().zip([u0, u1]).zip(&mut p.force) {
                *f = if hands[h].busy { hands[h].meet(u, patience) } else { 0.0 };
                s += *f * direct[h];
            }
            p.force[2] = knock.tick();
            p.force[3] = grain.tick();
            s += p.force[2] * *hoop_direct + p.force[3] * *gritty_direct;
            *o += s;
        }
        for (shape, force) in p.shape.into_iter().zip(p.force) {
            if force != 0.0 {
                bank::push(*simd, bank, shape, force);
            }
        }
    }

    /// The same with wires underneath, who have to be asked after each push.
    fn by_sample(&mut self, damp: f32, out: &mut [f32]) {
        let patience = (0.0012 * self.fs) as u32;
        for o in out {
            let mut s;
            if self.hands[0].busy || self.hands[1].busy {
                let [u0, u1, free] = bank::free_step(self.simd, &mut self.bank, damp, &self.phi);
                s = free;
                for (h, u) in [u0, u1].into_iter().enumerate() {
                    if self.hands[h].busy {
                        let f = self.hands[h].meet(u, patience);
                        if f > 0.0 {
                            bank::push(self.simd, &mut self.bank, &self.push[h], f);
                            s += f * self.direct[h];
                        }
                    }
                }
            } else {
                s = bank::step(self.simd, &mut self.bank, damp);
            }
            if self.knock.left > 0 {
                let f = self.knock.tick();
                bank::push(self.simd, &mut self.bank, &self.hoop, f);
                s += f * self.hoop_direct;
            }
            if self.grain.left > 0 {
                let f = self.grain.tick();
                bank::push(self.simd, &mut self.bank, &self.gritty, f);
                s += f * self.gritty_direct;
            }
            if let Some(w) = self.snare.as_deref_mut() {
                s += snare::rattle(self.simd, w, &mut self.bank);
            }
            *o += s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::design::{Kind, designs};
    use super::*;

    const ANYONE: Person = Person { cents: 0.0, ring: 1.0, hard: 1.0, reach: 0.0, strength: 1.0 };

    /// Contact force under one blow, N, every sample (analysis).
    fn force(kind: Kind, stroke: Stroke, velocity: f32, ms: f64) -> (Vec<f32>, f64) {
        let fs = 48_000.0;
        let mut d = Drum::new(&designs()[kind as usize], fs, ANYONE, 1);
        d.hit(Blow { stroke, velocity, wait: 0 });
        let mut out = Vec::new();
        d.land(d.queue[0]);
        d.queued = 0;
        for _ in 0..(ms * 0.001 * fs) as usize {
            let [u, w, _] = bank::free_step(d.simd, &mut d.bank, 0.0, &d.phi);
            let mut f = 0.0;
            for (h, u) in [u, w].into_iter().enumerate() {
                if d.hands[h].busy {
                    f = d.hands[h].meet(u, 60);
                    bank::push(d.simd, &mut d.bank, &d.push[h], f);
                }
            }
            out.push(f);
        }
        (out, fs)
    }

    #[test]
    #[ignore = "prints contact forces"]
    fn force_trace() {
        for (k, s, v) in [(Kind::Repique, Stroke::Open, 0.8), (Kind::Caixa, Stroke::Open, 0.8), (Kind::Dobra, Stroke::Open, 0.8), (Kind::FundoII, Stroke::Open, 0.8), (Kind::Timbau, Stroke::Open, 0.8), (Kind::Timbau, Stroke::Slap, 0.8), (Kind::Timbau, Stroke::Bass, 0.8)] {
            let (f, fs) = force(k, s, v, 40.0);
            let peak = f.iter().fold(0.0f32, |m, x| m.max(*x));
            let on: f64 = f.iter().filter(|x| **x > 0.02 * peak).count() as f64 / fs * 1e3;
            let imp: f32 = f.iter().sum::<f32>() / fs as f32;
            let every = (f.iter().rposition(|x| *x > 0.02 * peak).unwrap_or(1) / 24).max(1);
            println!("{k:?} {s:?} v{v}: peak {peak:.0} N, {on:.2} ms, impulse {imp:.4} N·s | {}", f.iter().step_by(every).take(26).map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" "));
        }
    }
}
