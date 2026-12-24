//! Many people playing the same thing at nearly the same time.
//!
//! One note sets a whole section going: every player has a drum of his own,
//! tuned a little apart, struck in a slightly different place, a little
//! early or late, standing somewhere in the street. Nothing is copied: a
//! section of eight is eight drums ringing.

use super::bank::RUN;
use super::design::{ALL, KINDS, Kind, designs};
use super::drum::{Blow, Drum, Person, Setup};
use super::rng::Rng;
use super::strike::Stroke;

/// Most players a section can field.
pub const PLAYERS: usize = 12;
/// Drums kept per section: the players and the one who steps out in front.
pub const SEATS: usize = PLAYERS + 1;
pub const LEAD: usize = PLAYERS;

const RING: usize = 8192;

/// Which drums a note is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    All,
    /// The soloist alone.
    Lead,
    /// One of the three drums on each rack (virado).
    Rack(u8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SectionControls {
    pub players: u32,
    pub level: f32,
    pub tune: f32,
    pub ring: f32,
    pub hard: f32,
    /// Spread of the attack, ms (standard deviation per player).
    pub loose: f32,
    pub side: f32,
}

impl Default for SectionControls {
    fn default() -> Self {
        Self { players: 4, level: 1.0, tune: 0.0, ring: 1.0, hard: 1.0, loose: 7.0, side: 0.0 }
    }
}

/// What the whole bloco shares.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Common {
    pub air: f32,
    pub wires: f32,
    pub width: f32,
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
    /// Path to each microphone: samples and gain; high-frequency loss.
    wait: [u32; 2],
    gain: [f32; 2],
    dull: f32,
    memory: f32,
    dirty: bool,
}

impl Seat {
    /// Samples to the nearer microphone.
    fn path(&self) -> u32 {
        self.wait[0].min(self.wait[1])
    }
}

pub struct Section {
    pub kind: Kind,
    seats: Vec<Seat>,
    c: SectionControls,
    common: Common,
    fs: f64,
    rng: Rng,
    /// What is on its way to the two microphones.
    ring: [Box<[f32; RING]>; 2],
    head: usize,
    /// Samples until nothing is left on its way.
    pending: usize,
    level: f32,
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
        Kind::Timbau => 0.0635,
    }
}

/// Semitones of the three drums of a rack.
const RACK: [f32; 3] = [-4.0, 0.0, 4.5];

impl Section {
    pub fn new(kind: Kind, fs: f64) -> Self {
        let d = &designs()[kind as usize];
        let mut rng = Rng::new(0xB10C0 + 31 * kind as u64);
        let seats = (0..SEATS)
            .map(|i| {
                let cents = if i == LEAD { 70.0 } else { spread(kind) * rng.gauss() } + if kind == Kind::Virado && i < PLAYERS { 100.0 * RACK[i % 3] } else { 0.0 };
                let who = Person { cents, ring: 1.0 + 0.14 * rng.gauss(), hard: (0.22 * rng.gauss()).exp(), reach: 1.0 + 0.25 * rng.gauss(), strength: 1.0 + 0.09 * rng.gauss() };
                // Fill from the middle outwards.
                let n = if kind == Kind::Virado { i / 3 } else { i } as f32;
                let of = if kind == Kind::Virado { 4.0 } else { PLAYERS as f32 };
                let side = if (n as i32) % 2 == 0 { 1.0 } else { -1.0 };
                let row = side * ((n + 1.0) * 0.5).floor() / (of * 0.5) + if kind == Kind::Virado { 0.10 * ((i % 3) as f32 - 1.0) } else { 0.04 * rng.gauss() };
                let mut drum = Drum::new(d, fs, who, 1000 * kind as u64 + i as u64 + 1);
                // −126 dBFS for one voice of one drum in the mix.
                drum.floor = 5.0e-7 / balance(kind);
                Seat {
                    drum,
                    habit: 0.45 * rng.gauss(),
                    drift: 0.0,
                    row: if i == LEAD { 0.12 } else { row },
                    deep: if i == LEAD { -1.2 } else { 0.35 * rng.gauss() },
                    wait: [0; 2],
                    gain: [0.0; 2],
                    dull: 0.0,
                    memory: 0.0,
                    dirty: false,
                }
            })
            .collect();
        let mut s = Self { kind, seats, c: SectionControls::default(), common: Common::default(), fs, rng, ring: [Box::new([0.0; RING]), Box::new([0.0; RING])], head: 0, pending: 0, level: 1.0, swing: [0.0; SEATS] };
        s.arrange();
        s
    }

    fn setup(&self) -> Setup {
        Setup { tune: self.c.tune, ring: self.c.ring, hard: self.c.hard, air: self.common.air, wires: self.common.wires }
    }

    /// Where everybody stands, seen from a pair of microphones on a pole.
    fn arrange(&mut self) {
        let (depth, width) = place(self.kind);
        // Close microphones shrink the street.
        let near = 0.45 + 0.75 * self.common.air;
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
            // Air, shoulders and T-shirts: the further back, the duller.
            let fc = 14_000.0 / (1.0 + 0.26 * r);
            s.dull = (-std::f32::consts::TAU * fc / self.fs as f32).exp();
        }
        // The nearest drum of the section is heard at once, and so is the
        // soloist: how far away they are, the level, the dullness and the
        // place tell.
        let nearest = |of: &[[f32; 2]]| of.iter().flatten().copied().fold(f32::MAX, f32::min);
        let (row, solo) = (nearest(&paths[..PLAYERS]), nearest(&paths[LEAD..]));
        for (i, (s, path)) in self.seats.iter_mut().zip(&paths).enumerate() {
            let from = if i == LEAD { solo } else { row };
            for m in 0..2 {
                s.wait[m] = ((path[m] - from) / c * self.fs as f32) as u32;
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
                    s.drum.retune(set);
                    s.dirty = false;
                    done += 1;
                }
            }
        }
        done
    }

    /// Set a note going.
    pub fn play(&mut self, stroke: Stroke, velocity: f32, who: Who, delay: u32) {
        if self.c.level <= 0.0 {
            // Sent home.
            return;
        }
        let n = (self.c.players.max(1) as usize).min(PLAYERS);
        let sd = f64::from(self.c.loose * self.common.loose) * 0.001 * self.fs;
        let mut late = [f32::MAX; SEATS];
        for (i, s) in self.seats.iter_mut().enumerate() {
            let in_it = match who {
                Who::Lead => i == LEAD,
                Who::All => i < if self.kind == Kind::Virado { 3 * n.min(4) } else { n },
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
                s.drum.retune(Setup { tune: self.c.tune, ring: self.c.ring, hard: self.c.hard, air: self.common.air, wires: self.common.wires });
                s.dirty = false;
            }
            let wait = delay + (f64::from((l - first).min(3.4)) * sd) as u32;
            let v = (velocity * (1.0 + 0.06 * self.rng.gauss())).clamp(0.01, 1.0);
            s.drum.hit(Blow { stroke, velocity: v, wait });
        }
    }

    pub fn is_idle(&self) -> bool {
        self.pending == 0 && self.seats.iter().all(|s| s.drum.is_idle())
    }

    /// Which seats are not idle, and why (analysis).
    pub fn why(&self) -> String {
        format!("pending {} {:?}", self.pending, self.seats.iter().enumerate().filter(|(_, s)| !s.drum.is_idle()).map(|(i, s)| format!("{i}:{}", s.drum.why())).collect::<Vec<_>>())
    }

    pub fn silence(&mut self) {
        for s in &mut self.seats {
            s.drum.silence();
            s.memory = 0.0;
        }
        for r in &mut self.ring {
            r.fill(0.0);
        }
        self.pending = 0;
        self.swing = [0.0; SEATS];
    }

    /// The next `n` (≤ [`RUN`]) samples of this section, added to `l`, `r`;
    /// `pull` as in [`Drum::play`].
    pub fn render(&mut self, l: &mut [f32], r: &mut [f32], pull: bool) {
        let n = l.len();
        let bal = balance(self.kind);
        let choke = (2.0 * 55.0 * f64::from(self.common.choke) / self.fs) as f32;
        for (i, s) in self.seats.iter_mut().enumerate() {
            if s.drum.is_idle() {
                self.swing[i] *= 0.9;
                continue;
            }
            let mut x = [0.0f32; RUN];
            s.drum.choke = choke;
            s.drum.play(&mut x[..n], pull);
            self.swing[i] = (self.swing[i] * 0.985).max(s.drum.swing);
            s.drum.swing = 0.0;
            let up = if i == LEAD { 1.7 * bal } else { bal };
            for v in &mut x[..n] {
                s.memory = *v + s.dull * (s.memory - *v);
                *v = s.memory * up;
            }
            for m in 0..2 {
                let g = s.gain[m];
                let at = self.head + s.wait[m] as usize;
                for (k, v) in x[..n].iter().enumerate() {
                    self.ring[m][(at + k) & (RING - 1)] += g * v;
                }
            }
            self.pending = self.pending.max(s.wait[0].max(s.wait[1]) as usize + n);
        }
        if self.pending == 0 {
            self.level = self.c.level;
            return;
        }
        if self.level <= 0.0 && self.c.level <= 0.0 {
            // Nobody hears it: stop working it out.
            self.silence();
            return;
        }
        let step = (self.c.level - self.level) / n as f32;
        for k in 0..n {
            let at = (self.head + k) & (RING - 1);
            self.level += step;
            l[k] += self.level * std::mem::take(&mut self.ring[0][at]);
            r[k] += self.level * std::mem::take(&mut self.ring[1][at]);
        }
        self.level = self.c.level;
        self.head = (self.head + n) & (RING - 1);
        self.pending = self.pending.saturating_sub(n);
    }
}

/// Everybody.
pub fn assemble(fs: f64) -> Vec<Section> {
    ALL.iter().map(|&k| Section::new(k, fs)).collect()
}

pub const SECTIONS: usize = KINDS;
