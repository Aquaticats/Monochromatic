//! Which instruction set the decode kernels may use.
///
/// With the `env-tuning` cargo feature,
/// `MP3_ISA=scalar` forces every kernel
/// onto its scalar twin,
/// read ONCE per process.
/// It exists for two measurements
/// no build flag can give cleanly:
/// the ISA-rung A/B (the value of every vector
/// kernel at once,
/// same binary both arms) and the scalar-arm census (proof that
/// the slow arm is not also what production runs).
/// Both arms are bit-identical
/// by construction,
/// so flipping it changes speed only.
///
/// The feature is off by default:
/// a shipping decoder never reads the
/// environment,
/// so no variable can change which kernels it runs.
/// A SIMD twin exists AND can run on this CPU (raw,
/// ignores the override):
/// AVX by runtime detection on x86_64;
/// NEON on aarch64,
/// where it is baseline
/// (every AArch64 core has it,
/// so there is nothing to detect);
/// `simd128` on
/// wasm32 when the build enables it (wasm has no runtime detection);
/// none
/// elsewhere.
#[inline]
#[must_use]
pub fn simd_available() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        return std::arch::is_x86_feature_detected!("avx");
    }
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
    #[cfg(target_arch = "wasm32")]
    {
        cfg!(target_feature = "simd128")
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "wasm32"
    )))]
    {
        false
    }
}

/// `MP3_ISA=scalar` in the environment (`env-tuning` builds only).
#[cfg(feature = "env-tuning")]
fn forced_scalar() -> bool {
    matches!(std::env::var("MP3_ISA").as_deref(), Ok("scalar"))
}

/// Without `env-tuning` nothing can force the scalar kernels.
#[cfg(not(feature = "env-tuning"))]
const fn forced_scalar() -> bool {
    return false;
}

/// Whether the shipping path takes the SIMD kernels:
/// available AND not forced off.
#[inline]
pub fn use_simd() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    return *V.get_or_init(|| return simd_available() && !forced_scalar());
}

/// Whether to run the copies of safe code compiled for AVX2:
/// [`use_simd`],
/// on an
/// x86-64 CPU that has it.
/// They give the same bits;
/// lanes are all that differs.
#[inline]
#[must_use]
pub fn use_avx2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        return *V
            .get_or_init(|| return use_simd() && std::arch::is_x86_feature_detected!("avx2"));
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}
