//! Sums that come up for every voice of every blow, written so that eight
//! can be done at once. Good to a few parts in a million: a player does not
//! know where he hits to a tenth of a millimetre.

use super::simd::{Lanes, mad};
use std::f32::consts::{FRAC_1_SQRT_2, LN_2, TAU};

/// Horner's rule, highest power first.
macro_rules! poly {
    ($fma:ident, $x:expr; $first:expr $(, $c:expr)*) => {{
        let x = $x;
        let y: f32 = $first;
        $(let y = mad::<$fma>(y, x, $c);)*
        y
    }};
}

/// Cosine, for arguments up to a hundred or two.
#[inline(always)]
pub fn cos<const FMA: bool>(x: f32) -> f32 {
    // Added and taken away, this leaves the nearest whole number.
    const WHOLE: f32 = 12_582_912.0;
    let t = x * (1.0 / TAU);
    let t = t - ((t + WHOLE) - WHOLE);
    let z = 0.25 - t.abs();
    z * poly!(FMA, z * z; -15.094_643, 42.058_69, -76.705_86, 81.605_25, -41.341_7, 6.283_185_5)
}

/// `2 J₁(x)/x`: what is left of a wave under a round patch (Abramowitz and
/// Stegun, 9.4.4 and 9.4.6). For `x ≥ 0`.
#[inline(always)]
pub fn jinc<const FMA: bool>(x: f32) -> f32 {
    let near = poly!(FMA, x * x * (1.0 / 9.0); 0.000_022_18, -0.000_635_22, 0.008_866_38, -0.079_085_78, 0.421_871_46, -1.124_999_7, 1.0);
    let y = x.max(3.0);
    let u = 3.0 / y;
    let size = poly!(FMA, u; -0.000_200_33, 0.001_136_53, -0.002_495_11, 0.000_171_05, 0.016_596_67, 0.000_001_56, 0.797_884_6);
    let turn = poly!(FMA, u; -0.000_291_66, 0.000_798_24, 0.000_743_48, -0.006_378_79, 0.000_056_5, 0.124_996_12, -2.356_194_5) + y;
    let far = 2.0 * size * cos::<FMA>(turn) / (y * y.sqrt());
    if x < 3.0 { near } else { far }
}

/// `x^p` for an ordinary positive `x`.
#[inline(always)]
pub fn power<L: Lanes>(x: f32, p: f32) -> f32 {
    if L::FMA { power_by::<true>(x, p) } else { power_by::<false>(x, p) }
}

#[inline(always)]
fn power_by<const FMA: bool>(x: f32, p: f32) -> f32 {
    // x = 2^e · m with m around 1; the logarithm of m as an odd series.
    let bits = x.to_bits();
    let e = (bits.wrapping_sub(FRAC_1_SQRT_2.to_bits()) as i32) >> 23;
    let m = f32::from_bits(bits.wrapping_sub((e << 23) as u32));
    let s = (m - 1.0) / (m + 1.0);
    let log = s * poly!(FMA, s * s; 0.222_222_22, 0.285_714_3, 0.4, 0.666_666_7, 2.0);
    let y = (p * (e as f32 + log * (1.0 / LN_2))).clamp(-120.0, 120.0);
    let whole = y.floor();
    let f = y - whole;
    let up = poly!(FMA, f; 0.000_216_906_2, 0.001_244_309_2, 0.009_678_47, 0.055_483_527, 0.240_229_8, LN_2, 1.0);
    up * f32::from_bits(((whole as i32 + 127) << 23) as u32)
}

#[cfg(test)]
mod tests {
    use super::super::bessel::j;
    use super::*;

    #[test]
    fn close_enough() {
        for i in 0..16_000 {
            let x = i as f32 * 0.011;
            assert!((f64::from(cos::<true>(x)) - f64::from(x).cos()).abs() < 3e-5, "cos {x}");
        }
        for i in 1..1500 {
            let x = i as f32 * 0.02;
            let want = 2.0 * j(1, f64::from(x)) / f64::from(x);
            assert!((f64::from(jinc::<true>(x)) - want).abs() < 1e-6, "jinc {x}: {} {want}", jinc::<true>(x));
        }
        for i in 0..400 {
            let x = 10f64.powf(-9.0 + 0.03 * f64::from(i));
            for p in [0.5f32, 0.6, 0.8] {
                let got = f64::from(power_by::<true>(x as f32, p)) / x.powf(f64::from(p));
                assert!((got - 1.0).abs() < 3e-6, "{x}^{p} is off by {:.1e}", got - 1.0);
            }
        }
    }
}
