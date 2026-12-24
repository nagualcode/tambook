//! The picture: stones, drums and people, seen from above and a little to
//! the front, so that the painted side of every shell shows.

use super::{BlocoUi, Ctx, Page, SECTION_IDS, Seen, View, alpha, glow, hash, mix, rgb};
use crate::dsp::bloco::{LEAD, SECTIONS};
use crate::params::BlocoParamsParamId as P;
use crate::params::load_f32;
use egui::{Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use truce_core::editor::PluginContextReadF32;

pub(super) const SHORT: [&str; SECTIONS] = ["Fundo II", "Fundo I", "Dobra", "Virado", "Repique", "Bacurinha", "Caixa", "Timbau"];
pub(super) const ABOUT: [&str; SECTIONS] = [
    "The 24-inch surdo at the back, and the floor under everybody. C1.",
    "The 22-inch surdo that answers it. F1.",
    "The 20-inch surdo with two mallets and something to add. G1.",
    "Racks of three 16-inch surdos, turned towards the player. C2, D2, E2.",
    "Twelve inches of nylon and two whips of plastic. F#1.",
    "The little one on the shoulder. C3.",
    "The snare drum that never stops. D1.",
    "The tall cone played with bare hands. Slap D3, open D#3, bass E3.",
];
pub(super) const PLACE: [&str; 4] = ["A wooden room with somebody listening on headphones.", "A narrow one, steep, between two rows of old houses.", "The bloco stopped in the open, and the church across it answering.", "A covered court with a tin roof and neighbours."];

/// Head, foot over head, height: inches.
const BUILT: [(f32, f32, f32); SECTIONS] = [(24.0, 1.0, 20.0), (22.0, 1.0, 20.0), (20.0, 1.0, 18.0), (16.0, 1.0, 16.0), (12.0, 1.0, 12.0), (8.5, 1.0, 12.0), (14.0, 1.0, 5.5), (14.0, 0.62, 35.0)];
/// Plan units per inch, and how much of a height is seen.
const INCH: f32 = 2.45;
const LEAN: f32 = 0.33;

const GOLD: Color32 = rgb(0xE3AE35);
const RED: Color32 = rgb(0xB5362B);
const GREEN: Color32 = rgb(0x3E8553);
const BLACK: Color32 = rgb(0x211C18);
const COTTON: Color32 = rgb(0xF4ECDC);
const WOOD: Color32 = rgb(0xC39A62);
const SKIN: [Color32; 6] = [rgb(0x4A2F22), rgb(0x5E3D2B), rgb(0x7A5038), rgb(0x3E2820), rgb(0x8C6045), rgb(0x553626)];

#[derive(Clone, Copy, PartialEq)]
pub(super) struct GroundKey {
    place: usize,
    page: u32,
    rect: Rect,
}

// ---------------------------------------------------------------------------
// The ground
// ---------------------------------------------------------------------------

fn quad(m: &mut Mesh, p: [Pos2; 4], c: Color32) {
    let i = m.vertices.len() as u32;
    for q in p {
        m.colored_vertex(q, c);
    }
    m.add_triangle(i, i + 1, i + 2);
    m.add_triangle(i, i + 2, i + 3);
}

fn ground(place: usize, r: Rect, k: f32, pg: &Page) -> Mesh {
    let mut m = Mesh::default();
    let light = mix(pg.ground, if pg.dark { rgb(0xFFF0DC) } else { rgb(0xFFFFFF) }, if pg.dark { 0.12 } else { 0.24 });
    let deep = mix(pg.ground, BLACK, if pg.dark { 0.34 } else { 0.20 });
    let tone = |x: f32| if x < 0.5 { mix(deep, pg.ground, x * 2.0) } else { mix(pg.ground, light, x * 2.0 - 1.0) };
    let clip = |p: Pos2| pos2(p.x.clamp(r.left(), r.right()), p.y.clamp(r.top(), r.bottom()));
    match place {
        // Boards.
        0 => {
            quad(&mut m, [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()], deep);
            let h = 21.0 * k;
            for j in 0..(r.height() / h) as u32 + 1 {
                let y = r.top() + j as f32 * h;
                let mut x = r.left() - hash(j * 91) * 160.0 * k;
                let mut n = 0;
                while x < r.right() {
                    let w = (110.0 + 170.0 * hash(j * 57 + n * 13)) * k;
                    let a = clip(pos2(x + 0.7 * k, y + 0.7 * k));
                    let b = clip(pos2(x + w, y + h));
                    if b.x > a.x && b.y > a.y {
                        let c = tone(0.34 + 0.34 * hash(j * 311 + n * 7));
                        quad(&mut m, [a, pos2(b.x, a.y), b, pos2(a.x, b.y)], c);
                        for g in 0..3 {
                            let yy = a.y + (b.y - a.y) * (0.2 + 0.28 * g as f32 + 0.1 * hash(n * 5 + g + j));
                            quad(&mut m, [pos2(a.x, yy), pos2(b.x, yy + 0.6 * k), pos2(b.x, yy + 1.2 * k), pos2(a.x, yy + 0.7 * k)], alpha(deep, 0.22));
                        }
                    }
                    x += w;
                    n += 1;
                }
            }
        }
        // Black and white stones laid in waves.
        2 => {
            quad(&mut m, [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()], deep);
            let s = 8.4 * k;
            for j in 0..(r.height() / s) as u32 + 1 {
                for i in 0..(r.width() / s) as u32 + 1 {
                    let seed = i * 7919 + j * 104_729;
                    let c = pos2(r.left() + (i as f32 + 0.5) * s, r.top() + (j as f32 + 0.5) * s);
                    let (u, w) = ((c.x - r.left()) / k, (c.y - r.top()) / k);
                    let wave = (w + 13.0 * (u * TAU / 128.0).sin()).rem_euclid(64.0) < 32.0;
                    let t = if wave { 0.16 } else { 0.76 } + 0.2 * hash(seed);
                    let e = s * (0.40 + 0.06 * hash(seed + 5));
                    let a = 0.35 * (hash(seed + 1) - 0.5);
                    let (sin, cos) = a.sin_cos();
                    let q = |x: f32, y: f32| clip(c + vec2(x * cos - y * sin, x * sin + y * cos) * e);
                    quad(&mut m, [q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)], tone(t));
                }
            }
        }
        // Cement, and the lines of three different sports.
        3 => {
            quad(&mut m, [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()], tone(0.42));
            let s = 78.0 * k;
            for j in 0..(r.height() / s) as u32 + 1 {
                for i in 0..(r.width() / s) as u32 + 1 {
                    let a = pos2(r.left() + i as f32 * s + 0.8 * k, r.top() + j as f32 * s + 0.8 * k);
                    let b = clip(a + vec2(s - 1.6 * k, s - 1.6 * k));
                    if b.x > a.x && b.y > a.y {
                        quad(&mut m, [a, pos2(b.x, a.y), b, pos2(a.x, b.y)], tone(0.50 + 0.16 * hash(i * 31 + j * 77)));
                    }
                }
            }
            let line = |m: &mut Mesh, a: Pos2, b: Pos2, c: Color32| {
                let d = (b - a).normalized();
                let n = vec2(-d.y, d.x) * 1.8 * k;
                quad(m, [clip(a + n), clip(b + n), clip(b - n), clip(a - n)], c);
            };
            let inset = r.shrink2(vec2(26.0 * k, 22.0 * k));
            let white = alpha(COTTON, if pg.dark { 0.20 } else { 0.55 });
            line(&mut m, inset.left_top(), inset.right_top(), white);
            line(&mut m, inset.left_bottom(), inset.right_bottom(), white);
            line(&mut m, inset.left_top(), inset.left_bottom(), white);
            line(&mut m, inset.right_top(), inset.right_bottom(), white);
            line(&mut m, pos2(r.center().x, inset.top()), pos2(r.center().x, inset.bottom()), white);
            for n in 0..48 {
                let p = |n: usize| r.center() + vec2((n as f32 * TAU / 48.0).cos(), (n as f32 * TAU / 48.0).sin()) * 74.0 * k;
                line(&mut m, p(n), p(n + 1), white);
            }
            let yellow = alpha(GOLD, if pg.dark { 0.20 } else { 0.55 });
            line(&mut m, pos2(r.left(), r.top() + r.height() * 0.3), pos2(r.right(), r.top() + r.height() * 0.3), yellow);
        }
        // Round stones set by hand.
        _ => {
            quad(&mut m, [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()], deep);
            let (sx, sy) = (17.0 * k, 14.2 * k);
            for j in 0..(r.height() / sy) as u32 + 2 {
                for i in 0..(r.width() / sx) as u32 + 2 {
                    let seed = i * 7919 + j * 104_729;
                    let c = pos2(r.left() + (i as f32 + if j % 2 == 0 { 0.0 } else { 0.5 }) * sx, r.top() + j as f32 * sy) + vec2(hash(seed + 1) - 0.5, hash(seed + 2) - 0.5) * 4.0 * k;
                    let col = tone(0.28 + 0.55 * hash(seed + 3));
                    let base = m.vertices.len() as u32;
                    m.colored_vertex(clip(c - vec2(1.5, 1.5) * k), mix(col, light, 0.35));
                    let n = 8;
                    for q in 0..n {
                        let a = TAU * q as f32 / n as f32 + hash(seed + 4);
                        let rad = (7.3 + 1.6 * hash(seed + 10 + q)) * k;
                        m.colored_vertex(clip(c + vec2(a.cos() * rad * 1.06, a.sin() * rad * 0.92)), col);
                    }
                    for q in 0..n {
                        m.add_triangle(base, base + 1 + q, base + 1 + (q + 1) % n);
                    }
                }
            }
        }
    }
    // The light falls off towards the far end.
    let i = m.vertices.len() as u32;
    let (top, none) = (alpha(BLACK, if pg.dark { 0.34 } else { 0.16 }), Color32::TRANSPARENT);
    for (p, c) in [(r.left_top(), top), (r.right_top(), top), (pos2(r.right(), r.top() + r.height() * 0.5), none), (pos2(r.left(), r.top() + r.height() * 0.5), none)] {
        m.colored_vertex(p, c);
    }
    m.add_triangle(i, i + 1, i + 2);
    m.add_triangle(i, i + 2, i + 3);
    m
}

// ---------------------------------------------------------------------------
// Drums and people
// ---------------------------------------------------------------------------

/// A drum: `c` the middle of the head, `rad` its radius on screen, `deep`
/// how far down the foot is drawn.
struct Body {
    c: Pos2,
    rad: f32,
    deep: f32,
    foot: f32,
}

fn shaded(c: Color32, th: f32) -> Color32 {
    // Light from the upper left.
    mix(c, BLACK, 0.10 + 0.34 * (0.5 + 0.5 * th.cos()).powf(1.5))
}

fn drum(pt: &egui::Painter, b: &Body, s: usize, hue: Color32, pg: &Page, g: f32, since: f32) {
    let (c, r) = (b.c, b.rad);
    // Shadow and light.
    pt.circle_filled(c + vec2(r * 0.16, b.deep + r * 0.14), r * b.foot * 1.02, alpha(BLACK, if pg.dark { 0.42 } else { 0.26 }));
    if g > 0.02 {
        for k in 0..3 {
            pt.circle_filled(c, r * (1.12 + 0.17 * k as f32), alpha(mix(hue, COTTON, 0.25), 0.26 * g * (1.0 - k as f32 / 3.4)));
        }
    }
    // The shell: a painted band round the side that shows.
    let top = |th: f32, d: f32| {
        let rr = r * (1.0 + (b.foot - 1.0) * d);
        c + vec2(th.cos() * rr, th.sin() * rr + b.deep * d)
    };
    let n = 14usize;
    let mut m = Mesh::default();
    let th = |k: f32| PI * k / n as f32;
    let (one, two) = match s {
        0 => (GOLD, GREEN),
        1 => (GREEN, GOLD),
        2 => (RED, BLACK),
        3 => (BLACK, GOLD),
        4 => (GOLD, RED),
        5 => (COTTON, GOLD),
        6 => (GOLD, COTTON),
        _ => (COTTON, GOLD),
    };
    for k in 0..n {
        let (a, z) = (th(k as f32), th(k as f32 + 1.0));
        quad(&mut m, [top(a, 0.0), top(z, 0.0), top(z, 1.0), top(a, 1.0)], shaded(hue, a));
        if b.deep > 3.2 {
            let i = m.vertices.len() as u32;
            let col = shaded(if k % 2 == 0 { one } else { two }, a);
            for p in [top(a, 0.16), top(z, 0.16), top((a + z) * 0.5, 0.84)] {
                m.colored_vertex(p, col);
            }
            m.add_triangle(i, i + 1, i + 2);
        }
    }
    pt.add(Shape::mesh(m));
    let mut edge: Vec<Pos2> = vec![top(0.0, 0.0)];
    edge.extend((0..=20).map(|k| top(PI * k as f32 / 20.0, 1.0)));
    edge.push(top(PI, 0.0));
    let w = (r * 0.045).clamp(0.6, 2.2);
    pt.add(Shape::line(edge, Stroke::new(w, alpha(BLACK, 0.65))));
    // The head.
    let skin = mix(pg.head, hue, 0.42 * g * g);
    pt.circle_filled(c, r, BLACK);
    pt.circle_filled(c, r * 0.93, skin);
    pt.circle_stroke(c, r * 0.965, Stroke::new(w * 1.1, mix(rgb(0xB9B4AA), COTTON, 0.4 * g)));
    let mark = mix(skin, hue, 0.72);
    if r > 7.0 {
        match s {
            // Triangles pointing in.
            0..=3 => {
                let teeth = if s == 0 { 12 } else if s == 3 { 8 } else { 10 };
                for k in 0..teeth {
                    let a = TAU * k as f32 / teeth as f32;
                    let h = TAU / teeth as f32 * 0.36;
                    let q = |a: f32, x: f32| c + vec2(a.cos(), a.sin()) * r * x;
                    pt.add(Shape::convex_polygon(vec![q(a - h, 0.86), q(a + h, 0.86), q(a, 0.62)], mark, Stroke::NONE));
                }
            }
            7 => {
                for k in 0..12 {
                    let a = TAU * k as f32 / 12.0;
                    pt.circle_filled(c + vec2(a.cos(), a.sin()) * r * 0.72, r * 0.055, mark);
                }
            }
            _ => {
                pt.circle_stroke(c, r * 0.78, Stroke::new((r * 0.06).max(0.7), mark));
            }
        }
    }
    // What the blow sends across it.
    if since < 0.7 && g > 0.0 {
        let fade = 1.0 - since / 0.7;
        for (late, x) in [(0.0, 0.40), (0.05, 0.24)] {
            let t = (since - late) / 0.20;
            if t > 0.0 {
                pt.circle_stroke(c, r * 0.90 * t.min(1.0), Stroke::new((r * 0.05).max(0.8), alpha(mix(hue, BLACK, 0.25), x * fade * fade)));
            }
        }
    }
}

/// The mark before the name.
pub(super) fn emblem(pt: &egui::Painter, c: Pos2, r: f32, pg: &Page) {
    drum(pt, &Body { c: c - vec2(0.0, r * 0.28), rad: r * 0.86, deep: r * 0.62, foot: 1.0 }, 0, pg.hue[0], pg, 0.0, 9.0);
}

/// Somebody, from above: `p` between the shoulders, `k` the scale, facing
/// `turn` from straight down the picture. Hands are placed by the caller.
fn person(pt: &egui::Painter, p: Pos2, k: f32, turn: f32, seed: u32, hue: Color32, lead: bool, hands: [Pos2; 2]) {
    let (sin, cos) = turn.sin_cos();
    let at = |x: f32, y: f32| p + vec2(x * cos - y * sin, x * sin + y * cos) * k;
    let skin = SKIN[(hash(seed) * 5.99) as usize];
    let shirt = if lead { mix(hue, BLACK, 0.05) } else { mix(COTTON, hue, 0.10) };
    let blob = |rx: f32, ry: f32, dy: f32| -> Vec<Pos2> { (0..22).map(|n| TAU * n as f32 / 22.0).map(|a| at(a.cos() * rx, a.sin() * ry + dy)).collect() };
    pt.add(Shape::convex_polygon(blob(18.0, 9.0, 3.0), alpha(BLACK, 0.22), Stroke::NONE));
    // Arms first: they go under the shoulders.
    for (h, side) in hands.into_iter().zip([-1.0f32, 1.0]) {
        let from = at(side * 13.5, 1.5);
        let mid = from + (h - from) * 0.45 + (at(side * 3.5, 0.0) - p);
        pt.add(Shape::line(vec![from, mid, h], Stroke::new(5.0 * k, skin)));
        pt.circle_filled(mid, 2.5 * k, skin);
        pt.circle_filled(h, 3.1 * k, mix(skin, COTTON, 0.12));
        pt.line_segment([from, from + (mid - from) * 0.55], Stroke::new(6.8 * k, shirt));
    }
    pt.add(Shape::convex_polygon(blob(17.0, 8.0, 0.0), shirt, Stroke::new((0.7 * k).max(0.4), alpha(BLACK, 0.35))));
    pt.add(Shape::line((0..=8).map(|n| at(-13.0 + 26.0 * n as f32 / 8.0, 4.4 - 2.6 * ((n as f32 / 4.0 - 1.0).powi(2)))).collect(), Stroke::new(2.0 * k, if lead { GOLD } else { hue })));
    // Head and cap.
    let bands = [GOLD, RED, GREEN, BLACK, COTTON];
    let pick = |n: u32| bands[(hash(seed * 7 + n) * 4.99) as usize];
    let c = at(0.0, 1.2);
    pt.circle_filled(c + vec2(1.4, 1.8) * k, 8.2 * k, alpha(BLACK, 0.25));
    pt.circle_filled(c, 7.9 * k, skin);
    pt.circle_filled(c, 7.1 * k, pick(1));
    pt.circle_filled(c, 5.0 * k, pick(2));
    pt.circle_filled(c, 2.7 * k, pick(3));
}

/// One player and what they play: size of the plot it takes at scale 1.
fn plot(s: usize) -> Vec2 {
    let (d, _, tall) = BUILT[s];
    let (dia, deep) = (d * INCH, tall * INCH * LEAN);
    let w = if s == 3 { dia * 2.95 } else { (dia + 7.0).max(42.0) };
    vec2(w, 17.0 + dia + deep + 5.0 + if s == 3 { 5.0 } else { 0.0 })
}

/// Rows of `n` plots in `area`: scale, and the top middle of each plot, the
/// far rows first.
fn rows(n: usize, area: Rect, size: Vec2, most: f32) -> (f32, Vec<Pos2>) {
    if n == 0 {
        return (1.0, Vec::new());
    }
    let mut best = (0.0f32, 1usize);
    for cols in 1..=n {
        let deep = n.div_ceil(cols);
        let k = (area.width() / (cols as f32 * size.x)).min(area.height() / (deep as f32 * size.y)).min(most);
        if k > best.0 + 1e-3 {
            best = (k, cols);
        }
    }
    let (k, cols) = best;
    let deep = n.div_ceil(cols);
    let spare = (area.height() - deep as f32 * size.y * k) / deep as f32;
    let gap = spare.min(16.0);
    let used = deep as f32 * (size.y * k + gap) - gap;
    let mut out = Vec::with_capacity(n);
    let mut left = n;
    for row in 0..deep {
        // The short row, if there is one, at the back.
        let here = if row == 0 { n - (deep - 1) * cols } else { cols }.min(left);
        left -= here;
        let y = area.top() + (area.height() - used) * 0.5 + row as f32 * (size.y * k + gap);
        let step = (area.width() / here as f32).min(size.x * k * 1.25);
        for i in 0..here {
            out.push(pos2(area.center().x + (i as f32 - (here as f32 - 1.0) * 0.5) * step, y));
        }
    }
    (k, out)
}

/// Which key a touch at `x` (0 middle, 1 rim) plays.
fn key_for(s: usize, seat: usize, x: f32) -> u8 {
    let rim = x > 0.80;
    match s {
        0 => if rim { 53 } else { 36 },
        1 => if rim { 55 } else { 41 },
        2 => if rim { 56 } else { 43 },
        3 => [48, 50, 52][seat % 3],
        4 if seat == LEAD => if rim { 66 } else { 65 },
        4 => if rim { 46 } else { 42 },
        5 => if rim { 61 } else { 60 },
        6 => if rim { 37 } else { 38 },
        _ => {
            let lead = seat == LEAD;
            if x < 0.36 { if lead { 71 } else { 64 } } else if x < 0.72 { if lead { 69 } else { 63 } } else if lead { 70 } else { 62 }
        }
    }
}

pub(super) fn street(ui: &mut egui::Ui, ctx: &Ctx, me: &mut BlocoUi, v: View, pg: &Page, time: f32) {
    let r = v.r(v.g.street);
    let resp = ui.interact(r, ui.id().with("street"), Sense::click_and_drag());
    let sh = &ctx.params().ui;
    // Who has just been struck.
    for s in 0..SECTIONS {
        for (seen, now) in me.seen[s].iter_mut().zip(&sh.swing[s]) {
            let e = load_f32(now);
            if e > seen.energy * 1.25 + 1e-7 {
                *seen = Seen { energy: e, at: time, left: !seen.left };
            } else {
                seen.energy = e;
            }
        }
    }
    let key = GroundKey { place: (ctx.get_param(P::Place) * 3.0).round() as usize, page: ctx.params().page.load().min(2), rect: r };
    if me.ground.as_ref().is_none_or(|(k, _)| *k != key) {
        me.ground = Some((key, Arc::new(ground(key.place, r, v.scale, pg))));
    }
    let pt = ui.painter().with_clip_rect(r);
    if let Some((_, m)) = &me.ground {
        pt.add(Shape::Mesh(Arc::clone(m)));
    }
    let mut touched: Option<(usize, usize, f32)> = None;
    let press = ui.input(|i| i.pointer.primary_pressed()).then(|| ui.input(|i| i.pointer.interact_pos())).flatten().filter(|p| resp.is_pointer_button_down_on() && r.contains(*p));
    if let Some(l) = v.g.leader {
        leader(&pt, v, l, pg, load_f32(&sh.fist), time);
    }
    for s in 0..SECTIONS {
        if ctx.get_param(SECTION_IDS[s].on) < 0.5 {
            continue;
        }
        let most = if s == 3 { 4 } else { 12 };
        let players = (ctx.get_param(SECTION_IDS[s].players) * (most - 1) as f32).round() as usize + 1;
        let hue = pg.hue[s];
        let mut area = v.g.stage[s];
        let size = plot(s);
        // The one who steps out in front has the front to themselves.
        let solo = matches!(s, 4 | 7);
        let big = if v.g.shape == super::Shape::Tall { 1.35 } else { 1.12 };
        let mut most = big;
        if solo {
            // As large as leaves the others at that size too.
            for _ in 0..12 {
                let mut rest = area;
                rest.max.y -= size.y * most + 3.0;
                let (k, _) = rows(players, rest, size, most);
                if k > most * 0.98 {
                    break;
                }
                most = 0.5 * (most + k);
            }
            area.max.y -= size.y * most + 3.0;
        }
        let (k, mut plots) = rows(players, area, size, most);
        if solo {
            let full = v.g.stage[s];
            plots.push(pos2(full.center().x, full.bottom() - size.y * k));
        }
        let (d, foot, tall) = BUILT[s];
        let (rad, deep) = (0.5 * d * INCH * k, tall * INCH * LEAN * k);
        for (u, top) in plots.iter().enumerate() {
            let lead = solo && u == players;
            let seed = (s * 131 + u * 17 + if lead { 5000 } else { 0 }) as u32;
            let top = *top + vec2(hash(seed + 1) - 0.5, hash(seed + 2) - 0.5) * 5.0 * k;
            // Drums of this player: middle of the head, and seat.
            let head_y = top.y + 15.0 * k + rad;
            let drums: Vec<(Pos2, usize)> = if s == 3 {
                [(-0.95, 0.0), (0.0, 7.0), (0.95, 0.0)].iter().enumerate().map(|(i, (x, y))| (pos2(top.x + x * 2.0 * rad, head_y + y * k), 3 * u + i)).collect()
            } else {
                vec![(pos2(top.x, head_y), if lead { LEAD } else { u })]
            };
            // Drawn with the drum under the hands and the person behind it.
            for (c, seat) in &drums {
                let seen = me.seen[s][*seat];
                drum(&pt, &Body { c: v.p(*c), rad: v.s(rad), deep: v.s(deep), foot }, s, hue, pg, glow(seen.energy), time - seen.at);
                if let Some(p) = press {
                    let x = p.distance(v.p(*c)) / v.s(rad).max(13.0);
                    let below = Rect::from_center_size(v.p(*c) + vec2(0.0, v.s(deep) * 0.6), vec2(v.s(rad) * 1.7, v.s(deep) + v.s(rad)));
                    if x <= 1.12 || below.contains(p) {
                        touched = Some((s, *seat, x.min(1.0)));
                    }
                }
            }
            let (target, seen) = drums.iter().map(|(c, seat)| (*c, me.seen[s][*seat])).max_by(|a, b| a.1.at.total_cmp(&b.1.at)).expect("a drum");
            let t = (time - seen.at).max(0.0);
            // The stroke has landed when we hear of it: only the way back is seen.
            let down = (-t / 0.075).exp();
            let body = pos2(top.x, top.y + 8.0 * k);
            let hand = |left: bool| -> (Pos2, Pos2) {
                let side = if left { -1.0 } else { 1.0 };
                let a = if seen.left == left { down } else { 0.0 };
                let lift = target + vec2(side * rad * 0.62, -rad * 0.42);
                let hit = target + vec2(side * rad * if s == 7 { 0.42 } else { 0.10 }, rad * 0.02);
                let tip = lift + (hit - lift) * a;
                if s == 7 {
                    return (tip, tip);
                }
                let grip = body + vec2(side * 15.0 * k, 11.0 * k) + (tip - body) * 0.10;
                (grip, tip)
            };
            let (l, r) = (hand(true), hand(false));
            person(&pt, v.p(body), v.s(k), 0.0, seed, hue, lead, [v.p(l.0), v.p(r.0)]);
            if s != 7 {
                for (grip, tip) in [l, r] {
                    let thin = matches!(s, 4 | 5);
                    pt.line_segment([v.p(grip), v.p(tip)], Stroke::new(v.s(k * if thin { 1.2 } else { 2.0 }).max(0.8), if thin { COTTON } else { WOOD }));
                    if s < 4 {
                        pt.circle_filled(v.p(tip), v.s(k * 4.4), COTTON);
                        pt.circle_stroke(v.p(tip), v.s(k * 4.4), Stroke::new(v.s(0.9 * k).max(0.5), alpha(BLACK, 0.45)));
                    }
                }
            }
        }
    }
    if let Some((s, seat, x)) = touched {
        sh.ask(key_for(s, seat, x), 0.82);
        me.chosen = s;
    }
    let pt = ui.painter();
    pt.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0_f32, alpha(BLACK, 0.35)), egui::StrokeKind::Inside);
}

/// Out in front, back to nobody: an open hand, or a fist.
fn leader(pt: &egui::Painter, v: View, area: Rect, pg: &Page, fist: f32, time: f32) {
    let k = 1.25;
    let p = pos2(area.left() + 17.0, area.center().y);
    let sway = 1.5 * (time * 0.9).sin();
    let hand = p + vec2(31.0, 25.0 + sway) * 1.0;
    let rest = p + vec2(16.0, -23.0);
    let skin = SKIN[2];
    // Looking up the street at everybody: a quarter turn.
    person(pt, v.p(p), v.s(k), -PI / 2.0, 77, pg.hue[2], true, [v.p(rest), v.p(hand)]);
    let c = v.p(hand);
    let open = 1.0 - fist.clamp(0.0, 1.0);
    for n in 0..5 {
        let a = if n == 4 { -1.25 } else { -0.42 + 0.28 * n as f32 };
        let d = vec2(a.cos(), a.sin());
        let len = if n == 4 { 7.0 } else { 9.5 } * open;
        pt.line_segment([c, c + d * v.s(5.0 + len)], Stroke::new(v.s(2.9), skin));
        pt.circle_filled(c + d * v.s(5.0 + len), v.s(1.45), skin);
    }
    pt.circle_filled(c, v.s(5.6 + 1.4 * fist), mix(skin, COTTON, 0.10));
}
