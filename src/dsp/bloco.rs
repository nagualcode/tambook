//! Many people playing the same thing at nearly the same time.
//!
//! One note sets a whole section going: every player has a drum of his own,
//! tuned a little apart, struck in a slightly different place, a little
//! early or late, standing somewhere in the street. Nothing is copied: a
//! section of eight is eight drums ringing.

use super::bank::{RUN, Rough};
use super::design::{ALL, IRONS, KINDS, Kind, design_of};
use super::drum::{Blow, Drum, Person, Setup, roughness};
use super::rng::Rng;
use super::snare::TOGETHER;
use super::strike::Stroke;
use std::sync::Arc;

/// Most players a section can field.
pub const PLAYERS: usize = 12;
/// Drums kept per section: the players and the one who steps out in front.
pub const SEATS: usize = PLAYERS + 1;
pub const LEAD: usize = PLAYERS;

/// Which drums a note is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    All,
    /// The soloist alone.
    Lead,
    /// One of the three things each player has in front of him: the drums of
    /// a rack (virado), low bell, high bell and triangle (agogô).
    Rack(u8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SectionControls {
    /// Joins in when the group plays, and answers its keys.
    pub on: bool,
    pub players: u32,
    pub level: f32,
    pub tune: f32,
    pub ring: f32,
    pub hard: f32,
    pub side: f32,
}

impl Default for SectionControls {
    fn default() -> Self {
        Self { on: true, players: 4, level: 1.0, tune: 0.0, ring: 1.0, hard: 1.0, side: 0.0 }
    }
}

/// What the whole bloco shares.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Common {
    pub air: f32,
    pub wires: f32,
    pub width: f32,
    /// How far apart everybody lands, against a normal Sunday.
    pub loose: f32,
    /// The leader's fist: damping on every head, 0 … 1.
    pub choke: f32,
}

impl Default for Common {
    fn default() -> Self {
        Self { air: 0.45, wires: 0.45, width: 1.0, loose: 1.0, choke: 0.0 }
    }
}

struct Seat {
    drum: Drum,
    /// Habitual lateness and the drift on top of it, in standard deviations.
    habit: f32,
    drift: f32,
    /// Place in the row, −1 … 1, and row behind row.
    row: f32,
    deep: f32,
    /// Path to each microphone: samples and gain.
    wait: [u32; 2],
    gain: [f32; 2],
    dirty: bool,
    mend: Mend,
}

/// A drum that is tuned while it rings is another drum from one sample to
/// the next. The difference is let go in a few milliseconds.
#[derive(Clone, Copy, Default)]
struct Mend {
    /// The last sample there was.
    last: f32,
    torn: bool,
    gap: [f32; 2],
}

impl Mend {
    /// `keep` of the gap from one sample to the next, and what is given of it.
    fn run(&mut self, x: &mut [f32], [keep, give]: [f32; 2]) {
        if std::mem::take(&mut self.torn) {
            self.gap = [self.last - x[0], 0.0];
        }
        if self.gap[0].abs() + self.gap[1].abs() > 1e-6 {
            for x in x.iter_mut() {
                *x += self.gap[0] + self.gap[1];
                self.gap = [keep * self.gap[0], keep * (self.gap[1] + give * self.gap[0])];
            }
        }
        self.last = x[x.len() - 1];
    }
}

impl Seat {
    /// Another setting, whether it rings or not.
    fn retune(&mut self, set: Setup) {
        self.mend.torn = !self.drum.is_idle();
        self.drum.retune(set);
        self.dirty = false;
    }

    /// Samples to the nearer microphone.
    fn path(&self) -> u32 {
        self.wait[0].min(self.wait[1])
    }
}

/// What is on its way from the drums to the two microphones.
pub struct Air {
    ring: [Box<[f32]>; 2],
    head: usize,
    /// Samples until nothing is left on its way.
    pub pending: usize,
    /// The treble that everybody loses: what is kept of the last sample.
    dull: f32,
    last: [f32; 2],
}

/// How much of its last sample a low-pass keeps to lose the treble that air,
/// shoulders and T-shirts take on a way of `r` metres: the further, the
/// duller.
fn dull(r: f32, fs: f64) -> f32 {
    (-std::f32::consts::TAU * 14_000.0 / (1.0 + 0.26 * r) / fs as f32).exp()
}

/// Close microphones shrink the street.
fn near(air: f32) -> f32 {
    0.45 + 0.75 * air
}

/// What everybody loses of it: that of somebody in the middle of the street.
fn dull_for_all(air: f32, fs: f64) -> f32 {
    dull(4.7 * near(air), fs)
}

impl Air {
    /// Room for ten metres more than the nearest drum has to go.
    pub fn new(fs: f64) -> Self {
        let len = ((0.0295 * fs) as usize + 2 * RUN).next_power_of_two();
        Self { ring: [0, 1].map(|_| vec![0.0; len].into_boxed_slice()), head: 0, pending: 0, dull: 0.0, last: [0.0; 2] }
    }

    /// The longest way anything can be sent.
    fn far(&self) -> usize {
        self.ring[0].len() - 2 * RUN
    }

    /// Off it goes to microphone `m`, to be there in `wait` samples.
    #[inline]
    fn send(&mut self, m: usize, wait: usize, x: &[f32], gain: f32) {
        let ring = &mut self.ring[m];
        let at = (self.head + wait) & (ring.len() - 1);
        let first = x.len().min(ring.len() - at);
        for (to, x) in ring[at..at + first].iter_mut().zip(&x[..first]) {
            *to += gain * x;
        }
        for (to, x) in ring.iter_mut().zip(&x[first..]) {
            *to += gain * x;
        }
        self.pending = self.pending.max(wait + x.len());
    }

    /// What gets there now, added to `l`, `r`. `air`: how far away the
    /// microphones are.
    pub fn hear(&mut self, l: &mut [f32], r: &mut [f32], air: f32, fs: f64) {
        let n = l.len();
        if self.pending == 0 {
            return self.settle(air, fs);
        }
        let from = self.dull;
        self.dull += 0.05 * (dull_for_all(air, fs) - self.dull);
        let step = (self.dull - from) / n as f32;
        for ((ring, last), out) in self.ring.iter_mut().zip(&mut self.last).zip([l, r]) {
            let first = n.min(ring.len() - self.head);
            let (b, a) = ring.split_at_mut(self.head);
            let mut keep = from;
            for (x, o) in a[..first].iter_mut().chain(b).zip(out) {
                keep += step;
                let x = std::mem::take(x);
                *last = x + keep * (*last - x);
                *o += *last;
            }
        }
        self.head = (self.head + n) & (self.ring[0].len() - 1);
        self.pending = self.pending.saturating_sub(n);
    }

    /// With nothing on its way the microphones move at once.
    pub fn settle(&mut self, air: f32, fs: f64) {
        self.last = [0.0; 2];
        self.dull = dull_for_all(air, fs);
    }

    pub fn clear(&mut self) {
        for r in &mut self.ring {
            r.fill(0.0);
        }
        self.last = [0.0; 2];
        self.pending = 0;
    }
}

pub struct Section {
    pub kind: Kind,
    seats: Vec<Seat>,
    c: SectionControls,
    common: Common,
    fs: f64,
    rng: Rng,
    level: f32,
    /// For the [`Mend`]s.
    keep: f32,
    give: f32,
    pub swing: [f32; SEATS],
}

/// Depth of each section in the formation, m, and width of its row.
fn place(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Repique => (3.0, 5.2),
        Kind::Bacurinha => (2.8, 3.4),
        Kind::Caixa => (4.0, 5.0),
        Kind::Timbau => (3.4, 6.0),
        Kind::Dobra => (5.0, 5.6),
        Kind::Virado => (4.6, 4.4),
        Kind::FundoI => (6.2, 5.0),
        Kind::FundoII => (6.6, 5.6),
        Kind::Agogo => (3.6, 3.2),
        Kind::Bloco => (3.4, 2.6),
    }
}

/// How far apart the players of a section tune, cents; the street does not
/// carry a tuner.
fn spread(kind: Kind) -> f32 {
    match kind {
        Kind::FundoII | Kind::FundoI => 16.0,
        Kind::Dobra | Kind::Virado => 20.0,
        Kind::Repique => 42.0,
        Kind::Bacurinha => 45.0,
        Kind::Caixa => 48.0,
        Kind::Timbau => 38.0,
        Kind::Agogo => 18.0,
        Kind::Bloco => 60.0,
    }
}

/// How much more of the one in front there is than of anybody else: enough to
/// be heard over the rest. Bare hands need more of it than rods.
fn front(kind: Kind) -> f32 {
    if kind == Kind::Timbau { 2.6 } else { 1.7 }
}

/// How far from the beat one player lands, ms (standard deviation).
fn loose(kind: Kind) -> f32 {
    match kind {
        Kind::FundoII | Kind::FundoI => 4.5,
        Kind::Repique => 6.0,
        Kind::Timbau => 7.0,
        Kind::Agogo | Kind::Bloco => 4.0,
        _ => 5.0,
    }
}

/// Level of one drum among the others at Level 0 dB. Thirty-odd drums playing
/// a groove come out around −17 LUFS with room above for the accents.
fn balance(kind: Kind) -> f32 {
    match kind {
        Kind::FundoII => 0.1628,
        Kind::FundoI => 0.1350,
        Kind::Dobra => 0.1231,
        Kind::Virado => 0.0834,
        Kind::Repique => 0.0246,
        Kind::Bacurinha => 0.0286,
        Kind::Caixa => 0.0405,
        Kind::Timbau => 0.0950,
        Kind::Agogo => 0.0300,
        Kind::Bloco => 0.0300,
    }
}

/// Whether every player of the section has three things to hit.
pub fn racked(kind: Kind) -> bool {
    matches!(kind, Kind::Virado | Kind::Agogo)
}

/// A voice of one drum that has fallen this low in the mix is let go:
/// −106 dBFS, under the last bit of a compact disc and under everything else
/// that is ringing.
const FLOOR: f32 = 5.0e-6;

/// Semitones of the three drums of a rack.
const RACK: [f32; 3] = [-4.0, 0.0, 4.5];
const _: () = assert!(IRONS == RACK.len());

impl Section {
    pub fn new(kind: Kind, fs: f64) -> Self {
        let mut rng = Rng::new(0xB10C0 + 31 * kind as u64);
        let mut kinds: Vec<(*const _, Arc<[Rough]>)> = Vec::new();
        let seats = (0..SEATS)
            .map(|i| {
                let cents = if i == LEAD { 70.0 } else { spread(kind) * rng.gauss() } + if kind == Kind::Virado && i < PLAYERS { 100.0 * RACK[i % 3] } else { 0.0 };
                let d = design_of(kind, i);
                let rough = kinds.iter().find(|k| std::ptr::eq(k.0, d)).map(|k| k.1.clone()).unwrap_or_else(|| {
                    let r = roughness(d, fs);
                    kinds.push((d, r.clone()));
                    r
                });
                let who = Person { cents, ring: 1.0 + 0.14 * rng.gauss(), hard: (0.22 * rng.gauss()).exp(), reach: 1.0 + 0.25 * rng.gauss(), strength: 1.0 + 0.09 * rng.gauss() };
                // Fill from the middle outwards.
                let rack = racked(kind);
                let n = if rack { i / 3 } else { i } as f32;
                let of = if rack { 4.0 } else { PLAYERS as f32 };
                let side = if (n as i32) % 2 == 0 { 1.0 } else { -1.0 };
                let row = side * ((n + 1.0) * 0.5).floor() / (of * 0.5) + if rack { 0.10 * ((i % 3) as f32 - 1.0) } else { 0.04 * rng.gauss() };
                let mut drum = Drum::of(d, fs, who, 1000 * kind as u64 + i as u64 + 1, rough);
                drum.floor = FLOOR / balance(kind);
                Seat { drum, habit: 0.45 * rng.gauss(), drift: 0.0, row: if i == LEAD { 0.12 } else { row }, deep: if i == LEAD { -1.2 } else { 0.35 * rng.gauss() }, wait: [0; 2], gain: [0.0; 2], dirty: false, mend: Mend::default() }
            })
            .collect();
        // A gap closes in some four milliseconds, without a corner.
        let (keep, give) = ((-1.0 / (0.001 * fs)).exp() as f32, (1.0 / (0.001 * fs)) as f32);
        let mut s = Self { kind, seats, c: SectionControls::default(), common: Common::default(), fs, rng, level: 1.0, keep, give, swing: [0.0; SEATS] };
        s.arrange();
        s.catch_up(usize::MAX);
        s
    }

    fn setup(&self) -> Setup {
        Setup { tune: self.c.tune, ring: self.c.ring, hard: self.c.hard, air: self.common.air, wires: self.common.wires }
    }

    /// Where everybody stands, seen from a pair of microphones on a pole.
    fn arrange(&mut self) {
        let (depth, width) = place(self.kind);
        let near = near(self.common.air);
        let all = dull_for_all(self.common.air, self.fs);
        let c = 348.0;
        let mut paths = [[0.0f32; 2]; SEATS];
        for (s, path) in self.seats.iter_mut().zip(&mut paths) {
            let x = (s.row * 0.5 * width * self.common.width + self.c.side * 3.2) * near;
            let y = ((depth + s.deep) * near).max(0.6);
            let up = 1.4;
            for (m, side) in [(0, -1.0f32), (1, 1.0)] {
                let mx = side * 0.16 * self.common.width.min(1.2);
                let (dx, dy) = (x - mx, y);
                let r = (dx * dx + dy * dy + up * up).sqrt();
                // Cardioid turned 55° outwards.
                let look = side * 0.96;
                let ang = dx.atan2(dy) - look;
                let card = 0.5 + 0.5 * ang.cos();
                s.gain[m] = 3.6 / (r + 1.2) * card * 1.25;
                path[m] = r;
            }
            let r = (x * x + y * y).sqrt();
            s.dirty |= s.drum.stand_back(dull(r, self.fs), all);
        }
        // The nearest drum of the section is heard at once, and so is the
        // soloist: how far away they are, the level, the dullness and the
        // place tell.
        let nearest = |of: &[[f32; 2]]| of.iter().flatten().copied().fold(f32::MAX, f32::min);
        let (row, solo) = (nearest(&paths[..PLAYERS]), nearest(&paths[LEAD..]));
        for (i, (s, path)) in self.seats.iter_mut().zip(&paths).enumerate() {
            let from = if i == LEAD { solo } else { row };
            for m in 0..2 {
                s.wait[m] = ((path[m] - from) / c * self.fs as f32).max(0.0) as u32;
            }
        }
    }

    pub fn control(&mut self, c: SectionControls, common: Common) {
        let before = self.setup();
        let moved = c.side != self.c.side || common.width != self.common.width || common.air != self.common.air;
        self.c = c;
        self.common = common;
        if moved {
            self.arrange();
        }
        if self.setup() != before {
            for s in &mut self.seats {
                s.dirty = true;
            }
        }
    }

    /// Retune at most `most` drums whose set-up changed; returns how many
    /// were done. Sounding drums come first.
    pub fn catch_up(&mut self, most: usize) -> usize {
        let set = self.setup();
        let mut done = 0;
        for pass in 0..2 {
            for s in &mut self.seats {
                if done == most {
                    return done;
                }
                if s.dirty && (pass == 1 || !s.drum.is_idle()) {
                    s.retune(set);
                    done += 1;
                }
            }
        }
        done
    }

    /// Set a note going.
    pub fn play(&mut self, stroke: Stroke, velocity: f32, who: Who, delay: u32) {
        if self.c.level <= 0.0 {
            // Turned all the way down.
            return;
        }
        let n = (self.c.players.max(1) as usize).min(PLAYERS);
        let sd = f64::from(loose(self.kind) * self.common.loose) * 0.001 * self.fs;
        let mut late = [f32::MAX; SEATS];
        for (i, s) in self.seats.iter_mut().enumerate() {
            let in_it = match who {
                Who::Lead => i == LEAD,
                Who::All => i < if racked(self.kind) { 3 * n.min(4) } else { n },
                Who::Rack(k) => i < 3 * n.min(4) && i % 3 == k as usize,
            };
            if in_it {
                s.drift = 0.7 * s.drift + 0.45 * self.rng.gauss();
                late[i] = s.habit + s.drift + 0.45 * self.rng.gauss();
            }
        }
        // Whoever is first is on time, and somebody near: the note answers at
        // once.
        let mut first = 0;
        let mut near = usize::MAX;
        for i in 0..SEATS {
            if late[i] < late[first] {
                first = i;
            }
            if late[i] < f32::MAX && (near == usize::MAX || self.seats[i].path() < self.seats[near].path()) {
                near = i;
            }
        }
        if near == usize::MAX {
            return;
        }
        if f64::from(self.seats[first].path()) > 0.001 * self.fs {
            late.swap(first, near);
            first = near;
        }
        let first = late[first];
        for (s, l) in self.seats.iter_mut().zip(late) {
            if l == f32::MAX {
                continue;
            }
            if s.dirty {
                s.retune(Setup { tune: self.c.tune, ring: self.c.ring, hard: self.c.hard, air: self.common.air, wires: self.common.wires });
            }
            let wait = delay + (f64::from((l - first).min(3.4)) * sd) as u32;
            let v = (velocity * (1.0 + 0.06 * self.rng.gauss())).clamp(0.01, 1.0);
            s.drum.hit(Blow { stroke, velocity: v, wait });
        }
    }

    pub fn is_idle(&self) -> bool {
        self.seats.iter().all(|s| s.drum.is_idle())
    }

    /// Which seats are not idle, and why (analysis).
    pub fn why(&self) -> String {
        format!("{:?}", self.seats.iter().enumerate().filter(|(_, s)| !s.drum.is_idle()).map(|(i, s)| format!("{i}:{}", s.drum.why())).collect::<Vec<_>>())
    }

    pub fn silence(&mut self) {
        for s in &mut self.seats {
            s.drum.silence();
        }
        self.swing = [0.0; SEATS];
    }

    /// The next `n` (≤ [`RUN`]) samples of this section, sent through the
    /// air; `tick` as in [`Drum::play`].
    pub fn render(&mut self, air: &mut Air, n: usize, tick: Option<u32>) {
        let from = std::mem::replace(&mut self.level, self.c.level);
        let still = self.is_idle();
        if still || from.max(self.level) <= 0.0 {
            if !still {
                // Nobody hears it: stop working it out.
                self.silence();
            } else if tick.is_some() {
                self.swing.iter_mut().for_each(|s| *s *= 0.9);
            }
            return;
        }
        let bal = balance(self.kind);
        let choke = (2.0 * 55.0 * f64::from(self.common.choke) / self.fs) as f32;
        let mut xs = [[0.0f32; RUN]; SEATS];
        let (mut heard, mut wires) = ([false; SEATS], [false; SEATS]);
        for (i, (s, x)) in self.seats.iter_mut().zip(&mut xs).enumerate() {
            heard[i] = !s.drum.is_idle();
            wires[i] = s.drum.rattling(n);
            s.drum.choke = choke;
            if heard[i] && !wires[i] {
                s.drum.play(&mut x[..n], tick);
            }
        }
        // Those with nothing but wires to see to go together.
        let mut rest = self.seats.iter_mut().zip(&mut xs).zip(wires).filter(|(_, wires)| *wires).map(|((s, x), _)| (&mut s.drum, x));
        loop {
            let mut them: [_; TOGETHER] = std::array::from_fn(|_| rest.next());
            if them[0].is_none() {
                break;
            }
            Drum::rattle_on(&mut them, n, tick);
        }
        for (i, s) in self.seats.iter_mut().enumerate() {
            if !heard[i] {
                self.swing[i] *= 0.9;
                s.mend = Mend::default();
                continue;
            }
            let x = &mut xs[i][..n];
            s.mend.run(x, [self.keep, self.give]);
            self.swing[i] = (self.swing[i] * 0.985).max(s.drum.swing);
            s.drum.swing = 0.0;
            let up = if i == LEAD { front(self.kind) * bal } else { bal };
            let mut gain = up * self.level;
            if from != self.level {
                // On its way from one level to another.
                let step = (self.level - from) / n as f32;
                for (k, v) in x.iter_mut().enumerate() {
                    *v *= from + step * (k + 1) as f32;
                }
                gain = up;
            }
            for m in 0..2 {
                air.send(m, (s.wait[m] as usize).min(air.far()), x, gain * s.gain[m]);
            }
        }
    }
}

/// Everybody.
pub fn assemble(fs: f64) -> Vec<Section> {
    ALL.iter().map(|&k| Section::new(k, fs)).collect()
}

pub const SECTIONS: usize = KINDS;
