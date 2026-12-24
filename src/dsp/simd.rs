//! Eight numbers at a time, on whatever machine this finds itself on.
//!
//! On x86-64 the published binaries must run on anything, so the hot
//! functions exist twice: with what every such processor has, and with AVX2
//! and FMA, chosen when the engine is built. On Apple Silicon there is one
//! kind and it has everything.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Simd {
    Baseline,
    #[cfg(target_arch = "x86_64")]
    Avx2,
}

impl Simd {
    pub fn detect() -> Self {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            return Self::Avx2;
        }
        Self::Baseline
    }
}

/// `a * b + c`, fused where the target has it.
#[inline(always)]
pub fn mad<const FMA: bool>(a: f32, b: f32, c: f32) -> f32 {
    if FMA || cfg!(target_arch = "aarch64") { a.mul_add(b, c) } else { a * b + c }
}

/// Numbers in a register, or in two.
pub const LANES: usize = 8;

/// Eight numbers. The compiler puts plain loops over eight in registers
/// when it feels like it; the innermost ones are not left to its mood. Not
/// to be used inside a closure: those are compiled apart, without AVX2, and
/// every one of these turns into a call.
pub trait Lanes: Copy {
    /// Whether [`mad`] should be fused.
    const FMA: bool;
    fn all(x: f32) -> Self;
    fn of(x: &[f32; LANES]) -> Self;
    fn put(self, to: &mut [f32; LANES]);
    fn plus(self, o: Self) -> Self;
    fn minus(self, o: Self) -> Self;
    fn times(self, o: Self) -> Self;
    /// `self · a + b`
    fn mad(self, a: Self, b: Self) -> Self;
    /// `b − self · a`
    fn nmad(self, a: Self, b: Self) -> Self;
    /// What is above zero.
    fn above(self) -> Self;
    /// All eight together.
    fn sum(self) -> f32;
    /// All eight of each of eight, together.
    fn sums(of: [Self; LANES]) -> Self;

    #[inline(always)]
    fn none() -> Self {
        Self::all(0.0)
    }
    /// The `g`th eight of `x`.
    #[inline(always)]
    fn at<const N: usize>(x: &[f32; N], g: usize) -> Self {
        Self::of(x[g * LANES..(g + 1) * LANES].try_into().expect("eight"))
    }
    #[inline(always)]
    fn put_at<const N: usize>(self, x: &mut [f32; N], g: usize) {
        self.put((&mut x[g * LANES..(g + 1) * LANES]).try_into().expect("eight"));
    }
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::{LANES, Lanes};
    use std::arch::x86_64::*;

    /// One register of eight. Only made inside functions compiled for AVX2
    /// and FMA, which run where [`super::Simd::detect`] has found both.
    #[derive(Clone, Copy)]
    pub struct Avx(__m256);

    // SAFETY (all of them): see above; loads and stores are of whole arrays
    // and ask for no alignment.
    impl Lanes for Avx {
        const FMA: bool = true;
        #[inline(always)]
        fn all(x: f32) -> Self {
            unsafe { Self(_mm256_set1_ps(x)) }
        }
        #[inline(always)]
        fn of(x: &[f32; LANES]) -> Self {
            unsafe { Self(_mm256_loadu_ps(x.as_ptr())) }
        }
        #[inline(always)]
        fn put(self, to: &mut [f32; LANES]) {
            unsafe { _mm256_storeu_ps(to.as_mut_ptr(), self.0) }
        }
        #[inline(always)]
        fn plus(self, o: Self) -> Self {
            unsafe { Self(_mm256_add_ps(self.0, o.0)) }
        }
        #[inline(always)]
        fn minus(self, o: Self) -> Self {
            unsafe { Self(_mm256_sub_ps(self.0, o.0)) }
        }
        #[inline(always)]
        fn times(self, o: Self) -> Self {
            unsafe { Self(_mm256_mul_ps(self.0, o.0)) }
        }
        #[inline(always)]
        fn mad(self, a: Self, b: Self) -> Self {
            unsafe { Self(_mm256_fmadd_ps(self.0, a.0, b.0)) }
        }
        #[inline(always)]
        fn nmad(self, a: Self, b: Self) -> Self {
            unsafe { Self(_mm256_fnmadd_ps(self.0, a.0, b.0)) }
        }
        #[inline(always)]
        fn above(self) -> Self {
            unsafe { Self(_mm256_max_ps(self.0, _mm256_setzero_ps())) }
        }
        #[inline(always)]
        fn sum(self) -> f32 {
            unsafe {
                let x = _mm_add_ps(_mm256_castps256_ps128(self.0), _mm256_extractf128_ps::<1>(self.0));
                let x = _mm_add_ps(x, _mm_movehl_ps(x, x));
                _mm_cvtss_f32(_mm_add_ss(x, _mm_movehdup_ps(x)))
            }
        }
        #[inline(always)]
        fn sums(of: [Self; LANES]) -> Self {
            unsafe {
                let [Self(a), Self(b), Self(c), Self(d), Self(e), Self(f), Self(g), Self(h)] = of;
                let (a, c, e, g) = (_mm256_hadd_ps(a, b), _mm256_hadd_ps(c, d), _mm256_hadd_ps(e, f), _mm256_hadd_ps(g, h));
                let (a, e) = (_mm256_hadd_ps(a, c), _mm256_hadd_ps(e, g));
                Self(_mm256_add_ps(_mm256_permute2f128_ps::<0x20>(a, e), _mm256_permute2f128_ps::<0x31>(a, e)))
            }
        }
    }

    /// Two registers of four, on any x86-64.
    #[derive(Clone, Copy)]
    pub struct Sse(__m128, __m128);

    // SAFETY (all of them): SSE2 is part of the architecture; loads and
    // stores as above.
    impl Lanes for Sse {
        const FMA: bool = false;
        #[inline(always)]
        fn all(x: f32) -> Self {
            unsafe { Self(_mm_set1_ps(x), _mm_set1_ps(x)) }
        }
        #[inline(always)]
        fn of(x: &[f32; LANES]) -> Self {
            unsafe { Self(_mm_loadu_ps(x.as_ptr()), _mm_loadu_ps(x.as_ptr().add(4))) }
        }
        #[inline(always)]
        fn put(self, to: &mut [f32; LANES]) {
            unsafe {
                _mm_storeu_ps(to.as_mut_ptr(), self.0);
                _mm_storeu_ps(to.as_mut_ptr().add(4), self.1);
            }
        }
        #[inline(always)]
        fn plus(self, o: Self) -> Self {
            unsafe { Self(_mm_add_ps(self.0, o.0), _mm_add_ps(self.1, o.1)) }
        }
        #[inline(always)]
        fn minus(self, o: Self) -> Self {
            unsafe { Self(_mm_sub_ps(self.0, o.0), _mm_sub_ps(self.1, o.1)) }
        }
        #[inline(always)]
        fn times(self, o: Self) -> Self {
            unsafe { Self(_mm_mul_ps(self.0, o.0), _mm_mul_ps(self.1, o.1)) }
        }
        #[inline(always)]
        fn mad(self, a: Self, b: Self) -> Self {
            self.times(a).plus(b)
        }
        #[inline(always)]
        fn nmad(self, a: Self, b: Self) -> Self {
            b.minus(self.times(a))
        }
        #[inline(always)]
        fn above(self) -> Self {
            unsafe { Self(_mm_max_ps(self.0, _mm_setzero_ps()), _mm_max_ps(self.1, _mm_setzero_ps())) }
        }
        #[inline(always)]
        fn sum(self) -> f32 {
            unsafe {
                let x = _mm_add_ps(self.0, self.1);
                let x = _mm_add_ps(x, _mm_movehl_ps(x, x));
                _mm_cvtss_f32(_mm_add_ss(x, _mm_shuffle_ps::<1>(x, x)))
            }
        }
        #[inline(always)]
        fn sums(of: [Self; LANES]) -> Self {
            unsafe {
                let four = |x: [Self; 4]| {
                    let [mut a, mut b, mut c, mut d] = x.map(|x| _mm_add_ps(x.0, x.1));
                    _MM_TRANSPOSE4_PS(&mut a, &mut b, &mut c, &mut d);
                    _mm_add_ps(_mm_add_ps(a, b), _mm_add_ps(c, d))
                };
                let [a, b, c, d, e, f, g, h] = of;
                Self(four([a, b, c, d]), four([e, f, g, h]))
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use super::{LANES, Lanes};
    use std::arch::aarch64::*;

    /// Two registers of four, on any 64-bit ARM.
    #[derive(Clone, Copy)]
    pub struct Neon(float32x4_t, float32x4_t);

    // SAFETY (all of them): NEON is part of the architecture; loads and
    // stores are of whole arrays and ask for no alignment.
    impl Lanes for Neon {
        const FMA: bool = true;
        #[inline(always)]
        fn all(x: f32) -> Self {
            unsafe { Self(vdupq_n_f32(x), vdupq_n_f32(x)) }
        }
        #[inline(always)]
        fn of(x: &[f32; LANES]) -> Self {
            unsafe { Self(vld1q_f32(x.as_ptr()), vld1q_f32(x.as_ptr().add(4))) }
        }
        #[inline(always)]
        fn put(self, to: &mut [f32; LANES]) {
            unsafe {
                vst1q_f32(to.as_mut_ptr(), self.0);
                vst1q_f32(to.as_mut_ptr().add(4), self.1);
            }
        }
        #[inline(always)]
        fn plus(self, o: Self) -> Self {
            unsafe { Self(vaddq_f32(self.0, o.0), vaddq_f32(self.1, o.1)) }
        }
        #[inline(always)]
        fn minus(self, o: Self) -> Self {
            unsafe { Self(vsubq_f32(self.0, o.0), vsubq_f32(self.1, o.1)) }
        }
        #[inline(always)]
        fn times(self, o: Self) -> Self {
            unsafe { Self(vmulq_f32(self.0, o.0), vmulq_f32(self.1, o.1)) }
        }
        #[inline(always)]
        fn mad(self, a: Self, b: Self) -> Self {
            unsafe { Self(vfmaq_f32(b.0, self.0, a.0), vfmaq_f32(b.1, self.1, a.1)) }
        }
        #[inline(always)]
        fn nmad(self, a: Self, b: Self) -> Self {
            unsafe { Self(vfmsq_f32(b.0, self.0, a.0), vfmsq_f32(b.1, self.1, a.1)) }
        }
        #[inline(always)]
        fn above(self) -> Self {
            unsafe { Self(vmaxq_f32(self.0, vdupq_n_f32(0.0)), vmaxq_f32(self.1, vdupq_n_f32(0.0))) }
        }
        #[inline(always)]
        fn sum(self) -> f32 {
            unsafe { vaddvq_f32(vaddq_f32(self.0, self.1)) }
        }
        #[inline(always)]
        fn sums(of: [Self; LANES]) -> Self {
            unsafe {
                let [a, b, c, d, e, f, g, h] = of.map(|x| vaddq_f32(x.0, x.1));
                Self(vpaddq_f32(vpaddq_f32(a, b), vpaddq_f32(c, d)), vpaddq_f32(vpaddq_f32(e, f), vpaddq_f32(g, h)))
            }
        }
    }
}

/// Anywhere else: eight of them in a row.
#[derive(Clone, Copy)]
pub struct Plain([f32; LANES]);

impl Lanes for Plain {
    const FMA: bool = false;
    #[inline(always)]
    fn all(x: f32) -> Self {
        Self([x; LANES])
    }
    #[inline(always)]
    fn of(x: &[f32; LANES]) -> Self {
        Self(*x)
    }
    #[inline(always)]
    fn put(self, to: &mut [f32; LANES]) {
        *to = self.0;
    }
    #[inline(always)]
    fn plus(self, o: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + o.0[i]))
    }
    #[inline(always)]
    fn minus(self, o: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] - o.0[i]))
    }
    #[inline(always)]
    fn times(self, o: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] * o.0[i]))
    }
    #[inline(always)]
    fn mad(self, a: Self, b: Self) -> Self {
        self.times(a).plus(b)
    }
    #[inline(always)]
    fn nmad(self, a: Self, b: Self) -> Self {
        b.minus(self.times(a))
    }
    #[inline(always)]
    fn above(self) -> Self {
        Self(self.0.map(|x| x.max(0.0)))
    }
    #[inline(always)]
    fn sum(self) -> f32 {
        let x = self.0;
        ((x[0] + x[4]) + (x[2] + x[6])) + ((x[1] + x[5]) + (x[3] + x[7]))
    }
    #[inline(always)]
    fn sums(of: [Self; LANES]) -> Self {
        Self(of.map(Self::sum))
    }
}

#[cfg(target_arch = "aarch64")]
pub use arm::Neon as Base;
#[cfg(target_arch = "x86_64")]
pub use x86::{Avx, Sse as Base};
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub type Base = Plain;

/// Defines `$name` as a dispatcher over two compilations of `$body`, which
/// is told whether multiplications and additions can be fused.
#[macro_export]
macro_rules! dispatch {
    ($(#[$m:meta])* $v:vis fn $name:ident($($a:ident : $t:ty),* $(,)?) $(-> $r:ty)? = $body:ident) => {
        $crate::dispatch!(@ $(#[$m])* $v fn $name($($a: $t),*) $(-> $r)? = $body, true, false);
    };
    ($(#[$m:meta])* $v:vis fn $name:ident($($a:ident : $t:ty),* $(,)?) $(-> $r:ty)? = $body:ident in eights) => {
        $crate::dispatch!(@ $(#[$m])* $v fn $name($($a: $t),*) $(-> $r)? = $body, $crate::dsp::simd::Avx, $crate::dsp::simd::Base);
    };
    (@ $(#[$m:meta])* $v:vis fn $name:ident($($a:ident : $t:ty),*) $(-> $r:ty)? = $body:ident, $fast:tt $(:: $fast2:tt)*, $base:tt $(:: $base2:tt)*) => {
        $(#[$m])*
        #[inline]
        $v fn $name(simd: $crate::dsp::simd::Simd, $($a: $t),*) $(-> $r)? {
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                unsafe fn fast($($a: $t),*) $(-> $r)? { $body::<$fast $(:: $fast2)*>($($a),*) }
                if simd == $crate::dsp::simd::Simd::Avx2 {
                    // SAFETY: only constructed after detecting both features.
                    return unsafe { fast($($a),*) };
                }
            }
            let _ = simd;
            $body::<$base $(:: $base2)*>($($a),*)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check<L: Lanes>() -> Vec<f32> {
        let a = [0.5f32, -1.0, 2.0, 3.5, -4.0, 5.0, 0.25, 7.0];
        let b = [1.0f32, 2.0, -3.0, 4.0, 5.0, -6.0, 7.0, 0.5];
        let (x, y) = (L::of(&a), L::of(&b));
        let mut out = Vec::new();
        for v in [x.plus(y), x.minus(y), x.times(y), x.mad(y, L::all(0.5)), x.nmad(y, L::all(0.5)), x.above(), L::sums(std::array::from_fn(|i| x.times(L::all(i as f32)))), L::none()] {
            let mut t = [9.0; LANES];
            v.put(&mut t);
            out.extend(t);
        }
        out.push(x.sum());
        out
    }

    #[test]
    fn eight_are_eight_everywhere() {
        let want = check::<Plain>();
        assert_eq!(want[48..56], [0.0, 13.25, 26.5, 39.75, 53.0, 66.25, 79.5, 92.75]);
        assert_eq!(check::<Base>(), want);
        #[cfg(target_arch = "x86_64")]
        if Simd::detect() == Simd::Avx2 {
            #[target_feature(enable = "avx2,fma")]
            unsafe fn fast() -> Vec<f32> {
                check::<Avx>()
            }
            // SAFETY: both features were found.
            assert_eq!(unsafe { fast() }, want);
        }
    }
}
