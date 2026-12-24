//! Bessel functions of integer order, their zeros and the zeros of their
//! derivatives: the shapes a round head can take.

use std::sync::OnceLock;

/// `J_m(x)` for `m = 0..=mmax`, by downward recurrence (Miller), normalised
/// with `J0 + 2 J2 + 2 J4 + … = 1`.
pub fn j_all(mmax: usize, x: f64) -> Vec<f64> {
    let mut out = vec![0.0; mmax + 1];
    let ax = x.abs();
    if ax < 1e-12 {
        out[0] = 1.0;
        return out;
    }
    let top = mmax.max(ax as usize) + 20 + (40.0 * (mmax.max(ax as usize) as f64)).sqrt() as usize;
    let top = top + (top & 1);
    let (mut jp, mut j, mut sum) = (0.0f64, 1e-300f64, 0.0f64);
    for k in (0..top).rev() {
        // j holds J_{k+1}, jp holds J_{k+2}
        let jm = 2.0 * (k as f64 + 1.0) / ax * j - jp;
        jp = j;
        j = jm;
        if j.abs() > 1e200 {
            j *= 1e-200;
            jp *= 1e-200;
            sum *= 1e-200;
            for v in &mut out {
                *v *= 1e-200;
            }
        }
        if k <= mmax {
            out[k] = j;
        }
        if k % 2 == 0 {
            sum += if k == 0 { j } else { 2.0 * j };
        }
    }
    for (m, v) in out.iter_mut().enumerate() {
        *v /= sum;
        if x < 0.0 && m % 2 == 1 {
            *v = -*v;
        }
    }
    out
}

pub fn j(m: usize, x: f64) -> f64 {
    j_all(m, x)[m]
}

/// `J'_m(x)`.
pub fn jp(m: usize, x: f64) -> f64 {
    let v = j_all(m + 1, x);
    if m == 0 { -v[1] } else { 0.5 * (v[m - 1] - v[m + 1]) }
}

fn roots(f: impl Fn(f64) -> f64, from: f64, n: usize) -> Vec<f64> {
    let mut out = Vec::with_capacity(n);
    let step = 0.2;
    let (mut a, mut fa) = (from, f(from));
    while out.len() < n {
        let b = a + step;
        let fb = f(b);
        if fa * fb < 0.0 {
            let (mut lo, mut hi, flo) = (a, b, fa);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if f(mid) * flo > 0.0 { lo = mid } else { hi = mid }
            }
            out.push(0.5 * (lo + hi));
        }
        a = b;
        fa = fb;
    }
    out
}

/// Zeros asked for again and again are looked for once.
const KNOWN: usize = 12;
static ZEROS: [OnceLock<Vec<f64>>; 32] = [const { OnceLock::new() }; 32];

/// First `n` positive zeros of `J_m`: the frequencies of an ideal head.
pub fn zeros(m: usize, n: usize) -> Vec<f64> {
    let find = |n| roots(|x| j(m, x), (m as f64).max(0.5), n);
    match ZEROS.get(m) {
        Some(z) if n <= KNOWN => z.get_or_init(|| find(KNOWN))[..n].to_vec(),
        _ => find(n),
    }
}

/// First `n` positive zeros of `J'_m`: the air modes of a rigid cylinder
/// (for `m = 0` the plane wave, zero, is not included).
pub fn dzeros(m: usize, n: usize) -> Vec<f64> {
    roots(|x| jp(m, x), if m == 0 { 0.5 } else { m as f64 * 0.8 }, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bessel_matches_the_tables() {
        // Abramowitz & Stegun, tables 9.1 and 9.5.
        assert!((j(0, 1.0) - 0.765_197_686_6).abs() < 1e-9);
        assert!((j(1, 5.0) + 0.327_579_137_6).abs() < 1e-9);
        assert!((j(5, 10.0) + 0.234_061_528_2).abs() < 1e-9);
        assert!((j(12, 3.0) - 2.275_7e-7).abs() < 1e-10);
        for (m, want) in [(0, [2.404_826, 5.520_078, 8.653_728]), (1, [3.831_706, 7.015_587, 10.173_468]), (4, [7.588_342, 11.064_709, 14.372_537])] {
            for (z, w) in zeros(m, 3).iter().zip(want) {
                assert!((z - w).abs() < 1e-5, "j_{m}: {z} vs {w}");
            }
        }
        assert!((dzeros(1, 1)[0] - 1.841_184).abs() < 1e-5);
        assert!((dzeros(0, 1)[0] - 3.831_706).abs() < 1e-5);
    }
}
