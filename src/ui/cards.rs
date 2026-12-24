//! What opens over the picture: the presets, and which key is which.

use super::{BlocoUi, Ctx, MIN_TEXT, Page, Shape, View, at, glow, mix, text};
use crate::dsp::bloco::SECTIONS;
use crate::dsp::notes::{KEYS, note_name};
use crate::presets;
use egui::{Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

/// The veil, the sheet, and whether to go on: the veil is registered first
/// so that whatever lies on the sheet takes the touch.
fn sheet(ui: &mut egui::Ui, me: &mut BlocoUi, v: View, pg: &Page, r: Rect, title: &str, sub: &str) -> Rect {
    let veil = ui.interact(v.rect, ui.id().with("veil"), Sense::click_and_drag());
    let rr = v.r(r);
    let _swallow = ui.interact(rr, ui.id().with("sheet"), Sense::click_and_drag());
    if veil.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        me.card = None;
    }
    let pt = ui.painter();
    pt.rect_filled(v.rect, CornerRadius::ZERO, Color32::from_black_alpha(if pg.dark { 130 } else { 90 }));
    pt.rect_filled(rr, v.round(9.0), pg.bg);
    pt.rect_stroke(rr, v.round(9.0), Stroke::new(1.0_f32, pg.line), StrokeKind::Inside);
    let t = text(pt, rr.min + vec2(v.s(20.0), v.s(13.0)), Align2::LEFT_TOP, title, v.font(20.0), pg.ink, rr.width() * 0.4);
    text(pt, pos2(t.right() + v.s(14.0), t.bottom() - v.s(3.0)), Align2::LEFT_BOTTOM, sub, v.font(13.0), pg.dim, rr.right() - t.right() - v.s(70.0));
    let close = Rect::from_min_size(pos2(rr.right() - v.s(46.0), rr.top() + v.s(6.0)), vec2(v.s(40.0), v.s(36.0)));
    let resp = ui.interact(close, ui.id().with("close"), Sense::click());
    if resp.clicked() {
        me.card = None;
    }
    let c = close.center();
    let d = v.s(6.0);
    let st = v.line(1.8, if resp.hovered() { pg.ink } else { pg.dim });
    ui.painter().line_segment([c + vec2(-d, -d), c + vec2(d, d)], st);
    ui.painter().line_segment([c + vec2(-d, d), c + vec2(d, -d)], st);
    rr
}

pub(super) fn presets(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page) {
    let lib = presets::library();
    let (r, cols) = match v.g.shape {
        Shape::Wide => (at(170.0, 58.0, 840.0, 486.0), 2),
        Shape::Tall => (at(24.0, 98.0, 712.0, 620.0), 2),
        Shape::Low => (at(166.0, 44.0, 1010.0, 368.0), 3),
        Shape::Small => (at(8.0, 42.0, 584.0, 426.0), 2),
        Shape::Slim => (at(8.0, 82.0, 464.0, 780.0), 1),
    };
    sheet(ui, me, v, pg, r, "Presets", "The bloco that is playing stops when another one arrives.");
    let cur = me.current(ctx);
    let rows = lib.len().div_ceil(cols);
    let inner = Rect::from_min_max(r.min + vec2(14.0, 48.0), r.max - vec2(14.0, 14.0));
    let (cw, ch) = (inner.width() / cols as f32, inner.height() / rows as f32);
    for (i, p) in lib.iter().enumerate() {
        let c = at(inner.left() + cw * (i / rows) as f32, inner.top() + ch * (i % rows) as f32, cw, ch).shrink(3.0);
        let rr = v.r(c);
        let resp = ui.interact(rr, ui.id().with(("item", i)), Sense::click());
        if resp.clicked() {
            me.load(ctx, p);
            me.card = None;
        }
        let on = cur == Some(i);
        let pt = ui.painter();
        pt.rect_filled(rr, v.round(6.0), if on { mix(pg.panel, pg.hue[2], if pg.dark { 0.35 } else { 0.45 }) } else if resp.hovered() { mix(pg.panel, pg.ink, 0.10) } else { pg.panel });
        let pad = v.s(12.0);
        let name = text(pt, rr.min + vec2(pad, v.s(6.0)), Align2::LEFT_TOP, &p.name, v.font(17.0), pg.ink, rr.width() * 0.66);
        text(pt, pos2(rr.right() - pad, name.center().y), Align2::RIGHT_CENTER, &p.category, v.font(12.5), pg.dim, rr.width() * 0.3);
        let room = rr.bottom() - name.bottom() - v.s(4.0);
        let f = v.font(13.0);
        let lines = (room / (f.size * 1.22)).floor() as usize;
        if lines > 0 {
            let mut job = egui::text::LayoutJob::simple(p.comment.clone(), f, pg.dim, rr.width() - 2.0 * pad);
            job.wrap.max_rows = lines;
            job.wrap.overflow_character = Some('…');
            let galley = pt.layout_job(job);
            pt.galley(pos2(rr.left() + pad, name.bottom() + v.s(1.0)), galley, pg.dim);
        }
    }
}

pub(super) fn keys(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page) {
    let (r, cols) = match v.g.shape {
        Shape::Wide => (at(120.0, 58.0, 940.0, 602.0), 3),
        Shape::Tall => (at(12.0, 98.0, 736.0, 700.0), 3),
        Shape::Low => (at(60.0, 6.0, 1130.0, 408.0), 4),
        Shape::Small => (at(4.0, 42.0, 592.0, 428.0), 4),
        Shape::Slim => (at(6.0, 42.0, 468.0, 850.0), 2),
    };
    sheet(ui, me, v, pg, r, "Keys", "One key, one section, all of it. Touch a row to hear it.");
    let rows = KEYS.len().div_ceil(cols);
    let inner = Rect::from_min_max(r.min + vec2(12.0, 46.0), r.max - vec2(12.0, 10.0));
    let (cw, ch) = (inner.width() / cols as f32, inner.height() / rows as f32);
    for (i, k) in KEYS.iter().enumerate() {
        let c = at(inner.left() + cw * (i / rows) as f32, inner.top() + ch * (i % rows) as f32, cw, ch).shrink2(vec2(3.0, 1.5));
        let rr = v.r(c);
        let resp = ui.interact(rr, ui.id().with(("key", i)), Sense::click_and_drag());
        if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            ctx.params().ui.ask(k.note, 0.82);
        }
        let many = k.hits.len() > 1;
        let s = k.hits[0].0 as usize;
        let hue = if many { mix(pg.dim, pg.ink, 0.3) } else { pg.hue[s] };
        let lit = if many { 0.0 } else { me.seen[s].iter().fold(0.0f32, |m, x| m.max(glow(x.energy))) };
        let pt = ui.painter();
        pt.rect_filled(rr, v.round(4.0), if resp.is_pointer_button_down_on() { mix(pg.panel, hue, 0.6) } else if resp.hovered() { mix(pg.panel, pg.ink, 0.10) } else { mix(pg.panel, hue, 0.22 * lit * lit) });
        pt.rect_filled(Rect::from_min_size(rr.min, vec2(v.s(5.0), rr.height())), v.round(2.0), hue);
        let small = v.g.shape.single();
        let note = text(pt, pos2(rr.left() + v.s(13.0), rr.center().y), Align2::LEFT_CENTER, &note_name(k.note), v.font(if small { 12.5 } else { 15.0 }), pg.ink, v.s(48.0));
        let num = k.note.to_string();
        let name_x = if small { note.left() + v.s(30.0).max(MIN_TEXT * 2.0) } else { rr.left() + v.s(94.0) };
        if !small {
            text(pt, pos2(rr.left() + v.s(58.0), rr.center().y), Align2::LEFT_CENTER, &num, v.font(12.5), pg.dim, v.s(32.0));
        }
        text(pt, pos2(name_x, rr.center().y), Align2::LEFT_CENTER, k.name, v.font(if small { 12.5 } else { 15.0 }), if small { pg.ink } else { mix(pg.ink, pg.dim, 0.2) }, rr.right() - name_x - v.s(4.0));
    }
    const _: () = assert!(SECTIONS == 8);
}
