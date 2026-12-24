//! The paper flower behind everybody. It has sixteen petals because a bar
//! has sixteen sixteenths: when the group plays, the petals of the clave are
//! lighter and one of them is now.

use super::Page;
use crate::dsp::roda::STEPS;
use egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};
use std::f32::consts::TAU;

/// A leaf from `from` to `to` (radii), `wide` at its middle.
fn leaf(pt: &Painter, c: Pos2, angle: f32, from: f32, to: f32, wide: f32, col: Color32) {
    const N: usize = 9;
    let (s, k) = angle.sin_cos();
    let mut v = Vec::with_capacity(2 * N);
    let mut put = |t: f32, side: f32| {
        // A little fuller towards the tip.
        let along = from + (to - from) * t;
        let w = side * wide * (4.0 * t * (1.0 - t)) * (0.80 + 0.40 * t);
        v.push(c + vec2(along * k - w * s, along * s + w * k));
    };
    for i in 0..=N {
        put(i as f32 / N as f32, 1.0);
    }
    for i in (1..N).rev() {
        put(i as f32 / N as f32, -1.0);
    }
    pt.add(Shape::convex_polygon(v, col, Stroke::NONE));
}

/// A moon with its back to the middle.
fn moon(pt: &Painter, c: Pos2, angle: f32, at: f32, r: f32, col: Color32, behind: Color32) {
    let d = vec2(angle.cos(), angle.sin());
    pt.circle_filled(c + d * at, r, col);
    pt.circle_filled(c + d * (at + 0.52 * r), 0.86 * r, behind);
}

pub(super) struct Wheel<'a> {
    pub clave: Option<&'a [u8; STEPS]>,
    pub now: Option<usize>,
    /// 0 … 1, from whatever is lowest.
    pub pulse: f32,
}

/// Straight up is the first sixteenth.
fn angle(i: usize, of: usize) -> f32 {
    (i as f32 / of as f32 - 0.25) * TAU
}

pub(super) fn wheel(pt: &Painter, c: Pos2, r: f32, w: &Wheel, pg: &Page) {
    let r = r * (1.0 + 0.022 * w.pulse);
    for i in 0..STEPS {
        let beat = i % 4 == 0;
        let on = w.clave.is_some_and(|v| v[i] != b'.');
        let now = w.now == Some(i);
        let col = if now {
            pg.accent
        } else if on {
            pg.lit
        } else {
            pg.motif
        };
        let grow = if now { 1.05 } else { 1.0 };
        let (from, to, wide) = if beat { (0.50, 1.0, 0.088) } else { (0.565, 0.885, 0.058) };
        leaf(pt, c, angle(i, STEPS), from * r, to * r * grow, wide * r * grow, col);
        if i % 2 == 1 {
            pt.circle_filled(c + vec2(angle(i, STEPS).cos(), angle(i, STEPS).sin()) * (0.965 * r), 0.017 * r, col);
        }
    }
    for i in 0..8 {
        moon(pt, c, angle(2 * i + 1, 16), 0.415 * r, 0.078 * r, pg.motif, pg.stage);
    }
    for i in 0..4 {
        leaf(pt, c, angle(i, 4), 0.10 * r, 0.40 * r, 0.062 * r, pg.motif);
        leaf(pt, c, angle(2 * i + 1, 8), 0.07 * r, 0.30 * r, 0.070 * r, pg.motif);
    }
    pt.circle_filled(c, 0.052 * r, pg.motif);
}

/// A smaller one, for the edges.
pub(super) fn flower(pt: &Painter, c: Pos2, r: f32, pg: &Page) {
    for i in 0..8 {
        leaf(pt, c, angle(i, 8), 0.24 * r, r, 0.135 * r, pg.motif);
        leaf(pt, c, angle(2 * i + 1, 16), 0.52 * r, 0.93 * r, 0.050 * r, pg.motif);
    }
    pt.circle_filled(c, 0.17 * r, pg.motif);
    pt.circle_filled(c, 0.075 * r, pg.stage);
}
