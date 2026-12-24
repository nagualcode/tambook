//! The group playing by itself: twelve rhythms of Bahia, written down as who
//! plays what on every sixteenth, and somebody in front to conduct them.
//!
//! The conductor counts in beats, the host's when the host is counting. A
//! key is a gesture of his: it brings in a part of the rhythm, or one section
//! alone, for as long as it is held. Nobody who comes in has to find the
//! beat; it is already there.

use super::bloco::{SECTIONS, Who};
use super::design::{ALL, Kind};
use super::rng::Rng;
use super::strike::Stroke;

pub const STEPS: usize = 16;
type Row = &'static [u8; STEPS];

/// One rhythm. `X` is loud, `x` is not, `r` buzzes; the timbau has `o` open,
/// `s` slap and `+` bass; the irons `H` and `L` for the two bells, `o` and `+`
/// for the triangle open and held. Where there are three rows, they are for
/// the parts A, B and Full.
pub struct Rhythm {
    pub name: &'static str,
    /// Where it likes to walk.
    pub bpm: f32,
    /// The line everybody carries in their head.
    pub clave: Row,
    /// Fundo II, Fundo I.
    fundos: [Row; 2],
    dobra: [Row; 3],
    repique: [Row; 3],
    caixa: [Row; 3],
    timbau: [Row; 3],
    irons: Row,
    block: Row,
}

pub const RHYTHMS: [Rhythm; 12] = [
    Rhythm {
        name: "Samba-Reggae",
        bpm: 112.0,
        clave: b"X..x..x...x..x..",
        fundos: [b"X.......X.......", b"....X.......X..."],
        dobra: [b"X.....x.....xxxx", b"X..x..x.X..x..xx", b"X.xx..x.X.xx.xxx"],
        repique: [b"x.X.x.X.x.X.x.X.", b"X.x.X.x.X.x.X.x.", b"XxxXxxXxxxXxxXxx"],
        caixa: [b"x.r.x.r.x.r.x.r.", b"x.r.X.r.x.r.X.r.", b"X.r.X.r.X.r.X.rr"],
        timbau: [b"o.ss+soo+ss+oooo", b"+ss+oo+s+ss+oooo", b"o.s.+.s.o.s.oooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X..x..x...x..x..",
    },
    Rhythm {
        name: "Pixote",
        bpm: 104.0,
        clave: b"X..x..x...x..x..",
        fundos: [b"X.......X.......", b"....X.......X..."],
        dobra: [b"....xx......xx..", b"..x.xx....x.xx..", b"X.x.xx..X.x.xxxx"],
        repique: [b"..x.X..x..x.X..x", b"x.x.X.xx..x.X.xx", b"X.xxX.xxX.xxX.xx"],
        caixa: [b"x..x..x.x..x..x.", b"x.rx..x.x.rx..x.", b"X.rx.xx.X.rx.xx."],
        timbau: [b"o.s.+soo+so.s.oo", b"o.ss+soo+so.ss+o", b"s.ss+soo+ss.sooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X..x..x...x..x..",
    },
    Rhythm {
        name: "Tamanquinho",
        bpm: 98.0,
        clave: b"X.x..x.x..x.x...",
        fundos: [b"X.....X.X.......", b"....X.......X..."],
        dobra: [b"..x.x.....x.x...", b"X.x.x..xX.x.x.xx", b"X.xxx.xxX.xxxxxx"],
        repique: [b"x.X.x.xx.xX.x.xx", b"X.X.x.xxX.X.x.xx", b"X.XXx.xxX.XXxxxx"],
        caixa: [b"..r...x...r...x.", b"x.r.x.x.x.r.x.xx", b"X.r.x.xxX.r.x.xx"],
        timbau: [b"o+ss+oo+s+oo+soo", b"s+ss+oo+ss+o+soo", b"s+ssooo+ss+soooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X.x..x.x..x.x...",
    },
    Rhythm {
        name: "Samba Afro",
        bpm: 96.0,
        clave: b".x.x..x..x..x...",
        fundos: [b"X...X...X...X...", b"..x...x...x...x."],
        dobra: [b"....xxxx....xxxx", b"..x.xxxx..x.xxxx", b"X.x.xxxxX.x.xxxx"],
        repique: [b".x.x..x..x..x...", b".x.x.xx..x.xx...", b"Xx.x.xx.Xx.xx.xx"],
        caixa: [b"x.r.x.r.x.r.x.r.", b"x.r.X.r.x.r.X.r.", b"X.r.X.r.X.r.X.rr"],
        timbau: [b"o.s.+soo.s.+.soo", b"o.ss+soo.ss+sooo", b"s.ss+ssos.ss+ooo"],
        irons: b"o+++o+++o+++o+++",
        block: b".x.x..x..x..x...",
    },
    Rhythm {
        name: "Ijexá",
        bpm: 82.0,
        clave: b"X.X.x..xX.X.x.x.",
        fundos: [b"X...X...X...X...", b"..x...x...x...x."],
        dobra: [b"X.....x.X...x.x.", b"X...x.xxX.x.x.x.", b"X.x.x.xxX.x.xxxx"],
        repique: [b"X..x..x.X..x..x.", b"X..x.xx.X..x.xx.", b"X.xx.xx.X.xx.xxx"],
        caixa: [b"x...x...x...x...", b"x..rx...x..rx...", b"x..rx..rx..rx..r"],
        timbau: [b"o..+o.s.o..+o.s.", b"o.+so.s.o.+so.oo", b"o.s+o.sso.s+o.oo"],
        irons: b"H.H.L..LH.H.L.L.",
        block: b"X.X.x..xX.X.x.x.",
    },
    Rhythm {
        name: "Samba de Roda",
        bpm: 94.0,
        clave: b"X..x..x...x.x...",
        fundos: [b"X.....x.X.....x.", b"....X.......X..."],
        dobra: [b"..x.x..x..x.x.xx", b"X.x.x..xX.x.x.xx", b"X.xxx.xxX.xxxxxx"],
        repique: [b"X..x..x.X..x.xx.", b"X.xx..x.X.xx.xx.", b"X.xx.xx.X.xx.xxx"],
        caixa: [b"x.r.x.x.x.r.x.x.", b"x.r.x.rx.r.x.rx.", b"X.r.X.rxX.r.X.rr"],
        timbau: [b"o.s.+soo.s.+sooo", b"o.ss+soo.ss+sooo", b"s.ss+soos.ss+ooo"],
        irons: b"H..L.H.LH..L.H.L",
        block: b"X..x..x...x.x...",
    },
    Rhythm {
        name: "Pagodão",
        bpm: 116.0,
        clave: b"X..x..x..x..x...",
        fundos: [b"X..x....X..x....", b"....X.......X..."],
        dobra: [b"..x.xx....x.xx..", b"X.x.xxx.X.x.xxx.", b"X.xxxxx.X.xxxxxx"],
        repique: [b"..x.X.xx..x.X.xx", b"x.x.X.xxx.x.X.xx", b"X.xxX.xxX.xxX.XX"],
        caixa: [b"..X...X...X...X.", b"x.X.x.X.x.X.x.XX", b"x.r.X.r.x.r.X.rr"],
        timbau: [b"+..s+oo++..s+oo+", b"+o.s+oo++o.s+ooo", b"so.ss+ooso.ss+oo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X..x..x..x..x...",
    },
    Rhythm {
        name: "Samba Duro",
        bpm: 108.0,
        clave: b"X.X..XX.X.X.X...",
        fundos: [b"....X.......X...", b"X.......X......."],
        dobra: [b"....xx......xx..", b"....xx.x..x.xx..", b"..x.xxxx.x.xxxxx"],
        repique: [b"X.X..XX.X.X.X...", b"X.X.xXX.X.X.X.x.", b"X.X.XXX.X.X.XXXX"],
        caixa: [b"X.r.xXr.X.r.X.r.", b"X.r.xXr.X.r.X.rr", b"X.r.XXr.X.r.XXrr"],
        timbau: [b"o.ss+.s.o.ss+.so", b"o.ss+ss.o.ss+soo", b"s.ss+ssso.ss+ooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X.X..XX.X.X.X...",
    },
    Rhythm {
        name: "Reggae-Samba",
        bpm: 84.0,
        clave: b"X..x..x.x.X.....",
        fundos: [b"....xx......xx..", b"....xx......xx.."],
        dobra: [b"X..x..x.x.X.....", b"X..x.xx.X..x.xx.", b"X.xx.xx.X.xx.xxx"],
        repique: [b"X..xX..xX.X.....", b"X..xX..xX.x.X.x.", b"X..xX..xX.xxX.xx"],
        caixa: [b"XrrxXrrxXrrxXrrx", b"XrrxXrrxXrrxXrrr", b"XrrXXrrXXrrXXrrr"],
        timbau: [b"+...o.s.+...o.s.", b"+..so.s.+..so.oo", b"o.s.+.s.o.s.+.oo"],
        irons: b"o+++o+++o+++o+++",
        block: b"..x...x...x...x.",
    },
    Rhythm {
        name: "Fricote",
        bpm: 126.0,
        clave: b"X..x..x...x..x..",
        fundos: [b"X.......X.......", b"....X.......X..."],
        dobra: [b"x..x.x..x..x.x..", b"x..xx.xxx..xx.xx", b"X.xxx.xxX.xxx.xx"],
        repique: [b"x.X.x.X.x.X.x.X.", b"X.x.X.x.X.x.X.xx", b"XxxXxxXxXxxXxxXx"],
        caixa: [b"x.r.x.r.x.r.x.r.", b"x.r.X.r.x.r.X.r.", b"X.r.X.r.X.r.X.rr"],
        timbau: [b"o.s.+soo.s.+.soo", b"o.ss+soo.ss+sooo", b"s.ss+ssos.ss+ooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X..x..x...x..x..",
    },
    Rhythm {
        name: "Marcha-Afro 2/4",
        bpm: 93.0,
        clave: b"X..X..X...X..X..",
        fundos: [b"....X.......X...", b"X.......X......."],
        dobra: [b"....xxx.....xxx.", b"xxxx.xxxxxxx.xxx", b"XXXX.xxxXXXX.xxx"],
        repique: [b"xxXx..Xx.xX.xxXx", b"xxXx.xXxxxXx.xXx", b"XXXX.xX.XXXX.xXX"],
        caixa: [b"xxrx.xrx.xrx.xrx", b"xxrx.xrxxxrx.xrx", b"XXrx.xrxXXrx.xrr"],
        timbau: [b"o.s.+.s.o.s.+.oo", b"o.ss+ss.o.ss+soo", b"s.ss+ssos.ss+ooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"X..X..X...X..X..",
    },
    Rhythm {
        name: "Samba de Caboclo",
        bpm: 110.0,
        clave: b"....x.x.x.xx.xx.",
        fundos: [b"X.......X.......", b"....X.......X..."],
        dobra: [b"X...x.x.X...xxxx", b"X.xxx.xxX.xxx.xx", b"X.xxx.xxX.xxxxxx"],
        repique: [b"X.X.X..X.X.X.X..", b"X.X.X.xX.X.X.X.x", b"X.X.X.XX.X.X.XXX"],
        caixa: [b"x.r.x.r.x.r.x.r.", b"x.r.X.r.x.r.X.r.", b"X.r.X.r.X.r.X.rr"],
        timbau: [b"ss+.oo+.ss+.oo+.", b"ss+.oo+.ss+.oooo", b"sss.ooo.sss.oooo"],
        irons: b"o+++o+++o+++o+++",
        block: b"....x.x.x.xx.xx.",
    },
];

/// How everybody is called together: repiques and caixas.
const INTRO: Row = b"....XxxxXxxxXxxx";
/// The last bar, before the one that ends it.
const ENDING: Row = b"X.xxX.xxX.X.X..X";

/// A beat of something else: high drums, dobra, fundos, timbau.
struct Fill([&'static [u8; 4]; 4]);
const FILLS: [Fill; 3] = [Fill([b"xxxX", b"xxXX", b"X.X.", b"ssso"]), Fill([b"X.xX", b"xXxX", b"X.XX", b"o+o+"]), Fill([b"XXXX", b"XxXx", b"XXXX", b"ssss"])];

/// Beats closer than this are the same beat, however they were added up.
const SAME: f64 = 1e-6;

/// The third and fourth sixteenth of a beat come early; beats.
const EARLY: [f64; 4] = [0.0, 0.004, -0.030, -0.024];

impl Rhythm {
    /// What `kind` has written for `step` of part 0, 1 or 2.
    pub fn at(&self, kind: Kind, part: usize, step: usize) -> u8 {
        let step = step % STEPS;
        let part = part.min(2);
        match kind {
            Kind::FundoII => self.fundos[0][step],
            Kind::FundoI => self.fundos[1][step],
            Kind::Dobra => self.dobra[part][step],
            Kind::Repique => self.repique[part][step],
            Kind::Caixa => self.caixa[part][step],
            Kind::Timbau => self.timbau[part][step],
            Kind::Agogo => self.irons[step],
            Kind::Bloco => self.block[step],
            // The small ones sing the clave, and in the end fill it in.
            Kind::Bacurinha => match self.clave[step] {
                b'.' if part == 2 && step.is_multiple_of(2) => b'x',
                b'x' if part == 2 => b'X',
                c => c,
            },
            // Three drums to one player: the fundos in low and middle, and
            // the dobra of the part before on top.
            Kind::Virado => match (self.fundos[0][step], self.fundos[1][step]) {
                (b'X', _) => b'1',
                (_, b'X') => b'2',
                (b'x', _) => b'a',
                (_, b'x') => b'b',
                _ if part == 0 => b'.',
                _ => match self.dobra[part - 1][step] {
                    b'X' => b'3',
                    b'x' => b'c',
                    _ => b'.',
                },
            },
        }
    }

    /// Bells rather than a triangle.
    pub fn rings(&self) -> bool {
        self.irons.iter().any(|c| matches!(c, b'H' | b'L'))
    }

    /// Whether anybody of this section has anything to do in it.
    pub fn uses(&self, kind: Kind) -> bool {
        (0..STEPS).any(|s| self.at(kind, 2, s) != b'.')
    }
}

/// The stroke, the drum and the arm behind a letter.
fn blow(kind: Kind, c: u8) -> Option<(Stroke, Who, f32)> {
    use Kind::{Agogo, Bacurinha, Bloco, Caixa, Repique, Timbau, Virado};
    use Stroke::{Accent, Bass, Buzz, Muted, Open, Slap};
    Some(match (kind, c) {
        (_, b'.') => return None,
        (Repique | Bacurinha | Caixa, b'X') => (Accent, Who::All, 0.92),
        (Repique | Bacurinha | Caixa, b'r') => (Buzz, Who::All, 0.66),
        (Bloco, b'X') => (Accent, Who::All, 0.88),
        (Timbau, b's') => (Slap, Who::All, 0.86),
        (Timbau, b'+') => (Bass, Who::All, 0.84),
        (Timbau, _) => (Open, Who::All, 0.84),
        (Agogo, b'H') => (Open, Who::Rack(1), 0.88),
        (Agogo, b'L') => (Open, Who::Rack(0), 0.84),
        (Agogo, b'+') => (Muted, Who::Rack(2), 0.80),
        (Agogo, _) => (Open, Who::Rack(2), 0.86),
        (Virado, b'1'..=b'3') => (Open, Who::Rack(c - b'1'), 0.92),
        (Virado, b'a'..=b'c') => (Open, Who::Rack(c - b'a'), 0.70),
        (Virado, b'X') => (Open, Who::Rack(2), 0.92),
        (Virado, _) => (Open, Who::Rack(1), 0.70),
        (_, b'X') => (Open, Who::All, 0.95),
        _ => (Open, Who::All, 0.70),
    })
}

/// What a key means to the group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    /// Repiques and caixas call.
    Intro,
    A,
    B,
    Full,
    /// Everybody, one beat over and over.
    Fill(u8),
    /// Hands off, and back in on the beat.
    Break,
    /// The last bar, the one after it, and silence.
    End,
    /// Parts and fills as they come, four bars at a time.
    Auto,
    /// One section, alone or with the others.
    Only(Kind),
}

/// The keys of the group: the left hand has everybody, the right hand one
/// section at a time, and above E3 the drums answer blow by blow as always.
pub const CUES: [(u8, Cue, &str); 20] = [
    (36, Cue::A, "A"),
    (37, Cue::Intro, "Intro"),
    (38, Cue::B, "B"),
    (39, Cue::Auto, "Auto"),
    (40, Cue::Full, "Full"),
    (41, Cue::Fill(0), "Fill 1"),
    (42, Cue::Break, "Break"),
    (43, Cue::Fill(1), "Fill 2"),
    (45, Cue::Fill(2), "Fill 3"),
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
    /// Finger, pedal, or a pad on the screen.
    finger: bool,
    pedal: bool,
    pad: bool,
}

const HELD: usize = 24;
const NOBODY: Held = Held { note: 0, cue: Cue::Break, force: 0.0, finger: false, pedal: false, pad: false };

/// What the picture wants to know.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    /// The sixteenth being played, or −1.
    pub step: i32,
    /// 0 … 2, or −1 when the group as such is silent.
    pub part: i32,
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
    /// The last sixteenth given out.
    last: i64,
    /// Auto: the bar it began in, the part, and the fill chosen for this phrase.
    began: i64,
    part: usize,
    fill: Option<usize>,
    last_fill: usize,
    /// End: the bar that closes it, and what brought it.
    closing: Option<(i64, f32)>,
    rng: Rng,
    /// Spread of a section around the beat, 0 … 2.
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
            began: 0,
            part: 0,
            fill: None,
            last_fill: usize::MAX,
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
                    self.began = self.began.min((there / 4.0).floor() as i64);
                }
                self.at = there;
            }
            self.counting = true;
        }
    }

    fn top(&self, f: impl Fn(Cue) -> bool) -> Option<Held> {
        self.held[..self.count].iter().rev().find(|h| f(h.cue)).copied()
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

    /// What `kind` plays on sixteenth `k`, and how hard. `on`: it goes with
    /// the group.
    fn score(&self, r: &Rhythm, kind: Kind, k: i64, on: bool) -> Option<(u8, f32)> {
        let step = k.rem_euclid(STEPS as i64) as usize;
        // The last bar, once it is there; until then everybody goes on.
        if let Some((bar, force)) = self.closing
            && k.div_euclid(STEPS as i64) >= bar
        {
            let here = k.div_euclid(STEPS as i64);
            if !on || here > bar + 1 {
                return None;
            }
            if here == bar + 1 {
                let last = match kind {
                    Kind::Timbau => b'o',
                    Kind::Agogo if r.irons[0] == b'H' => b'H',
                    Kind::Agogo => b'o',
                    Kind::Virado => b'1',
                    _ => b'X',
                };
                return (step == 0).then_some((last, 1.08 * force));
            }
            let c = match kind {
                Kind::Agogo | Kind::Bloco => r.at(kind, self.part, step),
                _ => ENDING[step],
            };
            return Some((c, force));
        }
        if self.top(|c| c == Cue::Break).is_some() {
            return None;
        }
        let alone = self.top(|c| c == Cue::Only(kind));
        let whole = if on { self.top(|c| matches!(c, Cue::A | Cue::B | Cue::Full | Cue::Auto | Cue::Intro)) } else { None };
        let fill = self.top(|c| matches!(c, Cue::Fill(_)));
        let called = match (whole, alone, fill) {
            (Some(h), _, _) | (None, Some(h), _) => h,
            (None, None, Some(h)) if on => h,
            _ => return None,
        };
        let which = match fill {
            Some(Held { cue: Cue::Fill(n), .. }) => Some(n as usize),
            _ if called.cue == Cue::Auto && step >= 12 => self.fill,
            _ => None,
        };
        if let Some(n) = which {
            let f = &FILLS[n % 3].0;
            let c = match kind {
                Kind::Repique | Kind::Bacurinha | Kind::Caixa => f[0][step % 4],
                Kind::Dobra | Kind::Virado => f[1][step % 4],
                Kind::FundoII | Kind::FundoI => f[2][step % 4],
                Kind::Timbau => f[3][step % 4],
                Kind::Agogo | Kind::Bloco => r.at(kind, 2, step),
            };
            // The rack runs down its three drums.
            let c = if kind == Kind::Virado && c != b'.' { b"3221"[step % 4] } else { c };
            return Some((c, fill.map_or(called.force, |h| h.force)));
        }
        let c = match called.cue {
            Cue::Intro => match kind {
                Kind::Repique | Kind::Caixa => INTRO[step],
                _ => b'.',
            },
            Cue::A => r.at(kind, 0, step),
            Cue::B => r.at(kind, 1, step),
            Cue::Full => r.at(kind, 2, step),
            Cue::Auto => r.at(kind, self.part, step),
            // Alone, the harder the key the fuller the part; a note drawn with a
            // mouse is somewhere in the middle.
            _ => r.at(
                kind,
                if called.force < 0.60 {
                    0
                } else if called.force < 0.92 {
                    1
                } else {
                    2
                },
                step,
            ),
        };
        Some((c, called.force))
    }

    fn give(&mut self, r: &Rhythm, kind: Kind, k: i64, on: bool, wait: u32, give: &mut impl FnMut(Order)) {
        let Some((c, force)) = self.score(r, kind, k, on) else { return };
        let Some((stroke, who, v)) = blow(kind, c) else { return };
        let v = v * force * (0.94 + 0.11 * self.rng.uniform() as f32);
        // A section is one breath early or late now and then.
        let late = 0.0022 * f64::from(self.loose) * self.rng.uniform() * self.fs;
        give(Order { kind, stroke, who, velocity: v.clamp(0.02, 1.0), wait: wait + late as u32 });
    }

    fn onset(k: i64) -> f64 {
        0.25 * k as f64 + EARLY[k.rem_euclid(4) as usize]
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
            if !self.host {
                self.counting = false;
            }
            self.at = end;
            self.done = to;
            return;
        }
        let mut k = (self.at * 4.0).floor() as i64 - 1;
        while Self::onset(k) < end - SAME {
            let t = Self::onset(k);
            if t >= self.at - SAME && k > self.last {
                self.last = k;
                self.turn_page(k);
                let wait = self.done + ((t - self.at) / self.pace).round() as u32;
                for kind in ALL {
                    self.give(r, kind, k, on[kind as usize], wait, give);
                }
                self.show(k);
                if let Some((bar, _)) = self.closing
                    && k.div_euclid(STEPS as i64) > bar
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

    fn show(&mut self, k: i64) {
        self.shown.step = k.rem_euclid(STEPS as i64) as i32;
        let whole = self.top(|c| matches!(c, Cue::A | Cue::B | Cue::Full | Cue::Auto | Cue::Intro));
        self.shown.part = match whole.map(|h| h.cue) {
            Some(Cue::A) => 0,
            Some(Cue::B) => 1,
            Some(Cue::Full) => 2,
            Some(Cue::Auto) => self.part as i32,
            _ => -1,
        };
        self.shown.fill = match self.top(|c| matches!(c, Cue::Fill(_))).map(|h| h.cue) {
            Some(Cue::Fill(n)) => i32::from(n),
            _ if matches!(whole.map(|h| h.cue), Some(Cue::Auto)) && self.shown.step >= 12 => self.fill.map_or(-1, |f| f as i32),
            _ => -1,
        };
    }

    /// Auto, at the start of a bar: every four of them something changes, and
    /// the last beat before that says so.
    fn turn_page(&mut self, k: i64) {
        if k.rem_euclid(STEPS as i64) != 0 || self.top(|c| c == Cue::Auto).is_none() {
            return;
        }
        let gone = k.div_euclid(STEPS as i64) - self.began;
        if gone > 0 && gone % 4 == 0 {
            self.part = self.next_part();
        }
        self.fill = None;
        if gone >= 0 && gone % 4 == 3 {
            let n = (self.rng.uniform() * 3.0) as usize;
            let n = if n == self.last_fill { (n + 1) % 3 } else { n };
            self.last_fill = n;
            self.fill = Some(n);
        }
    }

    fn next_part(&mut self) -> usize {
        let x = self.rng.uniform();
        match self.part {
            0 => 1 + usize::from(x >= 0.78),
            1 => 2 * usize::from(x < 0.68),
            _ => usize::from(x < 0.62),
        }
    }

    /// A key goes down at sample `wait` (call [`Self::advance`] first).
    pub fn press(&mut self, note: u8, velocity: f32, pad: bool, r: &Rhythm, on: &[bool; SECTIONS], give: &mut impl FnMut(Order)) {
        let Some(cue) = cue(note) else { return };
        if !self.counting {
            // The first gesture is the one.
            self.at = 0.0;
            self.last = i64::MIN;
            self.counting = true;
        }
        if self.closing.is_some() {
            self.closing = None;
            self.count = 0;
        }
        let force = 0.62 + 0.42 * velocity.clamp(0.0, 1.0);
        // The last sixteenth that has begun.
        let mut k = (self.at * 4.0).floor() as i64 + 1;
        while Self::onset(k) > self.at + SAME {
            k -= 1;
        }
        let before: [bool; SECTIONS] = std::array::from_fn(|s| self.score(r, ALL[s], k, on[s]).is_some());
        match cue {
            Cue::End => {
                self.closing = Some((self.bar_meant(), force));
            }
            Cue::Auto => {
                self.began = self.bar_meant();
                self.part = 0;
                self.fill = None;
            }
            _ => {}
        }
        if cue != Cue::End {
            self.held[..self.count].iter_mut().for_each(|h| h.pad &= !(pad && Self::rivals(h.cue, cue)));
            self.sweep();
            if let Some(i) = (0..self.count).find(|i| self.held[*i].note == note) {
                self.held.copy_within(i + 1..self.count, i);
                self.count -= 1;
            }
            if self.count == HELD {
                self.held.copy_within(1.., 0);
                self.count -= 1;
            }
            self.held[self.count] = Held { note, cue, force, finger: !pad, pedal: false, pad };
            self.count += 1;
        }
        // A hair late is still on the beat: whoever was silent plays the
        // sixteenth that has just gone by.
        let late = 4.0 * (self.at - Self::onset(k));
        if (-1e-3..0.42).contains(&late) && (late > 4.0 * SAME || k == self.last) {
            for s in 0..SECTIONS {
                if !before[s] {
                    self.give(r, ALL[s], k, on[s], self.done, give);
                }
            }
            self.last = self.last.max(k);
            self.show(k);
        }
    }

    /// Two pads that cannot both be lit.
    fn rivals(a: Cue, b: Cue) -> bool {
        let whole = |c| matches!(c, Cue::A | Cue::B | Cue::Full | Cue::Auto | Cue::Intro);
        (whole(a) && whole(b)) || (matches!(a, Cue::Fill(_)) && matches!(b, Cue::Fill(_)))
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
    const ALL_ON: [bool; SECTIONS] = [true; SECTIONS];

    /// Orders over `beats` beats at 120 with the host playing from `from`, in
    /// blocks of `block`; `keys`: (beat, note, down).
    fn play(r: &Rhythm, from: f64, beats: f64, block: u32, playing: bool, keys: &[(f64, u8, bool)]) -> Vec<(u64, Order)> {
        play_in(4.0, r, from, beats, block, playing, keys)
    }

    /// The same, with so many quarter notes to a bar.
    fn play_in(meter: f64, r: &Rhythm, from: f64, beats: f64, block: u32, playing: bool, keys: &[(f64, u8, bool)]) -> Vec<(u64, Order)> {
        let mut c = Conductor::new(FS);
        c.loose = 0.0;
        let (mut out, mut t) = (Vec::new(), 0u64);
        let per = 60.0 / 120.0 * FS;
        while (t as f64) < beats * per {
            c.next_stretch();
            let b = from + t as f64 / per;
            c.locate(Song { playing, beats: b, bar: (b / meter).floor() * meter, meter, bpm: 120.0 }, None, 100.0);
            for &(kb, note, down) in keys {
                let s = (kb * per).round() as u64;
                if s >= t && s < t + u64::from(block) {
                    c.advance((s - t) as u32, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
                    if down { c.press(note, 1.0, false, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o))) } else { c.release(note) }
                }
            }
            c.advance(block, r, &ALL_ON, &mut |o| out.push((t + u64::from(o.wait), o)));
            t += u64::from(block);
        }
        // The last block may run over.
        out.retain(|(t, _)| (*t as f64) < beats * per - 1.0);
        out
    }

    fn count(r: &Rhythm, part: usize) -> usize {
        ALL.iter().map(|k| (0..STEPS).filter(|s| r.at(*k, part, *s) != b'.').count()).sum()
    }

    #[test]
    fn a_part_is_played_as_written() {
        for r in &RHYTHMS {
            for (note, part) in [(36, 0), (38, 1), (40, 2)] {
                // Two bars and a hair, so that the early ones of the third do not count.
                let o = play(r, 0.0, 7.95, 256, true, &[(0.0, note, true)]);
                assert_eq!(o.len(), 2 * count(r, part), "{} {part}", r.name);
            }
        }
    }

    #[test]
    fn a_host_that_counts_in_two_gets_the_whole_part() {
        for r in &RHYTHMS {
            let four = play(r, 0.0, 15.9, 256, true, &[(0.0, 40, true)]);
            let two = play_in(2.0, r, 0.0, 15.9, 256, true, &[(0.0, 40, true)]);
            assert_eq!(four.len(), two.len(), "{}", r.name);
            assert!(four.iter().zip(&two).all(|(a, b)| a.0 == b.0 && a.1.kind == b.1.kind && a.1.stroke == b.1.stroke));
        }
        // Counting in three, every bar starts at the beginning.
        let r = &RHYTHMS[0];
        let three = play_in(3.0, r, 0.0, 9.0, 256, true, &[(0.0, 40, true)]);
        for bar in 0..3 {
            assert!(three.iter().any(|(t, o)| o.kind == Kind::Repique && t.abs_diff(bar * 72_000) <= 1), "{bar}");
        }
    }

    #[test]
    fn the_block_size_is_nobodys_business() {
        let r = &RHYTHMS[0];
        let keys = [(0.0, 36, true), (3.3, 38, true), (9.02, 41, true), (10.0, 41, false), (13.1, 38, false), (17.0, 48, true)];
        let a = play(r, 0.0, 24.0, 64, true, &keys);
        let b = play(r, 0.0, 24.0, 1024, true, &keys);
        assert_eq!(a.len(), b.len());
        for ((x, p), (y, q)) in a.iter().zip(&b) {
            assert!(x.abs_diff(*y) <= 1 && p.kind == q.kind && p.stroke == q.stroke, "{x} {p:?} / {y} {q:?}");
        }
    }

    #[test]
    fn a_late_finger_still_gets_the_one_and_an_early_one_waits_for_it() {
        let r = &RHYTHMS[0];
        let late = play(r, 8.0, 1.0, 128, true, &[(0.06, 36, true)]);
        assert!(late.iter().any(|(t, o)| o.kind == Kind::FundoII && *t < 2000), "nobody on the one");
        let early = play(r, 7.94, 1.0, 128, true, &[(0.0, 36, true)]);
        let first = early.iter().find(|(_, o)| o.kind == Kind::FundoII).unwrap().0;
        assert!((first as f64 - 0.06 * 24_000.0).abs() < 3.0, "{first}");
    }

    #[test]
    fn without_a_host_the_first_key_is_the_one_and_silence_starts_again() {
        let r = &RHYTHMS[1];
        let o = play(r, 0.0, 12.0, 128, false, &[(1.0, 36, true), (3.5, 36, false), (7.3, 48, true)]);
        let fundo: Vec<u64> = o.iter().filter(|(_, o)| o.kind == Kind::FundoII).map(|(t, _)| *t).collect();
        assert_eq!(fundo[0], 24_000);
        assert_eq!(fundo[2], (7.3 * 24_000.0) as u64, "{fundo:?}");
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
        let mut alone = play(r, 0.0, 8.0, 128, false, &[(100.0 * 128.0 / 24_000.0, 36, true)]);
        alone.retain(|(t, _)| *t < 1500 * 128);
        out.retain(|(t, _)| *t < 1500 * 128);
        assert_eq!(out.len(), alone.len());
        assert!(out.iter().zip(&alone).all(|(a, b)| a.0.abs_diff(b.0) <= 1 && a.1.kind == b.1.kind));
    }

    #[test]
    fn the_end_is_the_end() {
        let r = &RHYTHMS[0];
        let o = play(r, 0.0, 24.0, 256, true, &[(0.0, 36, true), (5.0, 47, true)]);
        let last = o.iter().map(|(t, _)| *t).max().unwrap();
        assert_eq!(last, 8 * 24_000);
        assert_eq!(o.iter().filter(|(t, _)| *t == last).count(), SECTIONS);
    }

    #[test]
    fn a_key_on_the_line_belongs_to_the_bar_after_it() {
        let r = &RHYTHMS[0];
        for early in [0.0, 1.0 / 24_000.0, 0.04, 0.2] {
            // The last bar is a whole one, and nobody stops before it.
            let o = play(r, 0.0, 24.0, 256, true, &[(0.0, 40, true), (16.0 - early, 47, true)]);
            assert_eq!(o.iter().map(|(t, _)| *t).max().unwrap(), 20 * 24_000, "{early} beats early");
            assert!(o.iter().filter(|(t, _)| (16 * 24_000..20 * 24_000).contains(t)).count() > 40);
            // Auto: four bars, the last of them with a fill.
            let o = play(r, 0.0, 40.0, 256, true, &[(4.0 - early, 39, true)]);
            let buzz = |bar: u64| o.iter().filter(|(t, o)| o.kind == Kind::Caixa && o.stroke == Stroke::Buzz && *t / 96_000 == bar && *t % 96_000 > 71_000).count();
            assert!(buzz(1) > 0 && buzz(3) > 0 && buzz(4) == 0 && buzz(5) > 0, "{early} beats early");
        }
    }

    #[test]
    fn auto_changes_parts_and_fills_before_it_does() {
        let r = &RHYTHMS[0];
        let o = play(r, 0.0, 64.0, 256, true, &[(0.0, 39, true)]);
        // The caixa of a fill never buzzes; that of the parts does, every bar.
        let buzz = |bar: u64| o.iter().filter(|(t, o)| o.kind == Kind::Caixa && o.stroke == Stroke::Buzz && *t / 96_000 == bar && *t % 96_000 > 71_000).count();
        assert!(buzz(0) > 0 && buzz(3) == 0 && buzz(4) > 0 && buzz(7) == 0);
    }

    #[test]
    fn a_break_is_silent_and_comes_back_in_time() {
        let r = &RHYTHMS[0];
        let o = play(r, 0.0, 8.0, 256, true, &[(0.0, 40, true), (2.1, 42, true), (3.9, 42, false)]);
        assert!(!o.iter().any(|(t, _)| (52_000..93_000).contains(t)));
        assert!(o.iter().any(|(t, o)| o.kind == Kind::FundoII && *t == 96_000));
    }

    #[test]
    fn every_letter_is_a_blow() {
        for r in &RHYTHMS {
            for k in ALL {
                for p in 0..3 {
                    for s in 0..STEPS {
                        let c = r.at(k, p, s);
                        assert_eq!(blow(k, c).is_none(), c == b'.', "{} {k:?} {}", r.name, c as char);
                    }
                }
            }
        }
    }
}
