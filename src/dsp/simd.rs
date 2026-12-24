//! One loop, compiled for the machine it finds itself on.
//!
//! The resonators are plain arrays and the loops are written so that the
//! compiler can put eight of them in a register. On x86-64 the published
//! binaries must run on anything, so the hot functions exist twice: as they
//! come, and with AVX2 + FMA, chosen when the engine is built. On Apple
//! Silicon the baseline already has everything.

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

/// Defines `$name` as a dispatcher over two compilations of `$body`.
#[macro_export]
macro_rules! dispatch {
    ($(#[$m:meta])* $v:vis fn $name:ident($($a:ident : $t:ty),* $(,)?) $(-> $r:ty)? = $body:ident) => {
        $(#[$m])*
        #[inline]
        $v fn $name(simd: $crate::dsp::simd::Simd, $($a: $t),*) $(-> $r)? {
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                unsafe fn fast($($a: $t),*) $(-> $r)? { $body::<true>($($a),*) }
                if simd == $crate::dsp::simd::Simd::Avx2 {
                    // SAFETY: only constructed after detecting both features.
                    return unsafe { fast($($a),*) };
                }
            }
            let _ = simd;
            $body::<false>($($a),*)
        }
    };
}
