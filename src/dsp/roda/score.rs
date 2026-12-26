//! How it is written down, and the twelve rhythms written down that way.
//!
//! A line is one voice, a beat at a time. The letters of a beat share it out
//! evenly, so `x..x` is in sixteenths, `xxxXxx` in sixths and `..xxX...` in
//! thirty-seconds, and one line can go from one to the other. `|` is a bar
//! line, for the eye. Lines are read while compiling: one that does not add
//! up is not a program.

use crate::dsp::design::Kind;

/// The finest thing there is, to the beat: sixteenths, thirty-seconds,
/// sixths and the ruff of a repique all begin on one.
pub const TICKS: usize = 48;
/// Sixteenths in a bar, for whoever only wants to look.
pub const STEPS: usize = 16;
/// Beats in the longest line.
const BEATS: usize = 16;

#[derive(Clone, Copy)]
pub struct Line {
    text: &'static [u8],
    /// Where each beat begins in it, and how many letters it has.
    from: [u16; BEATS],
    long: [u8; BEATS],
    beats: u8,
}

pub const fn line(s: &'static str) -> Line {
    let text = s.as_bytes();
    let mut l = Line { text, from: [0; BEATS], long: [0; BEATS], beats: 0 };
    let (mut i, mut n) = (0, 0);
    while i < text.len() {
        if text[i] == b' ' || text[i] == b'|' {
            assert!(text[i] == b' ' || n % 4 == 0, "a bar has four beats");
            i += 1;
            continue;
        }
        let from = i;
        while i < text.len() && text[i] != b' ' {
            i += 1;
        }
        assert!(TICKS.is_multiple_of(i - from), "a beat cannot be shared out like that");
        l.from[n] = from as u16;
        l.long[n] = (i - from) as u8;
        n += 1;
    }
    assert!(n % 4 == 0 || n == 1, "whole bars, or a beat");
    l.beats = n as u8;
    l
}

/// Whatever was going on goes on.
pub const ON: Line = line("");
/// Nothing at all.
pub const REST: Line = line(". . . .");

impl Line {
    /// The letter that begins on `tick` of `beat`: `.` for none, `=` where
    /// whatever was going on goes on.
    pub fn at(&self, beat: usize, tick: usize) -> u8 {
        if self.beats == 0 {
            return b'=';
        }
        let b = beat % self.beats as usize;
        let (from, long) = (self.from[b] as usize, self.long[b] as usize);
        if self.text[from] == b'=' {
            return b'=';
        }
        if (tick * long).is_multiple_of(TICKS) { self.text[from + tick * long / TICKS] } else { b'.' }
    }

    pub fn beats(&self) -> usize {
        self.beats as usize
    }

    /// On a sixteenth of its first bar.
    pub fn step(&self, step: usize) -> u8 {
        self.at(step % STEPS / 4, step % 4 * TICKS / 4)
    }

    pub fn is_silent(&self) -> bool {
        !self.text.iter().any(|c| !matches!(c, b'.' | b' ' | b'|'))
    }

    #[cfg(test)]
    pub fn letters(&self) -> impl Iterator<Item = u8> {
        self.text.iter().copied().filter(|c| !matches!(c, b' ' | b'|'))
    }
}

/// One rhythm. `X` is loud, `x` is not and `,` is hardly there; `r` buzzes;
/// the timbau has `o` open, `s` slap and `+` bass, and `O` and `S` for more of
/// it; the irons `H` and `L` for the two bells, `o` and `+` for the triangle
/// open and held. Where there are three lines, they are for the parts A, B
/// and Full.
pub struct Rhythm {
    pub name: &'static str,
    /// Where it likes to walk.
    pub bpm: f32,
    /// The line everybody carries in their head.
    pub clave: Line,
    /// Fundo II, Fundo I.
    fundos: [Line; 2],
    dobra: [Line; 3],
    repique: [Line; 3],
    caixa: [Line; 3],
    timbau: [Line; 3],
    irons: Line,
    block: Line,
    pub ways: Ways,
}

/// What this rhythm likes to be interrupted by: numbers in the lists of
/// [`super::turns`], in the order they come round.
pub struct Ways {
    pub short: &'static [u8],
    pub half: &'static [u8],
    pub whole: &'static [u8],
    pub breaks: &'static [u8],
    pub calls: &'static [u8],
    pub intro: u8,
    pub ending: u8,
}

const TRIANGLE: Line = line("o+++ o+++ o+++ o+++");
const WALKING: [Line; 2] = [line("X... .... X... ...."), line(".... X... .... X...")];

pub const RHYTHMS: [Rhythm; 12] = [
    // The slow one, reggae in the high drums: the & of every beat, the dobra
    // answering on the & of two and running up to four.
    Rhythm {
        name: "Samba-Reggae",
        bpm: 92.0,
        clave: line("X..x ..x. ..x. x..."),
        fundos: WALKING,
        dobra: [line(".... ..X. .... .XX."), line("..X. xxxx Xxxx X... | ..X. xxxx Xxxx X.XX"), line("..xx Xxx. ...x XxXx | ..xx Xxx. ..xX XxXX")],
        repique: [line("..X. ..X. ..X. ..Xx"), line(",xxX ,.X. ,.Xx ,.X, | ,xxX ,.X. ,.Xx ,xXx"), line("XxxX xxXx xxXx XxXx | XxxX xxXx xxXx XxXX")],
        caixa: [line(",.r. ,.r. ,.r. ,.r."), line(",,r, ,,X, ,,r, ,,X,"), line("x,r, X,r, x,r, X,rr")],
        timbau: [line("+.s. o.so +.s. o.oo"), line("o.ss +soo +ss+ oooo | o.ss +soo +so+ sSoo"), line("o,sS +soo +sS+ oooo | o,sS +soS oSoS oSoo")],
        irons: TRIANGLE,
        block: line("X..x ..x. ..x. x..."),
        ways: Ways { short: &[0, 2, 1, 6, 5], half: &[1, 3, 0, 2, 6], whole: &[0, 3, 1, 7, 6], breaks: &[0, 1, 4, 3, 2], calls: &[0, 1, 2], intro: 0, ending: 0 },
    },
    // Fundos on the four, a slap on every &, and the low drum pushing from
    // the last sixteenth of two and four.
    Rhythm {
        name: "Pixote",
        bpm: 98.0,
        clave: line("X..x ..x. ..x. .x.."),
        fundos: WALKING,
        dobra: [line(".... ...x .... ...x"), line(".... xx.X .... xx.X"), line("..x. xx.X ..x. xxxX | ..x. xx.X ..xx X.xX")],
        repique: [line("..X. ..X. ..X. ..X."), line("..Xx .xX. ..Xx .xX. | ..Xx .xX. ..Xx xxX."), line("X,xX ,xXx X,xX ,xXx | X,xX ,xXx X,xX xXxX")],
        caixa: [line("x..x ..x. x..x ..x."), line("x,rx ,,x, x,rx ,,x,"), line("X,rx ,xx, X,rx ,xxr")],
        timbau: [line("+.S. o.S. +.S. o.So"), line("+oSo ,oSs +oSo soSo"), line("+oSo soSs +oSo s.oo | +oSo soSs +SoS oSoo")],
        irons: TRIANGLE,
        block: line("X..x ..x. ..x. .x.."),
        ways: Ways { short: &[0, 4, 2, 3, 6], half: &[1, 4, 6, 3, 0], whole: &[0, 4, 1, 3, 2], breaks: &[1, 2, 0, 3, 4], calls: &[1, 0, 2], intro: 0, ending: 1 },
    },
    Rhythm {
        name: "Tamanquinho",
        bpm: 98.0,
        clave: line("X.x. .x.x ..x. x..."),
        fundos: [line("X... ..X. X... ...."), line(".... X... .... X...")],
        dobra: [line("..x. x... ..x. x..."), line("X.x. x..x X.x. x.xx"), line("X.xx x.xx X.xx xxxx | X.xx x.xx XxXx XxXX")],
        repique: [line("x.X. x.xx .xX. x.xx"), line("X.X. x.xx X.X. x.xx"), line("X,XX x,xx X,XX xxxx")],
        caixa: [line("..r. ..x. ..r. ..x."), line("x,r, x,x, x,r, x,xx"), line("X,r, x,xx X,r, x,xx")],
        timbau: [line("o+ss +oo+ s+oo +soo"), line("s+ss +oo+ ss+o +soo"), line("s+ss ooo+ ss+s oooo | s+ss ooo+ sSoS oSoo")],
        irons: TRIANGLE,
        block: line("X.x. .x.x ..x. x..."),
        ways: Ways { short: &[4, 0, 3, 1, 5], half: &[2, 1, 4, 6, 0], whole: &[4, 1, 0, 3, 5], breaks: &[4, 1, 2, 0, 3], calls: &[2, 1, 0], intro: 0, ending: 2 },
    },
    Rhythm {
        name: "Samba Afro",
        bpm: 96.0,
        clave: line(".x.x ..x. .x.. x..."),
        fundos: [line("X... X... X... X..."), line("..x. ..x. ..x. ..x.")],
        dobra: [line(".... xxxx .... xxxx"), line("..x. xxxx ..x. xxxx"), line("X.x. xxxx X.x. XxXx | X.x. xxxx X.xx XxXX")],
        repique: [line(".x.x ..x. .x.. x..."), line(".x.x .xx. .x.x x..."), line("Xx,x ,xx, Xx,x x,xx")],
        caixa: [line("x.r. x.r. x.r. x.r."), line("x,r, X,r, x,r, X,r,"), line("X,r, X,r, X,r, X,rr")],
        timbau: [line("o.s. +soo .s.+ .soo"), line("o.ss +soo .ss+ sooo"), line("s.ss +sso s.ss +ooo | s.ss +sso sSoS oSoo")],
        irons: TRIANGLE,
        block: line(".x.x ..x. .x.. x..."),
        ways: Ways { short: &[5, 0, 1, 2, 6], half: &[0, 3, 5, 2, 1], whole: &[7, 2, 3, 0, 1], breaks: &[0, 3, 4, 1, 2], calls: &[0, 2, 1], intro: 2, ending: 0 },
    },
    Rhythm {
        name: "Ijexá",
        bpm: 82.0,
        clave: line("X.X. x..x X.X. x.x."),
        fundos: [line("X... X... X... X..."), line("..x. ..x. ..x. ..x.")],
        dobra: [line("X... ..x. X... x.x."), line("X... x.xx X.x. x.x."), line("X.x. x.xx X.x. xxxx")],
        repique: [line("X..x ..x. X..x ..x."), line("X..x .xx. X..x .xx."), line("X,xx ,xx, X,xx ,xxx")],
        caixa: [line("x... x... x... x..."), line("x,.r x,.. x,.r x,.."), line("x,,r x,,r x,,r x,,r")],
        timbau: [line("o..+ o.s. o..+ o.s."), line("o.+s o.s. o.+s o.oo"), line("o.s+ o.ss o.s+ o.oo | o.s+ o.ss o,s+ sSoo")],
        irons: line("H.H. L..L H.H. L.L."),
        block: line("X.X. x..x X.X. x.x."),
        ways: Ways { short: &[2, 4, 0, 6], half: &[1, 6, 3], whole: &[4, 5, 0, 3], breaks: &[3, 2, 1, 0], calls: &[1, 0, 2], intro: 1, ending: 1 },
    },
    Rhythm {
        name: "Samba de Roda",
        bpm: 94.0,
        clave: line("X..x ..x. ..x. x..."),
        fundos: [line("X... ..x. X... ..x."), line(".... X... .... X...")],
        dobra: [line("..x. x..x ..x. x.xx"), line("X.x. x..x X.x. x.xx"), line("X.xx x.xx X.xx xxxx")],
        repique: [line("X..x ..x. X..x .xx."), line("X.xx ..x. X.xx .xx."), line("X,xx ,xx, X,xx ,xxx")],
        caixa: [line("x.r. x.x. x.r. x.x."), line("x,r, x,rx ,r,x ,rx,"), line("X,r, X,rx X,r, X,rr")],
        timbau: [line("o.s. +soo .s.+ sooo"), line("o.ss +soo .ss+ sooo"), line("s.ss +soo s.ss +ooo | s.ss +soo sSos oSoo")],
        irons: line("H..L .H.L H..L .H.L"),
        block: line("X..x ..x. ..x. x..."),
        ways: Ways { short: &[4, 2, 0, 5, 6], half: &[6, 4, 1, 3], whole: &[4, 0, 3, 1], breaks: &[2, 3, 1, 4], calls: &[2, 0, 1], intro: 1, ending: 1 },
    },
    Rhythm {
        name: "Pagodão",
        bpm: 116.0,
        clave: line("X..x ..x. .x.. x..."),
        fundos: [line("X..x .... X..x ...."), line(".... X... .... X...")],
        dobra: [line("..x. xx.. ..x. xx.."), line("X.x. xxx. X.x. xxx."), line("X.xx xxx. X.xx xxxx")],
        repique: [line("..x. X.xx ..x. X.xx"), line("x.x. X.xx x.x. X.xx"), line("X,xx X,xx X,xx X,XX")],
        caixa: [line("..X. ..X. ..X. ..X."), line("x,X, x,X, x,X, x,XX"), line("x,r, X,r, x,r, X,rr")],
        timbau: [line("+..s +oo+ +..s +oo+"), line("+o.s +oo+ +o.s +ooo"), line("so.s s+oo so.s s+oo | so.s s+oo SoSo SSoo")],
        irons: TRIANGLE,
        block: line("X..x ..x. .x.. x..."),
        ways: Ways { short: &[4, 1, 6, 5, 0], half: &[2, 4, 3, 0], whole: &[1, 4, 6, 3], breaks: &[4, 2, 0, 1, 3], calls: &[2, 0, 1], intro: 0, ending: 2 },
    },
    Rhythm {
        name: "Samba Duro",
        bpm: 108.0,
        clave: line("X.X. .XX. X.X. X..."),
        fundos: [line(".... X... .... X..."), line("X... .... X... ....")],
        dobra: [line(".... xx.. .... xx.."), line(".... xx.x ..x. xx.."), line("..x. xxxx .x.x xxxx")],
        repique: [line("X.X. .XX. X.X. X..."), line("X.X. xXX. X.X. X.x."), line("X,X, XXX, X,X, XXXX")],
        caixa: [line("X.r. xXr. X.r. X.r."), line("X,r, xXr, X,r, X,rr"), line("X,r, XXr, X,r, XXrr")],
        timbau: [line("o.ss +.s. o.ss +.so"), line("o.ss +ss. o.ss +soo"), line("s.ss +sss o.ss +ooo | s.ss +sss oSoS oSoo")],
        irons: TRIANGLE,
        block: line("X.X. .XX. X.X. X..."),
        ways: Ways { short: &[1, 5, 4, 0, 6], half: &[3, 2, 0, 4, 5], whole: &[6, 1, 3, 2], breaks: &[0, 4, 2, 1, 3], calls: &[0, 2, 1], intro: 2, ending: 0 },
    },
    Rhythm {
        name: "Reggae-Samba",
        bpm: 84.0,
        clave: line("X..x ..x. x.X. ...."),
        fundos: [line(".... xx.. .... xx.."), line(".... xx.. .... xx..")],
        dobra: [line("X..x ..x. x.X. ...."), line("X..x .xx. X..x .xx."), line("X.xx .xx. X.xx .xxx")],
        repique: [line("X..x X..x X.X. ...."), line("X..x X..x X.x. X.x."), line("X,,x X,,x X,xx X,xx")],
        caixa: [line("Xrrx Xrrx Xrrx Xrrx"), line("Xrrx Xrrx Xrrx Xrrr"), line("XrrX XrrX XrrX Xrrr")],
        timbau: [line("+... o.s. +... o.s."), line("+..s o.s. +..s o.oo"), line("o.s. +.s. o.s. +.oo | o.s. +.s. o.sS oSoo")],
        irons: TRIANGLE,
        block: line("..x. ..x. ..x. ..x."),
        ways: Ways { short: &[2, 0, 6, 3], half: &[1, 6, 3, 5], whole: &[5, 0, 3, 2], breaks: &[2, 0, 3, 1], calls: &[1, 0, 2], intro: 2, ending: 0 },
    },
    Rhythm {
        name: "Fricote",
        bpm: 126.0,
        clave: line("X..x ..x. ..x. .x.."),
        fundos: WALKING,
        dobra: [line("x..x .x.. x..x .x.."), line("x..x x.xx x..x x.xx"), line("X.xx x.xx X.xx x.xx | X.xx x.xx X.xx XxXX")],
        repique: [line("x.X. x.X. x.X. x.X."), line("X.x. X.x. X.x. X.xx"), line("XxxX xxXx XxxX xxXx")],
        caixa: [line("x.r. x.r. x.r. x.r."), line("x,r, X,r, x,r, X,r,"), line("X,r, X,r, X,r, X,rr")],
        timbau: [line("o.s. +soo .s.+ .soo"), line("o.ss +soo .ss+ sooo"), line("s.ss +sso s.ss +ooo | s.ss +sso sSoS oSoo")],
        irons: TRIANGLE,
        block: line("X..x ..x. ..x. .x.."),
        ways: Ways { short: &[1, 5, 0, 6], half: &[0, 2, 4, 3], whole: &[2, 6, 1, 7], breaks: &[1, 4, 0, 2, 3], calls: &[0, 2, 1], intro: 0, ending: 2 },
    },
    Rhythm {
        name: "Marcha-Afro 2/4",
        bpm: 93.0,
        clave: line("X..X ..X. ..X. .X.."),
        fundos: [line(".... X... .... X..."), line("X... .... X... ....")],
        dobra: [line(".... xxx. .... xxx."), line("xxxx .xxx xxxx .xxx"), line("XXXX .xxx XXXX .xxx")],
        repique: [line("xxXx ..Xx .xX. xxXx"), line("xxXx .xXx xxXx .xXx"), line("XXXX ,xX, XXXX ,xXX")],
        caixa: [line("xxrx .xrx .xrx .xrx"), line("xxrx ,xrx xxrx ,xrx"), line("XXrx ,xrx XXrx ,xrr")],
        timbau: [line("o.s. +.s. o.s. +.oo"), line("o.ss +ss. o.ss +soo"), line("s.ss +sso s.ss +ooo | s.ss +sso sSos oSoo")],
        irons: TRIANGLE,
        block: line("X..X ..X. ..X. .X.."),
        ways: Ways { short: &[5, 1, 2, 0, 6], half: &[5, 0, 3, 2], whole: &[7, 6, 2, 3], breaks: &[0, 4, 1, 2, 3], calls: &[2, 0, 1], intro: 2, ending: 0 },
    },
    Rhythm {
        name: "Samba de Caboclo",
        bpm: 110.0,
        clave: line(".... x.x. x.xx .xx."),
        fundos: WALKING,
        dobra: [line("X... x.x. X... xxxx"), line("X.xx x.xx X.xx x.xx"), line("X.xx x.xx X.xx xxxx")],
        repique: [line("X.X. X..X .X.X .X.."), line("X.X. X.xX .X.X .X.x"), line("X,X, X,XX ,X,X ,XXX")],
        caixa: [line("x.r. x.r. x.r. x.r."), line("x,r, X,r, x,r, X,r,"), line("X,r, X,r, X,r, X,rr")],
        timbau: [line("ss+. oo+. ss+. oo+."), line("ss+. oo+. ss+. oooo"), line("sss. ooo. sss. oooo | sss. ooo. sSs. SoSo")],
        irons: TRIANGLE,
        block: line(".... x.x. x.xx .xx."),
        ways: Ways { short: &[4, 0, 5, 1, 6], half: &[4, 1, 2, 3], whole: &[4, 1, 0, 6], breaks: &[3, 4, 0, 2, 1], calls: &[1, 2, 0], intro: 1, ending: 1 },
    },
];

impl Rhythm {
    /// What `kind` has written for a `tick` of a `beat` in part 0, 1 or 2.
    pub fn at(&self, kind: Kind, part: usize, beat: usize, tick: usize) -> u8 {
        let part = part.min(2);
        match kind {
            Kind::FundoII => self.fundos[0].at(beat, tick),
            Kind::FundoI => self.fundos[1].at(beat, tick),
            Kind::Dobra => self.dobra[part].at(beat, tick),
            Kind::Repique => self.repique[part].at(beat, tick),
            Kind::Caixa => self.caixa[part].at(beat, tick),
            Kind::Timbau => self.timbau[part].at(beat, tick),
            Kind::Agogo => self.irons.at(beat, tick),
            Kind::Bloco => self.block.at(beat, tick),
            // The small ones sing the clave, and in the end fill it in.
            Kind::Bacurinha => match self.clave.at(beat, tick) {
                b'.' if part == 2 && tick.is_multiple_of(TICKS / 2) => b',',
                b'x' if part == 2 => b'X',
                c => c,
            },
            // Three drums to one player: the fundos in low and middle, and
            // the dobra of the part before on top.
            Kind::Virado => match (self.fundos[0].at(beat, tick), self.fundos[1].at(beat, tick)) {
                (b'X', _) => b'1',
                (_, b'X') => b'2',
                (b'x', _) => b'a',
                (_, b'x') => b'b',
                _ if part == 0 => b'.',
                _ => match self.dobra[part - 1].at(beat, tick) {
                    b'X' => b'3',
                    b'x' => b'c',
                    _ => b'.',
                },
            },
        }
    }

    /// Bells rather than a triangle.
    pub fn rings(&self) -> bool {
        self.irons.step(0) == b'H'
    }

    /// Whether anybody of this section has anything to do in it.
    pub fn uses(&self, kind: Kind) -> bool {
        (0..STEPS).any(|s| self.at(kind, 2, s / 4, s % 4 * TICKS / 4) != b'.')
    }
}
