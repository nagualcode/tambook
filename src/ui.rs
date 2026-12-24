//! Editor: the bloco seen from a first-floor window.
//!
//! The picture is the street: every circle is a drum that is really being
//! computed, every person is the one playing it, and a head lights up with
//! the energy the model says is in it. Under it (beside it, when the window
//! is tall) one column per section, in the section's colour, with the same
//! seven controls in the same order; to the right, what everybody shares.
//! No knobs: a control is a bar you push along. No virtual keyboard: the
//! Keys card says which note is which, and answers when touched.
//!
//! Five plans hold the same controls: `Wide`, `Tall` and `Low` show every
//! section at once, `Small` and `Slim` one at a time. Whichever fills the
//! window and can still be read is used.

mod art;
mod cards;

use crate::dsp::bloco::{SEATS, SECTIONS};
use crate::params::BlocoParamsParamId as P;
use crate::params::{BlocoParams, SECTION_IDS, load_f32};
use crate::presets::{self, Preset};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::editor::{PluginContext, PluginContextReadF32};
use truce_egui::EguiEditor;

pub const MIN_W: u32 = 480;
pub const MIN_H: u32 = 380;
const FONT: &[u8] = include_bytes!("../assets/font/BarlowSemiCondensed-Medium.ttf");
/// Smallest type size in points.
const MIN_TEXT: f32 = 11.0;

type Ctx = PluginContext<BlocoParams>;

pub fn editor(params: Arc<BlocoParams>) -> Box<dyn Editor> {
    let g = Geo::wide();
    Box::new(EguiEditor::with_ui(params, (g.w as u32, g.h as u32), BlocoUi::default()).with_font(FONT).resizable(true).maximizable(true).min_size((MIN_W, MIN_H)))
}

// ---------------------------------------------------------------------------
// Colour: one page in three lights
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Page {
    bg: Color32,
    panel: Color32,
    well: Color32,
    line: Color32,
    ink: Color32,
    dim: Color32,
    ground: Color32,
    /// Drum heads and white cotton.
    head: Color32,
    /// How much of a section's colour goes into the filled part of a bar.
    fill: f32,
    hue: [Color32; SECTIONS],
    dark: bool,
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

const PAPER: Page = Page {
    bg: rgb(0xEDE4D3),
    panel: rgb(0xE4D9C4),
    well: rgb(0xD9CCB4),
    line: rgb(0xBDAE93),
    ink: rgb(0x221D19),
    dim: rgb(0x685D4F),
    ground: rgb(0xCBBB9E),
    head: rgb(0xF8F2E4),
    fill: 0.60,
    hue: [rgb(0xB23A2E), rgb(0xD0672F), rgb(0xDCA62B), rgb(0x92A03A), rgb(0x46905A), rgb(0x34918F), rgb(0x5677AB), rgb(0x935A88)],
    dark: false,
};
const LAMP: Page = Page {
    bg: rgb(0x2A211B),
    panel: rgb(0x342922),
    well: rgb(0x201914),
    line: rgb(0x57473A),
    ink: rgb(0xF3E7D2),
    dim: rgb(0xB9A78F),
    ground: rgb(0x43362C),
    head: rgb(0xEEDDBF),
    fill: 0.58,
    hue: [rgb(0xC4473A), rgb(0xD0703A), rgb(0xD9A53A), rgb(0x9AA647), rgb(0x559B66), rgb(0x459C9A), rgb(0x6885B8), rgb(0xA26995)],
    dark: true,
};
const NIGHT: Page = Page {
    bg: rgb(0x11131A),
    panel: rgb(0x1A1D26),
    well: rgb(0x0B0D12),
    line: rgb(0x373C4A),
    ink: rgb(0xE9E5DB),
    dim: rgb(0x9FA3B0),
    ground: rgb(0x232733),
    head: rgb(0xDDD8CB),
    fill: 0.56,
    hue: [rgb(0xC2493F), rgb(0xCC7140), rgb(0xD2A342), rgb(0x95A24C), rgb(0x52986A), rgb(0x43999B), rgb(0x6685BE), rgb(0xA0699A)],
    dark: true,
};
const PAGES: [Page; 3] = [PAPER, LAMP, NIGHT];

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA77);
    x ^= x >> 13;
    (x & 0xFFFF) as f32 / 65535.0
}

// ---------------------------------------------------------------------------
// Where everything is
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Wide,
    Tall,
    /// A strip along the bottom of a host.
    Low,
    Small,
    /// A phone upright, or a window as narrow as one.
    Slim,
}

impl Shape {
    /// Shows the controls of one section at a time.
    fn single(self) -> bool {
        matches!(self, Self::Small | Self::Slim)
    }
}

const CONTROLS: usize = 7;
const SHARED: usize = 8;

/// One plan, in its own units.
#[derive(Clone, Copy)]
struct Geo {
    shape: Shape,
    w: f32,
    h: f32,
    name: Rect,
    preset: Rect,
    /// Keys, page, silence.
    tools: [Rect; 3],
    street: Rect,
    /// Each section's stretch of street.
    stage: [Rect; SECTIONS],
    /// Where the leader stands, if there is room.
    leader: Option<Rect>,
    chip: [Rect; SECTIONS],
    /// Every section's controls; in `Small` they all lie in one place and
    /// only the chosen section's are there.
    cell: [[Rect; CONTROLS]; SECTIONS],
    /// Names of the controls: beside the rows or over the columns.
    title: [(Pos2, Align2); CONTROLS],
    place: Rect,
    /// Place as two rows of two, or one of four.
    place_rows: usize,
    shared: [Rect; SHARED],
    meter: Rect,
    hint: Option<Rect>,
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

const NOWHERE: Rect = Rect::NOTHING;

impl Geo {
    fn wide() -> Self {
        let (w, h) = (1180.0, 752.0);
        let street = at(14.0, 52.0, 936.0, 346.0);
        let (x0, pitch, cw) = (86.0, 108.0, 104.0);
        let mut g = Self { shape: Shape::Wide, w, h, name: at(16.0, 9.0, 220.0, 34.0), preset: at(300.0, 10.0, 420.0, 32.0), tools: [at(962.0, 10.0, 64.0, 32.0), at(1032.0, 10.0, 62.0, 32.0), at(1100.0, 10.0, 66.0, 32.0)], street, stage: [NOWHERE; SECTIONS], leader: Some(at(16.0, 214.0, 68.0, 180.0)), chip: [NOWHERE; SECTIONS], cell: [[NOWHERE; CONTROLS]; SECTIONS], title: [(Pos2::ZERO, Align2::RIGHT_CENTER); CONTROLS], place: at(962.0, 52.0, 204.0, 72.0), place_rows: 2, shared: [NOWHERE; SHARED], meter: at(962.0, 644.0, 204.0, 10.0), hint: Some(at(962.0, 664.0, 204.0, 74.0)) };
        for s in 0..SECTIONS {
            let x = x0 + pitch * s as f32;
            g.stage[s] = at(x, street.top() + 6.0, cw, street.height() - 12.0);
            g.chip[s] = at(x, 406.0, cw, 32.0);
            for c in 0..CONTROLS {
                g.cell[s][c] = at(x, 444.0 + 42.3 * c as f32, cw, 38.0);
            }
        }
        for c in 0..CONTROLS {
            g.title[c].0 = pos2(x0 - 10.0, g.cell[0][c].center().y);
        }
        for k in 0..SHARED {
            g.shared[k] = at(962.0, 132.0 + 63.4 * k as f32, 204.0, 58.0);
        }
        g
    }

    fn tall() -> Self {
        let (w, h) = (760.0, 1136.0);
        let street = at(12.0, 96.0, 736.0, 388.0);
        let mut g = Self { shape: Shape::Tall, w, h, name: at(14.0, 9.0, 220.0, 34.0), preset: at(12.0, 52.0, 736.0, 36.0), tools: [at(534.0, 10.0, 68.0, 34.0), at(608.0, 10.0, 66.0, 34.0), at(680.0, 10.0, 68.0, 34.0)], street, stage: [NOWHERE; SECTIONS], leader: None, chip: [NOWHERE; SECTIONS], cell: [[NOWHERE; CONTROLS]; SECTIONS], title: [(Pos2::ZERO, Align2::CENTER_BOTTOM); CONTROLS], place: at(12.0, 922.0, 736.0, 42.0), place_rows: 1, shared: [NOWHERE; SHARED], meter: at(12.0, 1082.0, 736.0, 10.0), hint: Some(at(12.0, 1100.0, 736.0, 28.0)) };
        for s in 0..SECTIONS {
            let (col, row) = (s % 4, s / 4);
            g.stage[s] = at(street.left() + 6.0 + 182.0 * col as f32, street.top() + 6.0 + 190.0 * row as f32, 178.0, 186.0);
            let y = 512.0 + 50.0 * s as f32;
            g.chip[s] = at(12.0, y, 112.0, 46.0);
            for c in 0..CONTROLS {
                g.cell[s][c] = at(130.0 + 88.6 * c as f32, y, 85.0, 46.0);
            }
        }
        for c in 0..CONTROLS {
            g.title[c].0 = pos2(g.cell[0][c].center().x, 508.0);
        }
        for k in 0..SHARED {
            g.shared[k] = at(12.0 + 184.8 * (k % 4) as f32, 972.0 + 54.0 * (k / 4) as f32, 181.0, 50.0);
        }
        g
    }

    fn low() -> Self {
        let (w, h) = (1400.0, 420.0);
        let street = at(10.0, 46.0, 500.0, 366.0);
        let mut g = Self { shape: Shape::Low, w, h, name: at(10.0, 7.0, 146.0, 33.0), preset: at(166.0, 8.0, 344.0, 32.0), tools: [at(1196.0, 8.0, 60.0, 30.0), at(1260.0, 8.0, 62.0, 30.0), at(1326.0, 8.0, 64.0, 30.0)], street, stage: [NOWHERE; SECTIONS], leader: None, chip: [NOWHERE; SECTIONS], cell: [[NOWHERE; CONTROLS]; SECTIONS], title: [(Pos2::ZERO, Align2::RIGHT_CENTER); CONTROLS], place: at(1196.0, 44.0, 194.0, 62.0), place_rows: 2, shared: [NOWHERE; SHARED], meter: at(1196.0, 405.0, 194.0, 7.0), hint: None };
        for s in 0..SECTIONS {
            let (col, row) = (s % 4, s / 4);
            g.stage[s] = at(street.left() + 5.0 + 123.0 * col as f32, street.top() + 5.0 + 179.0 * row as f32, 121.0, 177.0);
            let x = 580.0 + 76.4 * s as f32;
            g.chip[s] = at(x, 8.0, 73.0, 30.0);
            for c in 0..CONTROLS {
                g.cell[s][c] = at(x, 44.0 + 52.7 * c as f32, 73.0, 48.6);
            }
        }
        for c in 0..CONTROLS {
            g.title[c].0 = pos2(572.0, g.cell[0][c].center().y);
        }
        for k in 0..SHARED {
            g.shared[k] = at(1196.0, 111.0 + 36.6 * k as f32, 194.0, 33.0);
        }
        g
    }

    fn small() -> Self {
        let (w, h) = (600.0, 474.0);
        let street = at(8.0, 42.0, 584.0, 156.0);
        let mut g = Self { shape: Shape::Small, w, h, name: at(10.0, 5.0, 124.0, 32.0), preset: at(142.0, 5.0, 262.0, 32.0), tools: [at(410.0, 5.0, 58.0, 32.0), at(472.0, 5.0, 56.0, 32.0), at(532.0, 5.0, 60.0, 32.0)], street, stage: [NOWHERE; SECTIONS], leader: None, chip: [NOWHERE; SECTIONS], cell: [[NOWHERE; CONTROLS]; SECTIONS], title: [(Pos2::ZERO, Align2::LEFT_CENTER); CONTROLS], place: at(8.0, 346.0, 584.0, 36.0), place_rows: 1, shared: [NOWHERE; SHARED], meter: at(8.0, 466.0, 584.0, 5.0), hint: None };
        for s in 0..SECTIONS {
            let x = 8.0 + 73.2 * s as f32;
            g.stage[s] = at(x, street.top() + 3.0, 71.0, street.height() - 6.0);
            g.chip[s] = at(x, 203.0, 71.0, 34.0);
            for c in 0..CONTROLS {
                // Four and three.
                let (col, row) = if c < 4 { (c, 0) } else { (c - 4, 1) };
                let cw = if row == 0 { 143.2 } else { 192.0 };
                g.cell[s][c] = at(8.0 + (cw + 3.7) * col as f32, 243.0 + 50.0 * row as f32, cw, 46.5);
            }
        }
        for k in 0..SHARED {
            g.shared[k] = at(8.0 + 146.9 * (k % 4) as f32, 386.0 + 39.5 * (k / 4) as f32, 143.2, 36.0);
        }
        g
    }

    fn slim() -> Self {
        let (w, h) = (480.0, 900.0);
        let street = at(8.0, 84.0, 464.0, 306.0);
        let mut g = Self { shape: Shape::Slim, w, h, name: at(10.0, 6.0, 170.0, 32.0), preset: at(8.0, 44.0, 464.0, 34.0), tools: [at(268.0, 6.0, 64.0, 32.0), at(336.0, 6.0, 64.0, 32.0), at(404.0, 6.0, 68.0, 32.0)], street, stage: [NOWHERE; SECTIONS], leader: None, chip: [NOWHERE; SECTIONS], cell: [[NOWHERE; CONTROLS]; SECTIONS], title: [(Pos2::ZERO, Align2::LEFT_CENTER); CONTROLS], place: at(8.0, 662.0, 464.0, 38.0), place_rows: 1, shared: [NOWHERE; SHARED], meter: at(8.0, 868.0, 464.0, 6.0), hint: Some(at(8.0, 877.0, 464.0, 20.0)) };
        for s in 0..SECTIONS {
            let (col, row) = (s % 4, s / 4);
            g.stage[s] = at(street.left() + 3.0 + 115.0 * col as f32, street.top() + 4.0 + 150.0 * row as f32, 113.0, 148.0);
            g.chip[s] = at(8.0 + 116.7 * col as f32, 396.0 + 38.0 * row as f32, 113.5, 34.0);
            for c in 0..CONTROLS {
                g.cell[s][c] = if c == 0 { at(8.0, 478.0, 464.0, 44.0) } else { at(8.0 + 233.5 * ((c - 1) % 2) as f32, 526.0 + 44.0 * ((c - 1) / 2) as f32, 230.5, 40.0) };
            }
        }
        for k in 0..SHARED {
            g.shared[k] = at(8.0 + 233.5 * (k % 2) as f32, 704.0 + 41.0 * (k / 2) as f32, 230.5, 37.5);
        }
        g
    }
}

#[derive(Clone, Copy)]
struct View {
    rect: Rect,
    g: Geo,
    origin: Pos2,
    scale: f32,
}

impl View {
    fn new(rect: Rect) -> Self {
        let fit = |g: &Geo| ((rect.width() - 4.0) / g.w).min((rect.height() - 4.0) / g.h).max(0.05);
        // The one that draws largest; a later one has to win by 4 %, so that
        // nothing flickers near a tie.
        let largest = |all: &[Geo]| all.iter().skip(1).fold(all[0], |a, b| if fit(b) > fit(&a) * 1.04 { *b } else { a });
        let mut g = largest(&[Geo::wide(), Geo::tall(), Geo::low()]);
        // None of the full ones can be read: one section at a time.
        if fit(&g) < 0.66 {
            g = largest(&[Geo::small(), Geo::slim()]);
        }
        Self::of(rect, g, fit(&g))
    }

    fn of(rect: Rect, g: Geo, scale: f32) -> Self {
        Self { rect, g, origin: rect.center() - vec2(g.w, g.h) * (0.5 * scale), scale }
    }

    fn p(&self, p: Pos2) -> Pos2 {
        self.origin + p.to_vec2() * self.scale
    }

    fn r(&self, r: Rect) -> Rect {
        Rect::from_min_max(self.p(r.min), self.p(r.max))
    }

    fn s(&self, x: f32) -> f32 {
        x * self.scale
    }

    fn font(&self, size: f32) -> FontId {
        FontId::proportional((size * self.scale).max(MIN_TEXT))
    }

    fn round(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.scale).clamp(1.0, 20.0) as u8)
    }

    fn line(&self, w: f32, c: Color32) -> Stroke {
        Stroke::new((w * self.scale).max(0.7), c)
    }
}

/// Text cut short with an ellipsis past `max_w` points; returns where it is.
fn text(pt: &egui::Painter, at: Pos2, align: Align2, s: &str, font: FontId, col: Color32, max_w: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(s.to_owned(), font, col);
    job.wrap = egui::text::TextWrapping { max_width: max_w.max(MIN_TEXT), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = pt.layout_job(job);
    let r = align.anchor_size(at, galley.size());
    pt.galley(r.min, galley, col);
    r
}

// ---------------------------------------------------------------------------
// What the editor remembers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Card {
    Presets,
    Keys,
}

/// What the picture knows of one drum.
#[derive(Clone, Copy)]
struct Seen {
    energy: f32,
    /// When it was last struck, on the editor's clock, and with which hand.
    at: f32,
    left: bool,
}

impl Default for Seen {
    fn default() -> Self {
        Self { energy: 0.0, at: -100.0, left: false }
    }
}

struct BlocoUi {
    seen: [[Seen; SEATS]; SECTIONS],
    /// The section whose controls `Small` shows.
    chosen: usize,
    card: Option<Card>,
    infos: Vec<ParamInfo>,
    /// Set by whatever is under the pointer, shown on the next frame.
    hint: Option<(String, Color32)>,
    ground: Option<(art::GroundKey, Arc<egui::Mesh>)>,
    epoch: Option<f64>,
}

impl Default for BlocoUi {
    fn default() -> Self {
        Self { seen: [[Seen::default(); SEATS]; SECTIONS], chosen: 4, card: None, infos: Vec::new(), hint: None, ground: None, epoch: None }
    }
}

/// Opens a card for a screenshot: 1 presets, 2 keys.
#[cfg(test)]
pub(crate) static TEST_CARD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Energy in a head (J) to brightness: seven decades from still to white.
fn glow(energy: f32) -> f32 {
    ((energy.max(1e-12).log10() + 5.5) / 5.5).clamp(0.0, 1.0)
}

impl truce_egui::EditorUi<BlocoParams> for BlocoUi {
    fn ui(&mut self, ui: &mut egui::Ui, ctx: &Ctx) {
        if self.infos.is_empty() {
            self.infos = ctx.params().param_infos();
        }
        let now = ui.input(|i| i.time);
        let time = (now - *self.epoch.get_or_insert(now)) as f32;
        let pg = PAGES[ctx.params().page.load().min(2) as usize];
        let v = View::new(ui.available_rect_before_wrap());
        ui.painter().rect_filled(v.rect, CornerRadius::ZERO, pg.bg);
        let hint = self.hint.take();
        header(ui, ctx, self, v, &pg);
        art::street(ui, ctx, self, v, &pg, time);
        sections(ui, ctx, self, v, &pg);
        shared(ui, ctx, self, v, &pg);
        let hint = hint.unwrap_or_else(|| match self.current(ctx) {
            Some(i) => (format!("{}. {}", presets::library()[i].name, presets::library()[i].comment), pg.dim),
            None => ("Edited. Nobody has a name for this one yet.".into(), pg.dim),
        });
        hint_line(ui, v, &pg, &hint);
        #[cfg(test)]
        match TEST_CARD.load(Ordering::Relaxed) {
            1 => self.card = Some(Card::Presets),
            2 => self.card = Some(Card::Keys),
            _ => {}
        }
        match self.card {
            Some(Card::Presets) => cards::presets(ui, ctx, self, v, &pg),
            Some(Card::Keys) => cards::keys(ui, ctx, self, v, &pg),
            None => {}
        }
        let busy = self.seen.iter().flatten().any(|s| s.energy > 1e-7);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(if busy { 16 } else { 33 }));
    }

    fn state_changed(&mut self, _ctx: &Ctx) {
        self.card = None;
    }
}

impl BlocoUi {
    fn info(&self, id: P) -> Option<&ParamInfo> {
        let id: u32 = id.into();
        self.infos.iter().find(|i| i.id == id)
    }

    fn default_of(&self, id: P) -> f64 {
        self.info(id).map_or(0.5, |i| i.range.normalize(i.default_plain))
    }

    fn preset_norm(&self, key: &str, plain: f64) -> Option<(P, f64)> {
        let id = crate::params::key_id(key)?;
        Some((id, self.info(id)?.range.normalize(plain)))
    }

    fn load(&self, ctx: &Ctx, p: &Preset) {
        for (k, x) in &p.values {
            if let Some((id, n)) = self.preset_norm(k, *x)
                && (f64::from(ctx.get_param(id)) - n).abs() > 1e-5
            {
                ctx.automate(id, n);
            }
        }
        // A new bloco turns the corner: the old one stops.
        ctx.params().ui.preset_epoch.fetch_add(1, Ordering::Relaxed);
    }

    fn current(&self, ctx: &Ctx) -> Option<usize> {
        presets::library().iter().position(|p| p.values.iter().all(|(k, x)| self.preset_norm(k, *x).is_none_or(|(id, n)| (f64::from(ctx.get_param(id)) - n).abs() < 2e-3)))
    }
}

// ---------------------------------------------------------------------------
// Header
// ---------------------------------------------------------------------------

/// A flat button; true when pressed.
fn button(ui: &mut egui::Ui, v: View, pg: &Page, r: Rect, id: &str, label: &str, on: bool) -> bool {
    let rr = v.r(r);
    let resp = ui.interact(rr, ui.id().with(id), Sense::click());
    let pt = ui.painter();
    pt.rect_filled(rr, v.round(5.0), if on { mix(pg.panel, pg.ink, 0.18) } else if resp.hovered() { mix(pg.panel, pg.ink, 0.08) } else { pg.panel });
    text(pt, rr.center(), Align2::CENTER_CENTER, label, v.font(13.5), if on || resp.hovered() { pg.ink } else { pg.dim }, rr.width() - 6.0);
    resp.clicked()
}

fn header(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page) {
    let g = v.g;
    // The name, and a drum before it.
    {
        let r = v.r(g.name);
        let pt = ui.painter();
        let c = pos2(r.left() + r.height() * 0.46, r.center().y);
        art::emblem(pt, c, r.height() * 0.42, pg);
        text(pt, pos2(r.left() + r.height() * 1.05, r.center().y), Align2::LEFT_CENTER, "TAMBOOK", v.font(if matches!(g.shape, Shape::Small | Shape::Low) { 19.0 } else { 25.0 }), pg.ink, r.width() - r.height());
    }
    // Presets.
    let lib = presets::library();
    let cur = me.current(ctx);
    let r = g.preset;
    let bw = r.height();
    for (id, label, x, step) in [("prev", "‹", r.left(), lib.len() - 1), ("next", "›", r.right() - bw, 1)] {
        if button(ui, v, pg, at(x, r.top(), bw, r.height()), id, label, false) {
            me.load(ctx, &lib[cur.map_or(0, |c| (c + step) % lib.len())]);
        }
    }
    let mid = v.r(Rect::from_min_max(pos2(r.left() + bw + 3.0, r.top()), pos2(r.right() - bw - 3.0, r.bottom())));
    let resp = ui.interact(mid, ui.id().with("preset"), Sense::click());
    let open = me.card == Some(Card::Presets);
    if resp.clicked() {
        me.card = if open { None } else { Some(Card::Presets) };
    }
    let pt = ui.painter();
    pt.rect_filled(mid, v.round(5.0), if resp.hovered() || open { mix(pg.panel, pg.ink, 0.08) } else { pg.panel });
    match cur {
        Some(i) => {
            let cat = text(pt, pos2(mid.left() + v.s(12.0), mid.center().y), Align2::LEFT_CENTER, &lib[i].category, v.font(12.0), pg.dim, mid.width() * 0.3);
            text(pt, pos2(mid.center().x.max(cat.right() + v.s(50.0)), mid.center().y), Align2::CENTER_CENTER, &lib[i].name, v.font(16.0), pg.ink, mid.width() * 0.55);
        }
        None => {
            text(pt, mid.center(), Align2::CENTER_CENTER, "Edited", v.font(15.0), pg.dim, mid.width() * 0.7);
        }
    }
    // Keys, the light, silence.
    if button(ui, v, pg, g.tools[0], "keys", "Keys", me.card == Some(Card::Keys)) {
        me.card = if me.card == Some(Card::Keys) { None } else { Some(Card::Keys) };
    }
    let cell = v.r(g.tools[1]);
    let resp = ui.interact(cell, ui.id().with("page"), Sense::click());
    let page = ctx.params().page.load().min(2);
    if resp.clicked() {
        ctx.params().page.store((page + 1) % 3);
    }
    let pt = ui.painter();
    pt.rect_filled(cell, v.round(5.0), if resp.hovered() { mix(pg.panel, pg.ink, 0.08) } else { pg.panel });
    for (k, p) in PAGES.iter().enumerate() {
        let c = cell.center() + vec2((k as f32 - 1.0) * v.s(16.0), 0.0);
        let on = k as u32 == page;
        pt.circle_filled(c, v.s(5.4), p.bg);
        pt.circle_stroke(c, v.s(if on { 6.6 } else { 5.4 }), v.line(if on { 2.0 } else { 1.0 }, if on { pg.ink } else { pg.dim }));
    }
    if button(ui, v, pg, g.tools[2], "silence", "Silence", false) {
        ctx.params().ui.panic.fetch_add(1, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------------------
// Controls
// ---------------------------------------------------------------------------

/// Where a bar grows from.
#[derive(Clone, Copy, PartialEq)]
enum From {
    Left,
    Middle,
    /// A row of people.
    Heads(u32),
}

const NAMES: [(&str, From, &str); CONTROLS] = [
    ("Players", From::Heads(12), "How many people play it. Every one has a drum of their own."),
    ("Level", From::Left, "How loud the section is."),
    ("Tune", From::Middle, "All the tuning rods of the section at once, in semitones."),
    ("Ring", From::Left, "How long the heads sing, against the drum as built."),
    ("Attack", From::Middle, "What hits them, from felt to wood. In the middle, what usually does."),
    ("Loose", From::Left, "How far either side of the beat they land, each in their own way."),
    ("Side", From::Middle, "Which side of the street the section is on."),
];

const EVERYBODY: [(&str, P, From, &str); SHARED] = [
    ("Room", P::Room, From::Left, "How much of the place answers back."),
    ("Distance", P::Distance, From::Left, "Where the microphones are: on the heads, or across the street on a balcony."),
    ("Width", P::Width, From::Left, "How far apart everybody stands."),
    ("Crowd", P::Crowd, From::Left, "Every section's Loose at once. Halfway is a good Sunday."),
    ("Wires", P::Wires, From::Left, "Tension of the snares under the caixas. Slack ones talk to the fundos."),
    ("Fist", P::Fist, From::Left, "The leader closes a hand and every head is damped. The mod wheel does the same."),
    ("Glue", P::Glue, From::Left, "A compressor that leans on everybody together."),
    ("Output", P::Output, From::Left, "The last fader."),
];

fn ids(s: usize) -> [P; CONTROLS] {
    let i = SECTION_IDS[s];
    [i.players, i.level, i.tune, i.ring, i.attack, i.loose, i.side]
}

/// One control: a bar pushed along by dragging (Shift: fine), sent home by a
/// double click, nudged by the wheel.
#[allow(clippy::too_many_arguments)]
fn bar(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page, r: Rect, id: P, from: From, label: Option<&str>, hue: Color32, off: bool, hint: &str) {
    let rr = v.r(r);
    let resp = ui.interact(rr.expand(v.s(1.0)), ui.id().with(("bar", u32::from(id))), Sense::click_and_drag());
    let raw_id = resp.id.with("raw");
    let mut x = ctx.get_param(id);
    if resp.drag_started() {
        ctx.begin_edit(id);
        // The pixels it took to be sure this is a drag count too.
        let late = ui.input(|i| i.pointer.press_origin().zip(i.pointer.interact_pos())).map_or(0.0, |(a, b)| b.x - a.x - resp.drag_delta().x);
        ui.ctx().data_mut(|d| d.insert_temp(raw_id, x + late / rr.width()));
    }
    if resp.dragged() {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.15 } else { 1.0 };
        let d = resp.drag_delta();
        let raw: f32 = ui.ctx().data(|m| m.get_temp(raw_id)).unwrap_or(x);
        let raw = (raw + fine * (d.x / rr.width() - d.y / (rr.width() * 2.0))).clamp(0.0, 1.0);
        ui.ctx().data_mut(|m| m.insert_temp(raw_id, raw));
        ctx.set_param(id, f64::from(raw));
        x = ctx.get_param(id);
    }
    if resp.drag_stopped() {
        ctx.end_edit(id);
    }
    let inner = rr.shrink(v.s(1.5));
    // A row of people: where the first stands, and the step to the next.
    let row = |most: u32| {
        let left = inner.left() + v.s(if label.is_some() { 8.0 } else { 24.0 });
        (left, (inner.right() - v.s(4.0) - left) / most as f32)
    };
    if let From::Heads(most) = from {
        // Touch one, and that many come.
        if let (true, Some(p)) = (resp.clicked(), resp.interact_pointer_pos()) {
            let (left, step) = row(most);
            let n = ((p.x - left) / step).floor().clamp(0.0, (most - 1) as f32);
            ctx.automate(id, f64::from(n / (most - 1) as f32));
            x = ctx.get_param(id);
        }
    } else if resp.double_clicked() {
        ctx.automate(id, me.default_of(id));
    }
    let hot = resp.hovered() || resp.dragged();
    if hot {
        me.hint = Some((format!("{}. {hint}", me.info(id).map_or("", |i| i.name)), hue));
    }
    let pt = ui.painter();
    let hue = if off { mix(pg.well, pg.dim, 0.35) } else { hue };
    let ink = if off { pg.dim } else { pg.ink };
    let round = v.round(4.0);
    pt.rect_filled(rr, round, if hot { mix(pg.well, pg.ink, 0.06) } else { pg.well });
    let full = mix(pg.well, hue, if hot { pg.fill + 0.12 } else { pg.fill });
    let edge = inner.left() + inner.width() * x;
    match from {
        From::Left => {
            if x > 0.004 {
                pt.rect_filled(Rect::from_min_max(inner.min, pos2(edge, inner.bottom())), v.round(3.0), full);
            }
        }
        From::Middle => {
            let c = inner.center().x;
            pt.rect_filled(Rect::from_min_max(pos2(c.min(edge), inner.top()), pos2(c.max(edge), inner.bottom())), CornerRadius::ZERO, full);
            pt.line_segment([pos2(c, inner.top()), pos2(c, inner.bottom())], v.line(1.0, mix(pg.well, pg.ink, 0.25)));
        }
        From::Heads(_) => {}
    }
    let value = ctx.format_param(id);
    if let From::Heads(most) = from {
        let n = (x * (most - 1) as f32).round() as u32 + 1;
        let (left, step) = row(most);
        let y = if label.is_some() { inner.bottom() - v.s(11.0) } else { inner.center().y };
        let rad = (step * 0.36).min(v.s(5.0));
        for k in 0..most {
            let c = pos2(left + step * (k as f32 + 0.5), y);
            if k < n { pt.circle_filled(c, rad, if off { hue } else { mix(hue, pg.ink, if pg.dark { 0.0 } else { 0.12 }) }) } else { pt.circle_filled(c, rad * 0.55, mix(pg.well, pg.ink, 0.16)) };
        }
    } else if resp.dragged() || hot {
        pt.line_segment([pos2(edge, inner.top()), pos2(edge, inner.bottom())], v.line(2.0, mix(hue, pg.ink, 0.45)));
    }
    let pad = v.s(8.0);
    match label {
        None => {
            text(pt, pos2(rr.left() + pad, rr.center().y), Align2::LEFT_CENTER, &value, v.font(14.0), ink, rr.width() - pad * 1.3);
        }
        Some(l) if matches!(from, From::Heads(_)) => {
            let a = text(pt, pos2(rr.left() + pad, rr.top() + v.s(3.0)), Align2::LEFT_TOP, l, v.font(13.0), pg.dim, rr.width() * 0.6);
            text(pt, pos2(rr.right() - pad, rr.top() + v.s(3.0)), Align2::RIGHT_TOP, &value, v.font(13.0), ink, rr.right() - pad - a.right());
        }
        Some(l) => {
            let b = text(pt, pos2(rr.right() - pad, rr.center().y), Align2::RIGHT_CENTER, &value, v.font(14.0), ink, rr.width() * 0.62);
            text(pt, pos2(rr.left() + pad, rr.center().y), Align2::LEFT_CENTER, l, v.font(14.0), if off { pg.dim } else { mix(pg.ink, pg.dim, 0.18) }, b.left() - rr.left() - pad * 1.5);
        }
    }
}

/// Relative luminance (WCAG).
fn luminance(c: Color32) -> f32 {
    let l = |x: u8| {
        let x = f32::from(x) / 255.0;
        if x <= 0.040_45 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * l(c.r()) + 0.7152 * l(c.g()) + 0.0722 * l(c.b())
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A section's colour as a plate for its name: dark ink on the yellows,
/// cotton on the rest, which are deepened until it can be read.
fn plate(hue: Color32) -> (Color32, Color32) {
    let (dark, cotton) = (rgb(0x221D19), rgb(0xFFFBF2));
    if contrast(hue, dark) > 6.0 {
        return (hue, dark);
    }
    let mut c = hue;
    while contrast(c, cotton) < 4.5 {
        c = mix(c, dark, 0.05);
    }
    (c, cotton)
}

fn sections(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page) {
    let g = v.g;
    let small = g.shape.single();
    for s in 0..SECTIONS {
        let on_id = SECTION_IDS[s].on;
        let on = ctx.get_param(on_id) > 0.5;
        let hue = pg.hue[s];
        let r = v.r(g.chip[s]);
        let resp = ui.interact(r, ui.id().with(("chip", s)), Sense::click());
        if resp.clicked() {
            // In the small plan the first touch shows the section, the next
            // sends it home or calls it back.
            if small && me.chosen != s {
                me.chosen = s;
            } else {
                ctx.automate(on_id, if on { 0.0 } else { 1.0 });
            }
        }
        if resp.hovered() {
            me.hint = Some((format!("{}. {}", SECTION_IDS[s].name, art::ABOUT[s]), hue));
        }
        let chosen = small && me.chosen == s;
        let loud = me.seen[s].iter().fold(0.0f32, |m, x| m.max(glow(x.energy)));
        let pt = ui.painter();
        let (plate, ink) = if on { plate(hue) } else { (pg.well, pg.dim) };
        pt.rect_filled(r, v.round(5.0), if resp.hovered() { mix(plate, pg.ink, 0.12) } else { plate });
        if on && loud > 0.0 {
            let lamp = Rect::from_min_max(pos2(r.left() + v.s(7.0), r.bottom() - v.s(4.6)), pos2(r.right() - v.s(7.0), r.bottom() - v.s(2.0)));
            pt.rect_filled(lamp, v.round(1.5), alpha(rgb(0xFFF6E2), loud * loud));
        }
        if chosen {
            pt.rect_stroke(r.expand(v.s(1.0)), v.round(6.0), v.line(2.0, pg.ink), StrokeKind::Outside);
        }
        let name = if small || g.shape == Shape::Low { art::SHORT[s] } else { SECTION_IDS[s].name };
        let at = if g.shape == Shape::Tall { (pos2(r.left() + v.s(11.0), r.center().y), Align2::LEFT_CENTER) } else { (r.center(), Align2::CENTER_CENTER) };
        let t = text(pt, at.0, at.1, name, v.font(if small || g.shape == Shape::Low { 13.0 } else { 15.0 }), ink, r.width() - v.s(8.0));
        if !on {
            pt.line_segment([pos2(t.left() - 2.0, t.center().y + 1.0), pos2(t.right() + 2.0, t.center().y + 1.0)], v.line(1.2, pg.dim));
        }
        if small && !chosen {
            continue;
        }
        for (c, id) in ids(s).into_iter().enumerate() {
            let (label, from, hint) = NAMES[c];
            let from = if s == 3 && c == 0 { From::Heads(4) } else { from };
            let hint = if s == 3 && c == 0 { "How many racks: one person and three drums each." } else { hint };
            bar(ui, ctx, me, v, pg, g.cell[s][c], id, from, small.then_some(label), hue, !on, hint);
        }
    }
    if !small {
        for (c, (label, _, _)) in NAMES.iter().enumerate() {
            let (p, align) = g.title[c];
            text(ui.painter(), v.p(p), align, label, v.font(13.5), pg.dim, v.s(80.0));
        }
    }
}

fn shared(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page) {
    let g = v.g;
    let hue = mix(pg.dim, pg.ink, 0.25);
    // The place.
    let now = (ctx.get_param(P::Place) * 3.0).round() as usize;
    let cols = 4 / g.place_rows;
    let (cw, ch) = (g.place.width() / cols as f32, g.place.height() / g.place_rows as f32);
    for (k, name) in ["Studio", "Street", "Square", "Court"].into_iter().enumerate() {
        let r = at(g.place.left() + cw * (k % cols) as f32, g.place.top() + ch * (k / cols) as f32, cw, ch).shrink(1.5);
        let rr = v.r(r);
        let resp = ui.interact(rr, ui.id().with(("place", k)), Sense::click());
        if resp.clicked() {
            ctx.automate(P::Place, k as f64 / 3.0);
        }
        if resp.hovered() {
            me.hint = Some((format!("Place. {}", art::PLACE[k]), hue));
        }
        let on = k == now;
        let pt = ui.painter();
        pt.rect_filled(rr, v.round(4.0), if on { mix(pg.well, pg.ink, if pg.dark { 0.32 } else { 0.78 }) } else if resp.hovered() { mix(pg.well, pg.ink, 0.08) } else { pg.well });
        text(pt, rr.center(), Align2::CENTER_CENTER, name, v.font(14.5), if on { if pg.dark { pg.ink } else { pg.bg } } else { pg.dim }, rr.width() - 6.0);
    }
    for (k, (label, id, from, hint)) in EVERYBODY.into_iter().enumerate() {
        bar(ui, ctx, me, v, pg, g.shared[k], id, from, Some(label), hue, false, hint);
    }
    // The meter.
    let m = v.r(g.meter);
    let pt = ui.painter();
    for (k, p) in ctx.params().ui.peak.iter().enumerate() {
        let db = 20.0 * load_f32(p).max(1e-6).log10();
        let h = m.height() * 0.5;
        let r = Rect::from_min_size(m.min + vec2(0.0, h * k as f32), vec2(m.width(), h - 1.0));
        pt.rect_filled(r, CornerRadius::ZERO, pg.well);
        let x = |db: f32| r.left() + r.width() * ((db + 54.0) / 54.0).clamp(0.0, 1.0);
        pt.rect_filled(Rect::from_min_max(r.min, pos2(x(db.min(-3.0)), r.bottom())), CornerRadius::ZERO, pg.hue[4]);
        if db > -3.0 {
            pt.rect_filled(Rect::from_min_max(pos2(x(-3.0), r.top()), pos2(x(db), r.bottom())), CornerRadius::ZERO, pg.hue[0]);
        }
    }
}

fn hint_line(ui: &mut egui::Ui, v: View, pg: &Page, (s, hue): &(String, Color32)) {
    let Some(r) = v.g.hint else { return };
    let r = v.r(r);
    let (head, rest) = s.split_once(". ").unwrap_or((s, ""));
    let mut job = egui::text::LayoutJob::default();
    let f = v.font(13.0);
    let gap = if v.g.shape == Shape::Wide { "\n" } else { "   " };
    job.append(head, 0.0, egui::TextFormat::simple(f.clone(), mix(*hue, pg.ink, if pg.dark { 0.25 } else { 0.30 })));
    job.append(&format!("{gap}{rest}"), 0.0, egui::TextFormat::simple(f.clone(), pg.dim));
    job.wrap = egui::text::TextWrapping { max_width: r.width(), max_rows: (r.height() / (f.size * 1.2)).floor().max(1.0) as usize, break_anywhere: false, overflow_character: Some('…') };
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(r.min, galley, pg.dim);
}

/// The window, however it is, shows a whole plan.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_follows_the_window_and_fits_in_it() {
        for (w, h, want) in [(1180.0, 752.0, Shape::Wide), (1920.0, 1080.0, Shape::Wide), (820.0, 1180.0, Shape::Tall), (600.0, 1000.0, Shape::Tall), (480.0, 380.0, Shape::Small), (480.0, 900.0, Shape::Slim), (375.0, 812.0, Shape::Slim), (1400.0, 420.0, Shape::Low)] {
            let r = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let v = View::new(r);
            assert_eq!(v.g.shape, want, "{w}×{h}");
            assert!(r.contains_rect(v.r(at(0.0, 0.0, v.g.w, v.g.h))), "{w}×{h}");
        }
    }

    #[test]
    fn nothing_overlaps_and_nothing_leaves_the_plan() {
        for g in [Geo::wide(), Geo::tall(), Geo::low(), Geo::small(), Geo::slim()] {
            let all = at(0.0, 0.0, g.w, g.h);
            let mut rects: Vec<(String, Rect)> = vec![("name".into(), g.name), ("preset".into(), g.preset), ("street".into(), g.street), ("place".into(), g.place), ("meter".into(), g.meter)];
            rects.extend(g.tools.iter().enumerate().map(|(i, r)| (format!("tool {i}"), *r)));
            rects.extend(g.chip.iter().enumerate().map(|(i, r)| (format!("chip {i}"), *r)));
            rects.extend(g.shared.iter().enumerate().map(|(i, r)| (format!("shared {i}"), *r)));
            rects.extend(g.hint.iter().map(|r| ("hint".into(), *r)));
            let sections = if g.shape.single() { 1 } else { SECTIONS };
            for s in 0..sections {
                rects.extend(g.cell[s].iter().enumerate().map(|(i, r)| (format!("cell {s} {i}"), *r)));
            }
            for (i, (n, a)) in rects.iter().enumerate() {
                assert!(all.contains_rect(*a), "{:?}: {n} leaves the plan: {a:?}", g.shape);
                for (m, b) in &rects[i + 1..] {
                    let both = a.intersect(*b);
                    assert!(both.width() < 0.01 || both.height() < 0.01, "{:?}: {n} and {m} overlap", g.shape);
                }
            }
            for r in &g.stage {
                assert!(g.street.contains_rect(*r), "{:?}", g.shape);
            }
        }
    }

    /// A context whose edits reach the parameters.
    fn live(params: Arc<BlocoParams>) -> Ctx {
        use truce::core::editor::{ClosureBridge, PluginContext};
        let (g, pl, f, w) = (params.clone(), params.clone(), params.clone(), params.clone());
        let bridge = ClosureBridge {
            begin_edit: Box::new(|_| {}),
            set_param: Box::new(move |id, v| w.set_normalized(id, v)),
            end_edit: Box::new(|_| {}),
            request_resize: Box::new(|_, _| false),
            get_param: Box::new(move |id| g.get_normalized(id).unwrap_or(0.5)),
            get_param_plain: Box::new(move |id| pl.get_plain(id).unwrap_or(0.0)),
            format_param: Box::new(move |id| f.format_value(id, f.get_plain(id).unwrap_or(0.0)).unwrap_or_default()),
            get_meter: Box::new(|_| 0.0),
            get_state: Box::new(Vec::new),
            set_state: Box::new(|_| {}),
            transport: Box::new(|| None),
        };
        PluginContext::from_closures(bridge, params.clone() as Arc<dyn Params>).with_params(params)
    }

    /// An editor of a given size with a finger on it.
    struct Hand {
        me: BlocoUi,
        st: Ctx,
        egui: egui::Context,
        size: egui::Vec2,
        time: f64,
    }

    impl Hand {
        fn on(w: f32, h: f32) -> Self {
            let mut s = Self { me: BlocoUi::default(), st: live(Arc::new(BlocoParams::new())), egui: egui::Context::default(), size: vec2(w, h), time: 0.0 };
            s.frame(vec![]);
            s
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)), time: Some(self.time), events, ..Default::default() };
            let (me, st) = (&mut self.me, &self.st);
            let _ = self.egui.run_ui(raw, |ui| truce_egui::EditorUi::ui(me, ui, st));
        }

        fn view(&self) -> View {
            View::new(Rect::from_min_size(Pos2::ZERO, self.size))
        }

        fn button(pos: Pos2, pressed: bool) -> egui::Event {
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
        }

        fn tap(&mut self, p: Pos2) {
            for ev in [vec![egui::Event::PointerMoved(p)], vec![Self::button(p, true)], vec![Self::button(p, false)], vec![]] {
                self.frame(ev);
            }
            // Far enough from the next one not to be a double click.
            self.time += 1.0;
            self.frame(vec![]);
        }

        fn drag(&mut self, a: Pos2, b: Pos2) {
            self.frame(vec![egui::Event::PointerMoved(a)]);
            self.frame(vec![Self::button(a, true)]);
            for k in 1..=10 {
                self.frame(vec![egui::Event::PointerMoved(a + (b - a) * (k as f32 / 10.0))]);
            }
            self.frame(vec![Self::button(b, false)]);
            self.time += 1.0;
            self.frame(vec![]);
        }

        fn plain(&self, id: P) -> f64 {
            self.st.params().get_plain(id.into()).unwrap()
        }

        fn asked(&self, seen: &mut u32) -> Vec<u8> {
            let mut v = Vec::new();
            self.st.params().ui.answer(seen, |n, _| v.push(n));
            v
        }
    }

    #[test]
    fn a_bar_follows_the_finger_and_goes_home() {
        for (w, h) in [(1180.0, 752.0), (760.0, 1136.0), (1400.0, 420.0), (480.0, 380.0), (480.0, 900.0)] {
            let mut f = Hand::on(w, h);
            let v = f.view();
            let single = v.g.shape.single();
            let s = if single { 4 } else { 6 };
            let r = v.r(v.g.cell[s][3]);
            let id = ids(s)[3];
            f.drag(r.center(), r.center() + vec2(r.width() * 0.25, 0.0));
            let up = f.plain(id);
            assert!(up > 1.3, "{w}×{h}: ring after the drag {up}");
            // The bar is as wide as its range: a quarter of one is a quarter
            // of the other.
            let info = f.me.info(id).unwrap();
            let moved = info.range.normalize(up) - info.range.normalize(1.0);
            assert!((moved - 0.25).abs() < 0.04, "{w}×{h}: moved {moved}");
            let c = r.center();
            for ev in [true, false, true, false] {
                f.frame(vec![Hand::button(c, ev)]);
            }
            f.frame(vec![]);
            assert!((f.plain(id) - 1.0).abs() < 1e-3, "{w}×{h}: a double click sends it home");
        }
    }

    #[test]
    fn touching_the_fifth_head_brings_five() {
        let mut f = Hand::on(1180.0, 752.0);
        let r = f.view().r(f.view().g.cell[6][0]);
        f.tap(pos2(r.right() - 3.0, r.center().y));
        assert_eq!(f.plain(P::CaixaPlayers), 12.0);
        f.tap(pos2(r.left() + 3.0, r.center().y));
        assert_eq!(f.plain(P::CaixaPlayers), 1.0);
        let step = (r.width() - 1.5 - 4.0 - 1.5 - 24.0) / 12.0;
        f.tap(pos2(r.left() + 1.5 + 24.0 + 4.5 * step, r.center().y));
        assert_eq!(f.plain(P::CaixaPlayers), 5.0);
    }

    #[test]
    fn a_name_sends_the_section_home_and_back() {
        let mut f = Hand::on(1180.0, 752.0);
        let c = f.view().r(f.view().g.chip[2]).center();
        f.tap(c);
        assert_eq!(f.plain(P::DobraOn), 0.0);
        f.tap(c);
        assert_eq!(f.plain(P::DobraOn), 1.0);
        // One at a time: first show, then switch.
        let mut f = Hand::on(480.0, 380.0);
        let c = f.view().r(f.view().g.chip[2]).center();
        f.tap(c);
        assert_eq!((f.me.chosen, f.plain(P::DobraOn)), (2, 1.0));
        f.tap(c);
        assert_eq!(f.plain(P::DobraOn), 0.0);
    }

    #[test]
    fn the_cards_take_the_touch() {
        for (w, h) in [(1180.0, 752.0), (760.0, 1136.0), (480.0, 380.0)] {
            let mut f = Hand::on(w, h);
            let v = f.view();
            let mut seen = f.st.params().ui.count();
            let keys = v.r(v.g.tools[0]).center();
            f.tap(keys);
            assert_eq!(f.me.card, Some(Card::Keys), "{w}×{h}");
            // Somewhere in the middle of the sheet there is a row, and under
            // it a street that must not hear the touch.
            f.tap(v.rect.center() + vec2(v.s(40.0), v.s(6.0)));
            let asked = f.asked(&mut seen);
            assert_eq!(asked.len(), 1, "{w}×{h}: {asked:?}");
            assert_eq!(f.me.card, Some(Card::Keys), "{w}×{h}: stays open");
            f.tap(v.rect.min + vec2(3.0, h - 3.0));
            assert_eq!(f.me.card, None, "{w}×{h}: a touch outside closes it");
            // Presets: load one, and the card goes.
            f.tap(v.r(v.g.preset).center());
            assert_eq!(f.me.card, Some(Card::Presets), "{w}×{h}");
            let epoch = f.st.params().ui.preset_epoch.load(Ordering::Relaxed);
            f.tap(v.rect.center() + vec2(v.s(60.0), v.s(-20.0)));
            assert_eq!(f.me.card, None, "{w}×{h}");
            assert_eq!(f.st.params().ui.preset_epoch.load(Ordering::Relaxed), epoch + 1, "{w}×{h}");
            assert_ne!(f.me.current(&f.st), Some(0), "{w}×{h}: another preset is on");
            assert!(f.me.current(&f.st).is_some(), "{w}×{h}");
        }
    }

    /// Every drum in the street answers a touch with a key of its section.
    #[test]
    fn a_drum_answers_where_it_is_drawn() {
        for (w, h) in [(1180.0, 752.0), (760.0, 1136.0), (480.0, 380.0)] {
            let mut f = Hand::on(w, h);
            let v = f.view();
            for s in 0..SECTIONS {
                let stage = v.r(v.g.stage[s]);
                let mut seen = f.st.params().ui.count();
                let mut hits = 0;
                for k in 0..60 {
                    let p = pos2(stage.left() + stage.width() * (0.15 + 0.7 * hash(k * 2)), stage.top() + stage.height() * (0.05 + 0.9 * hash(k * 2 + 1)));
                    f.frame(vec![egui::Event::PointerMoved(p)]);
                    f.frame(vec![Hand::button(p, true)]);
                    f.frame(vec![Hand::button(p, false)]);
                    for n in f.asked(&mut seen) {
                        hits += 1;
                        let of = crate::dsp::notes::key(n).unwrap().hits[0].0 as usize;
                        assert_eq!(of, s, "{w}×{h}: touched section {s}, heard {n}");
                    }
                }
                assert!(hits >= 4, "{w}×{h}: section {s} answered {hits} of 60 touches");
            }
        }
    }

    #[test]
    fn the_light_changes_and_is_kept() {
        let mut f = Hand::on(1180.0, 752.0);
        let c = f.view().r(f.view().g.tools[1]).center();
        for want in [1, 2, 0] {
            f.tap(c);
            assert_eq!(f.st.params().page.load(), want);
        }
    }

    /// Names on their plates, words on the page: enough contrast to read.
    #[test]
    fn the_words_can_be_read() {
        for pg in PAGES {
            assert!(contrast(pg.ink, pg.bg) > 10.0 && contrast(pg.ink, pg.well) > 8.0);
            assert!(contrast(pg.dim, pg.bg) > 4.5 && contrast(pg.dim, pg.panel) > 4.5 && contrast(pg.dim, pg.well) > 3.9, "{} {} {}", contrast(pg.dim, pg.bg), contrast(pg.dim, pg.panel), contrast(pg.dim, pg.well));
            for h in pg.hue {
                let (p, i) = plate(h);
                assert!(contrast(p, i) >= 4.5);
                assert!(contrast(mix(pg.well, h, pg.fill), pg.ink) > 3.4, "value over a full bar: {}", contrast(mix(pg.well, h, pg.fill), pg.ink));
            }
        }
    }

    /// What a frame costs the host's window thread.
    /// `cargo test --release --lib frame_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "prints timings"]
    fn frame_cost() {
        for name in ["Ladeira", "Arrastão"] {
            let mut f = Hand::on(1180.0, 752.0);
            let p = presets::library().iter().find(|p| p.name == name).unwrap();
            f.me.load(&f.st, p);
            f.frame(vec![]);
            let n = 300;
            let t = std::time::Instant::now();
            for k in 0..n {
                let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, f.size)), time: Some(1.0 + f64::from(k) / 60.0), ..Default::default() };
                let (me, st) = (&mut f.me, &f.st);
                let out = f.egui.run_ui(raw, |ui| truce_egui::EditorUi::ui(me, ui, st));
                std::hint::black_box(f.egui.tessellate(out.shapes, 2.0));
            }
            eprintln!("{name}: {:.2} ms a frame", t.elapsed().as_secs_f64() * 1e3 / f64::from(n));
        }
    }
}
