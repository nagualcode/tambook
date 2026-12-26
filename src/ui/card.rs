//! The presets, in place of the stage: what your hands play on one side, what
//! the group plays by itself on the other.

use super::{BlocoUi, Ctx, Form, Page, Plan, at, text, under};
use crate::presets;
use egui::{Align2, Rect, Sense, pos2};

pub(super) fn presets(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, plan: &Plan, pg: &Page) {
    let u = plan.u;
    // As far from the edge as everything else.
    let m = plan.logo.left() - plan.all.left();
    let page = Rect::from_min_max(pos2(plan.logo.left(), plan.say.bottom() + 0.4 * m), plan.all.max - egui::vec2(m, 0.5 * m));
    // The page first, so that whatever is written on it takes the touch.
    let blank = ui.interact(page, ui.id().with("page"), Sense::click());
    if blank.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        me.open = false;
    }
    let lib = presets::library();
    let (kits, groups): (Vec<usize>, Vec<usize>) = (0..lib.len()).partition(|i| lib[*i].category != "Rhythm");
    // How many columns each, by the shape of the window.
    let (kit_cols, group_cols) = match plan.form {
        Form::Wide => (2, 2),
        Form::Tall => (1, 1),
        Form::Strip => (3, 2),
    };
    let rows = kits.len().div_ceil(kit_cols).max(groups.len().div_ceil(group_cols));
    let head = (56.0 * u).max(30.0);
    let row = ((page.height() - head) / rows as f32).min((58.0 * u).max(20.0));
    // Rhythms have the longer names.
    let cw = page.width() / (kit_cols + group_cols) as f32;
    let cur = me.current(ctx);
    for (list, x, n, title, about) in [(kits, page.left(), kit_cols, "Kits", "one key, one blow"), (groups, page.left() + cw * kit_cols as f32, group_cols, "Rhythms", "one key, a whole part")] {
        let t = text(ui.painter(), pos2(x, page.top() + 0.34 * head), Align2::LEFT_CENTER, title, plan.name(19.0), pg.ink, cw);
        let room = x + cw * n as f32 - t.right() - 20.0 * u;
        if ui.painter().layout_no_wrap(about.to_owned(), plan.font(12.5), pg.ink).size().x <= room {
            text(ui.painter(), pos2(t.right() + 10.0 * u, t.center().y + 1.0), Align2::LEFT_CENTER, about, plan.font(12.5), pg.soft(), room + 1.0);
        }
        let mine = list.len().div_ceil(n);
        for (k, i) in list.into_iter().enumerate() {
            let c = at(x + cw * (k / mine) as f32, page.top() + head + row * (k % mine) as f32, cw, row);
            let resp = ui.interact(c, ui.id().with(("item", i)), Sense::click());
            if resp.clicked() {
                me.load(ctx, &lib[i]);
                me.open = false;
            }
            if resp.hovered() {
                me.hint = Some(lib[i].comment.clone());
            }
            let on = cur == Some(i);
            let pt = ui.painter();
            let word = text(pt, pos2(c.left(), c.center().y), Align2::LEFT_CENTER, &lib[i].name, plan.font(16.5), if on { pg.hue } else { pg.ink }, c.width() - 10.0 * u);
            if on {
                under(pt, word, plan, pg.hue);
            } else if resp.hovered() || me.came == Some(i) {
                // Or it is where all this came from.
                under(pt, word, plan, pg.hair());
            }
        }
    }
}
