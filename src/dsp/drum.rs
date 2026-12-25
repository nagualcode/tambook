//! One drum and the person playing it.

use super::bank::{self, Block, EIGHTS, RUN, Rough, Sums, Under, WIDE, eights};
use super::design::{Design, N, Part, Spot};
use super::rng::Rng;
use super::simd::{Lanes, Simd};
use super::snare::{self, Alive, Alone, Forces, Snare, TOGETHER, WIRES};
use super::strike::{Grain, Hand, Knock, Stroke, Touch, touch};
use crate::dispatch;
use std::f64::consts::TAU;
use std::sync::Arc;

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
            Part::Solid => (0.006, 0.20, 0.8),
        };
        Self { f: 1.0 + df * rng.gauss().clamp(-2.5, 2.5), gain: (1.0 + dg * rng.gauss()).clamp(0.2, 1.9), late: dp * rng.gauss() }
    }
}

pub struct Drum {
    pub d: &'static Design,
    own: Box<[Own]>,
    fs: f64,
    simd: Simd,
    blocks: Box<[Block]>,
    /// The first block that rings by itself: the wires see to those before.
    first: usize,
    /// Groups of voices still worth computing from there on, and whether
    /// those before are.
    awake: usize,
    held: bool,
    hands: [Hand; 2],
    under: Box<[Under]>,
    /// Σ (c + d)·b of the push of each hand, of the hoop, of the grain.
    direct: [f32; 4],
    rough: Arc<[Rough]>,
    knock: Knock,
    grain: Grain,
    queue: [Blow; QUEUE],
    queued: usize,
    next_hand: usize,
    /// A hand on the head: damping per sample, and for how long.
    damp: f32,
    damp_left: u32,
    /// Extra damping from outside (the leader's fist).
    pub choke: f32,
    /// How the dice lay when the wires were put on.
    lie: Rng,
    snare: Option<Box<Snare>>,
    rng: Rng,
    who: Person,
    setup: Setup,
    out_scale: f32,
    /// Treble lost between here and the microphones: what a one-pole
    /// low-pass keeps of its last sample, and what the one that everybody
    /// goes through does.
    dull: [f32; 2],
    /// Below this a voice cannot be heard and goes to sleep.
    pub floor: f32,
    quiet_for: u32,
    /// Energy in the head when last looked at, and which ticks of the clock
    /// it may be left alone at: all those that have any of these bits.
    energy: f32,
    pass: u32,
    /// The damping the voices are ready to leap with, if they are.
    ready: Option<f32>,
    /// Nothing has moved the voices since the clock last struck; and samples
    /// since then that have been heard but not walked, because a leap is
    /// taken whole or not at all.
    whole: bool,
    ahead: usize,
    /// Loudest sample since the clock last struck.
    loudest: f32,
    /// The same at its loudest since last asked, for the picture.
    pub swing: f32,
}

/// Full scale: pascals at one metre.
const PASCAL: f64 = 1.0 / 14.0;

/// What a knock on the hoop and the grain of a blow do to every voice.
pub fn roughness(d: &Design, fs: f64) -> Arc<[Rough]> {
    let mut to = vec![Rough::NOTHING; d.voices.len().div_ceil(WIDE)];
    for (i, v) in d.voices.iter().enumerate() {
        let (r, i) = (&mut to[i / WIDE], i % WIDE);
        r.grain[i] = (v.grain / (fs * fs)) as f32;
        if v.part == Part::Shell {
            // The hoop feeds every shell mode, the high ones less.
            r.hoop[i] = (0.55 / (fs * fs) * (v.f / 1500.0).powf(-0.15)) as f32;
        }
    }
    to.into()
}

/// Output weights as heard through a one-pole low-pass that keeps `p` of its
/// last sample instead of the one that keeps `all`: a voice is a sine, and a
/// filter turns a sine into another.
fn muffled(c: f64, d: f64, w: f64, p: f64, all: f64) -> (f64, f64) {
    let (sin, cos) = w.sin_cos();
    // c (1 − z⁻¹) + d, times (1 − p) / (1 − p z⁻¹) · (1 − all z⁻¹) / (1 − all),
    // at z = e^{jw}.
    let (re, im) = (c * (1.0 - cos) + d, c * sin);
    let g = (1.0 - p) / (1.0 - all) / (1.0 - 2.0 * p * cos + p * p);
    let (hr, hi) = (g * ((1.0 - p * cos) * (1.0 - all * cos) + p * all * sin * sin), g * sin * (all * (1.0 - p * cos) - p * (1.0 - all * cos)));
    let (a, b) = (hr * re - hi * im, hr * im + hi * re);
    let c = b / sin;
    (c, a - c * (1.0 - cos))
}

impl Drum {
    pub fn new(d: &'static Design, fs: f64, who: Person, seed: u64) -> Self {
        Self::of(d, fs, who, seed, roughness(d, fs))
    }

    /// One of several of the same kind, which share their [`roughness`].
    pub fn of(d: &'static Design, fs: f64, who: Person, seed: u64, rough: Arc<[Rough]>) -> Self {
        let mut rng = Rng::new(seed);
        let first = d.held();
        let own = d.voices.iter().map(|v| Own::draw(v.part, v.m, &mut rng)).collect();
        let blocks = Block::row(d.voices.len());
        let mut s = Self {
            d,
            own,
            fs,
            simd: Simd::detect(),
            under: vec![Under::NOTHING; blocks.len()].into_boxed_slice(),
            blocks,
            first,
            awake: 0,
            held: false,
            hands: [Hand::away(), Hand::away()],
            direct: [0.0; 4],
            rough,
            knock: Knock::none(),
            grain: Grain::none(),
            queue: [Blow { stroke: Stroke::Open, velocity: 0.0, wait: 0 }; QUEUE],
            queued: 0,
            next_hand: 0,
            damp: 0.0,
            damp_left: 0,
            choke: 0.0,
            lie: rng.clone(),
            snare: (first > 0).then(|| Box::new(Snare::new(d, fs, 0.45, &mut rng))),
            rng,
            who,
            setup: Setup::default(),
            out_scale: (PASCAL * fs * fs) as f32,
            dull: [0.0; 2],
            floor: 3.0e-7,
            quiet_for: 0,
            energy: 0.0,
            pass: 0,
            ready: None,
            whole: false,
            ahead: 0,
            loudest: 0.0,
            swing: 0.0,
        };
        s.retune(Setup::default());
        s
    }

    pub fn setup(&self) -> Setup {
        self.setup
    }

    /// Move the microphones: how much of its last sample a low-pass would
    /// keep to lose the treble that is lost from here, and how much the one
    /// that all the sound goes through will. Heard from the next
    /// [`Self::retune`] on; returns whether that is called for.
    pub fn stand_back(&mut self, keep: f32, all: f32) -> bool {
        let moved = (keep - self.dull[0]).abs() + (all - self.dull[1]).abs() > 1e-4;
        self.dull = [keep, all];
        moved
    }

    /// Tighten, slacken, move the microphone. Cheap enough for the audio
    /// thread, not for every sample.
    pub fn retune(&mut self, set: Setup) {
        self.walk();
        let new_wires = set.wires != self.setup.wires;
        self.setup = set;
        let semis = f64::from(set.tune) + f64::from(self.who.cents) * 0.01;
        let pull = 2f64.powf(semis / 6.0);
        let ring = f64::from(set.ring * self.who.ring).max(0.05);
        let air = f64::from(set.air);
        for (i, (v, own)) in self.d.voices.iter().zip(&self.own).enumerate() {
            let (b, i) = (&mut self.blocks[i / WIDE], i % WIDE);
            // ω² = tension part · pull + air part; the shell stays put.
            let held = 1.0 - v.tension;
            let r = (v.tension * pull + held).max(0.05);
            let f = v.f * f64::from(own.f) * r.sqrt();
            // Losses in the material shorten and lengthen with Ring; the
            // sound that leaves is not negotiable, but a taut strap is.
            let alpha = v.alpha / ring;
            if b.tune(i, f, alpha, v.tension * pull / r, self.fs) {
                let g = v.near * (1.0 - air) + v.far * air;
                let g = g * f64::from(self.out_scale * own.gain);
                let (sin, cos) = (v.late + f64::from(own.late)).sin_cos();
                let w = TAU * f / self.fs;
                let (c, d) = muffled(g * cos, g * sin * w, w, f64::from(self.dull[0]), f64::from(self.dull[1]));
                b.c[i] = c as f32;
                b.d[i] = d as f32;
                b.hand[i] = v.struck as f32;
            }
        }
        if new_wires && self.snare.is_some() {
            // As they were put on, or as they have always lain on any other
            // screw: the presets are to sound as they did.
            let mut r = if set.wires == Setup::default().wires { self.lie.clone() } else { Rng::new(0x5EED ^ (self.who.cents * 1000.0) as i64 as u64) };
            if let Some(s) = self.snare.as_deref_mut() {
                s.tighten(Snare::new(self.d, self.fs, f64::from(set.wires), &mut r), &self.blocks[0]);
            }
        }
        if let Some(s) = self.snare.as_deref_mut() {
            s.hear(&self.blocks);
        }
        self.direct = [
            bank::direct(&self.blocks, self.under.iter().map(|u| &u.push[0])),
            bank::direct(&self.blocks, self.under.iter().map(|u| &u.push[1])),
            bank::direct(&self.blocks, self.rough.iter().map(|r| &r.hoop)),
            bank::direct(&self.blocks, self.rough.iter().map(|r| &r.grain)),
        ];
        bank::set_tension(self.simd, &mut self.blocks, 1.0);
        self.pass = 0;
        self.ready = None;
    }

    pub fn hit(&mut self, b: Blow) {
        if self.queued < QUEUE {
            self.queue[self.queued] = b;
            self.queued += 1;
        }
    }

    /// Something is on the head or on the hoop.
    fn touched(&self) -> bool {
        self.hands[0].busy || self.hands[1].busy || self.knock.left > 0 || self.grain.left > 0
    }

    pub fn is_idle(&self) -> bool {
        self.awake == 0 && !self.held && self.queued == 0 && !self.touched()
    }

    /// What keeps it from being idle (analysis).
    pub fn why(&self) -> String {
        format!("awake {} held {} queued {} hands {} {} knock {} grain {}", self.awake, self.held, self.queued, self.hands[0].busy, self.hands[1].busy, self.knock.left, self.grain.left)
    }

    /// The head stops where it was made.
    fn still(&mut self) {
        self.blocks.iter_mut().for_each(Block::still);
        if let Some(s) = self.snare.as_deref_mut() {
            s.settle();
        }
        self.awake = 0;
        self.held = false;
        self.ahead = 0;
        self.energy = 0.0;
        self.pass = 0;
        self.quiet_for = 0;
    }

    pub fn silence(&mut self) {
        self.still();
        self.queued = 0;
        self.hands = [Hand::away(), Hand::away()];
        self.knock = Knock::none();
        self.grain = Grain::none();
        self.damp = 0.0;
        self.swing = 0.0;
    }

    fn land(&mut self, b: Blow) {
        self.walk();
        let t: Touch = touch(self.d, b.stroke);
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
        self.awake = (self.blocks.len() - self.first) * EIGHTS;
        self.held = self.first > 0;
        // Those who slept have missed how tight the head is by now.
        self.look(0);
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
        if b.stroke == Stroke::Rim && self.d.solid.is_none() {
            return;
        }
        // Hard mallets are also smaller where they touch.
        let patch = t.patch * hard.powf(-0.25);
        let [all, known] = self.d.shapes(self.simd, Spot { r, th, patch, line: t.line }, h, &mut self.under);
        let sag = (self.d.sag(r, patch, t.line) - known).max(0.0);
        let [direct, here] = lay(self.simd, &self.blocks, &self.rough, &mut self.under, h, dt2 as f32, t.shell as f32);
        self.direct[h] = direct;
        self.hands[h].arrive(&t, speed, hard, all * dt2, sag, here, self.fs);
    }

    /// Head tension from here on: the energy in the skin pulls it tighter.
    /// `tick` counts the times it could be looked at, on a clock that all the
    /// drums go by; how often it need be depends on how much there is.
    fn look(&mut self, tick: u32) {
        if tick & self.pass != 0 && !self.touched() {
            return;
        }
        let ringing = self.first + self.awake.div_ceil(EIGHTS);
        let from = if self.held { 0 } else { self.first };
        if from < ringing {
            let e = f64::from(bank::stretch(self.simd, &self.blocks[from..ringing])) * self.fs * self.fs;
            let pull = 2.0 * f64::from(self.setup.tune) / 12.0;
            let bend = self.d.bend * 0.5 / 4f64.powf(pull);
            let more = (bend * e).min(0.6);
            bank::set_tension(self.simd, &mut self.blocks[from..ringing], (1.0 + more) as f32);
            self.ready = None;
            self.energy = e as f32;
            // Four cents of pitch go away in small steps, half a one in
            // larger ones, a hundredth of one in a few.
            self.pass = if more > 5e-3 {
                0
            } else if more > 6e-4 {
                1
            } else if more > 2e-5 {
                3
            } else {
                15
            };
        }
    }

    /// Every time the clock strikes: let go of whatever cannot be heard any
    /// more, and look at the tension.
    fn begin(&mut self, tick: u32) {
        self.walk();
        if !self.touched() {
            if tick.is_multiple_of(2) {
                self.awake = bank::doze(&mut self.blocks[self.first..], self.awake, self.floor);
            }
            // The wires keep the head from ever being quite still: go by what
            // can be heard.
            if self.held && self.loudest < self.floor * 30.0 {
                self.quiet_for += RUN as u32;
                if f64::from(self.quiet_for) > 0.08 * self.fs {
                    self.still();
                }
            } else {
                self.quiet_for = 0;
            }
        }
        self.loudest = 0.0;
        self.look(tick);
        self.swing = self.swing.max(self.energy);
        self.whole = true;
    }

    /// Add `out.len()` (≤ [`RUN`]) samples of this drum to `out`. `tick`: the
    /// clock strikes, for this many times now. It strikes every [`RUN`]
    /// samples whatever the pieces are, never in the middle of one, and what
    /// happens in between comes out the same however it is cut up.
    pub fn play(&mut self, out: &mut [f32], tick: Option<u32>) {
        let n = out.len();
        debug_assert!(n <= RUN);
        if self.is_idle() {
            return;
        }
        if let Some(tick) = tick {
            self.begin(tick);
        }
        let mut buf = [0.0f32; RUN];
        let mut done = 0;
        while done < n {
            // Anything landing now?
            let mut i = 0;
            while i < self.queued {
                if self.queue[i].wait > 0 {
                    i += 1;
                    continue;
                }
                let b = self.queue[i];
                self.queued -= 1;
                // Another blow takes its place: look again.
                self.queue[i] = self.queue[self.queued];
                self.land(b);
            }
            let (next, cut) = self.until(n - done);
            let damp = self.wait(next);
            self.sound(damp, &mut buf[done..done + next], cut);
            done += next;
        }
        for (o, x) in out.iter_mut().zip(&buf) {
            *o += x;
            self.loudest = self.loudest.max(x.abs());
        }
    }

    /// Samples until something lands or a hand is lifted, or `most`; and
    /// which of the two.
    fn until(&self, most: usize) -> (usize, bool) {
        let mut next = if self.damp_left == 0 { u32::MAX } else { self.damp_left };
        for b in &self.queue[..self.queued] {
            next = next.min(b.wait);
        }
        if next as usize <= most { (next as usize, true) } else { (most, false) }
    }

    /// `n` samples go by before anything lands; returns the damping
    /// meanwhile.
    fn wait(&mut self, n: usize) -> f32 {
        for b in &mut self.queue[..self.queued] {
            b.wait -= n as u32;
        }
        let damp = (if self.damp_left > 0 { self.damp } else { 0.0 }) + self.choke;
        if self.damp_left != u32::MAX {
            self.damp_left = self.damp_left.saturating_sub(n as u32);
        }
        damp
    }

    /// Whether the next `n` samples are only wires on a ringing head.
    pub fn rattling(&self, n: usize) -> bool {
        self.held && !self.touched() && !self.until(n).1
    }

    /// [`Self::play`] for several drums that are [`Self::rattling`].
    pub fn rattle_on(them: &mut [Option<(&mut Self, &mut [f32; RUN])>; TOGETHER], n: usize, tick: Option<u32>) {
        let mut forces = [[[0.0f32; WIRES]; RUN]; TOGETHER];
        let mut damp = [0.0f32; TOGETHER];
        for ((d, _), damp) in them.iter_mut().flatten().zip(&mut damp) {
            if let Some(tick) = tick {
                d.begin(tick);
            }
            *damp = d.wait(n);
        }
        {
            let mut each = them.iter_mut().zip(&mut forces).zip(&damp);
            let mut alone = std::array::from_fn(|_| {
                let ((slot, forces), damp) = each.next()?;
                let (d, out) = slot.as_mut().filter(|(d, _)| d.held)?;
                Some(Alone { s: d.snare.as_deref_mut()?, b: &mut d.blocks[0], damp: *damp, out, forces })
            });
            snare::alone(Simd::detect(), &mut alone, n);
        }
        for (((d, out), forces), damp) in them.iter_mut().flatten().zip(&forces).zip(damp).filter(|((x, _), _)| x.0.held) {
            d.above(damp, forces, &mut out[..n], false);
            d.loudest = out[..n].iter().fold(d.loudest, |m, x| m.max(x.abs()));
        }
    }

    /// The voices that ring by themselves. `cut`: something is about to
    /// happen to them at the end of `out`.
    fn ring(&mut self, damp: f32, out: &mut [f32], cut: bool) {
        if self.awake == 0 {
            return;
        }
        let from = self.ahead;
        let to = from + out.len();
        if from > 0 && self.ready != Some(damp) {
            self.walk();
        }
        if self.whole && (!cut || to == RUN) {
            // A leap, or a part of one: heard from the beginning, and
            // finished only with the last of it.
            let blocks = &mut self.blocks[self.first..];
            if self.ready != Some(damp) {
                bank::leap(self.simd, &mut blocks[..self.awake.div_ceil(EIGHTS)], damp);
                self.ready = Some(damp);
            }
            if to - from == RUN {
                bank::run(self.simd, blocks, self.awake, damp, out);
            } else {
                let mut x = [0.0f32; RUN];
                bank::run(self.simd, blocks, self.awake, damp, &mut x[..to]);
                out.iter_mut().zip(&x[from..to]).for_each(|(o, x)| *o += x);
            }
            self.ahead = to % RUN;
            self.whole = to < RUN;
        } else {
            let mut x = [0.0f32; RUN];
            let from = std::mem::take(&mut self.ahead);
            let to = from + out.len();
            bank::ring(self.simd, &mut self.blocks[self.first..], self.awake, damp, &mut x[..to]);
            out.iter_mut().zip(&x[from..to]).for_each(|(o, x)| *o += x);
            self.whole = false;
        }
    }

    /// Bring the voices to where they have been heard to be.
    fn walk(&mut self) {
        let n = std::mem::take(&mut self.ahead);
        if n > 0 {
            bank::ring(self.simd, &mut self.blocks[self.first..], self.awake, self.ready.unwrap_or(0.0), &mut [0.0; RUN][..n]);
        }
        self.whole = false;
    }

    /// The rest of a drum with wires, once those are done.
    fn above(&mut self, damp: f32, forces: &Forces, out: &mut [f32], cut: bool) {
        self.ring(damp, out, cut);
        let held = &mut self.blocks[..self.first];
        if let Some(s) = self.snare.as_deref() {
            snare::hiss(self.simd, s, &mut held[1..], forces, out);
        }
    }

    /// A stretch in which nothing lands. `cut` as in [`Self::ring`].
    fn sound(&mut self, damp: f32, out: &mut [f32], cut: bool) {
        let touched = self.touched();
        if !touched && !self.held {
            return self.ring(damp, out, cut);
        }
        if touched {
            self.walk();
        }
        let Self { blocks, first, hands, under, direct, rough, knock, grain, snare, simd, .. } = self;
        let patience = (0.0012 * self.fs) as u32;
        let mut on = On { hands, knock, grain, direct: *direct, patience };
        match snare.as_deref_mut() {
            None => press(*simd, blocks, 0, under, rough, damp, &mut on, None, out),
            Some(s) => {
                let mut forces: Forces = [[0.0; WIRES]; RUN];
                if touched {
                    press(*simd, blocks, *first, under, rough, damp, &mut on, Some((s, &mut forces)), out);
                    snare::hiss(*simd, s, &mut blocks[1..*first], &forces, out);
                } else {
                    let mut x = [0.0f32; RUN];
                    let one = Alone { s, b: &mut blocks[0], damp, out: &mut x, forces: &mut forces };
                    snare::alone(*simd, &mut [Some(one), None, None, None], out.len());
                    self.above(damp, &forces, &mut x[..out.len()], cut);
                    out.copy_from_slice(&x[..out.len()]);
                }
            }
        }
    }
}

#[inline(always)]
fn lay_impl<L: Lanes>(blocks: &[Block], rough: &[Rough], under: &mut [Under], h: usize, dt2: f32, shell: f32) -> [f32; 2] {
    let (mut direct, mut here) = (L::none(), L::none());
    for ((b, r), u) in blocks.iter().zip(rough).zip(under) {
        for i in 0..WIDE {
            // A voice too high to be computed is not there.
            u.phi[h][i] = if b.kt[i] + b.ka[i] == 0.0 { 0.0 } else { u.phi[h][i] };
        }
        let phi: [L; EIGHTS] = eights(&u.phi[h]);
        for (g, phi) in phi.into_iter().enumerate() {
            let push = phi.mad(L::all(dt2), L::at(&r.hoop, g).times(L::all(shell)));
            push.put_at(&mut u.push[h], g);
            direct = L::at(&b.c, g).plus(L::at(&b.d, g)).mad(push, direct);
            here = phi.mad(L::at(&b.q, g), here);
        }
    }
    [direct.sum(), here.sum()]
}
dispatch! {
    /// From where hand `h` is (φ) to what it does: φ·dt² and its share of the
    /// shell. Returns what a newton of it adds to the sound at once and
    /// where the head is now.
    fn lay(blocks: &[Block], rough: &[Rough], under: &mut [Under], h: usize, dt2: f32, shell: f32) -> [f32; 2] = lay_impl in eights
}

/// All that can be on a head at one time.
struct On<'a> {
    hands: &'a mut [Hand; 2],
    knock: &'a mut Knock,
    grain: &'a mut Grain,
    direct: [f32; 4],
    patience: u32,
}

/// Something is on the head. Forces are applied to the voices at the start
/// of the next sample, together with it; the sound of them is added at
/// once. Nothing new lands in here: one hand stays one hand.
///
/// With wires underneath, who have to be asked after each push, the voices
/// they feel are kept up to the minute.
#[inline(always)]
fn press_with<L: Lanes, const BOTH: bool, const HOOP: bool>(blocks: &mut [Block], first: usize, under: &[Under], rough: &[Rough], damp: f32, on: &mut On, mut wires: Option<(&mut Snare, &mut Forces)>, out: &mut [f32]) {
    // Whoever is alone goes first.
    let one = usize::from(!on.hands[0].busy);
    let two = 1 - one;
    let mut loss = [[0.0f32; WIDE]; N / WIDE];
    for (l, b) in loss.iter_mut().zip(&*blocks) {
        *l = b.loss(damp);
    }
    let (near, far) = blocks.split_at_mut(first);
    // No closures in here: they are compiled apart, for any processor.
    let mut alive = Alive::<L>::nobody();
    if let Some((w, _)) = &wires {
        alive = Alive::of(w, &near[0]);
    }
    let mut f = [0.0f32; 4];
    for (n, o) in out.iter_mut().enumerate() {
        let mut to: Sums<L> = [[L::none(); 2]; 3];
        if wires.is_some() {
            bank::free::<L, BOTH>(&near[0], &mut alive.q, &mut alive.v, &loss[0], &under[0], one, &mut to);
        }
        let pushed = [L::all(f[0]), L::all(f[1]), L::all(f[2]), L::all(f[3])];
        for (((b, l), u), r) in far.iter_mut().zip(&loss[first..]).zip(&under[first..]).zip(&rough[first..]) {
            bank::pushed::<L, BOTH, HOOP>(b, l, u, one, r, &pushed, &mut to);
        }
        f[0] = if on.hands[one].busy { on.hands[one].meet::<L>(to[0][0].plus(to[0][1]).sum(), on.patience) } else { 0.0 };
        if BOTH {
            f[1] = if on.hands[two].busy { on.hands[two].meet::<L>(to[1][0].plus(to[1][1]).sum(), on.patience) } else { 0.0 };
        }
        if HOOP {
            f[2] = on.knock.tick();
        }
        f[3] = on.grain.tick();
        let mut s = to[2][0].plus(to[2][1]);
        if let Some((w, forces)) = &mut wires {
            for (h, f) in [(one, f[0]), (two, f[1])] {
                if f != 0.0 {
                    alive.push(&under[0].push[h], f);
                }
            }
            s = s.plus(snare::rattle::<L>(w, &mut alive, &mut forces[n]));
        }
        *o += s.sum() + (f[0] * on.direct[one] + f[1] * on.direct[two]) + (f[2] * on.direct[2] + f[3] * on.direct[3]);
    }
    if let Some((w, _)) = wires {
        alive.back(w, &mut near[0]);
    }
    // Exactly as it would have been at the next sample.
    let owed = [L::all(f[0]), L::all(f[1]), L::all(f[2]), L::all(f[3])];
    for ((b, u), r) in far.iter_mut().zip(&under[first..]).zip(&rough[first..]) {
        for g in 0..EIGHTS {
            let d = bank::owed::<L, BOTH, HOOP>(u, one, r, g, &owed);
            L::at(&b.v, g).plus(d).put_at(&mut b.v, g);
            L::at(&b.q, g).plus(d).put_at(&mut b.q, g);
        }
    }
}

#[inline(always)]
fn press_impl<L: Lanes>(blocks: &mut [Block], first: usize, under: &[Under], rough: &[Rough], damp: f32, on: &mut On, wires: Option<(&mut Snare, &mut Forces)>, out: &mut [f32]) {
    match (on.hands[0].busy && on.hands[1].busy, on.knock.left > 0) {
        (false, false) => press_with::<L, false, false>(blocks, first, under, rough, damp, on, wires, out),
        (false, true) => press_with::<L, false, true>(blocks, first, under, rough, damp, on, wires, out),
        (true, false) => press_with::<L, true, false>(blocks, first, under, rough, damp, on, wires, out),
        (true, true) => press_with::<L, true, true>(blocks, first, under, rough, damp, on, wires, out),
    }
}
dispatch! {
    /// A stretch with something on the head, in one pass over the voices for
    /// each sample.
    fn press(blocks: &mut [Block], first: usize, under: &[Under], rough: &[Rough], damp: f32, on: &mut On, wires: Option<(&mut Snare, &mut Forces)>, out: &mut [f32]) = press_impl in eights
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
        d.land(Blow { stroke, velocity, wait: 0 });
        d.grain = Grain::none();
        d.knock = Knock::none();
        let mut out = Vec::new();
        for _ in 0..(ms * 0.001 * fs) as usize {
            // The momentum it loses is what the head gets.
            let before = d.hands[0].momentum();
            d.sound(0.0, &mut [0.0], false);
            out.push(before - d.hands[0].momentum());
        }
        (out, fs)
    }

    #[test]
    #[ignore = "prints contact forces"]
    fn force_trace() {
        for (k, s, v) in
            [(Kind::Repique, Stroke::Open, 0.8), (Kind::Caixa, Stroke::Open, 0.8), (Kind::Dobra, Stroke::Open, 0.8), (Kind::FundoII, Stroke::Open, 0.8), (Kind::Timbau, Stroke::Open, 0.8), (Kind::Timbau, Stroke::Slap, 0.8), (Kind::Timbau, Stroke::Bass, 0.8)]
        {
            let (f, fs) = force(k, s, v, 40.0);
            let peak = f.iter().fold(0.0f32, |m, x| m.max(*x));
            let on: f64 = f.iter().filter(|x| **x > 0.02 * peak).count() as f64 / fs * 1e3;
            let imp: f32 = f.iter().sum::<f32>() / fs as f32;
            let every = (f.iter().rposition(|x| *x > 0.02 * peak).unwrap_or(1) / 24).max(1);
            println!("{k:?} {s:?} v{v}: peak {peak:.0} N, {on:.2} ms, impulse {imp:.4} N·s | {}", f.iter().step_by(every).take(26).map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" "));
        }
    }

    /// A voice heard through a filter is another voice.
    #[test]
    fn muffled_is_filtered() {
        for (w, p, all) in [(0.008f64, 0.2f64, 0.0), (0.3, 0.35, 0.4), (1.9, 0.45, 0.3)] {
            let (c, d) = (0.7, -0.4 * w);
            let (c2, d2) = muffled(c, d, w, p, all);
            let say = |c: f64, d: f64, n: f64| c * ((w * n).cos() - (w * (n - 1.0)).cos()) + d * (w * n).cos();
            let (mut y, mut z) = (0.0, 0.0);
            for n in 0..4000 {
                let n = f64::from(n);
                y = say(c, d, n) + p * (y - say(c, d, n));
                z = say(c2, d2, n) + all * (z - say(c2, d2, n));
                assert!(n < 200.0 || (z - y).abs() < 1e-9 * (c.abs() + d.abs()), "w {w} p {p}: {z} {y}");
            }
        }
    }
}
