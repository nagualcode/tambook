//! Editor: one flat field, ten people on it, and as little else as possible.
//!
//! Three colours at a time: the field, the ink everything is drawn in, and
//! one more for the drums and for whatever is on. No boxes. The people are
//! the controls: touch one and he plays; drag him across and he is heard from
//! there; forward is louder. Touch his name and he leaves, or comes back.
//!
//! They stand on a line, and the line is the bar: sixteen marks, the tall
//! ones the clave, one of them now. Under it are the keys of whoever is
//! chosen (or, when the group plays by itself, what it can play), six rings
//! of his own and six that concern everybody.
//!
//! One plan, laid out for whatever window it is given: side by side when it
//! is wide, on top of one another when it is tall, controls to the right when
//! it is a strip along the bottom of a host.

mod card;
mod players;

use crate::dsp::bloco::{SEATS, SECTIONS};
use crate::dsp::notes::{KEYS, note_name};
use crate::dsp::roda::{CUES, Cue, RHYTHMS, STEPS};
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
    f.font_data.insert("text".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/font/SpaceGrotesk-Regular.ttf"))));
    f.font_data.insert("name".into(), Arc::new(egui::FontData::from_static(include_bytes!("../assets/font/Syne-Medium.ttf"))));
    for (family, faces) in [(FontFamily::Proportional, ["text", "name"]), (FontFamily::Monospace, ["text", "name"]), (names(), ["name", "text"])] {
        f.families.insert(family, faces.map(String::from).to_vec());
    }
    f
}

fn names() -> FontFamily {
    FontFamily::Name("name".into())
}

// ---------------------------------------------------------------------------
// Colour: three lights, three colours each
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Page {
    field: Color32,
    ink: Color32,
    /// The drums, and whatever is on.
    hue: Color32,
    /// What the smaller drums are thinned with.
    light: Color32,
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Day, dusk, night.
const PAGES: [Page; 3] = [
    Page { field: rgb(0xE7E9E7), ink: rgb(0x14302B), hue: rgb(0x3F5FD6), light: rgb(0xE7E9E7) },
    Page { field: rgb(0x2E459E), ink: rgb(0xF0F1EC), hue: rgb(0xFFA51F), light: rgb(0xF0F1EC) },
    Page { field: rgb(0x10271F), ink: rgb(0xE3E7E3), hue: rgb(0xFF7BC4), light: rgb(0xE3E7E3) },
];

/// The colour gets thinner as the drums get smaller.
const THIN: [f32; SECTIONS] = [0.0, 0.08, 0.17, 0.21, 0.34, 0.42, 0.46, 0.27, 0.30, 0.30];

impl Page {
    /// Ink from further away: what is said in passing.
    fn soft(&self) -> Color32 {
        mix(self.field, self.ink, 0.70)
    }

    /// Hardly there: a line to follow, somebody who has left.
    fn hair(&self) -> Color32 {
        mix(self.field, self.ink, 0.20)
    }

    fn skin(&self, s: usize) -> Color32 {
        mix(self.hue, self.light, THIN[s])
    }
}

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
    /// Points to a unit of the drawing.
    u: f32,
    /// Radius of a ring.
    ring: f32,
    logo: Rect,
    preset: Rect,
    /// One line of words: what this is, or what the hand is on.
    say: Rect,
    /// Tempo, light, silence.
    tools: [Rect; 3],
    stage: Rect,
    /// The line they stand on, and room for its marks.
    line: Rect,
    pads: Rect,
    rows: usize,
    who: Rect,
    own: [Rect; OWN],
    place: Rect,
    shared: [Rect; SHARED],
    /// Width of a player at scale 1.
    figure: f32,
    /// Five rows of two rather than two of whoever fits.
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
    /// `keys`: how many the row under the line has to hold.
    fn new(all: Rect, keys: usize) -> Self {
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
        // With little room the rings go in two rows, each a little larger.
        let small = form == Form::Wide && w < 760.0;
        let ring = (if small { 30.0 * u } else { 23.0 * u }).max(12.0);
        // A ring, the meter round it and its name.
        let cell = 2.5 * ring + (17.0 * u).max(14.0) + (5.0 * u).max(4.5);
        let pad = (40.0 * u).max(21.0);
        let mark = (22.0 * u).max(12.0);
        let (l, t, r, b) = (all.left(), all.top(), all.right(), all.bottom());
        let blank = Self {
            all,
            form,
            u,
            ring,
            logo: Rect::NOTHING,
            preset: Rect::NOTHING,
            say: Rect::NOTHING,
            tools: [Rect::NOTHING; 3],
            stage: Rect::NOTHING,
            line: Rect::NOTHING,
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
                let m = (30.0 * u).max(14.0);
                let rows = if small { keys.div_ceil(6) } else { 1 };
                let pads = rows as f32 * pad;
                let dials = if small { 2.0 * cell } else { cell };
                // The name of the preset, and a line about it.
                let title = (46.0 * u).max(24.0);
                let say = (22.0 * u).max(15.0);
                let top = at(l, t + 6.0 * u, w, title);
                let line = at(l + m, b - (mark + 4.0 * u + pads + 14.0 * u + dials + 8.0 * u), w - 2.0 * m, mark);
                let pads = at(l + m, line.bottom() + 4.0 * u, w - 2.0 * m, pads);
                let row = at(l + m, pads.bottom() + 14.0 * u, w - 2.0 * m, cell);
                let (who, own, shared) = if small {
                    let [who, own @ ..] = cells::<7>(row);
                    (who, own, row.translate(vec2(0.0, cell)))
                } else {
                    let who = at(row.left(), row.top(), row.width() * 0.145, row.height());
                    let gap = 0.035 * row.width();
                    let cw = (row.right() - who.right() - gap) / 12.0;
                    (who, cells(at(who.right(), row.top(), 6.0 * cw, cell)), at(row.right() - 6.0 * cw, row.top(), 6.0 * cw, cell))
                };
                let [place, shared @ ..] = cells::<6>(shared);
                let preset = Rect::from_center_size(top.center(), vec2((440.0 * u).max(190.0).min(0.42 * w), title));
                Self {
                    logo: at(l + m, top.top(), (190.0 * u).max(104.0).min(preset.left() - l - m), title),
                    preset,
                    say: at(l + m, top.bottom(), w - 2.0 * m, say),
                    tools: Self::tools(top, u, m),
                    stage: Rect::from_min_max(pos2(l, top.bottom() + say), pos2(r, line.top())),
                    line,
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
                let m = (24.0 * u).max(12.0);
                let first = at(l, t + 4.0 * u, w, (46.0 * u).max(26.0));
                let title = at(l + m, first.bottom(), w - 2.0 * m, (44.0 * u).max(24.0));
                let say = at(l + m, title.bottom(), w - 2.0 * m, (22.0 * u).max(15.0));
                let rows = keys.div_ceil(4);
                let (pads, name) = (rows as f32 * pad, 34.0 * u);
                let line = at(l + m, b - (mark + 4.0 * u + pads + 10.0 * u + name + 6.0 * u + 2.0 * cell + 8.0 * u), w - 2.0 * m, mark);
                let pads = at(l + m, line.bottom() + 4.0 * u, w - 2.0 * m, pads);
                let who = at(l + m, pads.bottom() + 10.0 * u, w - 2.0 * m, name);
                let own = at(l + m, who.bottom() + 6.0 * u, w - 2.0 * m, cell);
                let [place, shared @ ..] = cells::<6>(own.translate(vec2(0.0, cell)));
                let tools = Self::tools(first, u, m);
                Self {
                    logo: at(l + m, first.top(), (190.0 * u).max(104.0).min(tools[0].left() - l - m), first.height()),
                    preset: title,
                    say,
                    tools,
                    stage: Rect::from_min_max(pos2(l, say.bottom()), pos2(r, line.top())),
                    line,
                    pads,
                    rows,
                    who,
                    own: cells(own),
                    place,
                    shared,
                    ..blank
                }
            }
            Form::Strip => {
                let m = (22.0 * u).max(12.0);
                let split = l + w * 0.46;
                let top = at(l, t, w, (48.0 * u).max(26.0));
                let say = (20.0 * u).max(14.0);
                let inner = w - split + l - m;
                let line = at(l + m, b - mark, split - l - 2.0 * m, mark);
                let pads = at(split, top.bottom(), inner, 2.0 * pad);
                let free = (b - pads.bottom() - 2.0 * cell).max(0.0) / 3.0;
                let row = at(split, pads.bottom() + free, inner, cell);
                let who = at(row.left(), row.top(), row.width() * 0.22, cell);
                let own = Rect::from_min_max(pos2(who.right(), row.top()), row.max);
                let [place, shared @ ..] = cells::<6>(own.translate(vec2(0.0, cell + free)));
                let preset = Rect::from_center_size(top.center(), vec2(420.0 * u, top.height()));
                Self {
                    logo: at(l + m, t, 190.0 * u, top.height()),
                    preset,
                    say: at(l + m, top.bottom(), split - l - 2.0 * m, say),
                    tools: Self::tools(top, u, m),
                    stage: Rect::from_min_max(pos2(l, top.bottom() + say), pos2(split - 0.5 * m, line.top())),
                    line,
                    pads,
                    rows: 2,
                    who,
                    own: cells(own),
                    place,
                    shared,
                    ..blank
                }
            }
        }
        .fitted()
    }

    fn tools(bar: Rect, u: f32, m: f32) -> [Rect; 3] {
        let y = bar.center().y;
        let mut x = bar.right() - m + 7.0 * u;
        let mut out = [Rect::NOTHING; 3];
        for (i, w) in [(2, (30.0 * u).max(20.0)), (1, (30.0 * u).max(20.0)), (0, (92.0 * u).max(60.0))] {
            out[i] = Rect::from_center_size(pos2(x - 0.5 * w, y), vec2(w, (34.0 * u).max(20.0)));
            x -= w + 6.0 * u;
        }
        out
    }

    fn fitted(mut self) -> Self {
        let (w, h) = (self.stage.width(), self.stage.height());
        self.deep = w < 1.45 * h;
        // Five rows that do not step on one another's names.
        self.figure = if self.deep { (0.250 * w).min((h - 3.4 * self.named()) / 3.9) } else { (0.150 * w).min(0.365 * h) };
        self
    }

    /// Room for a name under somebody's feet.
    fn named(&self) -> f32 {
        (24.0 * self.u).max(16.0)
    }

    /// Where the middle of a section stands: across by its Side, back or
    /// front by habit. Those in front stand on the line, their names between.
    fn stand(&self, s: usize, side: f32) -> Pos2 {
        let row = if self.deep { [0.24, 0.24, 0.75, 0.49, 1.0, 0.465, 0.74, 1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0] }[s];
        let front = self.stage.height() - self.named() - 0.56 * self.figure - 7.0 * self.u;
        let back = (0.24 * self.stage.height() * f32::from(u8::from(!self.deep))).max(0.46 * self.figure);
        let x = (side / 0.80).clamp(-1.0, 1.0);
        pos2(self.stage.center().x + x.signum() * x.abs().powf(self.bend()) * self.reach(), self.stage.top() + back + row * (front - back))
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
        let c = pos2(r.center().x, r.top() + 1.25 * self.ring);
        (c, c + vec2(0.0, self.ring + (9.0 * self.u).max(5.0)))
    }

    fn font(&self, size: f32) -> FontId {
        FontId::proportional((size * self.u).max(MIN_TEXT))
    }

    fn name(&self, size: f32) -> FontId {
        FontId::new((size * self.u).max(MIN_TEXT + 1.0), names())
    }

    /// Thickness of a line.
    fn pen(&self, w: f32) -> f32 {
        (w * self.u).max(0.62 * w)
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

/// A part of a circle; turns, clockwise from the top.
fn arc(pt: &egui::Painter, c: Pos2, r: f32, from: f32, to: f32, line: Stroke) {
    let n = ((to - from).abs() * 48.0).ceil().max(1.0) as usize;
    pt.add(Shape::line((0..=n).map(|i| round(c, r, from + (to - from) * i as f32 / n as f32)).collect(), line));
}

/// A place on a circle; turns, clockwise from the top.
fn round(c: Pos2, r: f32, turn: f32) -> Pos2 {
    let (s, k) = (std::f32::consts::TAU * turn).sin_cos();
    c + vec2(s, -k) * r
}

/// The short stroke under a word that is on.
fn under(pt: &egui::Painter, word: Rect, plan: &Plan, col: Color32) {
    let h = plan.pen(2.6);
    pt.rect_filled(at(word.left(), word.bottom() + plan.pen(1.5), word.width(), h), CornerRadius::ZERO, col);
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
    /// Set by whatever is under the pointer, shown on the next frame.
    hint: Option<String>,
    epoch: Option<f64>,
    before: f64,
}

impl Default for BlocoUi {
    fn default() -> Self {
        let still = players::Pose { hand: 1.0, ..Default::default() };
        Self { dressed: false, chosen: 4, open: false, came: None, infos: Vec::new(), last: [0.0; SECTIONS], pose: [still; SECTIONS], hint: None, epoch: None, before: 0.0 }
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
        ui.painter().rect_filled(all, CornerRadius::ZERO, pg.field);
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
        let plan = Plan::new(all, self.keys(ctx).len());
        #[cfg(test)]
        match TEST_CARD.load(Ordering::Relaxed) {
            0 => {}
            1 => self.open = true,
            s => self.chosen = s as usize - 10,
        }
        let moving = self.watch(ctx, time);
        // What was under the hand a frame ago.
        let hint = self.hint.take();
        if self.open {
            card::presets(ui, ctx, self, &plan, &pg);
        } else {
            self.stage(ui, ctx, &plan, &pg);
            self.controls(ui, ctx, &plan, &pg);
        }
        self.bar(ui, ctx, &plan, &pg, hint);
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
        let playing = ui.step.load(Ordering::Relaxed) > 0;
        let bpm = load_f32(&ui.bpm);
        let bells = Self::rhythm(ctx).is_none_or(|r| r.rings());
        let fade = (-dt / 0.096).exp();
        let mut moving = playing;
        for s in 0..SECTIONS {
            let e = (0..SEATS).map(|i| load_f32(&ui.swing[s][i])).fold(0.0f32, f32::max);
            let p = &mut self.pose[s];
            p.energy *= fade;
            if e > self.last[s] * 1.30 + 1e-10 && glow(e) > 0.12 {
                p.energy = (p.energy + 0.35 + 0.95 * glow(e)).min(1.35);
                p.hand = -p.hand;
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
        moving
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
        let rhythm = Self::rhythm(ctx);
        let step = ctx.params().ui.step.load(Ordering::Relaxed) as usize;
        Self::line(ui.painter(), plan, pg, rhythm.map(|r| std::array::from_fn(|i| r.clave.step(i) != b'.')), step.checked_sub(1));
        // Back to front, and then the names, so that nobody stands on one.
        for s in [8, 9, 0, 1, 3, 5, 2, 6, 4, 7] {
            self.player(ui, ctx, plan, pg, s, rhythm.is_some());
        }
        for s in 0..SECTIONS {
            self.tag(ui, ctx, plan, pg, s, rhythm.is_some());
        }
    }

    /// The ground. When a group stands on it, it is also the bar: a mark for
    /// every sixteenth, tall ones for the clave, and one of them is now.
    fn line(pt: &egui::Painter, plan: &Plan, pg: &Page, clave: Option<[bool; STEPS]>, now: Option<usize>) {
        let r = plan.line;
        let y = r.top() + 1.0;
        pt.line_segment([pos2(r.left(), y), pos2(r.right(), y)], Stroke::new(plan.pen(1.2), pg.hair()));
        let Some(clave) = clave else { return };
        for (i, tall) in clave.into_iter().enumerate() {
            let x = r.left() + r.width() * i as f32 / STEPS as f32;
            let on = now == Some(i);
            let (long, wide): (f32, f32) = if tall { (0.74, 2.6) } else { (0.30, 1.2) };
            let col = if on {
                pg.hue
            } else if tall {
                pg.ink
            } else {
                pg.soft()
            };
            // It hangs from the line, thinner towards the end.
            let w = 0.5 * plan.pen(if on { 1.7 * wide.max(1.6) } else { wide });
            let end = y + (long + if on { 0.2 } else { 0.0 }) * r.height();
            pt.add(Shape::convex_polygon(vec![pos2(x, y), pos2(x + 2.0 * w, y), pos2(x + 1.5 * w, end), pos2(x + 0.5 * w, end)], col, Stroke::NONE));
        }
    }

    fn player(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, s: usize, group: bool) {
        let id = SECTION_IDS[s];
        let on = ctx.get_param(id.on) > 0.5;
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
            self.hint = Some(format!("{} Drag across for its side, down for louder.", ABOUT[s]));
        }
        let pt = ui.painter().with_clip_rect(Rect::from_min_max(plan.stage.min, pos2(plan.stage.right(), plan.stage.bottom() + 2.0)));
        players::player(&players::Pen::new(&pt, origin, k), s, self.pose[s], pg, !on);
    }

    /// The middle of a section and its scale: louder is larger.
    fn where_is(&self, ctx: &Ctx, plan: &Plan, s: usize) -> (Pos2, f32) {
        let id = SECTION_IDS[s];
        let own = [0.96, 0.96, 1.0, 0.98, 1.04, 0.96, 0.98, 1.06, 0.86, 0.86][s];
        (plan.stand(s, self.plain(ctx, id.side)), plan.figure / 160.0 * own * (1.0 + 0.017 * self.plain(ctx, id.level)).clamp(0.5, 1.2))
    }

    /// The name under somebody: touch it and he goes, or comes.
    fn tag(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, s: usize, group: bool) {
        let id = SECTION_IDS[s];
        let on = ctx.get_param(id.on) > 0.5;
        let (stand, k) = self.where_is(ctx, plan, s);
        let (cue, note) = cue_of(s);
        let lit = group && ctx.params().ui.lit.load(Ordering::Relaxed) & 1 << cue != 0;
        let key = note_name(if group { note } else { first_key(s) });
        let font = plan.font(13.0);
        let pt = ui.painter();
        let size = pt.layout_no_wrap(id.name.to_owned(), font.clone(), pg.ink).size();
        let gap = 5.0 * plan.u.max(0.7);
        let key_w = pt.layout_no_wrap(key.clone(), plan.font(11.0), pg.ink).size().x;
        // With little room, the name and nothing else.
        let brief = plan.figure < 86.0;
        let whole = size.x + if brief { 0.0 } else { gap + key_w };
        let feet = stand.y + 88.0 * k;
        let mut r = at(stand.x - 0.5 * whole, feet, whole, size.y);
        // Never off the stage.
        r = r.translate(vec2((plan.stage.left() + 3.0 - r.left()).max(0.0) - (r.right() - plan.stage.right() + 3.0).max(0.0), 0.0));
        let resp = ui.interact(r.expand2(vec2(8.0, 4.0) * plan.u.max(0.6)), ui.id().with(("tag", s)), Sense::click());
        if resp.clicked() {
            ctx.automate(id.on, if on { 0.0 } else { 1.0 });
            self.chosen = s;
        }
        if resp.hovered() {
            self.hint = Some(format!("{}: {}", id.name, if on { "touch the name to send them for a beer." } else { "gone for a beer. Touch the name to call them back." }));
        }
        let pt = ui.painter();
        let col = if lit {
            pg.hue
        } else if on || resp.hovered() {
            pg.ink
        } else {
            mix(pg.field, pg.ink, 0.45)
        };
        let word = text(pt, r.min, Align2::LEFT_TOP, id.name, font, col, size.x + 1.0);
        if !brief {
            text(pt, pos2(word.right() + gap, word.center().y + 0.5), Align2::LEFT_CENTER, &key, plan.font(11.0), if on { pg.soft() } else { mix(pg.field, pg.ink, 0.40) }, key_w + 1.0);
        }
        if self.chosen == s {
            under(pt, word, plan, if lit { pg.hue } else { pg.ink });
        }
    }

    // -----------------------------------------------------------------------
    // The top
    // -----------------------------------------------------------------------

    fn bar(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, hint: Option<String>) {
        let u = plan.u;
        {
            let r = plan.logo;
            let pt = ui.painter();
            let d = (9.5 * u).max(6.0);
            players::emblem(pt, pos2(r.left() + d, r.center().y), d, pg);
            text(pt, pos2(r.left() + 2.9 * d, r.center().y), Align2::LEFT_CENTER, "Tambook", plan.name(17.0), pg.ink, r.width() - 2.9 * d);
        }
        // Presets.
        let lib = presets::library();
        let cur = self.current(ctx);
        self.came = cur.or(self.came);
        let r = plan.preset;
        let side = (38.0 * u).max(22.0);
        for (left, step) in [(true, lib.len() - 1), (false, 1)] {
            let b = if left { at(r.left(), r.top(), side, r.height()) } else { at(r.right() - side, r.top(), side, r.height()) };
            let resp = ui.interact(b, ui.id().with(("step", left)), Sense::click());
            if resp.clicked() {
                self.load(ctx, &lib[self.came.map_or(0, |c| (c + step) % lib.len())]);
            }
            let (c, h) = (b.center(), (5.5 * u).max(3.6));
            let d = if left { -0.62 } else { 0.62 };
            ui.painter().add(Shape::line(vec![c + vec2(-d * h, -h), c + vec2(d * h, 0.0), c + vec2(-d * h, h)], Stroke::new(plan.pen(1.8), if resp.hovered() { pg.hue } else { pg.soft() })));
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
        text(ui.painter(), mid.center(), Align2::CENTER_CENTER, &name, plan.name(27.0), if resp.hovered() || self.open { pg.hue } else { pg.ink }, mid.width());
        // What the hand is on, or what all this is.
        let words = hint.or_else(|| self.came.filter(|_| cur.is_some()).map(|i| lib[i].comment.clone())).unwrap_or_default();
        let r = plan.say;
        let (from, align) = if plan.form == Form::Strip { (r.left_center(), Align2::LEFT_CENTER) } else { (r.center(), Align2::CENTER_CENTER) };
        text(ui.painter(), from, align, &words, plan.font(13.0), pg.soft(), r.width());
        self.tools(ui, ctx, plan, pg);
    }

    fn tools(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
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
            let a = text(pt, pos2(r.right() - 6.0 * u, r.center().y), Align2::RIGHT_CENTER, &format!("{shown:.0}"), plan.name(17.0), if own || resp.hovered() { pg.hue } else { pg.ink }, r.width());
            text(
                pt,
                pos2(a.left() - 6.0 * u, r.center().y),
                Align2::RIGHT_CENTER,
                if own {
                    "own"
                } else if crate::STANDALONE.load(Ordering::Relaxed) {
                    "bpm"
                } else {
                    "host"
                },
                plan.font(12.0),
                pg.soft(),
                r.width(),
            );
        }
        // The light: sun, half, moon.
        let r = plan.tools[1];
        let resp = ui.interact(r, ui.id().with("light"), Sense::click());
        let page = ctx.params().page.load().min(2);
        if resp.clicked() {
            ctx.params().page.store((page + 1) % 3);
        }
        if resp.hovered() {
            self.hint = Some("Day, dusk or night.".into());
        }
        let (c, d) = (r.center(), (7.0 * u).max(4.6));
        let col = if resp.hovered() { pg.hue } else { pg.ink };
        let pt = ui.painter();
        if page == 1 {
            // The upper half, on its way down.
            let half: Vec<Pos2> = (0..=24).map(|i| round(c, d, -0.25 + 0.5 * i as f32 / 24.0)).collect();
            pt.add(Shape::convex_polygon(half, col, Stroke::NONE));
            pt.line_segment([c + vec2(-1.35 * d, 0.45 * d), c + vec2(1.35 * d, 0.45 * d)], Stroke::new(plan.pen(1.5), col));
        } else {
            pt.circle_filled(c, d, col);
            if page == 2 {
                pt.circle_filled(c + vec2(0.45, -0.32) * d, 0.86 * d, pg.field);
            }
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
        ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(1.0, 1.0) * (12.0 * u).max(8.0)), CornerRadius::ZERO, if resp.hovered() { pg.hue } else { pg.ink });
    }

    // -----------------------------------------------------------------------
    // Under the line
    // -----------------------------------------------------------------------

    fn controls(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        self.pads(ui, ctx, plan, pg);
        // Whose controls these are.
        let s = self.chosen;
        let id = SECTION_IDS[s];
        let on = ctx.get_param(id.on) > 0.5;
        {
            let r = plan.who;
            let y = if plan.form == Form::Tall { r.center().y } else { plan.dial(r).0.y };
            text(ui.painter(), pos2(r.left(), y), Align2::LEFT_CENTER, id.name, plan.name(20.0), if on { pg.ink } else { pg.soft() }, r.width() - 2.0);
        }
        let col = if on { pg.hue } else { pg.soft() };
        for (r, (label, id, kind, hint)) in plan.own.into_iter().zip([
            ("Players", id.players, Kind::People(id.most), "How many play it. Everybody has an instrument of their own."),
            ("Level", id.level, Kind::Full, "How loud. Dragging the figure down does the same."),
            ("Side", id.side, Kind::Middle, "Which side of the street. Dragging the figure across does the same."),
            ("Tune", id.tune, Kind::Middle, "All the tuning rods at once."),
            ("Ring", id.ring, Kind::Full, "How long it sings, against how it was built."),
            ("Attack", id.attack, Kind::Middle, "What hits it, from felt to wood."),
        ]) {
            self.dial(ui, ctx, plan, pg, r, id, kind, label, col, hint);
        }
        self.place(ui, ctx, plan, pg);
        for (r, (label, id, hint)) in plan.shared.into_iter().zip([
            ("Room", P::Room, "How much of the place is heard."),
            ("Distance", P::Distance, "From the heads of the drums to a balcony across the street."),
            ("Loose", P::Loose, "How far apart everybody lands, and how much a group adds to what is written. Halfway is a good Sunday."),
            ("Glue", P::Glue, "A compressor that leans on everybody together."),
            ("Output", P::Output, "The last fader."),
        ]) {
            self.dial(ui, ctx, plan, pg, r, id, Kind::Full, label, pg.ink, hint);
        }
        self.meter(ui, ctx, plan, pg, plan.shared[4]);
    }

    /// What the row of keys has on it: strokes of whoever is chosen, or what
    /// the group can play. Note, name, gesture.
    fn keys(&self, ctx: &Ctx) -> Vec<(u8, &'static str, Option<Cue>)> {
        if Self::rhythm(ctx).is_some() {
            ORDER.iter().filter_map(|cue| CUES.iter().find(|c| c.1 == *cue)).map(|c| (c.0, c.2, Some(c.1))).collect()
        } else {
            KEYS.iter().filter(|k| k.hits.len() == 1 && k.hits[0].0 as usize == self.chosen && k.note < 86).map(|k| (k.note, short(k.name, SECTION_IDS[self.chosen].name), None)).collect()
        }
    }

    /// The row of keys.
    fn pads(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let u = plan.u;
        let shared = &ctx.params().ui;
        let group = Self::rhythm(ctx).is_some();
        let list = self.keys(ctx);
        let (lit, part, fill) = (shared.lit.load(Ordering::Relaxed), shared.part.load(Ordering::Relaxed), shared.fill.load(Ordering::Relaxed));
        // Few keys do not spread out: a row is as long as it would be for more.
        let cols = list.len().div_ceil(plan.rows).max(match plan.form {
            Form::Wide if plan.who.width() > plan.own[0].width() + 1.0 => 8,
            Form::Wide => 6,
            Form::Tall => 4,
            Form::Strip => 5,
        });
        let (w, h) = (plan.pads.width() / cols as f32, plan.pads.height() / plan.rows as f32);
        // The key as well, if there is room for everybody's.
        let gap = (5.0 * u).max(3.5);
        let wide = |s: &str, size: f32| ui.painter().layout_no_wrap(s.to_owned(), plan.font(size), pg.ink).size().x;
        let keyed = list.iter().map(|(note, name, _)| wide(name, 14.0) + gap + wide(&note_name(*note), 11.0)).fold(0.0f32, f32::max) + 2.0 * gap <= w;
        for (i, (note, name, cue)) in list.into_iter().enumerate() {
            // And, when it goes by itself, where it has got to.
            let on = cue.is_some_and(|c| match c {
                Cue::A => part == 1,
                Cue::B => part == 2,
                Cue::Full => part == 3,
                Cue::Fill(n) => fill == u32::from(n) + 1,
                Cue::Break => fill == 4,
                _ => false,
            }) || group && CUES.iter().enumerate().any(|(k, c)| c.0 == note && lit & 1 << k != 0);
            let r = at(plan.pads.left() + w * (i % cols) as f32, plan.pads.top() + h * (i / cols) as f32, w, h);
            let resp = ui.interact(r, ui.id().with(("pad", note)), Sense::click_and_drag());
            if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
                shared.ask(note, 0.8, group);
            }
            let down = on || (!group && resp.is_pointer_button_down_on());
            if resp.hovered() {
                self.hint = Some(cue.map_or_else(|| format!("{name}: {} on the keyboard.", note_name(note)), |c| cue_hint(c).into()));
            }
            let pt = ui.painter();
            let word = text(pt, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, name, plan.font(14.0), if down { pg.hue } else { pg.ink }, w - gap);
            if keyed {
                text(pt, pos2(word.right() + gap, r.center().y + 0.5), Align2::LEFT_CENTER, &note_name(note), plan.font(11.0), pg.soft(), w);
            }
            if down {
                under(pt, word, plan, pg.hue);
            } else if resp.hovered() {
                under(pt, word, plan, pg.hair());
            }
        }
    }

    /// Four places, a quarter of the ring each.
    fn place(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page) {
        let r = plan.place;
        let now = (ctx.get_param(P::Place) * 3.0).round() as usize;
        let resp = ui.interact(r.shrink(1.0), ui.id().with("place"), Sense::click());
        let (c, _) = plan.dial(r);
        // The quarter under the hand; from the middle, or from its name, the next.
        let over = resp.hover_pos().filter(|_| resp.hovered()).map(|p| {
            let d = p - c;
            if d.length() < 0.45 * plan.ring || d.length() > 1.45 * plan.ring { (now + 1) % 4 } else { ((d.x.atan2(-d.y) / std::f32::consts::TAU).rem_euclid(1.0) * 4.0) as usize % 4 }
        });
        if let Some(k) = over {
            self.hint = Some(PLACES[k].1.into());
            if resp.clicked() {
                ctx.automate(P::Place, k as f64 / 3.0);
            }
        }
        let pt = ui.painter();
        for k in 0..4 {
            let from = 0.25 * k as f32 + 0.022;
            let (w, col) = if k == now {
                (3.2, pg.ink)
            } else if over == Some(k) {
                (3.2, pg.hair())
            } else {
                (1.3, pg.hair())
            };
            arc(pt, c, plan.ring, from, from + 0.206, Stroke::new(plan.pen(w), col));
        }
        label(ui, plan, pg, r, PLACES[over.unwrap_or(now)].0, over.is_some());
    }

    /// A bead on a ring: drag, Shift for fine, double click for as built.
    #[allow(clippy::too_many_arguments)]
    fn dial(&mut self, ui: &mut egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, r: Rect, id: P, kind: Kind, name: &str, col: Color32, hint: &str) {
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
            self.hint = Some(hint.to_owned());
        }
        let (c, _) = plan.dial(r);
        let rad = plan.ring;
        let pt = ui.painter();
        let faint = Stroke::new(plan.pen(1.3), if hot { mix(pg.field, pg.ink, 0.42) } else { pg.hair() });
        let bold = Stroke::new(plan.pen(3.2), col);
        let value = ctx.format_param(id);
        match kind {
            Kind::Full | Kind::Middle => {
                // From the top round, or from the middle to either side.
                let (from, to) = if matches!(kind, Kind::Full) { (0.0, x) } else { (0.0, x - 0.5) };
                pt.circle_stroke(c, rad, faint);
                if (to - from).abs() > 0.004 {
                    arc(pt, c, rad, from.min(to), to.max(from), bold);
                }
                if matches!(kind, Kind::Middle) {
                    pt.line_segment([round(c, rad - plan.pen(4.0), 0.0), round(c, rad + plan.pen(4.0), 0.0)], faint);
                }
                pt.circle_filled(round(c, rad, to), plan.pen(3.9), col);
            }
            Kind::People(most) => {
                // As many as came, round a circle with room for all.
                let n = (x * (most - 1) as f32).round() as u32 + 1;
                for i in 0..most {
                    let (from, room) = (i as f32 / most as f32, 1.0 / most as f32);
                    arc(pt, c, rad, from + 0.13 * room, from + 0.87 * room, if i < n { bold } else { faint });
                }
                text(pt, c, Align2::CENTER_CENTER, &n.to_string(), plan.name(16.0), pg.ink, 2.0 * rad);
            }
        }
        let shown = if hot && !matches!(kind, Kind::People(_)) { value.as_str() } else { name };
        label(ui, plan, pg, r, shown, hot);
    }

    /// Round the last ring, how loud it all is.
    fn meter(&self, ui: &egui::Ui, ctx: &Ctx, plan: &Plan, pg: &Page, r: Rect) {
        let peak = load_f32(&ctx.params().ui.peak[0]).max(load_f32(&ctx.params().ui.peak[1]));
        let x = ((20.0 * peak.max(1e-6).log10() + 48.0) / 48.0).clamp(0.0, 1.0);
        if x > 0.0 {
            arc(ui.painter(), plan.dial(r).0, plan.ring + plan.pen(6.0), 0.0, x, Stroke::new(plan.pen(1.5), if peak > 0.97 { pg.hue } else { pg.soft() }));
        }
    }
}

/// How a ring fills.
#[derive(Clone, Copy)]
enum Kind {
    Full,
    Middle,
    People(u32),
}

fn label(ui: &egui::Ui, plan: &Plan, pg: &Page, r: Rect, s: &str, strong: bool) {
    text(ui.painter(), plan.dial(r).1, Align2::CENTER_TOP, s, plan.font(12.5), if strong { pg.ink } else { pg.soft() }, r.width() + 4.0);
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
fn short(name: &'static str, section: &str) -> &'static str {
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
    ("Square", "The bloco stopped in the open, and nothing in the way."),
    ("Court", "A covered court with a tin roof and neighbours."),
];

/// The gestures of the group in the order of a performance.
const ORDER: [Cue; 12] = [Cue::Intro, Cue::Call, Cue::A, Cue::B, Cue::Full, Cue::Auto, Cue::Fill(0), Cue::Fill(1), Cue::Fill(2), Cue::Break, Cue::Stop, Cue::End];

fn cue_hint(c: Cue) -> &'static str {
    match c {
        Cue::Intro => "Four bars that lead in.",
        Cue::Call => "One repique asks, the surdos answer, and then everybody.",
        Cue::A => "The group, walking.",
        Cue::B => "The group, with more to say.",
        Cue::Full => "Everybody, everything.",
        Cue::Auto => "Parts, turns and breaks as they come, four bars at a time.",
        Cue::Fill(0) => "A little turn into every beat.",
        Cue::Fill(1) => "Two beats of something else, and two more.",
        Cue::Fill(_) => "A whole bar that leads to the next one.",
        Cue::Break => "Two bars that everybody knows.",
        Cue::Stop => "Hands off, and back in on the beat.",
        Cue::End => "The last bar, one blow, and silence.",
        Cue::Only(_) => "",
    }
}

/// Relative luminance (WCAG).
#[cfg(test)]
fn luminance(c: Color32) -> f32 {
    let l = |x: u8| {
        let x = f32::from(x) / 255.0;
        if x <= 0.040_45 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * l(c.r()) + 0.7152 * l(c.g()) + 0.0722 * l(c.b())
}

#[cfg(test)]
fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [(f32, f32); 14] =
        [(1120.0, 700.0), (480.0, 380.0), (600.0, 1000.0), (900.0, 900.0), (1400.0, 420.0), (1180.0, 820.0), (820.0, 1180.0), (375.0, 1180.0), (320.0, 1180.0), (393.0, 852.0), (852.0, 393.0), (375.0, 667.0), (667.0, 375.0), (1920.0, 1080.0)];

    #[test]
    fn everything_is_inside_the_window_and_nothing_overlaps() {
        for (w, h) in SIZES {
            for keys in [2, 9, 12] {
                let p = Plan::new(at(0.0, 0.0, w, h), keys);
                let mut all = vec![p.logo, p.preset, p.say, p.line, p.pads, p.who, p.place];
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
    }

    #[test]
    fn type_can_be_read_in_every_light() {
        for (i, p) in PAGES.iter().enumerate() {
            for (what, a, least) in [("ink", p.ink, 7.0), ("soft", p.soft(), 4.5), ("hue", p.hue, 3.8), ("the palest drum", p.skin(6), 1.6)] {
                let c = contrast(a, p.field);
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
