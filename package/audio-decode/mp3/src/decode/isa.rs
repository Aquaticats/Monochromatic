//! Which instruction set the decode kernels may use.
//!
//! What:
//!     This module answers two questions at run time:
//!     does a SIMD twin of the scalar kernels exist and can this CPU run it,
//!     and should the decoder take that twin?
//!     SIMD means single instruction,
//!     multiple data:
//!     one CPU instruction works on several time samples at once.
//!     The twins are arithmetically identical to the scalar kernels,
//!     so choosing between them changes speed only.
//!     Example:
//!     on an x86-64 machine with AVX2,
//!     `simd_available` is true on both x86-64 and aarch64 if the CPU supports the required feature,
//!     while a scalar-only build returns false.
//! Why:
//!     With the `env-tuning` cargo feature,
//!     `MP3_ISA=scalar` forces every kernel onto its scalar twin,
//!     read ONCE per process.
//!     It exists for two measurements that no build flag can give cleanly:
//!     the ISA-rung A/B (the value of every vector kernel at once,
//!     with the same binary on both arms),
//!     and the scalar-arm census (proof that the slow arm is not also what production runs).
//!     Both arms are bit-identical by construction,
//!     so flipping it changes speed only.
//!     The feature is off by default:
//!     a shipping decoder never reads the environment,
//!     so no variable can change which kernels it runs.
//! Gotcha:
//!     `use_simd` and `use_avx2` cache their answer in a `OnceLock`,
//!     so the environment override is read at most once per process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function simdAvailable(): boolean { return runtimeHasAvx() || isAarch64(); }
//! function useSimd(): boolean { return cached ??= simdAvailable() && !forcedScalar(); }
//! function useAvx2(): boolean { return runtimeHasAvx2() && useSimd(); }
//! ```

/// A SIMD twin exists AND can run on this CPU (raw,
/// ignores the override):
/// AVX by runtime detection on x86_64;
/// NEON on aarch64,
/// where it is baseline
/// (every AArch64 core has it,
/// so there is nothing to detect);
/// `simd128` on wasm32 when the build enables it (wasm has no runtime detection);
/// none elsewhere.
///
/// What:
///     `fn simd_available() -> bool` is a raw capability query:
///     it checks whether the CPU can run the vectorized kernels,
///     ignoring the environment override.
///     Example:
///     on an x86-64 machine without AVX it returns false even though the binary exists;
///     on this project's supported AArch64 CPUs it returns true because NEON is baseline.
/// Why:
///     `use_simd` combines this capability answer with the optional measurement override,
///     so the two questions stay separate and the raw answer can be reasoned about in tests.
///     On x86-64 the feature is detected at run time so one binary works on every AVX-capable CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function simdAvailable(): boolean {
///   if (isX86_64()) return runtimeDetect("avx");
///   if (isAarch64()) return true;
///   if (isWasm32()) return cfgFeature("simd128");
///   return false;
/// }
/// ```
#[inline]
#[must_use]
pub fn simd_available() -> bool {
    // What: on x86-64, ask the standard library's runtime CPU detector whether AVX is usable.
    // Why: x86-64 does not guarantee AVX, so the same binary must decide per machine.
    #[cfg(target_arch = "x86_64")]
    {
        return std::arch::is_x86_feature_detected!("avx");
    }
    // What: on aarch64, report true.
    // Why: NEON is part of the AArch64 baseline, so every AArch64 CPU running this code has it.
    #[cfg(target_arch = "aarch64")]
    {
        return true;
    }
    // What: on wasm32, report whether the build enabled the simd128 feature.
    // Why: wasm has no runtime CPU detection, so the feature flag fixed at compile time is the answer.
    #[cfg(target_arch = "wasm32")]
    {
        return cfg!(target_feature = "simd128");
    }
    // What: on every other architecture, report false.
    // Why: no SIMD twin exists for those targets.
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "wasm32"
    )))]
    {
        return false;
    }
}

/// `MP3_ISA=scalar` in the environment (`env-tuning` builds only).
///
/// What:
///     `fn forced_scalar() -> bool` reads the `MP3_ISA` environment variable and returns true only when it equals
///     `"scalar"`.
///     This version exists only when the `env-tuning` cargo feature is enabled.
///     Its sibling without the feature is a constant false.
/// Why:
///     Measurement builds need a way to force the scalar arms of both kernels at once;
///     shipping builds do not read the environment at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forcedScalar(): boolean { return process.env.MP3_ISA === "scalar"; }
/// ```
#[cfg(feature = "env-tuning")]
fn forced_scalar() -> bool {
    // What: compare the environment variable's value with the literal "scalar".
    // Why: only that exact value forces the scalar path; any other value leaves the CPU choice alone.
    matches!(std::env::var("MP3_ISA").as_deref(), Ok("scalar"))
}

/// Without `env-tuning` nothing can force the scalar kernels.
///
/// What:
///     `const fn forced_scalar() -> bool` always returns false in builds without the `env-tuning` feature.
///     Its sibling with the feature reads `MP3_ISA`.
/// Why:
///     A shipping decoder compiles out the environment read and always uses the detected best kernels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forcedScalar(): boolean { return false; }
/// ```
#[cfg(not(feature = "env-tuning"))]
const fn forced_scalar() -> bool {
    // What: return false unconditionally.
    // Why: without the measurement feature nothing may force the scalar path.
    return false;
}

/// What:
///     `fn shipping_simd()` returns whether this CPU can run a SIMD twin and the environment did not force scalar.
/// Why:
///     `use_simd` caches this answer in a `OnceLock`;
///     a named function path keeps the initializer free of a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shippingSimd(): boolean { return simdAvailable() && !forcedScalar(); }
/// ```
fn shipping_simd() -> bool {
    // What: combine the architecture capability check with the optional measurement override.
    // Why: SIMD is taken only when it exists and nothing forced the scalar arm.
    return simd_available() && !forced_scalar();
}

/// Whether the shipping path takes the SIMD kernels:
/// available AND not forced off.
///
/// What:
///     `fn use_simd() -> bool` caches the first answer in a process-wide `OnceLock`:
///     true when a SIMD twin can run on this CPU and the environment did not force scalar.
/// Why:
///     Every kernel asks this question on every granule;
///     caching it once avoids a CPUID query and an environment lookup on the hot path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useSimd(): boolean {
///   let v: boolean | undefined;
///   return v ??= simdAvailable() && !forcedScalar();
/// }
/// ```
#[inline]
pub fn use_simd() -> bool {
    /// What:
    ///     `static V` is the one process-wide cached answer to `use_simd`.
    /// Why:
    ///     `OnceLock` initializes it on the first call without a lock on later reads,
    ///     so every kernel can ask cheaply.
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // What: return the cached answer, initializing it from `simd_available() && !forced_scalar()` on first use.
    // Why: `get_or_init` runs the initializer once even with concurrent callers.
    return *V.get_or_init(shipping_simd);
}

/// Whether to run the copies of safe code compiled for AVX2:
/// [`use_simd`],
/// on an x86-64 CPU that has it.
/// They give the same bits;
/// lanes are all that differs.
///
/// What:
///     `fn use_avx2() -> bool` is true only on x86-64 when the shipping SIMD path is active and the CPU also reports
///     AVX2.
///     Example:
///     an AVX-only x86-64 CPU returns true from `simd_available` (for AVX) but false here;
///     an AArch64 machine returns false because this question is x86-64-only.
/// Why:
///     Some safe source copies are compiled with AVX2 target features to get wider vectors;
///     they are chosen only when both the general SIMD decision and the CPU support that instruction set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useAvx2(): boolean { return isX86_64() && useSimd() && runtimeDetect("avx2"); }
/// ```
#[inline]
#[must_use]
pub fn use_avx2() -> bool {
    // What: on x86-64, cache and return whether AVX2 is available and SIMD is active.
    // Why: this branch is the only one where the AVX2 copies exist.
    #[cfg(target_arch = "x86_64")]
    {
        /// What:
        ///     `static V` is the one process-wide cached answer to `use_avx2` on x86-64.
        /// Why:
        ///     `OnceLock` builds the answer once and every later caller reads it without locking.
        static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        // What: return the cached answer, initializing it from `shipping_avx2` on first use.
        // Why: one runtime capability check per process is enough.
        return *V.get_or_init(shipping_avx2);
    }
    // What: on every other architecture, return false.
    // Why: the AVX2 copies are compiled only for x86-64.
    #[cfg(not(target_arch = "x86_64"))]
    {
        return false;
    }
}

/// What:
///     `fn shipping_avx2()` returns whether the general SIMD path is active and the CPU reports AVX2.
/// Why:
///     `use_avx2` caches this answer in a `OnceLock`;
///     a named function path keeps the initializer free of a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shippingAvx2(): boolean { return useSimd() && runtimeDetect("avx2"); }
/// ```
#[cfg(target_arch = "x86_64")]
fn shipping_avx2() -> bool {
    // What: combine the general SIMD decision with the runtime AVX2 capability check.
    // Why: the AVX2 copies are taken only when both hold.
    return use_simd() && std::arch::is_x86_feature_detected!("avx2");
}
