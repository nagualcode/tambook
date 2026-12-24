//! The players. Each is a handful of strokes of a loaded brush, thin where
//! it lands and where it leaves: one for the head, one or two to stand on,
//! two for the arms, over a patch of colour that is the drum. No two stand
//! alike. (They began as cut-outs in a study by Jardim Sonoro, "Bahia,
//! paisagem rítmica", and have been losing detail since.)

use super::Page;
use crate::dsp::bloco::SECTIONS;
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2, vec2};
use std::sync::OnceLock;

/// Where a stroke of the pen ends up: the 160 × 188 sheet each figure is
/// drawn on, moved, turned and scaled onto the window.
#[derive(Clone, Copy)]
pub(super) struct Pen<'a> {
    pub pt: &'a Painter,
    /// x' = a x + c y + e, y' = b x + d y + f.
    m: [f32; 6],
    /// Window points to a unit of the sheet.
    k: f32,
}

type P2 = (f32, f32);

/// The rest of a path, a piece at a time.
#[derive(Clone, Copy)]
pub(super) enum To {
    Line(P2),
    Quad(P2, P2),
    Cubic(P2, P2, P2),
}
use To::{Cubic, Line, Quad};

/// One stroke: where the brush goes and how hard it is pressed on the way,
/// as half its width at places evenly spaced.
#[derive(Clone, Copy)]
struct Brush {
    from: P2,
    to: &'static [To],
    press: &'static [f32],
}

const fn b(from: P2, to: &'static [To], press: &'static [f32]) -> Brush {
    Brush { from, to, press }
}

impl<'a> Pen<'a> {
    pub fn new(pt: &'a Painter, origin: Pos2, k: f32) -> Self {
        Self { pt, m: [k, 0.0, 0.0, k, origin.x, origin.y], k }
    }

    pub fn at(&self, (x, y): P2) -> Pos2 {
        let m = &self.m;
        pos2(m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
    }

    fn then(&self, n: [f32; 6]) -> Self {
        let m = &self.m;
        Self { m: [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]], ..*self }
    }

    pub fn moved(&self, x: f32, y: f32) -> Self {
        self.then([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// Degrees, about a point.
    pub fn turned(&self, deg: f32, (x, y): P2) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        self.then([c, s, -s, c, x - c * x + s * y, y - s * x - c * y])
    }

    pub fn scaled(&self, kx: f32, ky: f32, (x, y): P2) -> Self {
        let mut p = self.then([kx, 0.0, 0.0, ky, x * (1.0 - kx), y * (1.0 - ky)]);
        p.k *= (kx * ky).abs().sqrt();
        p
    }

    /// A convex shape.
    pub fn fill(&self, points: &[P2], c: Color32) {
        self.pt.add(Shape::convex_polygon(points.iter().map(|p| self.at(*p)).collect(), c, Stroke::NONE));
    }

    pub fn disc(&self, c: P2, r: f32, col: Color32) {
        self.pt.circle_filled(self.at(c), r * self.k, col);
    }

    /// A stroke, worked out before, onto `to`; `weight` is how much of the
    /// brush touches. Softened over one pixel.
    fn ink(&self, ribs: &[Rib], weight: f32, c: Color32, to: &mut Mesh) {
        let soft = 0.5 / self.pt.ctx().pixels_per_point();
        let m = &self.m;
        to.vertices.reserve(4 * ribs.len());
        to.indices.reserve(18 * ribs.len());
        for (i, rib) in ribs.iter().enumerate() {
            let p = self.at(rib.at);
            let across = vec2(m[0] * rib.across.0 + m[2] * rib.across.1, m[1] * rib.across.0 + m[3] * rib.across.1).normalized();
            let r = weight * self.k * rib.half;
            // Thinner than a pixel is paler than ink.
            let ink = if r < soft { c.linear_multiply(r / soft) } else { c };
            let inner = (r - soft).max(0.0);
            let v = to.vertices.len() as u32;
            for (d, color) in [(-r - soft, Color32::TRANSPARENT), (-inner, ink), (inner, ink), (r + soft, Color32::TRANSPARENT)] {
                to.vertices.push(Vertex { pos: p + across * d, uv: WHITE_UV, color });
            }
            if i > 0 {
                for k in v..v + 3 {
                    to.indices.extend([k - 4, k - 3, k, k - 3, k + 1, k]);
                }
            }
        }
    }

    /// A line of even width, thin.
    fn hair(&self, points: &[P2], w: f32, c: Color32) {
        self.stroke(points, &[0.5 * w, 0.5 * w], c);
    }

    fn stroke(&self, points: &[P2], press: &[f32], c: Color32) {
        let mut mesh = Mesh::default();
        self.ink(&ribs(points, press), 1.0, c, &mut mesh);
        self.pt.add(Shape::mesh(mesh));
    }
}

/// A stroke cut across here: where, which way across, half its width.
struct Rib {
    at: P2,
    across: P2,
    half: f32,
}

/// The skin of a row of discs along `points`, `press` their radii at places
/// evenly spaced.
fn ribs(points: &[P2], press: &[f32]) -> Vec<Rib> {
    let mut run = vec![0.0f32];
    for w in points.windows(2) {
        run.push(run[run.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
    }
    let len = run[run.len() - 1].max(1e-3);
    // Pressed harder and lighter without a jerk (Catmull and Rom).
    let wide = |s: f32| {
        let u = (s / len).clamp(0.0, 1.0) * (press.len() - 1) as f32;
        let i = (u as usize).min(press.len() - 2);
        let t = u - i as f32;
        let (b, c) = (press[i], press[i + 1]);
        let a = if i > 0 { press[i - 1] } else { b };
        let d = press.get(i + 2).copied().unwrap_or(c);
        (b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))).max(0.3)
    };
    let place = |s: f32| {
        let j = run.partition_point(|r| *r < s).clamp(1, run.len() - 1) - 1;
        let t = (s - run[j]) / (run[j + 1] - run[j]).max(1e-6);
        // Past the ends, straight on.
        (points[j].0 + (points[j + 1].0 - points[j].0) * t, points[j].1 + (points[j + 1].1 - points[j].1) * t)
    };
    // Close together where the ends are round, further apart between.
    let (r0, r1) = (wide(0.0).min(0.4 * len), wide(len).min(0.4 * len));
    let ends = [0.0f32, 0.12, 0.34, 0.64, 1.0];
    let n = if points.len() < 4 { 2 } else { ((len / 2.8) as usize).clamp(8, 90) };
    let round = |d: f32, r: f32| if d < r { (1.0 - (1.0 - d / r).powi(2)).max(0.0).sqrt() } else { 1.0 };
    ends.iter()
        .map(|e| e * r0)
        .chain((1..n).map(|i| r0 + (len - r0 - r1) * i as f32 / n as f32))
        .chain(ends.iter().rev().map(|e| len - e * r1))
        .map(|s| {
            // Which way it goes, seen from as far as it is wide: a brush
            // does not turn on the spot.
            let h = wide(s).max(2.0);
            let (a, b) = (place(s - h), place(s + h));
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let l = x.hypot(y).max(1e-6);
            Rib { at: place(s), across: (-y / l, x / l), half: wide(s) * round(s, r0) * round(len - s, r1) }
        })
        .collect()
}

fn flat(from: P2, to: &[To]) -> Vec<P2> {
    let mut v = vec![from];
    for t in to {
        let a = *v.last().unwrap();
        match *t {
            Line(b) => v.push(b),
            Quad(c, b) => v.extend((1..=18).map(|i| {
                let t = i as f32 / 18.0;
                let u = 1.0 - t;
                (u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1)
            })),
            Cubic(c, d, b) => v.extend((1..=24).map(|i| {
                let t = i as f32 / 24.0;
                let u = 1.0 - t;
                let (p, q, r, s) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                (p * a.0 + q * c.0 + r * d.0 + s * b.0, p * a.1 + q * c.1 + r * d.1 + s * b.1)
            })),
        }
    }
    v
}

/// A round patch, or an egg: `squeeze` narrows its lower end. Turned by
/// `tilt` degrees.
fn egg((x, y): P2, rx: f32, ry: f32, tilt: f32, squeeze: f32) -> Vec<P2> {
    let (s, c) = tilt.to_radians().sin_cos();
    (0..36)
        .map(|i| {
            let a = i as f32 / 36.0 * std::f32::consts::TAU;
            let (u, v) = (rx * a.cos() * (1.0 - squeeze * a.sin()), ry * a.sin());
            (x + u * c - v * s, y + u * s + v * c)
        })
        .collect()
}

/// The part of a convex shape to the left of the line from `a` to `b`.
fn cut(shape: &[P2], a: P2, b: P2) -> Vec<P2> {
    let side = |p: P2| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let mut out = Vec::with_capacity(shape.len() + 2);
    for i in 0..shape.len() {
        let (p, q) = (shape[i], shape[(i + 1) % shape.len()]);
        let (s, t) = (side(p), side(q));
        if s >= 0.0 {
            out.push(p);
        }
        if s * t < 0.0 {
            let u = s / (s - t);
            out.push((p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u));
        }
    }
    out
}

/// How somebody is moving.
#[derive(Clone, Copy, Default)]
pub(super) struct Pose {
    /// Side to side with the beat, degrees or so.
    pub sway: f32,
    /// Down with the beat.
    pub bob: f32,
    /// Of the last blow, 0 … 1.4.
    pub energy: f32,
    /// Which hand it was: 1 or −1.
    pub hand: f32,
    /// The irons: bells rather than triangle.
    pub bells: bool,
}

/// What is at the end of an arm.
#[derive(Clone, Copy)]
enum Holds {
    /// A mallet: a dot of this radius.
    Mallet(f32),
    /// A stick, a hair's breadth, this long.
    Stick(f32),
    /// Nothing: an open hand.
    Hand,
}

struct Body {
    head: Brush,
    /// What he stands on.
    frame: &'static [Brush],
    arms: [Brush; 2],
    /// Where the arms turn.
    neck: P2,
    holds: Holds,
}

/// In the order of the sections.
const BODIES: [Body; SECTIONS] = [
    // Fundo II: a post.
    Body {
        head: b((87.0, 17.0), &[Cubic((72.0, 26.0), (72.0, 38.0), (84.0, 49.0))], &[1.0, 6.4, 7.8, 5.6, 1.0]),
        frame: &[
            b((80.0, 58.0), &[Quad((76.0, 92.0), (80.0, 126.0))], &[2.4, 7.0, 7.8, 6.0, 3.6]),
            b((79.0, 118.0), &[Quad((70.0, 148.0), (48.0, 173.0))], &[3.6, 5.0, 3.6, 0.8]),
            b((81.0, 118.0), &[Quad((94.0, 146.0), (113.0, 171.0))], &[3.6, 5.0, 3.6, 0.8]),
        ],
        arms: [b((80.0, 74.0), &[Quad((52.0, 66.0), (24.0, 86.0))], &[4.6, 3.8, 2.4, 1.0]), b((80.0, 74.0), &[Quad((110.0, 64.0), (138.0, 80.0))], &[4.6, 3.8, 2.4, 1.0])],
        neck: (80.0, 74.0),
        holds: Holds::Mallet(6.4),
    },
    // Fundo I: an arch, and a smaller one over it.
    Body {
        head: b((61.0, 47.0), &[Cubic((63.0, 20.0), (97.0, 18.0), (101.0, 44.0))], &[0.9, 4.2, 7.0, 4.6, 0.9]),
        frame: &[b((44.0, 174.0), &[Cubic((54.0, 116.0), (58.0, 62.0), (80.0, 62.0)), Cubic((102.0, 62.0), (106.0, 116.0), (117.0, 173.0))], &[0.8, 3.6, 5.6, 7.6, 5.6, 3.6, 0.8])],
        arms: [b((78.0, 68.0), &[Cubic((54.0, 60.0), (38.0, 72.0), (25.0, 100.0))], &[4.4, 3.6, 2.4, 1.0]), b((82.0, 68.0), &[Cubic((106.0, 58.0), (124.0, 70.0), (136.0, 96.0))], &[4.4, 3.6, 2.4, 1.0])],
        neck: (80.0, 70.0),
        holds: Holds::Mallet(5.8),
    },
    // Dobra: two strokes that cross.
    Body {
        head: b((66.0, 50.0), &[Quad((72.0, 28.0), (98.0, 19.0))], &[1.0, 5.6, 7.2, 3.8, 0.8]),
        frame: &[b((56.0, 62.0), &[Cubic((72.0, 96.0), (94.0, 122.0), (117.0, 173.0))], &[1.2, 5.6, 7.4, 4.6, 0.8]), b((106.0, 61.0), &[Cubic((94.0, 98.0), (66.0, 126.0), (43.0, 173.0))], &[1.0, 3.6, 5.0, 3.8, 0.8])],
        arms: [b((66.0, 78.0), &[Quad((42.0, 66.0), (21.0, 78.0))], &[3.8, 3.4, 2.2, 0.9]), b((98.0, 78.0), &[Quad((124.0, 80.0), (139.0, 104.0))], &[3.8, 3.4, 2.2, 0.9])],
        neck: (80.0, 78.0),
        holds: Holds::Mallet(5.0),
    },
    // Virado: a bow round three drums.
    Body {
        head: b((97.0, 18.0), &[Cubic((76.0, 19.0), (70.0, 38.0), (86.0, 48.0))], &[0.9, 5.2, 7.2, 4.2, 0.8]),
        frame: &[b((99.0, 60.0), &[Cubic((62.0, 70.0), (58.0, 112.0), (86.0, 126.0)), Quad((106.0, 138.0), (118.0, 172.0))], &[1.2, 4.8, 7.4, 6.0, 4.4, 0.8]), b((78.0, 120.0), &[Quad((64.0, 146.0), (44.0, 173.0))], &[3.4, 4.0, 0.8])],
        arms: [b((82.0, 72.0), &[Quad((54.0, 58.0), (35.0, 86.0))], &[4.0, 3.4, 2.2, 0.9]), b((84.0, 71.0), &[Quad((116.0, 56.0), (131.0, 84.0))], &[4.0, 3.4, 2.2, 0.9])],
        neck: (83.0, 72.0),
        holds: Holds::Mallet(4.4),
    },
    // Repique: lightning.
    Body {
        head: b((76.0, 48.0), &[Quad((86.0, 30.0), (108.0, 18.0))], &[1.0, 6.2, 6.8, 3.6, 0.8]),
        frame: &[b((97.0, 54.0), &[Cubic((74.0, 80.0), (56.0, 96.0), (84.0, 104.0)), Cubic((104.0, 112.0), (82.0, 140.0), (50.0, 173.0))], &[1.0, 5.6, 6.6, 6.8, 5.0, 0.8]), b((90.0, 112.0), &[Quad((108.0, 136.0), (123.0, 168.0))], &[3.0, 4.2, 0.8])],
        arms: [b((80.0, 76.0), &[Quad((52.0, 88.0), (24.0, 88.0))], &[4.0, 3.4, 2.2, 0.9]), b((82.0, 74.0), &[Quad((108.0, 68.0), (132.0, 48.0))], &[4.0, 3.4, 2.2, 0.9])],
        neck: (82.0, 75.0),
        holds: Holds::Stick(20.0),
    },
    // Bacurinha: a leaning one, arms in the air.
    Body {
        head: b((112.0, 17.0), &[Cubic((90.0, 18.0), (86.0, 40.0), (104.0, 47.0))], &[0.8, 4.6, 6.6, 4.0, 0.8]),
        frame: &[b((106.0, 57.0), &[Cubic((92.0, 88.0), (78.0, 122.0), (43.0, 173.0))], &[1.0, 4.8, 6.6, 4.4, 0.8]), b((82.0, 112.0), &[Quad((100.0, 136.0), (118.0, 172.0))], &[3.0, 4.0, 0.8])],
        arms: [b((98.0, 74.0), &[Quad((68.0, 70.0), (36.0, 92.0))], &[3.6, 3.2, 2.0, 0.9]), b((99.0, 72.0), &[Quad((120.0, 62.0), (131.0, 38.0))], &[3.6, 3.2, 2.0, 0.9])],
        neck: (98.0, 73.0),
        holds: Holds::Stick(18.0),
    },
    // Caixa: a ladder with one rung.
    Body {
        head: b((68.0, 19.0), &[Quad((86.0, 28.0), (89.0, 49.0))], &[0.9, 5.4, 6.8, 4.8, 0.9]),
        frame: &[b((80.0, 57.0), &[Line((80.0, 128.0))], &[1.6, 5.8, 6.6, 5.0, 3.0]), b((79.0, 120.0), &[Quad((72.0, 148.0), (53.0, 173.0))], &[3.0, 4.0, 0.8]), b((81.0, 120.0), &[Quad((88.0, 148.0), (108.0, 172.0))], &[3.0, 4.0, 0.8])],
        arms: [b((80.0, 71.0), &[Cubic((52.0, 64.0), (30.0, 62.0), (28.0, 90.0))], &[4.0, 3.4, 2.4, 0.9]), b((80.0, 71.0), &[Cubic((108.0, 62.0), (131.0, 62.0), (133.0, 88.0))], &[4.0, 3.4, 2.4, 0.9])],
        neck: (80.0, 71.0),
        holds: Holds::Stick(19.0),
    },
    // Timbau: a wave.
    Body {
        head: b((70.0, 14.0), &[Cubic((100.0, 20.0), (62.0, 40.0), (89.0, 49.0))], &[0.8, 5.2, 7.0, 5.6, 0.8]),
        frame: &[
            b((82.0, 55.0), &[Cubic((60.0, 82.0), (100.0, 98.0), (80.0, 126.0))], &[1.6, 6.4, 7.2, 6.4, 3.0]),
            b((78.0, 118.0), &[Cubic((62.0, 136.0), (62.0, 160.0), (36.0, 173.0))], &[3.4, 5.0, 4.0, 0.8]),
            b((82.0, 118.0), &[Cubic((100.0, 136.0), (98.0, 160.0), (125.0, 172.0))], &[3.4, 5.0, 4.0, 0.8]),
        ],
        arms: [b((80.0, 73.0), &[Cubic((52.0, 52.0), (44.0, 86.0), (24.0, 96.0))], &[4.4, 3.8, 3.0, 1.2]), b((80.0, 73.0), &[Cubic((110.0, 50.0), (116.0, 84.0), (137.0, 94.0))], &[4.4, 3.8, 3.0, 1.2])],
        neck: (80.0, 73.0),
        holds: Holds::Hand,
    },
    // Agogô: hardly there.
    Body {
        head: b((69.0, 23.0), &[Cubic((94.0, 18.0), (98.0, 44.0), (74.0, 48.0))], &[0.7, 3.8, 5.6, 3.8, 0.7]),
        frame: &[b((82.0, 57.0), &[Quad((78.0, 112.0), (56.0, 173.0))], &[1.0, 4.0, 5.2, 3.6, 0.7]), b((79.0, 104.0), &[Quad((94.0, 136.0), (107.0, 172.0))], &[2.4, 3.4, 0.7])],
        arms: [b((81.0, 73.0), &[Quad((58.0, 84.0), (40.0, 104.0))], &[3.2, 2.8, 2.0, 0.9]), b((81.0, 72.0), &[Quad((108.0, 74.0), (130.0, 56.0))], &[3.2, 2.8, 2.0, 0.9])],
        neck: (81.0, 73.0),
        holds: Holds::Stick(13.0),
    },
    // Bloco: corners.
    Body {
        head: b((95.0, 21.0), &[Quad((80.0, 28.0), (76.0, 48.0))], &[0.8, 5.0, 6.0, 4.2, 0.7]),
        frame: &[b((80.0, 57.0), &[Quad((88.0, 92.0), (76.0, 124.0))], &[1.2, 5.0, 6.0, 4.6, 2.6]), b((77.0, 116.0), &[Quad((72.0, 148.0), (50.0, 173.0))], &[2.8, 3.8, 0.7]), b((79.0, 116.0), &[Quad((92.0, 144.0), (110.0, 172.0))], &[2.8, 3.8, 0.7])],
        arms: [b((82.0, 74.0), &[Quad((56.0, 74.0), (40.0, 98.0))], &[3.6, 3.0, 2.0, 0.9]), b((82.0, 73.0), &[Quad((108.0, 62.0), (128.0, 72.0))], &[3.6, 3.0, 2.0, 0.9])],
        neck: (82.0, 74.0),
        holds: Holds::Stick(16.0),
    },
];

/// Every stroke of every body, worked out once: the head, the arms, then
/// what he stands on.
fn strokes(s: usize) -> &'static [Vec<Rib>] {
    static ALL: OnceLock<Vec<Vec<Vec<Rib>>>> = OnceLock::new();
    &ALL.get_or_init(|| BODIES.iter().map(|b| [&b.head].into_iter().chain(&b.arms).chain(b.frame).map(|s| ribs(&flat(s.from, s.to), s.press)).collect()).collect())[s]
}

/// The drum: a patch of colour that changes where something crosses it.
fn instrument(p: &Pen, s: usize, bells: bool, one: Color32, two: Color32, ink: Color32) {
    // A shape in two colours either side of a line.
    let split = |shape: &[P2], a: P2, b: P2| {
        p.fill(shape, one);
        p.fill(&cut(shape, a, b), two);
    };
    match s {
        0 => split(&egg((80.0, 118.0), 29.0, 27.0, 0.0, 0.0), (92.0, 80.0), (74.0, 160.0)),
        1 => split(&egg((80.0, 124.0), 25.0, 23.0, 0.0, 0.0), (40.0, 118.0), (120.0, 132.0)),
        2 => split(&egg((80.0, 112.0), 23.5, 19.0, -14.0, 0.0), (58.0, 86.0), (100.0, 142.0)),
        3 => {
            p.hair(&flat((33.0, 113.0), &[Quad((80.0, 128.0), (128.0, 112.0))]), 2.2, ink);
            p.fill(&egg((51.0, 108.0), 12.0, 11.0, 0.0, 0.0), one);
            p.fill(&egg((110.0, 107.0), 12.0, 11.0, 0.0, 0.0), one);
            split(&egg((81.0, 109.0), 15.0, 14.0, 0.0, 0.0), (90.0, 80.0), (72.0, 140.0));
        }
        4 => split(&egg((78.0, 110.0), 25.0, 13.5, -16.0, 0.0), (92.0, 84.0), (70.0, 140.0)),
        5 => split(&egg((76.0, 100.0), 16.0, 14.0, 24.0, 0.0), (52.0, 92.0), (100.0, 112.0)),
        6 => {
            split(&egg((80.0, 108.0), 28.0, 11.0, -4.0, 0.0), (96.0, 80.0), (74.0, 140.0));
            // The wires.
            for x in [66.0, 73.0, 87.0, 94.0] {
                p.hair(&[(x, 121.0), (x - 1.0, 129.0)], 1.6, ink);
            }
        }
        7 => split(&egg((80.0, 122.0), 17.0, 37.0, 0.0, 0.42), (40.0, 116.0), (120.0, 104.0)),
        8 if bells => {
            p.hair(&flat((52.0, 116.0), &[Quad((44.0, 96.0), (40.0, 104.0))]), 2.0, ink);
            p.fill(&egg((40.0, 119.0), 8.0, 13.0, 14.0, -0.42), one);
            p.fill(&egg((57.0, 122.0), 6.4, 10.0, -16.0, -0.42), two);
        }
        8 => {
            // Three lines that nearly meet.
            p.hair(&[(40.0, 100.0), (24.0, 130.0)], 3.0, one);
            p.hair(&[(26.0, 134.0), (57.0, 133.0)], 3.0, one);
            p.hair(&[(58.0, 128.0), (44.0, 101.0)], 3.0, two);
        }
        _ => {
            let block = [(57.0, 101.0), (101.0, 95.0), (105.0, 113.0), (60.0, 120.0)];
            split(&block, (70.0, 80.0), (78.0, 140.0));
            p.hair(&[(66.0, 110.5), (98.0, 105.5)], 2.2, ink);
        }
    }
}

/// Three hairs that cross: what a blow leaves in the air.
fn star(p: &Pen, c: P2, r: f32, turn: f32, col: Color32) {
    for i in 0..3 {
        let (s, k) = (turn + i as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
        // One arm longer than the others.
        let r = if i == 0 { 1.25 * r } else { r };
        p.stroke(&[(c.0 - r * k, c.1 - r * s), c, (c.0 + r * k, c.1 + r * s)], &[0.5, 1.5, 0.5], col);
    }
}

/// The strokes alone, all of one colour and lighter of hand: the others of
/// the section, and whoever has left.
pub(super) fn shadow_of(p: &Pen, s: usize, weight: f32, c: Color32) {
    let mut mesh = Mesh::default();
    for s in strokes(s) {
        p.ink(s, weight, c, &mut mesh);
    }
    p.pt.add(Shape::mesh(mesh));
}

/// Section `s` at the drum. `out`: gone for a beer, only the strokes of him
/// left.
pub(super) fn player(p: &Pen, s: usize, pose: Pose, pg: &Page, out: bool) {
    if out {
        shadow_of(p, s, 0.9, pg.shade);
        return;
    }
    let b = &BODIES[s];
    let strokes = strokes(s);
    let (one, two) = pg.coat[s];
    let ink = pg.limb;
    let e = pose.energy;
    // The ground.
    p.scaled(1.0 + 0.18 * e, 1.0, (80.0, 176.0)).stroke(&[(40.0, 177.0), (80.0, 175.0), (120.0, 177.0)], &[0.6, 2.6, 0.6], pg.shade);
    let body = p.moved(pose.sway * 0.75, pose.bob).turned(pose.sway * 1.15, (80.0, 124.0));
    // The drum behind the strokes, so that they cross it.
    let beat = 1.0 + 0.10 * e;
    instrument(&body.scaled(beat, beat, (80.0, 112.0)), s, pose.bells, one, two, ink);
    let mut mesh = Mesh::default();
    for (i, f) in strokes[3..].iter().enumerate() {
        // The spine sways, the feet stay.
        if i == 0 { &body } else { p }.ink(f, 1.0, ink, &mut mesh);
    }
    let far = if s < 2 { 26.0 } else { 22.0 };
    let turn = if pose.hand > 0.0 { [e * far, e * 8.0] } else { [-e * 8.0, -e * far] };
    let arms = [body.turned(turn[0], b.neck), body.turned(turn[1], b.neck)];
    for (arm, s) in arms.iter().zip(&strokes[1..3]) {
        arm.ink(s, 1.0, ink, &mut mesh);
    }
    body.moved(0.0, e * 4.2).turned(pose.sway * 1.3 + e * 14.0 * pose.hand, (80.0, 46.0)).ink(&strokes[0], 1.0, ink, &mut mesh);
    p.pt.add(Shape::mesh(mesh));
    for (arm, s) in arms.iter().zip(&strokes[1..3]) {
        let hand = &s[s.len() - 1];
        let on = |d: f32| (hand.at.0 + hand.across.1 * d, hand.at.1 - hand.across.0 * d);
        match b.holds {
            Holds::Mallet(r) => arm.disc(on(0.8 * r), r, two),
            Holds::Stick(l) => arm.hair(&[on(-0.35 * l), on(0.65 * l)], 1.9, two),
            Holds::Hand => {}
        }
    }
    if e > 0.10 {
        let w = ((e - 0.10) * 1.2).min(1.0);
        star(&body, if pose.hand > 0.0 { (34.0, 40.0) } else { (128.0, 34.0) }, 11.0 * w, 0.35 + 0.5 * e, one);
    }
}

/// A patch and the stroke that crosses it, for the name of the thing.
pub(super) fn emblem(pt: &Painter, c: Pos2, r: f32, ink: Color32, one: Color32, two: Color32) {
    let p = Pen::new(pt, c - vec2(80.0, 80.0) * (r / 26.0), r / 26.0);
    let round = egg((80.0, 80.0), 24.0, 24.0, 0.0, 0.0);
    p.fill(&round, one);
    p.fill(&cut(&round, (92.0, 50.0), (68.0, 110.0)), two);
    p.stroke(&flat((97.0, 46.0), &[Quad((80.0, 76.0), (64.0, 116.0))]), &[1.4, 5.6, 6.6, 1.6], ink);
}
