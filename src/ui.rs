//! Editor: a flat stage, ten people on it, and as little else as possible.
//!
//! The people are the controls. Touch one and he plays; drag him across the
//! stage and he is heard from there; forward is louder. Touch his name and he
//! leaves, or comes back. Underneath are the keys of whoever is chosen (or,
//! when the group plays by itself, the parts it can play), six discs of his
//! own and six that concern everybody. A control is a disc that fills up.
//!
//! One plan, laid out for whatever window it is given: side by side when it
//! is wide, on top of one another when it is tall, panel to the right when it
//! is a strip along the bottom of a host.

mod card;
mod motif;
mod players;

use crate::dsp::bloco::{SEATS, SECTIONS};
use crate::dsp::notes::{KEYS, note_name};
use crate::dsp::roda::{CUES, Cue, RHYTHMS};
use crate::params::BlocoParamsParamId as P;
use crate::params::{BlocoParams, SECTION_IDS, load_f32};
use crate::presets::{self, Preset};
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::editor::{PluginContext, PluginContextReadF32};
use truce_egui::EguiEditor;

pub const MIN_W: u32 = 480;
pub const MIN_H: u32 = 380;
const SIZE: (u32, u32) = (1120, 700);
/// Smallest type size in points.
const MIN_TEXT: f32 = 11.0;

type Ctx = PluginContext<BlocoParams>;

pub fn editor(params: Arc<BlocoParams>) -> Box<dyn Editor> {
    Box::new(EguiEditor::with_ui(params, SIZE, BlocoUi::default()).resizable(true).maximizable(true).min_size((MIN_W, MIN_H)))
}

/// The two typefaces, and none of egui's own.
fn typefaces() -> egui::FontDefinitions {
    let mut f = egui::FontDefinitions::empty();
    f.font_data.insert("text".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/font/SpaceGrotesk-Medium.ttf"))));
    f.font_data.insert("name".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/font/Syne-ExtraBold.ttf"))));
    for (family, faces) in [(FontFamily::Proportional, ["text", "name"]), (FontFamily::Monospace, ["text", "name"]), (names(), ["name", "text"])] {
        f.families.insert(family, faces.map(String::from).to_vec());
    }
    f
}

fn names() -> FontFamily {
    FontFamily::Name("name".into())
}

// ---------------------------------------------------------------------------
// Colour: three lights, all of them flat
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Page {
    /// The stage, the paper flower on it, its lit petals, and what stands in
    /// the way of the light.
    stage: Color32,
    motif: Color32,
    lit: Color32,
    shade: Color32,
    /// Type on the stage.
    text: Color32,
    /// The bar along the top, and type on it.
    bar: Color32,
    bar_text: Color32,
    /// The panel, holes in it, and type on it.
    panel: Color32,
    well: Color32,
    ink: Color32,
    soft: Color32,
    accent: Color32,
    /// Type on the accent.
    on_accent: Color32,
    /// The ink the players are drawn in.
    limb: Color32,
    /// The two colours of everybody, low drums first.
    coat: [(Color32, Color32); SECTIONS],
}

impl Page {
    /// The colour of a section's controls: of its two, one that shows on
    /// paper.
    fn hue(&self, s: usize) -> Color32 {
        let (a, b) = self.coat[s];
        if a == CREAM { b } else { a }
    }
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

const PINK: Color32 = rgb(0xFF70C1);
const ORANGE: Color32 = rgb(0xFFA300);
const LIME: Color32 = rgb(0xE5FB53);
const GREEN: Color32 = rgb(0x32E867);
const MINT: Color32 = rgb(0x97E6D0);
const SKY: Color32 = rgb(0xA1D9FF);
const CREAM: Color32 = rgb(0xF9EBD6);
const RED: Color32 = rgb(0xE8443F);
const LILAC: Color32 = rgb(0xA889F3);
const COBALT: Color32 = rgb(0x4365D9);
const PAPER: Color32 = rgb(0xDCDDDD);
const FOREST: Color32 = rgb(0x354039);
const NIGHT: Color32 = rgb(0x10302B);

const COATS: [(Color32, Color32); SECTIONS] = [(RED, CREAM), (ORANGE, SKY), (LIME, PINK), (GREEN, CREAM), (PINK, LIME), (SKY, ORANGE), (CREAM, RED), (MINT, PINK), (LIME, SKY), (ORANGE, MINT)];

const PAGES: [Page; 3] = [
    // Day.
    Page { stage: COBALT, motif: rgb(0x8C7CEB), lit: PAPER, shade: rgb(0x3652B4), text: PAPER, bar: FOREST, bar_text: CREAM, panel: PAPER, well: rgb(0xC6C9C8), ink: NIGHT, soft: rgb(0x5B6963), accent: LIME, on_accent: NIGHT, limb: NIGHT, coat: COATS },
    // Dusk.
    Page { stage: LILAC, motif: rgb(0x7A78E6), lit: CREAM, shade: rgb(0x8E72D8), text: NIGHT, bar: COBALT, bar_text: PAPER, panel: FOREST, well: rgb(0x27312B), ink: CREAM, soft: rgb(0xA9B3AC), accent: LIME, on_accent: NIGHT, limb: NIGHT, coat: COATS },
    // Night.
    Page {
        stage: rgb(0x12332D),
        motif: rgb(0x23574C),
        lit: MINT,
        shade: rgb(0x0C2520),
        text: PAPER,
        bar: rgb(0x0A1D19),
        bar_text: PAPER,
        panel: rgb(0x0A1D19),
        well: rgb(0x1B3B34),
        ink: PAPER,
        soft: rgb(0x8FA59D),
        accent: GREEN,
        on_accent: rgb(0x0A1D19),
        limb: PAPER,
        coat: COATS,
    },
];

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

// ---------------------------------------------------------------------------
// Where everything is
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Wide,
    Tall,
    /// A strip along the bottom of a host.
    Strip,
}

/// Players, Level, Side, Tune, Ring, Attack.
const OWN: usize = 6;
/// Room, Distance, Loose, Glue, Output.
const SHARED: usize = 5;

#[derive(Clone, Copy, Debug)]
struct Plan {
    all: Rect,
    form: Form,
    /// Little room: whoever is chosen is a head with a name under it, like
    /// any other control.
    small: bool,
    /// Points to a unit of the drawing.
    u: f32,
    /// Radius of a control.
    disc: f32,
    bar: Rect,
    logo: Rect,
    preset: Rect,
    /// Tempo, light, silence.
    tools: [Rect; 3],
    stage: Rect,
    panel: Rect,
    pads: Rect,
    rows: usize,
    who: Rect,
    own: [Rect; OWN],
    place: Rect,
    shared: [Rect; SHARED],
    /// Width of a player at scale 1.
    figure: f32,
    /// Five rows of two rather than three rows of whoever fits.
    deep: bool,
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// Cells side by side.
fn cells<const N: usize>(r: Rect) -> [Rect; N] {
    let w = r.width() / N as f32;
    std::array::from_fn(|i| at(r.left() + w * i as f32, r.top(), w, r.height()))
}

impl Plan {
    fn new(all: Rect) -> Self {
        let (w, h) = (all.width(), all.height());
        let form = if h > 1.08 * w {
            Form::Tall
        } else if w > 2.3 * h {
            Form::Strip
        } else {
            Form::Wide
        };
        let u = match form {
            Form::Wide => (w / 1120.0).min(h / 700.0),
            Form::Tall => (w / 640.0).min(h / 1080.0),
            Form::Strip => (w / 1400.0).min(h / 420.0),
        }
        .clamp(0.4, 2.6);
        let small = form == Form::Wide && w < 760.0;
        let disc = (if small { 32.0 * u } else { 26.0 * u }).max(13.0);
        // A disc, the ring round it and its name.
        let cell = 2.4 * disc + (17.0 * u).max(14.0) + (5.0 * u).max(4.5);
        let pad = (46.0 * u).max(22.0);
        let gap = 8.0 * u;
        let (l, t, r, b) = (all.left(), all.top(), all.right(), all.bottom());
        let blank = Self {
            all,
            form,
            small,
            u,
            disc,
            bar: Rect::NOTHING,
            logo: Rect::NOTHING,
            preset: Rect::NOTHING,
            tools: [Rect::NOTHING; 3],
            stage: Rect::NOTHING,
            panel: Rect::NOTHING,
            pads: Rect::NOTHING,
            rows: 1,
            who: Rect::NOTHING,
            own: [Rect::NOTHING; OWN],
            place: Rect::NOTHING,
            shared: [Rect::NOTHING; SHARED],
            figure: 0.0,
            deep: false,
        };
        match form {
            Form::Wide => {
                let m = 22.0 * u;
                let rows = if small { 2 } else { 1 };
                let pads = rows as f32 * (pad + gap) - gap;
                let dials = if small { 2.0 * cell } else { cell };
                let bar = at(l, t, w, (56.0 * u).max(26.0));
                let panel = Rect::from_min_max(pos2(l, b - (14.0 * u + pads + 13.0 * u + dials + 8.0 * u)), pos2(r, b));
                let pads = at(l + m, panel.top() + 14.0 * u, w - 2.0 * m, pads);
                let row = at(l + m, pads.bottom() + 13.0 * u, w - 2.0 * m, cell);
                let (who, own, shared) = if small {
                    let [who, own @ ..] = cells::<7>(row);
                    (who, own, row.translate(vec2(0.0, cell)))
                } else {
                    let who = at(row.left(), row.top(), row.width() * 0.165, row.height());
                    let gap = 0.03 * row.width();
                    let cw = (row.right() - who.right() - gap) / 12.0;
                    (who, cells(at(who.right(), row.top(), 6.0 * cw, cell)), at(row.right() - 6.0 * cw, row.top(), 6.0 * cw, cell))
                };
                let [place, shared @ ..] = cells::<6>(shared);
                let preset = Rect::from_center_size(bar.center(), vec2((400.0 * u).max(190.0).min(0.40 * w), bar.height()));
                Self {
                    bar,
                    logo: at(l + m, t, (232.0 * u).max(128.0).min(preset.left() - l - m), bar.height()),
                    preset,
                    tools: Self::tools(bar, u, m),
                    stage: Rect::from_min_max(bar.left_bottom(), panel.right_top()),
                    panel,
                    pads,
                    rows,
                    who,
                    own,
                    place,
                    shared,
                    ..blank
                }
            }
            Form::Tall => {
                let m = 18.0 * u;
                let bar = at(l, t, w, 104.0 * u);
                let top = at(l, t, w, 54.0 * u);
                let (pads, name) = (2.0 * pad + gap, 30.0 * u);
                let panel = Rect::from_min_max(pos2(l, b - (14.0 * u + pads + 12.0 * u + name + 6.0 * u + 2.0 * cell + 10.0 * u)), pos2(r, b));
                let pads = at(l + m, panel.top() + 14.0 * u, w - 2.0 * m, pads);
                let who = at(l + m, pads.bottom() + 12.0 * u, w - 2.0 * m, name);
                let own = at(l + m, who.bottom() + 6.0 * u, w - 2.0 * m, cell);
                let [place, shared @ ..] = cells::<6>(own.translate(vec2(0.0, cell)));
                Self {
                    bar,
                    logo: at(l + m, t, (232.0 * u).max(128.0), top.height() - 5.0 * u),
                    preset: at(l + m, top.bottom() - 4.0 * u, w - 2.0 * m, 50.0 * u),
                    tools: Self::tools(top, u, m),
                    stage: Rect::from_min_max(bar.left_bottom(), panel.right_top()),
                    panel,
                    pads,
                    rows: 2,
                    who,
                    own: cells(own),
                    place,
                    shared,
                    ..blank
                }
            }
            Form::Strip => {
                let split = l + w * 0.46;
                let m = 16.0 * u;
                let bar = at(l, t, w, 46.0 * u);
                let panel = Rect::from_min_max(pos2(split, bar.bottom()), all.max);
                let pads = at(split + m, panel.top() + 14.0 * u, panel.width() - 2.0 * m, 2.0 * pad + gap);
                let free = (b - pads.bottom() - 2.0 * cell).max(0.0) / 3.0;
                let row = at(split + m, pads.bottom() + free, panel.width() - 2.0 * m, cell);
                let who = at(row.left(), row.top(), row.width() * 0.25, cell);
                let own = Rect::from_min_max(pos2(who.right(), row.top()), row.max);
                let [place, shared @ ..] = cells::<6>(own.translate(vec2(0.0, cell + free)));
                let preset = Rect::from_center_size(bar.center(), vec2(420.0 * u, bar.height()));
                Self { bar, logo: at(l + m, t, 232.0 * u, bar.height()), preset, tools: Self::tools(bar, u, m), stage: Rect::from_min_max(bar.left_bottom(), pos2(split, b)), panel, pads, rows: 2, who, own: cells(own), place, shared, ..blank }
            }
        }
        .fitted()
    }

    fn tools(bar: Rect, u: f32, m: f32) -> [Rect; 3] {
        let y = bar.center().y;
        let mut x = bar.right() - m;
        let mut out = [Rect::NOTHING; 3];
        for (i, w) in [(2, (30.0 * u).max(18.0)), (1, (30.0 * u).max(18.0)), (0, (104.0 * u).max(62.0))] {
            out[i] = Rect::from_center_size(pos2(x - 0.5 * w, y), vec2(w, (34.0 * u).max(20.0)));
            x -= w + 8.0 * u;
        }
        out
    }

    fn fitted(mut self) -> Self {
        let (w, h) = (self.stage.width(), self.stage.height());
        self.deep = w < 1.45 * h;
        self.figure = if self.deep { (0.245 * w).min(0.250 * h) } else { (0.148 * w).min(0.345 * h) };
        self
    }

    /// Where the middle of a section stands: across by its Side, back or
    /// front by habit.
    fn stand(&self, s: usize, side: f32) -> Pos2 {
        let y = if self.deep { [0.300, 0.300, 0.605, 0.455, 0.775, 0.455, 0.605, 0.765, 0.150, 0.150] } else { [0.265, 0.265, 0.555, 0.590, 0.690, 0.590, 0.555, 0.680, 0.250, 0.250] }[s];
        // With his name above the line at the foot of the stage.
        let foot = self.stage.height() - (30.0 * self.u).max(19.0) - 0.62 * self.figure - (13.0 * self.u).max(9.0);
        let x = (side / 0.80).clamp(-1.0, 1.0);
        pos2(self.stage.center().x + x.signum() * x.abs().powf(self.bend()) * self.reach(), self.stage.top() + (y * self.stage.height()).min(foot))
    }

    /// The Side of somebody standing there.
    fn side_at(&self, x: f32) -> f32 {
        let x = ((x - self.stage.center().x) / self.reach()).clamp(-1.0, 1.0);
        0.80 * x.signum() * x.abs().powf(1.0 / self.bend())
    }

    fn reach(&self) -> f32 {
        0.5 * self.stage.width() - 0.46 * self.figure
    }

    /// On a narrow stage those in the middle make room for one another.
    fn bend(&self) -> f32 {
        if self.deep { 0.72 } else { 1.0 }
    }

    /// The middle of a control, and where its name goes.
    fn dial(&self, r: Rect) -> (Pos2, Pos2) {
        let c = pos2(r.center().x, r.top() + 1.2 * self.disc);
        (c, c + vec2(0.0, self.disc + (8.0 * self.u).max(5.0)))
    }

    fn font(&self, size: f32) -> FontId {
        FontId::proportional((size * self.u).max(MIN_TEXT))
    }

    fn name(&self, size: f32) -> FontId {
        FontId::new((size * self.u).max(MIN_TEXT), names())
    }

    fn round(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.u).clamp(1.0, 40.0) as u8)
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

/// A part of a disc, clockwise from the top; negative goes the other way.
fn pie(pt: &egui::Painter, c: Pos2, r: f32, share: f32, col: Color32, back: Color32) {
    use std::f32::consts::TAU;
    let sector = |from: f32, to: f32, col| {
        let n = ((to - from).abs() * 40.0).ceil().max(2.0) as usize;
        let mut v = vec![c];
        v.extend((0..=n).map(|i| {
            let a = TAU * (from + (to - from) * i as f32 / n as f32 - 0.25);
            c + vec2(a.cos(), a.sin()) * r
        }));
        pt.add(Shape::convex_polygon(v, col, Stroke::NONE));
    };
    let x = share.clamp(-1.0, 1.0);
    if x.abs() > 0.997 {
        pt.circle_filled(c, r, col);
    } else if x.abs() > 0.5 {
        // Past half, what is left is the simpler shape.
        pt.circle_filled(c, r, col);
        sector(x, x.signum(), back);
    } else if x.abs() > 0.002 {
        sector(0.0, x, col);
    }
}

// ---------------------------------------------------------------------------
// What the editor remembers
// ---------------------------------------------------------------------------

struct BlocoUi {
    dressed: bool,
    /// Whose controls are out.
    chosen: usize,
    /// The presets are open.
    open: bool,
    /// The preset all this started from, whatever has been done to it since.
    came: Option<usize>,
    infos: Vec<ParamInfo>,
    /// Energy last seen in each section, and what the figure makes of it.
    last: [f32; SECTIONS],
    pose: [players::Pose; SECTIONS],
    pulse: f32,
    /// Set by whatever is under the pointer, shown on the next frame.
    hint: Option<String>,
    epoch: Option<f64>,
    before: f64,
}

impl Default for BlocoUi {
    fn default() -> Self {
        let still = players::Pose { hand: 1.0, ..Default::default() };
        Self { dressed: false, chosen: 4, open: false, came: None, infos: Vec::new(), last: [0.0; SECTIONS], pose: [still; SECTIONS], pulse: 0.0, hint: None, epoch: None, before: 0.0 }
    }
}

/// For screenshots: 1 opens the presets, 10 and up choose a section.
#[cfg(test)]
pub(crate) static TEST_CARD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Energy in a head (J) to brightness: seven decades from still to white.
fn glow(energy: f32) -> f32 {
    ((energy.max(1e-12).log10() + 5.5) / 5.5).clamp(0.0, 1.0)
}

impl truce_egui::EditorUi<BlocoParams> for BlocoUi {
    fn ui(&mut self, ui: &mut egui::Ui, ctx: &Ctx) {
        let pg = PAGES[ctx.params().page.load().min(2) as usize];
        let all = ui.available_rect_before_wrap();
        ui.painter().rect_filled(all, CornerRadius::ZERO, pg.stage);
        if !self.dressed {
            // New type is there from the next pass on.
            self.dressed = true;
            self.infos = ctx.params().param_infos();
            ui.ctx().set_fonts(typefaces());
            ui.ctx().request_discard("typefaces");
            ui.ctx().request_repaint();
            return;
        }
        let now = ui.input(|i| i.time);
        let time = now - *self.epoch.get_or_insert(now);
        let plan = Plan::new(all);
        #[cfg(test)]
        match TEST_CARD.load(Ordering::Relaxed) {
            0 => {}
            1 => self.open = true,
            s => self.chosen = s as usize - 10,
        }
        let moving = self.watch(ctx, time);
        self.stage(ui, ctx, &plan, &pg);
        self.panel(ui, ctx, &plan, &pg);
        self.bar(ui, ctx, &plan, &pg);
        if self.open {
            card::presets(ui, ctx, self, &plan, &pg);
        }
        // Still water: look up now and then in case somebody plays.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(if moving { 16 } else { 50 }));
    }

    fn state_changed(&mut self, _ctx: &Ctx) {
        self.open = false;
    }
}

impl BlocoUi {
    /// See what the drums are doing and move everybody accordingly. True if
    /// anything on the stage moves.
    fn watch(&mut self, ctx: &Ctx, time: f64) -> bool {
        let ui = &ctx.params().ui;
        let dt = (time - self.before).clamp(0.0, 0.1) as f32;
        self.before = time;
        let step = ui.step.load(Ordering::Relaxed);
        let playing = step > 0;
        let bpm = load_f32(&ui.bpm);
        let bells = Self::rhythm(ctx).is_none_or(|r| r.rings());
        let fade = (-dt / 0.096).exp();
        let mut moving = playing;
        self.pulse *= (-dt / 0.13).exp();
        for s in 0..SECTIONS {
            let e = (0..SEATS).map(|i| load_f32(&ui.swing[s][i])).fold(0.0f32, f32::max);
            let p = &mut self.pose[s];
            p.energy *= fade;
            if e > self.last[s] * 1.30 + 1e-10 && glow(e) > 0.12 {
                p.energy = (p.energy + 0.35 + 0.95 * glow(e)).min(1.35);
                p.hand = -p.hand;
                if s < 2 {
                    self.pulse = 1.0;
                }
            }
            if p.energy < 0.004 {
                p.energy = 0.0;
            }
            self.last[s] = e;
            // They walk in place while the group plays.
            let beat = time as f32 * bpm / 60.0 * std::f32::consts::PI;
            let (sway, bob) = if playing { ((beat + s as f32 * 0.52).sin() * 5.4, beat.sin().abs() * 4.0) } else { (p.sway * fade, 0.0) };
            p.sway = if sway.abs() < 0.02 { 0.0 } else { sway };
            p.bob = bob + p.energy * 6.8;
            p.bells = bells;
            moving |= p.energy > 0.0 || p.sway != 0.0;
        }
        moving || self.pulse > 0.01
    }

    fn rhythm(ctx: &Ctx) -> Option<&'static crate::dsp::roda::Rhythm> {
        let n = (ctx.get_param(P::Rhythm) * RHYTHMS.len() as f32).round() as usize;
        RHYTHMS.get(n.wrapping_sub(1))
    }

    fn info(&self, id: P) -> Option<&ParamInfo> {
        let id: u32 = id.into();
        self.infos.iter().find(|i| i.id == id)
    }

    fn default_of(&self, id: P) -> f64 {
        self.info(id).map_or(0.5, |i| i.range.normalize(i.default_plain))
    }

    fn plain(&self, ctx: &Ctx, id: P) -> f32 {
        let x = f64::from(ctx.get_param(id));
        self.info(id).map_or(0.0, |i| i.range.denormalize(x)) as f32
    }

    fn preset_norm(&self, key: &str, plain: f64) -> Option<(P, f64)> {
        let id = crate::params::key_id(key)?;
        Some((id, self.info(id)?.range.normalize(plain)))
    }

    fn load(&mut self, ctx: &Ctx, p: &Preset) {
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

    // -----------------------------------------------------------------------
    // The stage
    // -----------------------------------------------------------------------

    fn stage(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let st = plan.stage;
        let shared = &ctx.params().ui;
        let rhythm = Self::rhythm(ctx);
        let step = shared.step.load(Ordering::Relaxed) as usize;
        {
            let pt = ui.painter().with_clip_rect(st);
            let r = if plan.deep { (0.46 * st.height()).min(0.60 * st.width()) } else { 0.60 * st.height() };
            let c = pos2(st.center().x, st.top() + 0.50 * st.height());
            for x in [st.left(), st.right()] {
                motif::flower(&pt, pos2(x, c.y + if plan.deep { 0.06 } else { 0.10 } * st.height()), if plan.deep { 0.50 } else { 0.62 } * r, pg);
            }
            motif::wheel(&pt, c, r, &motif::Wheel { clave: rhythm.map(|r| r.clave), now: step.checked_sub(1), pulse: self.pulse }, pg);
        }
        // Back to front, and then the names, so that nobody stands on one.
        for s in if plan.deep { [8, 9, 0, 1, 3, 5, 2, 6, 4, 7] } else { [8, 9, 0, 1, 2, 6, 3, 5, 4, 7] } {
            self.player(ui, ctx, plan, pg, s, rhythm.is_some());
        }
        for s in 0..SECTIONS {
            self.tag(ui, ctx, plan, pg, s, rhythm.is_some());
        }
        let hint = self.hint.take();
        if self.open {
            // The sheet says it instead.
            return;
        }
        let line = hint.or_else(|| self.current(ctx).map(|i| presets::library()[i].comment.clone())).unwrap_or_default();
        let pt = ui.painter();
        text(pt, pos2(st.left() + 22.0 * plan.u, st.bottom() - 9.0 * plan.u), Align2::LEFT_BOTTOM, &line, plan.font(13.5), mix(pg.stage, pg.text, 0.86), st.width() - 44.0 * plan.u);
    }

    fn player(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, s: usize, group: bool) {
        let id = SECTION_IDS[s];
        let on = ctx.get_param(id.on) > 0.5;
        let n = self.plain(ctx, id.players).round() as usize;
        let (stand, k) = self.where_is(ctx, plan, s);
        let origin = stand - vec2(80.0, 94.0) * k;
        // Touch him and he plays; pull him and he goes there.
        let body = Rect::from_min_size(origin + vec2(30.0, 14.0) * k, vec2(100.0, 150.0) * k);
        let resp = ui.interact(body, ui.id().with(("player", s)), Sense::click_and_drag());
        if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            self.chosen = s;
            if !group {
                ctx.params().ui.ask(first_key(s), 0.8, false);
            }
        }
        // In the group a touch is a whole part, until the next touch.
        if group && resp.clicked() {
            ctx.params().ui.ask(cue_of(s).1, 0.8, true);
        }
        let raw = resp.id.with("raw");
        if resp.drag_started() {
            ctx.begin_edit(id.side);
            ctx.begin_edit(id.level);
            ui.ctx().data_mut(|d| d.insert_temp(raw, (stand.x, ctx.get_param(id.level))));
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            let (mut x, mut y): (f32, f32) = ui.ctx().data(|m| m.get_temp(raw)).unwrap_or((stand.x, 0.7));
            let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
            x = (x + fine * d.x).clamp(plan.stage.left(), plan.stage.right());
            y = (y + fine * d.y / (0.9 * plan.stage.height())).clamp(0.0, 1.0);
            ui.ctx().data_mut(|m| m.insert_temp(raw, (x, y)));
            ctx.set_param(id.side, f64::from(0.5 + 0.5 * plan.side_at(x)));
            ctx.set_param(id.level, f64::from(y));
        }
        if resp.drag_stopped() {
            ctx.end_edit(id.side);
            ctx.end_edit(id.level);
        }
        if resp.double_clicked() {
            ctx.automate(id.side, self.default_of(id.side));
            ctx.automate(id.level, self.default_of(id.level));
        }
        if resp.dragged() {
            self.hint = Some(format!("{}: {} dB, {}", id.name, ctx.format_param(id.level).trim_end_matches(" dB"), ctx.format_param(id.side)));
        } else if resp.hovered() {
            self.hint = Some(format!("{}. {} Drag across for its side, down for louder.", id.name, ABOUT[s]));
        }
        let pt = ui.painter().with_clip_rect(plan.stage);
        let pen = players::Pen::new(&pt, origin, k);
        // The others of the section, a lighter hand for each.
        if on {
            let behind = match n {
                0 | 1 => 0,
                2 | 3 => 1,
                4 | 5 => 2,
                6..=8 => 3,
                _ => 4,
            };
            for i in (0..behind).rev() {
                let (dx, dy, z) = [(-17.0, -9.0, 0.90), (18.0, -11.0, 0.88), (-33.0, -17.0, 0.80), (34.0, -18.0, 0.79)][i];
                let sway = self.pose[s].sway * (0.6 - 0.1 * i as f32);
                let tone = mix(pg.stage, pg.coat[s].0, [0.72, 0.62, 0.50, 0.42][i]);
                players::shadow_of(&pen.moved(dx, dy + 0.5 * self.pose[s].bob).scaled(z, z, (80.0, 94.0)).turned(sway, (80.0, 124.0)), s, [0.50, 0.46, 0.40, 0.38][i], tone);
            }
        }
        players::player(&pen, s, self.pose[s], pg, !on);
    }

    /// The middle of a section and its scale: louder is larger.
    fn where_is(&self, ctx: &Ctx, plan: &Plan, s: usize) -> (Pos2, f32) {
        let id = SECTION_IDS[s];
        let own = [0.93, 0.93, 1.0, 0.98, 1.10, 0.98, 1.0, 1.13, 0.84, 0.84][s];
        (plan.stand(s, self.plain(ctx, id.side)), plan.figure / 160.0 * own * (1.0 + 0.017 * self.plain(ctx, id.level)).clamp(0.5, 1.2))
    }

    /// The name under somebody: touch it and he goes, or comes.
    fn tag(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, s: usize, group: bool) {
        let id = SECTION_IDS[s];
        let u = plan.u;
        let on = ctx.get_param(id.on) > 0.5;
        let n = self.plain(ctx, id.players).round() as usize;
        let (stand, k) = self.where_is(ctx, plan, s);
        let c = stand + vec2(0.0, 87.0 * k);
        let (cue, note) = cue_of(s);
        let lit = group && ctx.params().ui.lit.load(Ordering::Relaxed) & 1 << cue != 0;
        let key = if group { note } else { first_key(s) };
        // With little room, the name and nothing else.
        let brief = plan.figure < 96.0;
        let label = if n > 1 && !brief { format!("{} ×{n}", id.name) } else { id.name.to_owned() };
        let chosen = self.chosen == s;
        let col = if chosen {
            pg.on_accent
        } else if on {
            pg.ink
        } else {
            pg.text
        };
        let font = plan.font(12.5);
        let pt = ui.painter();
        let galley = pt.layout_no_wrap(label, font.clone(), col);
        let note = pt.layout_no_wrap(note_name(key), plan.font(11.0), col);
        let pad = 9.0 * u.max(0.65);
        let gap = 6.0 * u.max(0.65);
        let size = vec2(galley.size().x + if brief { 0.0 } else { note.size().x + gap } + 2.0 * pad, galley.size().y + 6.0 * u.max(0.6));
        let mut r = Rect::from_center_size(c, size);
        // Never off the stage.
        r = r.translate(vec2((plan.stage.left() + 3.0 - r.left()).max(0.0) - (r.right() - plan.stage.right() + 3.0).max(0.0), 0.0));
        let resp = ui.interact(r.expand(2.0), ui.id().with(("tag", s)), Sense::click());
        if resp.clicked() {
            ctx.automate(id.on, if on { 0.0 } else { 1.0 });
            self.chosen = s;
        }
        if resp.hovered() {
            self.hint = Some(format!("{}: {}", id.name, if on { "touch the name to send them for a beer." } else { "gone for a beer. Touch the name to call them back." }));
        }
        let pt = ui.painter();
        let full = CornerRadius::same((0.5 * size.y).min(127.0) as u8);
        if chosen {
            pt.rect_filled(r, full, pg.accent);
        } else if on {
            pt.rect_filled(r, full, if resp.hovered() { mix(pg.panel, pg.accent, 0.5) } else { pg.panel });
        } else {
            pt.rect_filled(r, full, pg.shade);
        }
        let x = r.left() + pad;
        let y = r.center().y;
        let w = galley.size().x;
        pt.galley(pos2(x, y - 0.5 * galley.size().y), galley, col);
        let dim = if chosen {
            mix(pg.accent, pg.on_accent, 0.62)
        } else if on {
            pg.soft
        } else {
            mix(pg.shade, pg.text, 0.6)
        };
        if !brief {
            let r = Rect::from_min_size(pos2(x + w + gap, y - 0.5 * note.size().y), note.size());
            if lit && !chosen {
                pt.rect_filled(r.expand2(vec2(0.55 * gap, 0.0)), CornerRadius::same(4), pg.accent);
            }
            pt.galley_with_override_text_color(r.min, note, if lit { pg.on_accent } else { dim });
        }
    }

    // -----------------------------------------------------------------------
    // The bar
    // -----------------------------------------------------------------------

    fn bar(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
        ui.painter().rect_filled(plan.bar, CornerRadius::ZERO, pg.bar);
        {
            let r = plan.logo;
            let pt = ui.painter();
            let d = 13.0 * u;
            players::emblem(pt, pos2(r.left() + d * 1.1, r.center().y), d, if pg.bar == NIGHT { PAPER } else { mix(pg.bar, Color32::BLACK, 0.35) }, LIME, PINK);
            text(pt, pos2(r.left() + d * 2.9, r.center().y), Align2::LEFT_CENTER, "TAMBOOK", plan.name(21.0), pg.bar_text, r.width() - d * 2.9);
        }
        // Presets.
        let lib = presets::library();
        let cur = self.current(ctx);
        self.came = cur.or(self.came);
        let r = plan.preset;
        let side = 34.0 * u;
        for (left, step) in [(true, lib.len() - 1), (false, 1)] {
            let b = if left { at(r.left(), r.top(), side, r.height()) } else { at(r.right() - side, r.top(), side, r.height()) };
            let resp = ui.interact(b, ui.id().with(("step", left)), Sense::click());
            if resp.clicked() {
                self.load(ctx, &lib[self.came.map_or(0, |c| (c + step) % lib.len())]);
            }
            let (c, h) = (b.center(), 6.5 * u);
            let d = if left { -1.0 } else { 1.0 };
            ui.painter().add(Shape::convex_polygon(vec![c + vec2(-0.6 * d * h, -h), c + vec2(0.8 * d * h, 0.0), c + vec2(-0.6 * d * h, h)], if resp.hovered() { pg.accent } else { pg.bar_text }, Stroke::NONE));
        }
        let mid = Rect::from_min_max(pos2(r.left() + side, r.top()), pos2(r.right() - side, r.bottom()));
        let resp = ui.interact(mid, ui.id().with("preset"), Sense::click());
        if resp.clicked() {
            self.open = !self.open;
        }
        // With a star, once somebody has moved.
        let name = match (cur, self.came) {
            (Some(i), _) => lib[i].name.clone(),
            (None, Some(i)) => format!("{} *", lib[i].name),
            (None, None) => "Edited".into(),
        };
        text(ui.painter(), mid.center(), Align2::CENTER_CENTER, &name, plan.name(21.0), if resp.hovered() || self.open { pg.accent } else { pg.bar_text }, mid.width());
        self.tools(ui, ctx, plan, pg);
    }

    fn tools(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
        let ink = pg.bar_text;
        // The tempo, when there is somebody to keep it.
        if Self::rhythm(ctx).is_some() {
            let r = plan.tools[0];
            let resp = ui.interact(r, ui.id().with("tempo"), Sense::click_and_drag());
            let raw = resp.id.with("raw");
            let own = ctx.get_param(P::Tempo) > 0.004;
            let bpm = load_f32(&ctx.params().ui.bpm).max(1.0);
            if resp.drag_started() {
                ctx.begin_edit(P::Tempo);
                let from = if own { self.plain(ctx, P::Tempo) } else { bpm };
                ui.ctx().data_mut(|d| d.insert_temp(raw, from));
            }
            if resp.dragged() {
                let x: f32 = ui.ctx().data(|m| m.get_temp(raw)).unwrap_or(bpm);
                let x = (x + 0.25 * (resp.drag_delta().x - resp.drag_delta().y)).clamp(60.0, 180.0);
                ui.ctx().data_mut(|m| m.insert_temp(raw, x));
                if let Some(i) = self.info(P::Tempo) {
                    ctx.set_param(P::Tempo, i.range.normalize(f64::from(x.round())));
                }
            }
            if resp.drag_stopped() {
                ctx.end_edit(P::Tempo);
            }
            if resp.clicked() {
                // The host's, or the one the rhythm likes.
                let to = if own { 59.0 } else { Self::rhythm(ctx).map_or(100.0, |r| f64::from(r.bpm)) };
                if let Some(i) = self.info(P::Tempo) {
                    ctx.automate(P::Tempo, i.range.normalize(to));
                }
            }
            if resp.hovered() || resp.dragged() {
                self.hint = Some(if own { "A tempo of its own. Drag to change it, touch to go back to the host's." } else { "Following the host. Touch for the tempo the rhythm likes, drag for another." }.into());
            }
            let pt = ui.painter();
            let shown = if own { self.plain(ctx, P::Tempo) } else { bpm };
            let a = text(pt, pos2(r.right() - 6.0 * u, r.center().y), Align2::RIGHT_CENTER, &format!("{shown:.0}"), plan.name(17.0), if own { pg.accent } else { ink }, r.width());
            text(pt, pos2(a.left() - 6.0 * u, r.center().y), Align2::RIGHT_CENTER, if own { "own" } else { "host" }, plan.font(12.0), mix(pg.bar, ink, 0.62), r.width());
        }
        // The light.
        let r = plan.tools[1];
        let resp = ui.interact(r, ui.id().with("light"), Sense::click());
        let page = ctx.params().page.load().min(2);
        if resp.clicked() {
            ctx.params().page.store((page + 1) % 3);
        }
        if resp.hovered() {
            self.hint = Some("Day, dusk or night.".into());
        }
        let d = 9.5 * u;
        let pen = players::Pen::new(ui.painter(), r.center() - vec2(80.0, 46.0) * (d / 26.0), d / 26.0);
        pen.disc((80.0, 46.0), 26.0, if resp.hovered() { pg.accent } else { ink });
        if page > 0 {
            pen.disc(if page == 1 { (80.0, 62.0) } else { (91.0, 38.0) }, if page == 1 { 23.0 } else { 22.0 }, pg.bar);
        }
        // Silence.
        let r = plan.tools[2];
        let resp = ui.interact(r, ui.id().with("silence"), Sense::click());
        if resp.clicked() {
            ctx.params().ui.panic.fetch_add(1, Ordering::Relaxed);
        }
        if resp.hovered() {
            self.hint = Some("Silence, at once.".into());
        }
        ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(1.0, 1.0) * 15.0 * u), plan.round(2.5), if resp.hovered() { pg.accent } else { ink });
    }

    // -----------------------------------------------------------------------
    // The panel
    // -----------------------------------------------------------------------

    fn panel(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
        ui.painter().rect_filled(plan.panel, CornerRadius::ZERO, pg.panel);
        self.pads(ui, ctx, plan, pg);
        // Whose controls these are.
        let s = self.chosen;
        let id = SECTION_IDS[s];
        let on = ctx.get_param(id.on) > 0.5;
        {
            let r = plan.who;
            let pt = ui.painter();
            let (c, name) = plan.dial(r);
            if plan.small {
                players::emblem(pt, c, 0.86 * plan.disc, pg.ink, pg.coat[s].0, pg.coat[s].1);
                text(pt, name, Align2::CENTER_TOP, id.name, plan.font(13.0), pg.ink, r.width());
            } else {
                let y = if plan.form == Form::Tall { r.center().y } else { c.y };
                let d = 11.0 * u;
                players::emblem(pt, pos2(r.left() + 1.1 * d, y), d, pg.ink, pg.coat[s].0, pg.coat[s].1);
                text(pt, pos2(r.left() + 2.9 * d, y), Align2::LEFT_CENTER, id.name, plan.name(18.0), pg.ink, r.width() - 3.0 * d);
            }
        }
        let hue = if on { pg.hue(s) } else { pg.soft };
        for (r, (label, id, kind, hint)) in plan.own.into_iter().zip([
            ("Players", id.players, Kind::People(id.most), "How many play it. Everybody has an instrument of their own."),
            ("Level", id.level, Kind::Full, "How loud. Dragging the figure down does the same."),
            ("Side", id.side, Kind::Middle, "Which side of the street. Dragging the figure across does the same."),
            ("Tune", id.tune, Kind::Middle, "All the tuning rods at once."),
            ("Ring", id.ring, Kind::Full, "How long it sings, against how it was built."),
            ("Attack", id.attack, Kind::Middle, "What hits it, from felt to wood."),
        ]) {
            self.dial(ui, ctx, plan, pg, r, id, kind, label, hue, hint);
        }
        self.place(ui, ctx, plan, pg);
        let all = pg.stage;
        let all = if contrast(all, pg.panel) < 1.8 { pg.accent } else { all };
        for (r, (label, id, hint)) in plan.shared.into_iter().zip([
            ("Room", P::Room, "How much of the place answers back."),
            ("Distance", P::Distance, "From the heads of the drums to a balcony across the street."),
            ("Loose", P::Loose, "How far apart everybody lands. Halfway is a good Sunday."),
            ("Glue", P::Glue, "A compressor that leans on everybody together."),
            ("Output", P::Output, "The last fader."),
        ]) {
            self.dial(ui, ctx, plan, pg, r, id, Kind::Full, label, all, hint);
        }
        self.meter(ui, ctx, plan, pg, plan.shared[4]);
    }

    /// The row of keys: strokes of whoever is chosen, or the parts of the
    /// rhythm.
    fn pads(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
        let shared = &ctx.params().ui;
        let group = Self::rhythm(ctx).is_some();
        // Note, name, glyph, lit.
        let list: Vec<(u8, &str, Glyph, bool)> = if group {
            let lit = shared.lit.load(Ordering::Relaxed);
            let part = shared.part.load(Ordering::Relaxed);
            let fill = shared.fill.load(Ordering::Relaxed);
            let auto = lit & 1 << 3 != 0;
            [1, 0, 2, 4, 5, 7, 8, 6, 9, 3]
                .into_iter()
                .map(|i| {
                    let (note, cue, name) = CUES[i];
                    let on = lit & 1 << i != 0
                        || auto
                            && match cue {
                                Cue::A => part == 1,
                                Cue::B => part == 2,
                                Cue::Full => part == 3,
                                Cue::Fill(n) => fill == u32::from(n) + 1,
                                _ => false,
                            };
                    (note, name, Glyph::Cue(cue), on)
                })
                .collect()
        } else {
            KEYS.iter().filter(|k| k.hits.len() == 1 && k.hits[0].0 as usize == self.chosen && k.note < 86).map(|k| (k.note, short(k.name, SECTION_IDS[self.chosen].name), Glyph::Disc, false)).collect()
        };
        let rows = plan.rows.min(list.len().div_ceil(5));
        let cols = if plan.rows == 1 { list.len().max(6) } else { list.len().div_ceil(rows).max(4) };
        let gap = 8.0 * u;
        let (w, h) = ((plan.pads.width() + gap) / cols as f32, (plan.pads.height() + gap) / rows as f32);
        // The name first; then the key, then the sign, if there is room for
        // everybody's.
        let edge = (8.5 * u).max(5.0);
        let sign = (27.5 * u).max(18.0);
        let wide = |s: &str, size: f32| ui.painter().layout_no_wrap(s.to_owned(), plan.font(size), pg.ink).size().x;
        let need = list.iter().map(|(note, name, ..)| wide(name, 13.5) + wide(&note_name(*note), 11.0)).fold(0.0f32, f32::max) + 2.0 * edge;
        let keyed = need + 0.5 * edge <= w - gap;
        let signed = need + sign - edge <= w - gap;
        for (i, (note, name, glyph, lit)) in list.into_iter().enumerate() {
            let r = at(plan.pads.left() + w * (i % cols) as f32, plan.pads.top() + h * (i / cols) as f32, w - gap, h - gap);
            let resp = ui.interact(r, ui.id().with(("pad", note)), Sense::click_and_drag());
            if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
                shared.ask(note, 0.8, group);
            }
            let down = lit || (!group && resp.is_pointer_button_down_on());
            if resp.hovered() {
                self.hint = Some(if group { format!("{}. {}", name, cue_hint(glyph)) } else { format!("{name}: {} on the keyboard.", note_name(note)) });
            }
            let pt = ui.painter();
            let col = if down {
                pg.accent
            } else if resp.hovered() {
                mix(pg.well, pg.accent, 0.35)
            } else {
                pg.well
            };
            pt.rect_filled(r, plan.round(9.0), col);
            let ink = if down { pg.on_accent } else { pg.ink };
            let y = r.center().y;
            let g = pos2(r.left() + (15.0 * u).max(9.0), y);
            if signed {
                glyph.draw(pt, g, 7.0 * u, if matches!(glyph, Glyph::Disc) { pg.hue(self.chosen) } else { ink }, col);
            }
            let end = if keyed { text(pt, pos2(r.right() - edge, y), Align2::RIGHT_CENTER, &note_name(note), plan.font(11.0), if down { mix(pg.accent, pg.on_accent, 0.6) } else { pg.soft }, r.width()).left() } else { r.right() };
            let x = r.left() + if signed { sign } else { edge };
            text(pt, pos2(x, y), Align2::LEFT_CENTER, name, plan.font(13.5), ink, end - x);
        }
    }

    fn place(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let r = plan.place;
        let now = (ctx.get_param(P::Place) * 3.0).round() as usize;
        let d = 0.96 * plan.disc;
        let (c, _) = plan.dial(r);
        let mut told = None;
        for k in 0..4 {
            let o = c + vec2(((k % 2) as f32 - 0.5) * 1.12 * d, ((k / 2) as f32 - 0.5) * 1.12 * d);
            let cell = Rect::from_center_size(o, vec2(1.0, 1.0) * d);
            let resp = ui.interact(cell.expand(0.06 * d), ui.id().with(("place", k)), Sense::click());
            if resp.clicked() {
                ctx.automate(P::Place, k as f64 / 3.0);
            }
            if resp.hovered() {
                told = Some(k);
                self.hint = Some(PLACES[k].1.into());
            }
            let on = k == now;
            let pt = ui.painter();
            let back = if on {
                pg.accent
            } else if resp.hovered() {
                mix(pg.well, pg.accent, 0.35)
            } else {
                pg.well
            };
            pt.rect_filled(cell, plan.round(5.0), back);
            place_glyph(pt, o, 0.30 * d, k, if on { pg.on_accent } else { pg.soft });
        }
        label(ui, plan, pg, r, PLACES[told.unwrap_or(now)].0, true);
    }

    /// A disc that fills up: drag, Shift for fine, double click for as built.
    #[allow(clippy::too_many_arguments)]
    fn dial(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, r: Rect, id: P, kind: Kind, name: &str, hue: Color32, hint: &str) {
        let u = plan.u;
        let resp = ui.interact(r.shrink(1.0), ui.id().with(("dial", u32::from(id))), Sense::click_and_drag());
        let raw = resp.id.with("raw");
        let mut x = ctx.get_param(id);
        if resp.drag_started() {
            ctx.begin_edit(id);
            // The pixels it took to be sure this is a drag count too.
            let late = ui.input(|i| i.pointer.press_origin().zip(i.pointer.interact_pos())).map_or(0.0, |(a, b)| (b.x - a.x) - (b.y - a.y) - resp.drag_delta().x + resp.drag_delta().y);
            ui.ctx().data_mut(|d| d.insert_temp(raw, x + late / 170.0));
        }
        if resp.dragged() {
            let fine = if ui.input(|i| i.modifiers.shift) { 0.15 } else { 1.0 };
            let d = resp.drag_delta();
            let to: f32 = ui.ctx().data(|m| m.get_temp(raw)).unwrap_or(x);
            let to = (to + fine * (d.x - d.y) / 170.0).clamp(0.0, 1.0);
            ui.ctx().data_mut(|m| m.insert_temp(raw, to));
            ctx.set_param(id, f64::from(to));
            x = ctx.get_param(id);
        }
        if resp.drag_stopped() {
            ctx.end_edit(id);
        }
        if resp.double_clicked() {
            ctx.automate(id, self.default_of(id));
        }
        let hot = resp.hovered() || resp.dragged();
        if hot {
            self.hint = Some(format!("{}. {hint}", self.info(id).map_or(name, |i| i.name)));
        }
        let (c, _) = plan.dial(r);
        let rad = plan.disc;
        let pt = ui.painter();
        let back = if hot { mix(pg.well, pg.ink, 0.10) } else { pg.well };
        let value = ctx.format_param(id);
        match kind {
            Kind::Full => {
                pt.circle_filled(c, rad, back);
                pie(pt, c, rad, x, hue, back);
            }
            Kind::Middle => {
                pt.circle_filled(c, rad, back);
                pie(pt, c, rad, x - 0.5, hue, back);
                pt.line_segment([c - vec2(0.0, rad), c - vec2(0.0, 0.62 * rad)], Stroke::new((1.6 * u).max(1.0), mix(back, pg.ink, 0.55)));
            }
            Kind::People(most) => {
                // As many heads as came, round a table with room for all.
                let n = (x * (most - 1) as f32).round() as u32 + 1;
                let dot = (0.20 * rad).max(1.8);
                for i in 0..most {
                    let a = (i as f32 / most as f32 - 0.25) * std::f32::consts::TAU;
                    pt.circle_filled(c + vec2(a.cos(), a.sin()) * (rad - 0.55 * dot), if i < n { dot } else { 0.55 * dot }, if i < n { hue } else { mix(back, pg.ink, 0.12) });
                }
                text(pt, c, Align2::CENTER_CENTER, &n.to_string(), plan.name(16.0), pg.ink, 2.0 * rad);
            }
        }
        let shown = if hot && !matches!(kind, Kind::People(_)) { value.as_str() } else { name };
        label(ui, plan, pg, r, shown, hot);
    }

    /// Round the last disc, how loud it all is.
    fn meter(&self, ui: &egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, r: Rect) {
        let peak = load_f32(&ctx.params().ui.peak[0]).max(load_f32(&ctx.params().ui.peak[1]));
        let x = ((20.0 * peak.max(1e-6).log10() + 48.0) / 48.0).clamp(0.0, 1.0);
        if x <= 0.0 {
            return;
        }
        let (c, _) = plan.dial(r);
        let rad = plan.disc + 3.6 * plan.u.max(0.7);
        let n = (40.0 * x).ceil() as usize + 1;
        let v = (0..=n).map(|i| {
            let a = (x * i as f32 / n as f32 - 0.25) * std::f32::consts::TAU;
            c + vec2(a.cos(), a.sin()) * rad
        });
        ui.painter().add(Shape::line(v.collect(), Stroke::new((2.6 * plan.u).max(1.4), if peak > 0.97 { RED } else { pg.ink })));
    }
}

/// How a disc fills.
#[derive(Clone, Copy)]
enum Kind {
    Full,
    Middle,
    People(u32),
}

fn label(ui: &egui::Ui, plan: &Plan, pg: &Page, r: Rect, s: &str, strong: bool) {
    text(ui.painter(), plan.dial(r).1, Align2::CENTER_TOP, s, plan.font(13.0), if strong { pg.ink } else { pg.soft }, r.width() + 4.0);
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

/// The plain blow of a section.
fn first_key(s: usize) -> u8 {
    [36, 41, 43, 48, 42, 60, 38, 63, 74, 75][s]
}

/// The key that has a section of the group play its part, and its place in
/// the list.
fn cue_of(s: usize) -> (usize, u8) {
    CUES.iter().enumerate().find(|(_, c)| matches!(c.1, Cue::Only(k) if k as usize == s)).map_or((0, 36), |(i, c)| (i, c.0))
}

/// "Repique rim" on the repique's own row is just "Rim".
fn short<'a>(name: &'a str, section: &str) -> &'a str {
    let cut = name.strip_prefix(section).map(str::trim).filter(|s| !s.is_empty());
    match cut {
        Some("accent") => "Accent",
        Some("muted") => "Muted",
        Some("rim") => "Rim",
        Some("rebote") => "Rebote",
        Some("rufo") => "Rufo",
        Some("slap") => "Slap",
        Some("open") => "Open",
        Some("bass") => "Bass",
        Some("fingers") => "Fingers",
        Some("low") => "Low",
        Some("mid") => "Mid",
        Some("high") => "High",
        Some("low muted") => "Low muted",
        Some("high muted") => "High muted",
        Some(s) => s,
        None if name == section => "Open",
        None => match name {
            "Lead repique" | "Lead timbau open" => "Lead",
            "Lead repique accent" => "Lead accent",
            "Lead timbau slap" => "Lead slap",
            "Lead timbau bass" => "Lead bass",
            n => n,
        },
    }
}

const ABOUT: [&str; SECTIONS] = [
    "The 24-inch surdo at the back, and the floor under everybody.",
    "The 22-inch surdo that answers it.",
    "The 20-inch surdo, with something to add.",
    "Racks of three small surdos, turned towards the player.",
    "Twelve inches of nylon and two whips of plastic.",
    "The little one on the shoulder.",
    "The snare drum that never stops.",
    "The tall cone played with bare hands.",
    "Two forged bells on one stem, and a triangle in the other pocket.",
    "A hollow piece of wood that keeps everybody honest.",
];

const PLACES: [(&str, &str); 4] = [
    ("Studio", "A wooden room with somebody listening on headphones."),
    ("Street", "A narrow one, steep, between two rows of old houses."),
    ("Square", "The bloco stopped in the open, and the church across it answering."),
    ("Court", "A covered court with a tin roof and neighbours."),
];

fn place_glyph(pt: &egui::Painter, c: Pos2, r: f32, k: usize, col: Color32) {
    let poly = |v: &[(f32, f32)]| pt.add(Shape::convex_polygon(v.iter().map(|(x, y)| c + vec2(*x, *y) * r).collect(), col, Stroke::NONE));
    match k {
        // Boards.
        0 => {
            for x in [-0.72, 0.0, 0.72] {
                poly(&[(x - 0.22, -0.9), (x + 0.22, -0.9), (x + 0.22, 0.9), (x - 0.22, 0.9)]);
            }
        }
        // Two rows of houses.
        1 => {
            poly(&[(-1.0, -1.0), (-0.15, -0.25), (-0.15, 0.25), (-1.0, 1.0)]);
            poly(&[(1.0, -1.0), (0.15, -0.25), (0.15, 0.25), (1.0, 1.0)]);
        }
        // Sun on an open square.
        2 => {
            pt.circle_filled(c, 0.92 * r, col);
        }
        // A roof.
        _ => {
            let arc: Vec<(f32, f32)> = (0..=14).map(|i| std::f32::consts::PI * (1.0 + i as f32 / 14.0)).map(|a| (1.05 * a.cos(), 0.25 + 1.05 * a.sin())).collect();
            poly(&arc);
            poly(&[(-1.05, 0.45), (1.05, 0.45), (1.05, 0.80), (-1.05, 0.80)]);
        }
    }
}

/// A small sign on a pad.
#[derive(Clone, Copy)]
enum Glyph {
    Disc,
    Cue(Cue),
}

impl Glyph {
    fn draw(self, pt: &egui::Painter, c: Pos2, r: f32, col: Color32, back: Color32) {
        let r = r.max(4.0);
        let poly = |v: &[(f32, f32)]| pt.add(Shape::convex_polygon(v.iter().map(|(x, y)| c + vec2(*x, *y) * r).collect(), col, Stroke::NONE));
        match self {
            Self::Disc => {
                pt.circle_filled(c, 0.85 * r, col);
            }
            Self::Cue(Cue::Intro) => {
                pt.circle_filled(c, r, col);
                pt.circle_filled(c + vec2(0.55 * r, 0.0), 0.85 * r, back);
            }
            // One, two, three steps.
            Self::Cue(cue @ (Cue::A | Cue::B | Cue::Full)) => {
                let n = match cue {
                    Cue::A => 1,
                    Cue::B => 2,
                    _ => 3,
                };
                for i in 0..3 {
                    let x = -0.95 + 0.68 * i as f32;
                    let h = if i < n { 0.7 + 0.6 * i as f32 } else { 0.22 };
                    poly(&[(x, 0.95 - h), (x + 0.5, 0.95 - h), (x + 0.5, 0.95), (x, 0.95)]);
                }
            }
            Self::Cue(Cue::Fill(n)) => {
                let k = [1.0, 0.72, 0.56][usize::from(n).min(2)];
                for i in 0..=n {
                    let x = (f32::from(i) - 0.5 * f32::from(n)) * 1.16 * k;
                    poly(&[(x, -k), (x + 0.86 * k, 0.72 * k), (x - 0.86 * k, 0.72 * k)]);
                }
            }
            Self::Cue(Cue::Break) => {
                for x in [-0.75, 0.2] {
                    poly(&[(x, -0.85), (x + 0.55, -0.85), (x + 0.55, 0.85), (x, 0.85)]);
                }
            }
            Self::Cue(Cue::End) => {
                poly(&[(-0.85, -0.8), (0.3, -0.8), (0.3, 0.8), (-0.85, 0.8)]);
                poly(&[(0.55, -0.95), (0.9, -0.95), (0.9, 0.95), (0.55, 0.95)]);
            }
            Self::Cue(_) => {
                // A flower that turns by itself.
                for i in 0..4 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                    pt.circle_filled(c + vec2(a.cos(), a.sin()) * (0.55 * r), 0.44 * r, col);
                }
                pt.circle_filled(c, 0.26 * r, back);
            }
        }
    }
}

fn cue_hint(g: Glyph) -> &'static str {
    match g {
        Glyph::Cue(Cue::Intro) => "Repiques and caixas call the others.",
        Glyph::Cue(Cue::A) => "The group, walking.",
        Glyph::Cue(Cue::B) => "The group, with more to say.",
        Glyph::Cue(Cue::Full) => "Everybody, everything.",
        Glyph::Cue(Cue::Fill(_)) => "One beat of something else, over and over while it is held.",
        Glyph::Cue(Cue::Break) => "Hands off, and back in on the beat.",
        Glyph::Cue(Cue::End) => "The last bar, the one after it, and silence.",
        Glyph::Cue(Cue::Auto) => "Parts and fills as they come, four bars at a time.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [(f32, f32); 14] =
        [(1120.0, 700.0), (480.0, 380.0), (600.0, 1000.0), (900.0, 900.0), (1400.0, 420.0), (1180.0, 820.0), (820.0, 1180.0), (375.0, 1180.0), (320.0, 1180.0), (393.0, 852.0), (852.0, 393.0), (375.0, 667.0), (667.0, 375.0), (1920.0, 1080.0)];

    #[test]
    fn everything_is_inside_the_window_and_nothing_overlaps() {
        for (w, h) in SIZES {
            let p = Plan::new(at(0.0, 0.0, w, h));
            let mut all = vec![p.logo, p.preset, p.pads, p.who, p.place];
            all.extend(p.own.iter().chain(&p.shared).chain(&p.tools));
            for (i, a) in all.iter().enumerate() {
                assert!(p.all.expand(0.5).contains_rect(*a), "{w}×{h}: {i} is out at {a:?}");
                for (j, b) in all.iter().enumerate().skip(i + 1) {
                    assert!(!a.shrink(1.0).intersects(b.shrink(1.0)), "{w}×{h}: {i} and {j} overlap: {a:?} {b:?} ({:?})", p.form);
                }
            }
            assert!(p.stage.height() > 0.30 * h && p.stage.width() > 0.40 * w, "{w}×{h}: no room for the stage");
        }
    }

    #[test]
    fn type_can_be_read_in_every_light() {
        for (i, p) in PAGES.iter().enumerate() {
            for (what, a, b, least) in [("panel", p.ink, p.panel, 7.0), ("soft", p.soft, p.panel, 3.9), ("pad", p.ink, p.well, 6.0), ("bar", p.bar_text, p.bar, 3.6), ("accent", p.on_accent, p.accent, 7.0), ("stage", mix(p.stage, p.text, 0.86), p.stage, 2.9)] {
                let c = contrast(a, b);
                assert!(c >= least, "page {i} {what}: {c:.1}");
            }
        }
    }

    /// What a picture costs, and how much there is in it (analysis).
    /// `cargo test --release --lib pictures -- --ignored --nocapture`
    #[test]
    #[ignore = "prints timings"]
    fn pictures() {
        use truce_egui::EditorUi;
        let params = Arc::new(BlocoParams::new());
        let state = truce_core::editor::for_test_params(params.clone() as Arc<dyn Params>).with_params(params.clone());
        for (what, moving) in [("still", false), ("everybody playing", true)] {
            let ctx = egui::Context::default();
            let mut ui = BlocoUi::default();
            let (mut run, mut cut, mut size) = (f64::MAX, f64::MAX, (0, 0));
            for k in 0..120 {
                if moving {
                    for (s, seats) in params.ui.swing.iter().enumerate() {
                        crate::params::store_f32(&seats[0], if (k + 3 * s) % 12 < 2 { 0.1 } else { 1e-6 });
                    }
                }
                let input = egui::RawInput { screen_rect: Some(at(0.0, 0.0, SIZE.0 as f32, SIZE.1 as f32)), time: Some(k as f64 / 60.0), ..Default::default() };
                let t = std::time::Instant::now();
                let out = ctx.run_ui(input, |root| ui.ui(root, &state));
                let a = t.elapsed().as_secs_f64();
                let t = std::time::Instant::now();
                let shapes = ctx.tessellate(out.shapes, 2.0);
                let b = t.elapsed().as_secs_f64();
                if k > 10 {
                    (run, cut) = (run.min(a), cut.min(b));
                    size = shapes.iter().fold((0, 0), |n, s| if let egui::epaint::Primitive::Mesh(m) = &s.primitive { (n.0 + m.vertices.len(), n.1 + m.indices.len() / 3) } else { n });
                }
            }
            eprintln!("{what}: {:.2} ms to lay out, {:.2} ms to cut up, {} corners, {} triangles", run * 1e3, cut * 1e3, size.0, size.1);
        }
    }

    #[test]
    fn every_section_has_a_key_and_a_cue() {
        for s in 0..SECTIONS {
            let k = crate::dsp::notes::key(first_key(s)).unwrap();
            assert_eq!(k.hits[0].0 as usize, s);
            assert!(CUES.iter().any(|c| matches!(c.1, Cue::Only(k) if k as usize == s)));
        }
    }
}
