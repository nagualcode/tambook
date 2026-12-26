//! The group playing by itself: twelve rhythms of Bahia, everything that
//! interrupts them, and somebody in front to conduct it.
//!
//! The conductor counts in beats, the host's when the host is counting. A
//! key is a gesture of his: it brings in a part of the rhythm, a turn, a
//! break, or one section alone, for as long as it is held. Nobody who comes in
//! has to find the beat; it is already there.
//!
//! What is written ([`score`], [`turns`]) is only the half of it. Weak
//! strokes come and go, and the one in front talks between the others, more
//! towards the end of a phrase. All of that hangs on the place in the song
//! and on nothing else: the same bar is played the same way whenever it
//! comes by, and what was heard is what is bounced.

mod score;
mod turns;

use super::bloco::{SECTIONS, Who};
use super::design::{ALL, Kind};
use super::rng::Rng;
use super::strike::Stroke;
use score::{Line, TICKS};
pub use score::{RHYTHMS, Rhythm, STEPS};
use turns::{BREAKS, CALLS, ENDINGS, HALF, INTROS, SAYS, SHORT, Turn, WHOLE};

/// Ticks in a bar.
const BAR: i64 = 4 * TICKS as i64;
/// Ticks in a sixteenth.
const SIXTEENTH: usize = TICKS / 4;

/// Beats closer than this are the same beat, however they were added up.
const SAME: f64 = 1e-6;

/// How far off its place each sixteenth of a beat is, beats: the & comes
/// early, and takes its neighbours along. Counted on the recordings of
/// docs/ACOUSTICS.md.
const EARLY: [f64; 5] = [0.0, -0.010, -0.032, -0.024, 0.0];

/// Auto: eight phrases of four bars, and round again. The part, whether a
/// break opens it, and how it ends.
const FORM: [(usize, bool, Way); 8] = [(0, false, Way::Short), (1, false, Way::Half), (2, false, Way::Short), (2, false, Way::Whole), (1, true, Way::Short), (0, false, Way::Half), (2, false, Way::Short), (2, false, Way::Whole)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    Short,
    Half,
    Whole,
    Break,
}

impl Way {
    fn of(n: u8) -> Self {
        [Self::Short, Self::Half, Self::Whole][n.min(2) as usize]
    }

    /// The `n`th of the kind that this rhythm likes.
    fn pick(self, r: &Rhythm, n: i64) -> &'static Turn {
        let (list, all): (&[u8], &'static [Turn]) = match self {
            Self::Short => (r.ways.short, &SHORT),
            Self::Half => (r.ways.half, &HALF),
            Self::Whole => (r.ways.whole, &WHOLE),
            Self::Break => (r.ways.breaks, &BREAKS),
        };
        &all[list[n.rem_euclid(list.len() as i64) as usize] as usize]
    }
}

/// A turn being played: which, the beat of it we are on, the beat it was
/// taken up at and the one it is over at.
#[derive(Clone, Copy)]
struct Turning {
    turn: &'static Turn,
    way: Option<Way>,
    at: usize,
    from: usize,
    long: usize,
    force: f32,
}

/// What a section is told on a tick: a letter for everybody, one for whoever
/// is in front, and how hard.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Word {
    all: u8,
    lead: u8,
    force: f32,
}

/// The stroke, the drum and the arm behind a letter for everybody.
fn blow(kind: Kind, c: u8) -> Option<(Stroke, Who, f32)> {
    use Kind::{Agogo, Bacurinha, Bloco, Caixa, Repique, Timbau, Virado};
    use Stroke::{Accent, Bass, Buzz, Muted, Open, Slap};
    Some(match (kind, c) {
        (_, b'.') => return None,
        (_, b',') => (Open, Who::All, 0.41),
        (Repique | Bacurinha | Caixa, b'X') => (Accent, Who::All, 0.92),
        (Repique | Bacurinha | Caixa, b'r') => (Buzz, Who::All, 0.66),
        (Repique | Bacurinha | Caixa, b'R') => (Buzz, Who::All, 1.0),
        (Bloco, b'X') => (Accent, Who::All, 0.88),
        (Timbau, b'S') => (Slap, Who::All, 0.97),
        (Timbau, b's') => (Slap, Who::All, 0.80),
        (Timbau, b'+') => (Bass, Who::All, 0.84),
        (Timbau, b'O') => (Open, Who::All, 0.95),
        (Timbau, _) => (Open, Who::All, 0.80),
        (Agogo, b'H') => (Open, Who::Rack(1), 0.88),
        (Agogo, b'L') => (Open, Who::Rack(0), 0.84),
        (Agogo, b'+') => (Muted, Who::Rack(2), 0.80),
        (Agogo, _) => (Open, Who::Rack(2), 0.86),
        (Virado, b'1'..=b'3') => (Open, Who::Rack(c - b'1'), 0.92),
        (Virado, b'a'..=b'c') => (Open, Who::Rack(c - b'a'), 0.70),
        (_, b'X') => (Open, Who::All, 0.95),
        _ => (Open, Who::All, 0.70),
    })
}

/// The same for the one in front.
fn solo(kind: Kind, c: u8) -> Option<(Stroke, Who, f32)> {
    use Stroke::{Accent, Bass, Open, Slap};
    Some(match (kind, c) {
        (Kind::Repique, b'L') => (Accent, Who::Lead, 0.97),
        (Kind::Repique, b'l') => (Open, Who::Lead, 0.80),
        (Kind::Timbau, b'L') => (Slap, Who::Lead, 0.97),
        (Kind::Timbau, b'l') => (Open, Who::Lead, 0.86),
        (Kind::Timbau, b'b') => (Bass, Who::Lead, 0.88),
        _ => return None,
    })
}

/// What a section has for the blow that everybody lands on.
fn landing(r: &Rhythm, kind: Kind) -> u8 {
    match kind {
        Kind::Timbau => b'S',
        Kind::Agogo if r.rings() => b'H',
        Kind::Agogo => b'o',
        Kind::Virado => b'1',
        _ => b'X',
    }
}

/// The line a turn has for a section.
fn voice(t: &'static Turn, kind: Kind) -> &'static Line {
    match kind {
        Kind::Repique | Kind::Bacurinha => &t.high,
        Kind::Caixa => &t.caixa,
        Kind::Timbau => &t.timbau,
        Kind::Dobra | Kind::Virado => &t.dobra,
        Kind::FundoII | Kind::FundoI => &t.fundos,
        Kind::Agogo | Kind::Bloco => &t.irons,
    }
}

impl Turn {
    fn beats(&self) -> usize {
        [&self.high, &self.caixa, &self.timbau, &self.dobra, &self.fundos, &self.irons].into_iter().map(Line::beats).max().unwrap_or(4).max(4)
    }
}

/// What a key means to the group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    /// Four bars that lead in: the &, and turns into it.
    Intro,
    /// One repique asks, the group answers.
    Call,
    A,
    B,
    Full,
    /// Turns: of a beat, of two, of a whole bar.
    Fill(u8),
    /// Two bars that everybody knows.
    Break,
    /// Hands off, and back in on the beat.
    Stop,
    /// The last bar, the one after it, and silence.
    End,
    /// The whole performance, four bars at a time.
    Auto,
    /// One section, alone or with the others.
    Only(Kind),
}

impl Cue {
    /// Says what the whole group is at.
    fn is_whole(self) -> bool {
        matches!(self, Self::A | Self::B | Self::Full | Self::Auto | Self::Intro | Self::Call)
    }

    /// Goes over the top of that.
    fn is_turn(self) -> bool {
        matches!(self, Self::Fill(_) | Self::Break)
    }
}

/// The keys of the group: the left hand has everybody, the right hand one
/// section at a time, and above E3 the drums answer blow by blow as always.
pub const CUES: [(u8, Cue, &str); 22] = [
    (36, Cue::A, "A"),
    (37, Cue::Intro, "Intro"),
    (38, Cue::B, "B"),
    (39, Cue::Auto, "Auto"),
    (40, Cue::Full, "Full"),
    (41, Cue::Fill(0), "Fill 1"),
    (42, Cue::Break, "Break"),
    (43, Cue::Fill(1), "Fill 2"),
    (44, Cue::Stop, "Stop"),
    (45, Cue::Fill(2), "Fill 3"),
    (46, Cue::Call, "Call"),
    (47, Cue::End, "End"),
    (48, Cue::Only(Kind::FundoII), "Fundo II"),
    (50, Cue::Only(Kind::FundoI), "Fundo I"),
    (52, Cue::Only(Kind::Dobra), "Dobra"),
    (53, Cue::Only(Kind::Virado), "Virado"),
    (55, Cue::Only(Kind::Repique), "Repique"),
    (57, Cue::Only(Kind::Bacurinha), "Bacurinha"),
    (59, Cue::Only(Kind::Caixa), "Caixa"),
    (60, Cue::Only(Kind::Timbau), "Timbau"),
    (62, Cue::Only(Kind::Agogo), "Agogô"),
    (64, Cue::Only(Kind::Bloco), "Bloco"),
];

/// Notes below this belong to the group when there is one.
pub const FREE_FROM: u8 = 65;

pub fn cue(note: u8) -> Option<Cue> {
    CUES.iter().find(|c| c.0 == note).map(|c| c.1)
}

/// Where the host is in the song.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Song {
    pub playing: bool,
    /// Quarter notes since the beginning, and at the start of this bar.
    pub beats: f64,
    pub bar: f64,
    /// Quarter notes in a bar.
    pub meter: f64,
    pub bpm: f64,
}

/// A blow for the engine, `wait` samples from the start of the stretch.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    pub kind: Kind,
    pub stroke: Stroke,
    pub who: Who,
    pub velocity: f32,
    pub wait: u32,
}

#[derive(Clone, Copy, PartialEq)]
struct Held {
    note: u8,
    cue: Cue,
    force: f32,
    /// The bar it went down in, and what it counts its turns from.
    since: i64,
    turns: i64,
    /// The ticks it is good for. A key is good while it is down; a pad waits
    /// for the bar line, and one that leads somewhere is over when it is there.
    from: i64,
    till: i64,
    /// Finger, pedal, or a pad on the screen.
    finger: bool,
    pedal: bool,
    pad: bool,
}

impl Held {
    fn is_good(&self, k: i64) -> bool {
        self.from <= k && k < self.till
    }
}

const HELD: usize = 24;
const NOBODY: Held = Held { note: 0, cue: Cue::Stop, force: 0.0, since: 0, turns: 0, from: i64::MIN, till: i64::MAX, finger: false, pedal: false, pad: false };

/// What the picture wants to know.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    /// The sixteenth being played, or −1.
    pub step: i32,
    /// 0 … 2, or −1 when the group as such is silent.
    pub part: i32,
    /// 0 … 2 for the fills, 3 for a break, −1 for neither.
    pub fill: i32,
    pub bpm: f32,
}

pub struct Conductor {
    fs: f64,
    held: [Held; HELD],
    count: usize,
    pedal: bool,
    /// Where we are, in beats, and how many beats a sample is.
    at: f64,
    pace: f64,
    /// Somebody is counting.
    counting: bool,
    /// The host is.
    host: bool,
    /// Where it last said it was, beats.
    heard: f64,
    /// Samples of this stretch already conducted.
    done: u32,
    /// The last tick given out.
    last: i64,
    /// The bar line a turn has just led to, and whether it was a long one.
    lands: Option<(i64, bool)>,
    /// With nobody counting for us, how often we have begun: no two alike.
    begun: i64,
    /// End: the bar that closes it, and what brought it.
    closing: Option<(i64, f32)>,
    rng: Rng,
    /// How loosely it is played, 0 … 2: the spread of a section around the
    /// beat, and what people add and leave out. At 0 it is as written.
    pub loose: f32,
    shown: Shown,
}

impl Conductor {
    pub fn new(fs: f64) -> Self {
        Self {
            fs,
            held: [NOBODY; HELD],
            count: 0,
            pedal: false,
            at: 0.0,
            pace: 0.0,
            counting: false,
            host: false,
            heard: f64::NAN,
            done: 0,
            last: i64::MIN,
            lands: None,
            begun: 0,
            closing: None,
            rng: Rng::new(0x0DA),
            loose: 1.0,
            shown: Shown { step: -1, part: -1, fill: -1, bpm: 0.0 },
        }
    }

    pub fn shown(&self) -> Shown {
        self.shown
    }

    /// Everybody lets go.
    pub fn stop(&mut self) {
        self.count = 0;
        self.pedal = false;
        self.closing = None;
        self.lands = None;
        self.counting = false;
        self.last = i64::MIN;
        self.shown = Shown { step: -1, part: -1, fill: -1, bpm: self.shown.bpm };
    }

    pub fn is_silent(&self) -> bool {
        self.count == 0 && self.closing.is_none()
    }

    /// At the start of what the host asks for: where it is, and the tempo to
    /// go by when it does not say.
    pub fn locate(&mut self, song: Song, own: Option<f64>, natural: f64) {
        let bpm = own.unwrap_or(if song.bpm > 1.0 { song.bpm } else { natural }).clamp(20.0, 400.0);
        self.pace = bpm / 60.0 / self.fs;
        self.shown.bpm = bpm as f32;
        // With a tempo of its own the group keeps its own count as well; and
        // a host that says it plays and never moves is not counting.
        let moves = song.beats != self.heard;
        self.heard = song.beats;
        self.host = song.playing && own.is_none() && moves;
        if self.host {
            // Bars of four beats start where the host says they do; two of
            // its bars of two make one of ours.
            let bar = if song.meter == 2.0 { 2.0 } else { 4.0 };
            let there = song.beats - (song.bar - bar * (song.bar / bar).floor());
            if !self.counting || (there - self.at).abs() > 1e-3 {
                if (there - self.at).abs() > 0.2 {
                    self.last = i64::MIN;
                    self.lands = None;
                    // For a key it is another place in the song; a pad has
                    // only been told a different number.
                    let (bar, moved) = (self.bar(there), ((there - self.at) / 4.0).round() as i64);
                    for h in &mut self.held[..self.count] {
                        if h.pad {
                            h.since += moved;
                            h.from = h.from.saturating_add(moved * BAR);
                            h.till = h.till.saturating_add(moved * BAR);
                        } else {
                            h.since = h.since.min(bar);
                        }
                    }
                }
                self.at = there;
            }
            self.counting = true;
        }
    }

    /// The last one of its kind that is good on tick `k`.
    fn top(&self, k: i64, f: impl Fn(Cue) -> bool) -> Option<Held> {
        self.held[..self.count].iter().rev().find(|h| f(h.cue) && h.is_good(k)).copied()
    }

    fn bar(&self, at: f64) -> i64 {
        (at / 4.0 + 1e-9).floor() as i64
    }

    /// The bar somebody who does something now has in mind: a hair before
    /// the line, it is the next one. A note on the line may well arrive a
    /// sample ahead of it.
    fn bar_meant(&self) -> i64 {
        self.bar(self.at + 0.25)
    }

    /// 0 … 1, always the same for the same place in the song.
    fn toss(&self, bar: i64, place: usize, what: usize) -> f32 {
        let mut x = (bar + 7919 * self.begun * i64::from(!self.host)) as u64;
        x = (x << 16 | (place << 8 | what) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x = (x ^ x >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ x >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ x >> 31) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Auto: the part that `gone` bars from the start belong to, and the turn
    /// on this beat of it, if any.
    fn page(r: &Rhythm, gone: i64, beat: usize, force: f32) -> (usize, Option<Turning>) {
        let (phrase, bar) = (gone.div_euclid(4), gone.rem_euclid(4) as usize);
        let place = phrase.rem_euclid(FORM.len() as i64) as usize;
        let (part, opens, ends) = FORM[place];
        // The lists go round, so that nobody hears the same one twice running.
        let nth = |way: Way| {
            let uses = |to: usize| FORM[..to].iter().filter(|f| if way == Way::Break { f.1 } else { f.2 == way }).count() as i64;
            phrase.div_euclid(FORM.len() as i64) * uses(FORM.len()) + uses(place)
        };
        let turning = |way: Way, at: usize, from: usize| {
            let turn = way.pick(r, nth(way));
            Some(Turning { turn, way: Some(way), at, from, long: turn.beats(), force })
        };
        let from = match ends {
            Way::Short => 3,
            Way::Half => 2,
            _ => 0,
        };
        let turn = if opens && bar < 2 {
            turning(Way::Break, 4 * bar + beat, 0)
        } else if bar == 3 && beat >= from {
            turning(ends, beat, from)
        } else {
            None
        };
        (part, turn)
    }

    /// What the group as a whole is at on tick `k`: the part, the turn over
    /// it, and how hard. Nothing if nobody has called the whole group.
    fn page_at(&self, r: &Rhythm, k: i64) -> Option<(usize, Option<Turning>, f32)> {
        let (bar, beat) = (k.div_euclid(BAR), k.rem_euclid(BAR) as usize / TICKS);
        let whole = self.top(k, Cue::is_whole);
        let long = |turn: &'static Turn, h: Held, way: Option<Way>| {
            let long = turn.beats();
            Some(Turning { turn, way, at: (4 * (bar - h.since)).rem_euclid(long as i64) as usize + beat, from: 0, long, force: h.force })
        };
        let (part, mut turn, force) = match whole {
            None => (1, None, 1.0),
            Some(h) => match h.cue {
                Cue::A => (0, None, h.force),
                Cue::Full => (2, None, h.force),
                Cue::Auto => {
                    let (part, turn) = Self::page(r, bar - h.since, beat, h.force);
                    (part, turn, h.force)
                }
                Cue::Intro => (1, long(&INTROS[r.ways.intro as usize], h, None), h.force),
                Cue::Call => {
                    let round = h.turns + (bar - h.since).div_euclid(4);
                    (1, long(&CALLS[r.ways.calls[round.rem_euclid(r.ways.calls.len() as i64) as usize] as usize], h, None), h.force)
                }
                _ => (1, None, h.force),
            },
        };
        let over = self.top(k, Cue::is_turn);
        if let Some(h) = over {
            turn = match h.cue {
                Cue::Fill(n) => long(Way::of(n).pick(r, h.turns + bar - h.since), h, Some(Way::of(n))),
                _ => long(Way::Break.pick(r, h.turns + (bar - h.since).div_euclid(2)), h, Some(Way::Break)),
            };
        }
        whole.or(over).map(|h| (part, turn, if whole.is_some() { force } else { h.force }))
    }

    /// Whether whoever is weak today plays all the same.
    fn vary(&self, r: &Rhythm, kind: Kind, c: u8, bar: i64, step: usize) -> u8 {
        use Kind::{Bacurinha, Caixa, Dobra, FundoI, FundoII, Repique, Timbau};
        let odds = |x: f32| self.toss(bar, step, kind as usize) < x * self.loose;
        match (kind, c) {
            (Repique | Bacurinha | Caixa | Dobra, b'x') if odds(0.10) => b',',
            (Repique | Caixa | Dobra, b',') if odds(0.16) => b'.',
            (Repique | Caixa, b'.') if odds(0.08) => b',',
            (Dobra, b'.') if !step.is_multiple_of(4) && odds(0.05) => b',',
            (Timbau, b'o' | b's') if !step.is_multiple_of(4) && odds(0.08) => b',',
            (Timbau, b'.') if odds(0.14) => b',',
            // Whoever has the one steps up to it.
            (FundoII | FundoI, b'.') if step == 15 && r.at(kind, 0, 0, 0) == b'X' && odds(0.16) => b'x',
            _ => c,
        }
    }

    /// What the one in front of `kind` puts in between.
    fn says(&self, kind: Kind, part: usize, bar: i64, beat: usize, tick: usize) -> u8 {
        let who = match kind {
            Kind::Repique => 0,
            Kind::Timbau => 1,
            _ => return b'.',
        };
        // A bar each, more or less, and more towards the end of the phrase.
        let turn = if (bar + who as i64).rem_euclid(2) == 0 { 1.0 } else { 0.35 };
        let p = [0.12, 0.24, 0.34][part.min(2)] * [0.6, 1.0, 0.7, 1.5][beat] * [0.6, 1.0, 0.8, 1.4][bar.rem_euclid(4) as usize];
        if self.toss(bar, beat, 32 + who) >= p * turn * self.loose {
            return b'.';
        }
        let known = [3, 6, SAYS[who].len()][part.min(2)];
        SAYS[who][(self.toss(bar, beat, 40 + who) * known as f32) as usize].at(0, tick)
    }

    /// The rhythm itself, as people play it.
    fn groove(&self, r: &Rhythm, kind: Kind, part: usize, bar: i64, tick: usize, force: f32) -> Word {
        let (beat, t) = (tick / TICKS, tick % TICKS);
        let c = r.at(kind, part, (4 * bar).rem_euclid(16) as usize + beat, t);
        let all = if self.loose > 0.0 && t.is_multiple_of(SIXTEENTH) { self.vary(r, kind, c, bar, tick / SIXTEENTH) } else { c };
        let lead = if self.loose > 0.0 { self.says(kind, part, bar, beat, t) } else { b'.' };
        Word { all, lead, force }
    }

    /// A turn, where it has something of its own for this section.
    fn turned(&self, x: &Turning, kind: Kind, tick: usize) -> Option<Word> {
        let t = tick % TICKS;
        let c = voice(x.turn, kind).at(x.at, t);
        if c == b'=' {
            return None;
        }
        let gone = (x.at.saturating_sub(x.from) as f32 + t as f32 / TICKS as f32) / (x.long - x.from) as f32;
        let force = x.force * (x.turn.grow + (1.05 - x.turn.grow) * gone);
        let (all, lead) = match (kind, c) {
            (Kind::Repique | Kind::Timbau, b'L' | b'l' | b'b') => (b'.', c),
            (Kind::Bacurinha, b'L' | b'l') => (b'.', b'.'),
            (Kind::FundoII, b'2') | (Kind::FundoI, b'1') => (b'X', b'.'),
            (Kind::FundoII | Kind::FundoI, b'1' | b'2') => (b'.', b'.'),
            // The rack runs down its three drums.
            (Kind::Virado, b'X') => (b"3221"[t / SIXTEENTH], b'.'),
            (Kind::Virado, b'x') => (b"cbba"[t / SIXTEENTH], b'.'),
            (Kind::Virado, _) => (b'.', b'.'),
            _ => (c, b'.'),
        };
        Some(Word { all, lead, force })
    }

    /// What `kind` is told on tick `k`, or nothing if it is not in at all.
    /// `on`: it goes with the group.
    fn word(&self, r: &Rhythm, kind: Kind, k: i64, on: bool) -> Option<Word> {
        let (bar, tick) = (k.div_euclid(BAR), k.rem_euclid(BAR) as usize);
        let (beat, t) = (tick / TICKS, tick % TICKS);
        // The last bar, once it is there; until then everybody goes on.
        if let Some((last, force)) = self.closing
            && bar >= last
        {
            if !on || bar > last + 1 {
                return None;
            }
            if bar == last + 1 {
                return Some(Word { all: if tick == 0 { landing(r, kind) } else { b'.' }, lead: b'.', force: 1.08 * force });
            }
            let turn = &ENDINGS[r.ways.ending as usize];
            return self.turned(&Turning { turn, way: None, at: beat, from: 0, long: 4, force }, kind, tick);
        }
        if self.top(k, |c| c == Cue::Stop).is_some() {
            return None;
        }
        let alone = self.top(k, |c| c == Cue::Only(kind));
        let page = self.page_at(r, k);
        let (part, turn, force) = match (page, alone) {
            (Some(p), _) if on => p,
            (p, Some(h)) => {
                // Alone, the harder the key the fuller the part; a note drawn
                // with a mouse is somewhere in the middle. It goes along with
                // a turn, not with a part.
                let part = if h.force < 0.60 {
                    0
                } else if h.force < 0.92 {
                    1
                } else {
                    2
                };
                (part, p.and_then(|p| p.1).filter(|_| self.top(k, Cue::is_turn).is_some()), h.force)
            }
            _ => return None,
        };
        let mut w = turn.and_then(|x| self.turned(&x, kind, tick)).unwrap_or_else(|| {
            // Four bars breathe.
            let breath = 1.0 + self.loose.min(1.0) * [0.02, -0.03, 0.0, 0.03][bar.rem_euclid(4) as usize];
            self.groove(r, kind, part, bar, tick, force * breath)
        });
        // Where a turn has led to, everybody lands.
        if let Some((there, long)) = self.lands
            && there == k
            && t == 0
            && (long || !matches!(kind, Kind::FundoII | Kind::FundoI | Kind::Dobra | Kind::Virado))
        {
            w = Word { all: landing(r, kind), lead: b'.', force: 1.06 * force };
        }
        Some(w)
    }

    fn give(&mut self, r: &Rhythm, kind: Kind, k: i64, on: bool, wait: u32, give: &mut impl FnMut(Order)) {
        let Some(w) = self.word(r, kind, k, on) else { return };
        for (stroke, who, v) in [blow(kind, w.all), solo(kind, w.lead)].into_iter().flatten() {
            let v = v * w.force * (0.94 + 0.11 * self.rng.uniform() as f32);
            // A section is one breath early or late now and then.
            let late = 0.0022 * f64::from(self.loose) * self.rng.uniform() * self.fs;
            give(Order { kind, stroke, who, velocity: v.clamp(0.02, 1.0), wait: wait + late as u32 });
        }
    }

    fn onset(k: i64) -> f64 {
        let (n, part) = (k.rem_euclid(TICKS as i64) as usize / SIXTEENTH, k.rem_euclid(SIXTEENTH as i64) as f64 / SIXTEENTH as f64);
        k as f64 / TICKS as f64 + EARLY[n] + (EARLY[n + 1] - EARLY[n]) * part
    }

    /// Conduct up to sample `to` of this stretch.
    pub fn advance(&mut self, to: u32, r: &Rhythm, on: &[bool; SECTIONS], give: &mut impl FnMut(Order)) {
        if to <= self.done || !self.counting {
            self.done = self.done.max(to);
            return;
        }
        let end = self.at + f64::from(to - self.done) * self.pace;
        if self.is_silent() {
            self.shown.step = -1;
            self.shown.part = -1;
            self.shown.fill = -1;
            self.lands = None;
            if !self.host {
                self.counting = false;
            }
            self.at = end;
            self.done = to;
            return;
        }
        let mut k = (self.at * TICKS as f64).floor() as i64 - 1;
        while Self::onset(k) < end - SAME {
            let t = Self::onset(k);
            if t >= self.at - SAME && k > self.last {
                self.last = k;
                let wait = self.done + ((t - self.at) / self.pace).round() as u32;
                for kind in ALL {
                    self.give(r, kind, k, on[kind as usize], wait, give);
                }
                self.turn_page(r, k);
                if self.held[..self.count].iter().any(|h| h.till <= k + 1) {
                    self.held[..self.count].iter_mut().for_each(|h| h.pad &= h.till > k + 1);
                    self.sweep();
                }
                if let Some((bar, _)) = self.closing
                    && k.div_euclid(BAR) > bar
                {
                    // That was it.
                    self.closing = None;
                    self.count = 0;
                    break;
                }
            }
            k += 1;
        }
        self.at = end;
        self.done = to;
    }

    /// The next stretch counts its samples from zero again.
    pub fn next_stretch(&mut self) {
        self.done = 0;
    }

    /// After tick `k`: what there is to see, and where it leads.
    fn turn_page(&mut self, r: &Rhythm, k: i64) {
        self.shown.step = (k.rem_euclid(BAR) as usize / SIXTEENTH) as i32;
        if k.rem_euclid(SIXTEENTH as i64) != 0 {
            return;
        }
        let whole = self.top(k, Cue::is_whole).filter(|h| !matches!(h.cue, Cue::Intro | Cue::Call));
        let page = self.page_at(r, k);
        self.shown.part = page.filter(|_| whole.is_some()).map_or(-1, |p| p.0 as i32);
        let turn = page.and_then(|p| p.1);
        self.shown.fill = turn.and_then(|x| x.way).map_or(-1, |w| w as i32);
        // Every turn ends on a bar line.
        let next = (k.div_euclid(BAR) + 1) * BAR;
        self.lands = turn.filter(|x| x.at + 1 == x.long && self.closing.is_none()).map(|x| (next, x.way != Some(Way::Short)));
    }

    /// A key goes down at sample `wait` (call [`Self::advance`] first).
    pub fn press(&mut self, note: u8, velocity: f32, pad: bool, r: &Rhythm, on: &[bool; SECTIONS], give: &mut impl FnMut(Order)) {
        let Some(cue) = cue(note) else { return };
        if !self.counting {
            // The first gesture is the one.
            self.at = 0.0;
            self.last = i64::MIN;
            self.counting = true;
            self.begun += 1;
        }
        if self.closing.is_some() {
            self.closing = None;
            self.count = 0;
        }
        let force = 0.62 + 0.42 * velocity.clamp(0.0, 1.0);
        // The last sixteenth that has begun.
        let six = SIXTEENTH as i64;
        let mut k = ((self.at * 4.0).floor() as i64 + 1) * six;
        while Self::onset(k) > self.at + SAME {
            k -= six;
        }
        let before: [bool; SECTIONS] = std::array::from_fn(|s| self.word(r, ALL[s], k, on[s]).is_some());
        if cue == Cue::End {
            self.closing = Some((self.bar_meant(), force));
        } else if pad {
            self.press_pad(note, cue, force, k);
        } else {
            self.hold(Held { note, cue, force, since: self.bar_meant(), finger: true, ..NOBODY });
        }
        // A hair late is still on the beat: whoever was silent plays the
        // sixteenth that has just gone by.
        let late = 4.0 * (self.at - Self::onset(k));
        if (-1e-3..0.42).contains(&late) && (late > 4.0 * SAME || k <= self.last) {
            for s in 0..SECTIONS {
                if !before[s] {
                    self.give(r, ALL[s], k, on[s], self.done, give);
                }
            }
            self.last = self.last.max(k);
            self.turn_page(r, k);
        }
    }

    /// The latest is on top of the others.
    fn hold(&mut self, h: Held) {
        if let Some(i) = (0..self.count).find(|i| self.held[*i].note == h.note) {
            self.held.copy_within(i + 1..self.count, i);
            self.count -= 1;
        }
        if self.count == HELD {
            self.held.copy_within(1.., 0);
            self.count -= 1;
        }
        // Which turn it is goes by the place in the song, so that it is the
        // same one next time; with no song, by how often we began.
        let turns = if self.host { h.since.div_euclid(4) + h.since.rem_euclid(4) } else { self.begun - 1 + h.since };
        self.held[self.count] = Held { turns, ..h };
        self.count += 1;
    }

    /// A pad on the screen, where nobody can be expected to click on the
    /// beat: a part waits for the bar line, a turn leads to the next one and
    /// is over, and after a way in there is something to have come into.
    fn press_pad(&mut self, note: u8, cue: Cue, force: f32, k: i64) {
        let playing = self.held[..self.count].iter().any(|h| h.is_good(k) && (h.cue.is_whole() || h.cue.is_turn()));
        let line = if playing { self.bar(self.at) + i64::from(self.at.rem_euclid(4.0) > SAME) } else { self.bar_meant() };
        let from = if playing { line * BAR } else { i64::MIN };
        let pad = Held { note, cue, force, since: line, from, pad: true, ..NOBODY };
        match cue {
            Cue::Fill(_) => {
                let bar = self.bar_meant();
                self.hold(Held { since: bar, from: i64::MIN, till: (bar + 1) * BAR, ..pad });
            }
            Cue::Break => self.hold(Held { till: (line + 2) * BAR, ..pad }),
            Cue::Intro | Cue::Call => {
                let till = (line + 4) * BAR;
                if !self.held[..self.count].iter().any(|h| h.cue.is_whole() && h.till == i64::MAX) {
                    self.hold(Held { note: 39, cue: Cue::Auto, since: line + 4, from: till, ..pad });
                }
                self.hold(Held { till, ..pad });
            }
            c if c.is_whole() => {
                let others = self.held[..self.count].iter_mut().filter(|h| h.pad && h.cue.is_whole());
                others.for_each(|h| h.till = h.till.min(if playing { line * BAR } else { k }));
                self.hold(pad);
            }
            _ => self.hold(Held { from: i64::MIN, ..pad }),
        }
    }

    pub fn release(&mut self, note: u8) {
        for h in &mut self.held[..self.count] {
            if h.note == note && h.finger {
                h.finger = false;
                h.pedal = self.pedal;
            }
        }
        self.sweep();
    }

    pub fn pedal(&mut self, down: bool) {
        self.pedal = down;
        if !down {
            self.held[..self.count].iter_mut().for_each(|h| h.pedal = false);
            self.sweep();
        }
    }

    /// Pads on the screen stay down until touched again. True if it did.
    pub fn lift_pad(&mut self, note: u8) -> bool {
        let mut any = false;
        for h in &mut self.held[..self.count] {
            any |= h.note == note && h.pad;
            h.pad &= h.note != note;
        }
        // Nobody is left waiting for a way in that is not coming.
        let next = self.last.saturating_add(1);
        if any && !self.held[..self.count].iter().any(|h| (h.finger || h.pedal || h.pad) && h.is_good(next)) {
            self.held[..self.count].iter_mut().for_each(|h| h.pad = false);
        }
        self.sweep();
        any
    }

    /// Bit per entry of [`CUES`]: what is held, for the picture.
    pub fn lit(&self) -> u32 {
        let mut b = 0;
        for (i, c) in CUES.iter().enumerate() {
            if self.held[..self.count].iter().any(|h| h.note == c.0) || (c.1 == Cue::End && self.closing.is_some()) {
                b |= 1 << i;
            }
        }
        b
    }

    fn sweep(&mut self) {
        let mut n = 0;
        for i in 0..self.count {
            let h = self.held[i];
            if h.finger || h.pedal || h.pad {
                self.held[n] = h;
                n += 1;
            }
        }
        self.count = n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f64 = 48_000.0;
    const BEAT: u64 = 24_000;
    const ALL_ON: [bool; SECTIONS] = [true; SECTIONS];

    struct Take {
        meter: f64,
        from: f64,
        beats: f64,
        block: u32,
        playing: bool,
        loose: f32,
    }

    impl Default for Take {
        fn default() -> Self {
            Self { meter: 4.0, from: 0.0, beats: 16.0, block: 256, playing: true, loose: 0.0 }
        }
    }

    impl Take {
        /// Orders over so many beats at 120; `keys`: (beat, note, down).
        fn play(&self, r: &Rhythm, keys: &[(f64, u8, bool)]) -> Vec<(u64, Order)> {
            let mut c = Conductor::new(FS);
            c.loose = self.loose;
            let (mut out, mut t) = (Vec::new(), 0u64);
            let per = BEAT as f64;
            while (t as f64) < self.beats * per {
                c.next_stretch();
                let b = self.from + t as f64 / per;
                c.locate(Song { playing: self.playing, beats: b, bar: (b / self.meter).floor() * self.meter, meter: self.meter, bpm: 120.0 }, None, 100.0);
                for &(kb, note, down) in keys {
                    let s = (kb * per).round() as u64;
                    if s >= t && s < t + u64::from(self.block) {
                        c.advance((s - t) as u32, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                        if down { c.press(note, 1.0, false, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o))) } else { c.release(note) }
                    }
                }
                c.advance(self.block, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                t += u64::from(self.block);
            }
            // The last block may run over.
            out.retain(|(t, _)| (*t as f64) < self.beats * per - 1.0);
            out
        }
    }

    fn play(r: &Rhythm, from: f64, beats: f64, block: u32, playing: bool, keys: &[(f64, u8, bool)]) -> Vec<(u64, Order)> {
        Take { from, beats, block, playing, ..Take::default() }.play(r, keys)
    }

    /// Strokes written for two bars of a part.
    fn count(r: &Rhythm, part: usize) -> usize {
        ALL.iter().map(|k| (0..8 * TICKS).filter(|t| r.at(*k, part, t / TICKS, t % TICKS) != b'.').count()).sum()
    }

    fn turns() -> Vec<(&'static str, &'static Turn)> {
        [("short", &SHORT[..]), ("half", &HALF), ("whole", &WHOLE), ("break", &BREAKS), ("call", &CALLS), ("intro", &INTROS), ("ending", &ENDINGS)].into_iter().flat_map(|(n, l)| l.iter().map(move |t| (n, t))).collect()
    }

    #[test]
    fn a_part_is_played_as_written() {
        for r in &RHYTHMS {
            for (note, part) in [(36, 0), (38, 1), (40, 2)] {
                // Two bars less a hair, so that the early ones of the third do not count.
                let o = play(r, 0.0, 7.95, 256, true, &[(0.0, note, true)]);
                assert_eq!(o.len(), count(r, part), "{} {part}", r.name);
            }
        }
    }

    #[test]
    fn a_host_that_counts_in_two_gets_the_whole_part() {
        for r in &RHYTHMS {
            let four = Take { beats: 15.9, ..Take::default() }.play(r, &[(0.0, 40, true)]);
            let two = Take { beats: 15.9, meter: 2.0, ..Take::default() }.play(r, &[(0.0, 40, true)]);
            assert_eq!(four.len(), two.len(), "{}", r.name);
            assert!(four.iter().zip(&two).all(|(a, b)| a.0 == b.0 && a.1.kind == b.1.kind && a.1.stroke == b.1.stroke));
        }
        // Counting in three, every bar starts at the beginning.
        let three = Take { beats: 9.0, meter: 3.0, ..Take::default() }.play(&RHYTHMS[0], &[(0.0, 40, true)]);
        for bar in 0..3 {
            assert!(three.iter().any(|(t, o)| o.kind == Kind::Repique && t.abs_diff(bar * 3 * BEAT) <= 1), "{bar}");
        }
    }

    #[test]
    fn the_block_size_is_nobodys_business() {
        let r = &RHYTHMS[0];
        let keys = [(0.0, 36, true), (3.3, 38, true), (9.02, 41, true), (10.0, 41, false), (13.1, 38, false), (17.0, 48, true), (20.0, 45, true), (24.0, 45, false), (28.0, 42, true)];
        for loose in [0.0, 1.0] {
            let go = |block| {
                let mut c = Take { beats: 36.0, block, loose, ..Take::default() }.play(r, &keys);
                // Who breathes when is a matter of taste.
                c.sort_by_key(|(t, o)| (*t / 300, o.kind as usize, o.stroke as usize));
                c
            };
            let (a, b) = (go(64), go(1024));
            assert_eq!(a.len(), b.len());
            for ((x, p), (y, q)) in a.iter().zip(&b).filter(|_| loose == 0.0) {
                assert!(x.abs_diff(*y) <= 1 && p.kind == q.kind && p.stroke == q.stroke, "{x} {p:?} / {y} {q:?}");
            }
        }
    }

    #[test]
    fn the_same_bar_is_played_the_same_way_every_time() {
        let r = &RHYTHMS[0];
        let take = |from: f64, key: u8| Take { from, beats: 32.0, loose: 1.0, ..Take::default() }.play(r, &[(0.0, key, true)]);
        let what = |o: &[(u64, Order)]| o.iter().map(|(_, o)| (o.kind as usize, o.stroke as usize, o.who)).collect::<Vec<_>>();
        for key in [36, 38, 40, 45] {
            assert_eq!(what(&take(16.0, key)), what(&take(16.0, key)));
        }
        // And no two bars alike.
        let o = take(0.0, 40);
        let bar = |n: u64| what(&o.iter().filter(|(t, _)| (*t + 1000) / (4 * BEAT) == n).copied().collect::<Vec<_>>());
        assert!((1..7).all(|n| bar(n) != bar(n + 1)));
    }

    #[test]
    fn a_late_finger_still_gets_the_one_and_an_early_one_waits_for_it() {
        let r = &RHYTHMS[0];
        let late = play(r, 8.0, 1.0, 128, true, &[(0.06, 36, true)]);
        assert!(late.iter().any(|(t, o)| o.kind == Kind::FundoII && *t < 2000), "nobody on the one");
        let early = play(r, 7.94, 1.0, 128, true, &[(0.0, 36, true)]);
        let first = early.iter().find(|(_, o)| o.kind == Kind::FundoII).unwrap().0;
        assert!((first as f64 - 0.06 * BEAT as f64).abs() < 3.0, "{first}");
    }

    #[test]
    fn without_a_host_the_first_key_is_the_one_and_silence_starts_again() {
        let r = &RHYTHMS[1];
        let o = play(r, 0.0, 12.0, 128, false, &[(1.0, 36, true), (3.5, 36, false), (7.3, 48, true)]);
        let fundo: Vec<u64> = o.iter().filter(|(_, o)| o.kind == Kind::FundoII).map(|(t, _)| *t).collect();
        assert_eq!(fundo[0], BEAT);
        assert_eq!(fundo[2], (7.3 * BEAT as f64) as u64, "{fundo:?}");
    }

    #[test]
    fn a_host_that_plays_and_never_moves_is_not_counting() {
        let r = &RHYTHMS[0];
        let mut c = Conductor::new(FS);
        c.loose = 0.0;
        let mut out = Vec::new();
        for block in 0..1500u64 {
            c.next_stretch();
            c.locate(Song { playing: true, beats: 0.0, bar: 0.0, meter: 4.0, bpm: 120.0 }, None, 100.0);
            if block == 100 {
                c.press(36, 1.0, false, r, &ALL_ON, &mut |o| out.push((block * 128, o)));
            }
            c.advance(128, r, &ALL_ON, &mut |o| out.push((block * 128 + u64::from(o.wait), o)));
        }
        // Seven beats and a bit since the key went down.
        let mut alone = play(r, 0.0, 8.0, 128, false, &[(100.0 * 128.0 / BEAT as f64, 36, true)]);
        alone.retain(|(t, _)| *t < 1500 * 128);
        out.retain(|(t, _)| *t < 1500 * 128);
        assert_eq!(out.len(), alone.len());
        assert!(out.iter().zip(&alone).all(|(a, b)| a.0.abs_diff(b.0) <= 1 && a.1.kind == b.1.kind));
    }

    #[test]
    fn the_end_is_the_end() {
        for r in &RHYTHMS {
            let o = play(r, 0.0, 24.0, 256, true, &[(0.0, 36, true), (5.0, 47, true)]);
            let last = o.iter().map(|(t, _)| *t).max().unwrap();
            assert_eq!(last, 8 * BEAT);
            assert_eq!(o.iter().filter(|(t, _)| *t == last).count(), SECTIONS);
        }
    }

    #[test]
    fn a_key_on_the_line_belongs_to_the_bar_after_it() {
        let r = &RHYTHMS[0];
        for early in [0.0, 1.0 / BEAT as f64, 0.04, 0.2] {
            // The last bar is a whole one, and nobody stops before it.
            let o = play(r, 0.0, 24.0, 256, true, &[(0.0, 40, true), (16.0 - early, 47, true)]);
            assert_eq!(o.iter().map(|(t, _)| *t).max().unwrap(), 20 * BEAT, "{early} beats early");
            assert!(o.iter().filter(|(t, _)| (16 * BEAT..20 * BEAT).contains(t)).count() > 40);
            // Auto: the turn is at the end of the fourth bar counted from there.
            let turned = |bar: u64, o: &[(u64, Order)]| o.iter().filter(|(t, o)| o.kind == Kind::Repique && *t > (4 * bar + 3) * BEAT + 100 && *t < (4 * bar + 4) * BEAT - 1200).count();
            let o = play(r, 0.0, 40.0, 256, true, &[(4.0 - early, 39, true)]);
            assert!(turned(4, &o) > turned(1, &o) && turned(1, &o) == turned(3, &o), "{early} beats early: {:?}", (1..6).map(|b| turned(b, &o)).collect::<Vec<_>>());
        }
    }

    #[test]
    fn auto_plays_every_kind_of_turn_and_repeats_none_too_soon() {
        for r in &RHYTHMS {
            let mut seen: Vec<(Option<Way>, *const Turn)> = Vec::new();
            for bar in 0..64 {
                if let Some(x) = Conductor::page(r, bar, 3, 1.0).1
                    && (x.way != Some(Way::Break) || x.at + 1 == x.long)
                {
                    seen.push((x.way, x.turn));
                }
            }
            for way in [Way::Short, Way::Half, Way::Whole, Way::Break] {
                let of: Vec<_> = seen.iter().filter(|s| s.0 == Some(way)).map(|s| s.1).collect();
                assert!(of.len() >= 2 && of.windows(2).all(|w| w[0] != w[1]), "{} {way:?}", r.name);
            }
        }
    }

    #[test]
    fn a_turn_lands() {
        // After any of them everybody is on the one, whoever was not there.
        for r in &RHYTHMS {
            for (note, bars) in [(43, 1u64), (45, 1), (42, 2), (37, 4), (46, 4)] {
                let end = 4.0 * bars as f64;
                let o = play(r, 0.0, end + 1.0, 256, true, &[(0.0, note, true), (end, note, false), (end, 36, true)]);
                let there = o.iter().filter(|(t, _)| t.abs_diff(4 * bars * BEAT) <= 1).count();
                assert_eq!(there, SECTIONS, "{} {note}", r.name);
            }
        }
    }

    #[test]
    fn a_stop_is_silent_and_comes_back_in_time() {
        let r = &RHYTHMS[0];
        let o = play(r, 0.0, 8.0, 256, true, &[(0.0, 40, true), (2.1, 44, true), (3.9, 44, false)]);
        assert!(!o.iter().any(|(t, _)| (52_000..93_000).contains(t)));
        assert!(o.iter().any(|(t, o)| o.kind == Kind::FundoII && *t == 4 * BEAT));
    }

    #[test]
    fn every_letter_is_a_blow_and_every_line_as_long_as_the_others() {
        for r in &RHYTHMS {
            for k in ALL {
                for p in 0..3 {
                    for t in 0..8 * TICKS {
                        let c = r.at(k, p, t / TICKS, t % TICKS);
                        assert_eq!(blow(k, c).is_none(), c == b'.', "{} {k:?} {}", r.name, c as char);
                    }
                }
            }
        }
        for (what, t) in turns() {
            for (known, line) in [("Xx,rRlL.=", &t.high), ("Xx,rR.=", &t.caixa), ("SsOo+,lLb.=", &t.timbau), ("Xx,.=", &t.dobra), ("Xx,12.=", &t.fundos), (".", &t.irons)] {
                assert!(line.letters().all(|c| known.as_bytes().contains(&c)), "{what}: {}", line.letters().map(char::from).collect::<String>());
                assert!([0, t.beats()].contains(&line.beats()) || line.is_silent(), "{what}: {} beats of {}", line.beats(), t.beats());
            }
        }
        for (who, kind) in [(0, Kind::Repique), (1, Kind::Timbau)] {
            for l in &SAYS[who] {
                assert!(l.beats() == 1 && l.letters().all(|c| c == b'.' || solo(kind, c).is_some()));
            }
        }
    }

    #[test]
    fn a_pad_waits_for_the_line_and_a_turn_ends_by_itself() {
        let r = &RHYTHMS[0];
        let mut c = Conductor::new(FS);
        c.loose = 0.0;
        // What is lit when each block begins, by name, and what was ordered.
        let go = |c: &mut Conductor, beats: f64, touch: &[(f64, u8)]| {
            let (mut out, mut t) = (Vec::new(), 0u64);
            while t < (beats * BEAT as f64) as u64 {
                c.next_stretch();
                c.locate(Song::default(), Some(120.0), 100.0);
                for &(b, note) in touch {
                    let s = (b * BEAT as f64) as u64;
                    if (t..t + 256).contains(&s) {
                        c.advance((s - t) as u32, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                        if !c.lift_pad(note) {
                            c.press(note, 1.0, true, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                        }
                    }
                }
                c.advance(256, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                t += 256;
            }
            out
        };
        let names = |c: &Conductor| CUES.iter().enumerate().filter(|(i, _)| c.lit() & 1 << i != 0).map(|(_, x)| x.2).collect::<Vec<_>>();
        // A, and Full in the middle of its first bar; a fill in the third.
        let o = go(&mut c, 7.0, &[(0.0, 36), (2.3, 40)]);
        assert_eq!(names(&c), ["Full"]);
        let dobras = |bar: u64| o.iter().filter(|(t, o)| o.kind == Kind::Dobra && *t / (4 * BEAT) == bar).count();
        assert_eq!(dobras(0), 3);
        assert!(dobras(1) > 5);
        go(&mut c, 2.0, &[(1.5, 43)]);
        assert_eq!(names(&c), ["Full", "Fill 2"]);
        go(&mut c, 4.0, &[]);
        assert_eq!(names(&c), ["Full"]);
        // Touched again it goes out, and with it everything.
        assert!(c.lift_pad(40) && c.is_silent());
        // A way in leads somewhere; taken back, nowhere.
        c.stop();
        go(&mut c, 2.0, &[(0.0, 37)]);
        assert_eq!(names(&c), ["Intro", "Auto"]);
        go(&mut c, 15.0, &[]);
        assert_eq!(names(&c), ["Auto"]);
        c.stop();
        go(&mut c, 2.0, &[(0.0, 46), (1.0, 46)]);
        assert!(c.is_silent());
    }

    #[test]
    fn time_only_goes_forward() {
        for k in -200..200 {
            assert!(Conductor::onset(k) < Conductor::onset(k + 1));
        }
    }
}
