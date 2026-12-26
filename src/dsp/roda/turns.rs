//! What interrupts a rhythm: little turns into the next beat, longer ones
//! into the next bar, stops, calls, ways in and ways out.
//!
//! The words are the street's, heard on seven recordings and written down in
//! docs/ACOUSTICS.md: two quick ones into the &, the ruff of five, sixths that
//! high and low drums hand each other, threes across the four, one repique
//! that asks and the surdos that answer with two, a roll and then everybody
//! on 3-3-2, the surdos a sixteenth ahead of the beat, sixteenths together
//! and out. The sentences are our own.
//!
//! Letters as in [`super::score`], and three more: `L` and `l` are the one in
//! front, loud and not (for the timbau: slap and open), `b` his bass; for the
//! fundos `2` and `1` are the lower and the higher alone.

use super::score::{Line, ON, REST, line};

pub struct Turn {
    /// Repiques, and bacurinhas with them.
    pub high: Line,
    pub caixa: Line,
    pub timbau: Line,
    /// Dobra, and the rack runs down its three drums with it.
    pub dobra: Line,
    pub fundos: Line,
    /// Agogô, triangle, block.
    pub irons: Line,
    /// How hard it begins; it ends a little over full.
    pub grow: f32,
}

const T: Turn = Turn { high: ON, caixa: ON, timbau: ON, dobra: ON, fundos: ON, irons: ON, grow: 1.0 };
const fn t(high: &'static str, caixa: &'static str, timbau: &'static str, dobra: &'static str, fundos: &'static str, grow: f32) -> Turn {
    Turn { high: line(high), caixa: line(caixa), timbau: line(timbau), dobra: line(dobra), fundos: line(fundos), grow, ..T }
}
/// The same with nobody on iron or wood.
const fn bare(high: &'static str, caixa: &'static str, timbau: &'static str, dobra: &'static str, fundos: &'static str, grow: f32) -> Turn {
    Turn { irons: REST, ..t(high, caixa, timbau, dobra, fundos, grow) }
}

/// A turn on every beat, over the rhythm. At the end of a phrase only the
/// last beat of it.
pub const SHORT: [Turn; 7] = [
    // Two quick ones and the &.
    t("..xxX... ..xxX... ..xxX... x.xxX...", "", "..S. ..S. ..S. ..S.", "", "", 1.0),
    // Off the & into the next one.
    t("x.X. x.X. x.X. ..xxxxxX", "", "..S. ..S. ..S. oooooooS", "", "", 0.9),
    // The ruff of five.
    t("....xxxxX....... = ....xxxxX....... X.XX", "", "= ..S. = S.SS", "", "", 1.0),
    // Sixths.
    t("x..xxX x..xxX x..xxX xxxXxX", "= = = rrrr", "s..... s..... s..... S.SS.S", "", "", 0.9),
    // Two slaps and six open ones.
    t("", "", "SSoooooo SSoooooo SSoooooo SoSoSSSS", "", "", 1.0),
    // Everybody but the fundos, straight on.
    t("x.xX x.xX x.xX XxXX", "x,xr x,xr x,xr rrXX", "s.sS s.sS s.sS SoSS", "= = = X.XX", "", 0.9),
    // A hole, and one of them in it.
    t("= = = l.llL...", "= = = ....", "= = = ....", "= = = ....", "= = = ....", 1.0),
];

/// Two beats, and two again.
pub const HALF: [Turn; 7] = [
    // Sixteenths, louder and louder.
    t("xxxx XXXX xxxx XXXX", "rrrr XxXx rrrr XXXX", "soso SSSS soso SSSS", "x.xx XxXX x.xx XXXX", "X... X.X. X... X.XX", 0.72),
    // Sixths: the high ones say it, the low ones say it back.
    t("xxxX.. ...... xxxX.. xxxXxX", "X..X.. ...... X..X.. ....", "...... oooS.. ...... oooS.S", "...... xxxX.. ...... X.XX", "X... .... X... ..X.", 0.92),
    // Three, three, two.
    t("XxxX xxXx XxxX xxXX", "XxxX xxXx XxxX xxXX", "SooS ooSo SooS ooSS", "X..X ..X. X..X .XX.", "X..X ..X. X..X ..XX", 0.92),
    // The surdos have the last word.
    t("XxXx X... XxXx X...", "XxXx X... XxXx X...", "SoSo S... SoSo S...", ".... ..XX .... .XXX", ".... ..XX .... ..XX", 0.95),
    // Everywhere but on the beat; the surdos are on it.
    t(".XxX .XxX .XxX .XXX", ".XxX .XxX .XxX .Xrr", "+.SS +.SS +.SS +SSS", "X... X... X... X.X.", "X... X... X... X...", 0.9),
    // Thirty-seconds.
    t("X.xxX.xx XxxxXxxx X.xxX.xx XxxxXXXX", "rrrr rrrr rrrr rrrr", "S.oo S.oo S.oo SSSS", "X.X. X.XX X.X. XXXX", "X... X... X... X.X.", 0.78),
    // One asks, all answer.
    bare("L.llL.l. X.XX L.llL.l. XXXX", ".... X.XX .... XXXX", ".... S.SS .... SSSS", ".... X.XX .... XXXX", "X... X.XX X... X.XX", 1.0),
];

/// A whole bar.
pub const WHOLE: [Turn; 8] = [
    // The old way into a song: sixths from high to low and back, the last
    // together, half a beat of nothing.
    bare("xxxX.. ...... xxxXxx XxxX..", ".... .... x..X.. X..X..", "s..S.. oooS.. s..S.. SooS..", "...... xxxX.. ...... XxxX..", "X... .... .... ....", 0.92),
    // Threes across the four.
    t("XxxX xxXx xXxx XxXX", "XxxX xxXx xXxx XxXX", "SSoS SoSS oSSo SSSS", "X..X ..X. .X.. X.XX", "X..X ..X. .X.. X.X.", 0.9),
    // Quarters, eighths, sixteenths, thirty-seconds.
    bare("X... X.X. XxXx XxxxXxxx", "X... X.X. XxXx rrrr", "S... S.S. SoSo SoooSooo", "X... X.X. X.X. XxXX", "X... X... X.X. X.X.", 0.66),
    // The high drums ask, the low ones answer.
    bare("X.xx X.X. .... ....", "X.xx X.X. .... ....", ".... .... S..S ..S.", ".... .... X..X ..X.", ".... .... X..X ..X.", 1.0),
    // The timbaus by themselves, over the walking.
    t("X... X... X... X.XX", ",,,, ,,,, ,,,, ,,rr", "SSoooooo SSoooooo SSoooooo SoSoSSSS", ".... .... .... ..XX", "X... X... X... X...", 0.85),
    // Four flams.
    bare(
        "X..............x X..............x X..............x X.xx",
        "X..............x X..............x X..............x X.rr",
        "S..............s S..............s S..............s S.oo",
        "X..............x X..............x X..............x X.X.",
        "X... X... X... X.X.",
        1.0,
    ),
    // All together to the end of the bar.
    bare("XX.. X..X XXXX XXXX", "XX.. X..X rrrr XXXX", "SS.. S..S SoSo SSSS", "XX.. X..X x.xx XxXX", "X... X..X X.X. X.X.", 0.88),
    // The surdos run, the others hold the &.
    t("..X. ..X. ..X. X.XX", "", "..S. ..S. ..S. S.SS", "X.xx X.xx XxXx XxXX", "2.1. 2.1. 2121 2121", 0.82),
];

/// Two bars that everybody knows.
pub const BREAKS: [Turn; 5] = [
    // A roll, and three, three, two under it.
    bare(
        "..XRRRRR RRRRRR.. .... .... | ..XRRRRR RRRRRR.. .... .xxX",
        "..XRRRRR RRRRRR.. .... .... | ..XRRRRR RRRRRR.. .... ....RRRR",
        "S... .... S..S ..S. | S... .... S..S S.SS",
        "X... .... X..X X.X. | X... .... X..X XXXX",
        "X... .... X..X X.X. | X... .... X..X X.X.",
        1.0,
    ),
    // The surdos get there a sixteenth early, for a bar and a half.
    t("", "", "", "...X ...X ...X ...X | ...X ...X X.XX X.XX", "...X ...X ...X ...X | ...X ...X X... X.X.", 1.0),
    // One blow, nobody, one of them, and back in.
    bare("= = = X... | .... ..llL... xxxx XXXX", "= = = X... | .... .... rrrr XXXX", "= = = S... | .... ....ll.L soso SSSS", "= = = X... | .... .... x.xx XxXX", "= = = X... | .... .... X... X.X.", 1.0),
    // Nobody low, and two blows to say so.
    t("", "", "", ".... .... .... .... | .... .... ...X X...", ".... .... .... .... | .... .... ...X X...", 1.0),
    // Threes, together, twice.
    bare("XxxX xxXx xXxx X... | XxxX xxXx X.X. XXXX", "XxxX xxXx xXxx X... | XxxX xxXx X.X. rrXX", "SooS ooSo oSoo S... | SooS ooSo S.S. SSSS", "X..X ..X. .X.. X... | X..X ..X. X.X. X.XX", "X..X ..X. .X.. X... | X..X ..X. X.X. X.X.", 0.95),
];

/// Four bars of one repique asking, and what he gets for it. The first bar
/// is a whole question already.
pub const CALLS: [Turn; 3] = [
    bare(
        "L.ll L.l. L... .... | L.ll L.l. L... .... | L.ll L.ll L.ll L.L. | XxXx XxXx XXXX X...",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | x,x, x,x, rrrr X...",
        ".... .... ..S. S... | .... .... ..S. S... | .... .... .... .... | S.S. S.S. SSSS S...",
        ".... .... ..X. X... | .... .... ..X. X... | .... .... .... .... | X... X... X.X. X...",
        ".... .... ..X. X... | .... .... ..X. X... | .... .... .... .... | X... X... X.X. X...",
        1.0,
    ),
    bare(
        "....llllL....... ....llllL....... L.L. .... | ....llllL....... ....llllL....... L.L. .... | L..L ..L. .L.. L.ll | xxxx xxxx XXXX X...",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | rrrr rrrr XXXX X...",
        ".... .... .... S.S. | .... .... .... S.S. | .... .... .... .... | soso soso SSSS S...",
        ".... .... .... X.X. | .... .... .... X.X. | .... .... .... .... | X... X... X.XX X...",
        ".... .... .... X.X. | .... .... .... X.X. | .... .... .... .... | X... X... X.X. X...",
        1.0,
    ),
    // Six and two, and the group is in: each bar shorter of breath.
    bare(
        ".... ...L llll L.L. | L... ...L llll L.L. | L..lL.l. L..lL.l. L..lL.l. L.llL.ll | xxxX.. xxxX.. xxxXxx X...",
        ".... .... .... .... | X... .... .... .... | X... .... .... .... | X..X.. X..X.. rrrr X...",
        ".... .... .... .... | S..S ..S. .... .... | S... .... .... .... | s..S.. s..S.. sssSss S...",
        ".... .... .... .... | X..X ..X. .... .... | X... X... X... X... | X... X... X.XX X...",
        ".... .... .... .... | X..X ..X. .... .... | X... X... X... X... | X... X... X.X. X...",
        1.0,
    ),
];

/// Four bars before there is a rhythm.
pub const INTROS: [Turn; 3] = [
    // The & and nothing else, a turn into it on every four, and the big one.
    bare(
        ".... .... .... ..llL... | .... .... .... l.llL... | .... ..llL... .... ....llllL....... | xxxX.. ...... xxxXxx XxxX..",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | X..X.. ...... X..X.. X..X..",
        "..S. ..S. ..S. ..S. | ..S. ..S. ..S. ..S. | ..S. ..S. ..S. ..S. | s..S.. oooS.. s..S.. SooS..",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | ...... xxxX.. ...... XxxX..",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
        1.0,
    ),
    // One after another: iron, hands, sticks, and the low ones last.
    t(
        ".... .... .... .... | .... .... .... .... | = = = = | = = = X.XX",
        ".... .... .... .... | .... .... .... .... | = = = = | = = = rrXX",
        ".... .... .... .... | = = = = | = = = = | = = = SoSS",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | = = = X.XX",
        ".... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... X.X.",
        1.0,
    ),
    // From the bottom up.
    bare(
        ".... .... .... .... | .... .... .... .... | = = = = | = = xxxx XXXX",
        ".... .... .... .... | = = = = | = = = = | = = rrrr XXXX",
        ".... .... .... .... | .... .... .... ..llL... | = = = = | = = soso SSSS",
        ".... .... .... .... | = = = = | = = = = | = = x.xx XxXX",
        "",
        1.0,
    ),
];

/// The last bar, before the blow that ends it.
pub const ENDINGS: [Turn; 3] = [
    bare("XX.. X..X XXXX XXXX", "XX.. X..X XXXX XXXX", "SS.. S..S SSSS SSSS", "XX.. X..X XXXX XXXX", "X... X..X X.X. X.X.", 0.86),
    bare("X.xx X.X. X.XX ....", "X.xx X.X. X.XX ....", "S.oo S.S. S.SS ....", "X... X.X. X.XX ....", "X... X.X. X..X ....", 0.95),
    bare("X.xX X.xX X.X. X..X", "X.xX X.xX X.X. X..X", "S.oS S.oS S.S. S..S", "X..X X..X X.X. X..X", "X..X X..X X.X. X..X", 0.92),
];

/// What the one in front says over the others, a beat at a time: small
/// things, then more. Repique, then timbau.
pub const SAYS: [[Line; 8]; 2] = [
    [line("..llL..."), line("l.llL..."), line("....llllL......."), line("..l.llL."), line("....llL."), line("L..lL.l."), line("..l.llll"), line("lllLll")],
    [line("..llL..."), line("L..ll.l."), line("LlLl"), line("LLlL"), line("....llL."), line("b.L.llL."), line("LLllllll"), line("lllLll")],
];
