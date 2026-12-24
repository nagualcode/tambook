//! The presets, laid over the stage: what your hands play on one side, what
//! the group plays by itself on the other.

use super::{BlocoUi, Ctx, Form, Page, Plan, at, mix, text};
use crate::presets;
use egui::{Align2, Color32, CornerRadius, Rect, Sense, pos2, vec2};

pub(super) fn presets(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, plan: &Plan, pg: &Page) {
    let u = plan.u;
    let under = Rect::from_min_max(pos2(plan.all.left(), plan.bar.bottom()), plan.all.max);
    // The veil first, so that whatever lies on it takes the touch.
    let veil = ui.interact(under, ui.id().with("veil"), Sense::click_and_drag());
    if veil.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        me.open = false;
    }
    ui.painter().rect_filled(under, CornerRadius::ZERO, Color32::from_black_alpha(110));
    let lib = presets::library();
    let (kits, groups): (Vec<usize>, Vec<usize>) = (0..lib.len()).partition(|i| lib[*i].category != "Rhythm");
    let tall = plan.form == Form::Tall;
    let (cols, m) = (if tall { 3 } else { 4 }, 26.0 * u);
    let kit_cols = 2;
    let rows = kits.len().div_ceil(kit_cols).max(groups.len().div_ceil(cols - kit_cols));
    let head = 44.0 * u;
    let h = (head + rows as f32 * 47.0 * u + 1.2 * m).min(under.height() - 0.6 * m);
    let r = if tall { at(under.left() + 0.6 * m, under.top() + 0.6 * m, under.width() - 1.2 * m, h) } else { Rect::from_center_size(pos2(under.center().x, under.top() + 0.5 * h + 0.5 * m), vec2((980.0 * u).max(470.0).min(under.width() - m), h)) };
    let _swallow = ui.interact(r, ui.id().with("sheet"), Sense::click_and_drag());
    ui.painter().rect_filled(r, plan.round(14.0), pg.panel);
    let inner = r.shrink2(vec2(0.7 * m, 0.5 * m));
    // Rhythms have the longer names.
    let (kit_w, group_w) = if tall { (inner.width() / 3.0, inner.width() / 3.0) } else { (0.235 * inner.width(), 0.265 * inner.width()) };
    let row = (inner.height() - head) / rows as f32;
    let cur = me.current(ctx);
    // What is said of the one under the hand, or of the one playing; and the
    // corner the shorter list leaves free, to say it in.
    let mut told = me.came;
    let mut corner = Rect::NOTHING;
    for (list, from, cw, n, title, sub) in [(kits, 0.0, kit_w, kit_cols, "Kits", "one key, one blow"), (groups, kit_cols as f32 * kit_w, group_w, cols - kit_cols, "Rhythms", "one key, one whole part")] {
        let x = inner.left() + from;
        let t = text(ui.painter(), pos2(x + 10.0 * u, inner.top() + 0.42 * head), Align2::LEFT_CENTER, title, plan.name(17.0), pg.ink, cw);
        let room = x + cw * n as f32 - t.right() - 14.0 * u;
        let font = plan.font(12.0);
        if ui.painter().layout_no_wrap(sub.to_owned(), font.clone(), pg.soft).size().x <= room {
            text(ui.painter(), pos2(t.right() + 9.0 * u, t.center().y + 1.0 * u), Align2::LEFT_CENTER, sub, font, pg.soft, room + 1.0);
        }
        let mine = list.len().div_ceil(n);
        if mine < rows {
            corner = at(x, inner.top() + head + row * mine as f32, cw * n as f32, row * (rows - mine) as f32);
        }
        for (k, i) in list.into_iter().enumerate() {
            let c = at(x + cw * (k / mine) as f32, inner.top() + head + row * (k % mine) as f32, cw, row).shrink(2.5 * u);
            let resp = ui.interact(c, ui.id().with(("item", i)), Sense::click());
            if resp.clicked() {
                me.load(ctx, &lib[i]);
                me.open = false;
            }
            if resp.hovered() {
                told = Some(i);
            }
            let on = cur == Some(i);
            let pt = ui.painter();
            let back = if on {
                pg.accent
            } else if resp.hovered() || me.came == Some(i) {
                // Or it is where all this came from.
                mix(pg.well, pg.accent, 0.35)
            } else {
                pg.well
            };
            pt.rect_filled(c, plan.round(8.0), back);
            text(pt, pos2(c.left() + 12.0 * u, c.center().y), Align2::LEFT_CENTER, &lib[i].name, plan.font(15.5), if on { pg.on_accent } else { pg.ink }, c.width() - 18.0 * u);
        }
    }
    if let Some(i) = told {
        let room = corner.shrink2(vec2(14.0 * u, 8.0 * u));
        let words = ui.painter().layout(lib[i].comment.clone(), plan.font(14.5), pg.soft, room.width().max(1.0));
        if words.size().y <= room.height() {
            ui.painter().galley(pos2(room.left(), room.bottom() - words.size().y), words, pg.soft);
        }
    }
}
